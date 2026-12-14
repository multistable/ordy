// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's policy of selection, read from the table `impact` of its configuration: each key closed, each entry's `why` asked for (section 7 of `docs/spec/impact.md`).

use std::collections::BTreeSet;

use declarations::Why;
use graph::{Graph, Head, Selector};
use impact::{Declared, Group, Owes, Paths, Policy, Stand, StandsFor};
use ports::{Tool, Value};

use spelling::distance;

use crate::Because;
use crate::check::Unjudged;
use crate::question::strict;

/// The keys of the table `impact`.
const KEYS: [&str; 9] = [
    "suite",
    "ceiling",
    "fresh_for",
    "recording",
    "decline",
    "everything",
    "owes",
    "stands_for",
    "inert",
];

/// The keys of an entry of each list of the table `impact`.
const ENTRIES: [(&str, &[&str]); 4] = [
    ("everything", &["change", "why"]),
    ("owes", &["change", "tests", "why"]),
    ("stands_for", &["change", "as", "up", "why"]),
    ("inert", &["change", "why"]),
];

/// The longest that `fresh_for` may state, in seconds: 72 hours, which a
/// policy may shorten and never lengthen.
const LONGEST: i64 = impact::FRESH_FOR;

/// What reads a policy: the configuration's file, and the empty graph that
/// a selector naming the member in hand is refused on.
struct Reading<'a> {
    /// The configuration's file, by its path from the top.
    file: &'a str,
    /// A graph of nothing.
    empty: &'a Graph<'a, Head>,
}

/// One step of a key's path, as [`ports::Projects::paths`] writes one: its
/// name, read from its quotes where it is quoted, and the place of a table
/// of a list, counted from 1, where it is one.
struct Step {
    /// The key's name.
    name: String,
    /// The place of a table of the list that the key holds, where it is one.
    place: Option<usize>,
}

/// Returns the first step of `rest`, a path that [`ports::Projects::paths`]
/// writes or what follows a step of one, with what follows it; none where
/// it writes none.
fn step(rest: &str) -> Option<(Step, &str)> {
    let (name, after) = if let Some(quoted) = rest.strip_prefix('"') {
        let mut name = String::new();
        let mut chars = quoted.char_indices();
        let end = loop {
            match chars.next()? {
                (_, '\\') => name.push(chars.next()?.1),
                (at, '"') => break at + 1,
                (_, other) => name.push(other),
            }
        };
        (name, quoted.get(end..)?)
    } else {
        let end = rest.find(['.', '[']).unwrap_or(rest.len());
        (rest.get(..end)?.to_owned(), rest.get(end..)?)
    };
    let Some(counted) = after.strip_prefix('[') else {
        return Some((Step { name, place: None }, after));
    };
    let (number, after) = counted.split_once(']')?;
    let place = Some(number.parse().ok()?);
    Some((Step { name, place }, after))
}

/// Returns the steps of `path`, a path that [`ports::Projects::paths`]
/// writes; none where it writes none.
fn steps(path: &str) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    let mut rest = path;
    loop {
        let (step, after) = step(rest)?;
        steps.push(step);
        let Some(next) = after.strip_prefix('.') else {
            return after.is_empty().then_some(steps);
        };
        rest = next;
    }
}

/// Returns the keys that the last step of `steps`, a key's path beneath the
/// table `impact`, may be, where they are known, with the path above it as
/// a known key's path is written: the table's own for a key of it, and an
/// entry's for a key of an entry of a list; none for a key deeper, whose
/// value is refused as its key's.
fn known(steps: &[Step]) -> Option<(&'static [&'static str], String)> {
    match steps {
        [_] => Some((&KEYS, "impact".to_owned())),
        [list, _] => {
            let place = list.place?;
            let keys = ENTRIES.iter().find(|(name, _)| *name == list.name)?.1;
            Some((keys, format!("impact.{}[{place}]", list.name)))
        }
        _ => None,
    }
}

/// The key of a configuration that holds the policy.
pub(crate) const KEY: &str = "impact";

/// Returns the line at which `document`, the configuration's table, writes
/// the key at `steps` beneath its table `impact`: the line of the deepest
/// key of them that it holds, or the table's own where it holds none.
fn written_at(document: &declarations::Table, steps: &[Step]) -> u32 {
    let Some(entry) = document.entry(KEY) else {
        return document.line;
    };
    let mut line = entry.line;
    let mut value = &entry.value;
    for step in steps {
        let declarations::Value::Table(table) = value else {
            return line;
        };
        let Some(entry) = table.entry(&step.name) else {
            return line;
        };
        line = entry.line;
        value = &entry.value;
        if let Some(place) = step.place {
            let declarations::Value::List(items) = value else {
                return line;
            };
            let Some((at, item)) = place.checked_sub(1).and_then(|at| items.get(at)) else {
                return line;
            };
            line = *at;
            value = item;
        }
    }
    line
}

/// Returns the refusal of the first key of `paths`, the keys beneath the
/// table `impact` in the order that they come in, each named apart from its
/// path, that this version does not know, with the known key nearest to it
/// and its line in `document`, the configuration's table; none where it
/// knows each.
pub(crate) fn unknown(
    file: &str,
    paths: &[String],
    document: &declarations::Table,
) -> Option<Unjudged> {
    for path in paths {
        let Some(steps) = steps(path) else {
            continue;
        };
        let Some(((keys, above), last)) = known(&steps).zip(steps.last()) else {
            continue;
        };
        if keys.contains(&last.name.as_str()) {
            continue;
        }
        let nearest = keys.iter().min_by_key(|key| distance(&last.name, key));
        let nearest = nearest.map_or_else(String::new, |key| format!("{above}.{key}"));
        return Some(Unjudged::UnknownKey {
            file: file.to_owned(),
            key: format!("{KEY}.{path}"),
            nearest,
            line: written_at(document, &steps),
        });
    }
    None
}

impl Reading<'_> {
    /// Returns the refusal of the value at `key`, as `why` says.
    fn invalid(&self, key: &str, why: impl Into<Why>) -> Unjudged {
        Unjudged::InvalidConfiguration {
            file: self.file.to_owned(),
            line: None,
            why: Because::of(Why::words(format!("`{key}` ")).and(why.into())),
        }
    }

    /// Returns the text at `key` of `table`, where it holds one.
    fn text<'t>(&self, table: &'t Tool, at: &str, key: &str) -> Result<Option<&'t str>, Unjudged> {
        match table.get(key) {
            None => Ok(None),
            Some(Value::Text(text)) if !text.is_empty() => Ok(Some(text)),
            Some(_) => Err(self.invalid(&format!("{at}.{key}"), "is no text that is not empty")),
        }
    }

    /// Returns the selector that the text at `key` of `table` writes,
    /// where it holds one, read from the top.
    fn selector(&self, table: &Tool, at: &str, key: &str) -> Result<Option<Selector>, Unjudged> {
        let Some(text) = self.text(table, at, key)? else {
            return Ok(None);
        };
        let named = format!("{at}.{key}");
        let read = Selector::read(text, "").map_err(|refusal| {
            let why = Why::selector(refusal.reason);
            self.invalid(&named, Why::words("writes no selector: ").and(why))
        })?;
        let followed = graph::Followed::up_to(graph::Point::Mentioned);
        read.set(self.empty, strict(&followed), None)
            .map_err(|unbound| self.invalid(&named, format!("writes no selector: {unbound}")))?;
        Ok(Some(read))
    }

    /// Returns the paths of `change` of `table`, a text or a list of texts,
    /// each a path, a folder or a glob, where it holds them.
    fn paths(&self, table: &Tool, at: &str) -> Result<Option<Paths>, Unjudged> {
        let named = format!("{at}.change");
        let texts: Vec<&str> = match table.get("change") {
            None => return Ok(None),
            Some(Value::Text(text)) => vec![text.as_str()],
            Some(Value::List(items)) if !items.is_empty() => items
                .iter()
                .map(|item| match item {
                    Value::Text(text) => Ok(text.as_str()),
                    Value::Boolean(_) | Value::Written(_) | Value::List(_) | Value::Table(_) => {
                        Err(self.invalid(&named, "holds a value that is no text"))
                    }
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err(self.invalid(&named, "is no text and no list of texts")),
        };
        let mut paths = Vec::with_capacity(texts.len());
        for text in texts {
            let read = Selector::read(text, "")
                .ok()
                .filter(|read| read.names_path("").is_some())
                .ok_or_else(|| {
                    self.invalid(
                        &named,
                        Why::words("holds `")
                            .quoting(text)
                            .then("`, which is no path, folder or glob"),
                    )
                })?;
            paths.push(read);
        }
        Ok(Some(Paths(paths)))
    }

    /// Returns the entries of the list of tables at `key` of `table`, each
    /// read by `entry` with its name, as `impact.owes[1]` names the first.
    fn entries<T>(
        &self,
        table: &Tool,
        key: &str,
        entry: impl Fn(&Self, &Tool, &str) -> Result<T, Unjudged>,
    ) -> Result<Vec<T>, Unjudged> {
        let named = format!("impact.{key}");
        let items = match table.get(key) {
            None => return Ok(Vec::new()),
            Some(Value::List(items)) => items,
            Some(_) => return Err(self.invalid(&named, "is no array of tables")),
        };
        items
            .iter()
            .enumerate()
            .map(|(place, item)| {
                let at = format!("{named}[{}]", place + 1);
                match item {
                    Value::Table(inner) => entry(self, inner, &at),
                    Value::Text(_) | Value::Boolean(_) | Value::Written(_) | Value::List(_) => {
                        Err(self.invalid(&at, "is no table"))
                    }
                }
            })
            .collect()
    }

    /// Returns the `why` of the entry `table`, which every entry holds.
    fn why(&self, table: &Tool, at: &str) -> Result<String, Unjudged> {
        self.text(table, at, "why")?
            .filter(|why| !why.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| self.invalid(at, "holds no `why`, which every entry gives"))
    }

    /// Returns an entry that holds some changed paths, with why.
    fn declared(&self, table: &Tool, at: &str) -> Result<Declared, Unjudged> {
        let change = self
            .paths(table, at)?
            .ok_or_else(|| self.invalid(at, "holds no `change`"))?;
        Ok(Declared {
            change,
            why: self.why(table, at)?,
        })
    }

    /// Returns an entry of `owes`.
    fn owes(&self, table: &Tool, at: &str) -> Result<Owes, Unjudged> {
        let tests = self
            .selector(table, at, "tests")?
            .ok_or_else(|| self.invalid(at, "holds no `tests`"))?;
        Ok(Owes {
            change: self.paths(table, at)?,
            tests,
            why: self.why(table, at)?,
        })
    }

    /// Returns an entry of `stands_for`.
    fn stands_for(&self, table: &Tool, at: &str) -> Result<StandsFor, Unjudged> {
        let change = self
            .paths(table, at)?
            .ok_or_else(|| self.invalid(at, "holds no `change`"))?;
        let up = match table.get("up") {
            None => None,
            Some(Value::Written(number)) => Some(
                number
                    .parse::<usize>()
                    .ok()
                    .filter(|up| *up > 0)
                    .ok_or_else(|| {
                        self.invalid(&format!("{at}.up"), "is no whole number from 1")
                    })?,
            ),
            Some(_) => return Err(self.invalid(&format!("{at}.up"), "is no whole number from 1")),
        };
        let stands = match (self.text(table, at, "as")?, up) {
            (Some("package"), None) => Stand::Package,
            (Some("folder"), up) => Stand::Folder(up.unwrap_or(1)),
            (Some("package"), Some(_)) => {
                return Err(self.invalid(&format!("{at}.up"), "is given beside `as = \"package\"`"));
            }
            _ => return Err(self.invalid(&format!("{at}.as"), "is neither `package` nor `folder`")),
        };
        Ok(StandsFor {
            change,
            stands,
            why: self.why(table, at)?,
        })
    }
}

/// The finest share that a ceiling is read to: a billionth.
const FINEST: u64 = 1_000_000_000;

/// Returns the share that `written`, a number as TOML writes it, a whole
/// one or one with a fraction or an exponent, states: from 0 to one half,
/// as a fraction in its lowest terms, read to the nearest billionth.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the share is from 0 to one half, so a billion times it, rounded, is a whole number from 0 to half a billion"
)]
fn share(written: &str) -> Option<(usize, usize)> {
    let number: f64 = written.replace('_', "").parse().ok()?;
    if !(0.0..=0.5).contains(&number) {
        return None;
    }
    let above = (number * 1e9).round() as u64;
    let common = gcd(above, FINEST).max(1);
    let lowest = (above / common, FINEST / common);
    Some((
        usize::try_from(lowest.0).ok()?,
        usize::try_from(lowest.1).ok()?,
    ))
}

/// Returns the greatest common divisor of `one` and `other`.
const fn gcd(mut one: u64, mut other: u64) -> u64 {
    while other != 0 {
        let rest = one % other;
        one = other;
        other = rest;
    }
    one
}

/// Returns the seconds that `written`, a whole number of hours followed by
/// `h` or of days followed by `d`, its digits alone, states.
fn span(written: &str) -> Option<i64> {
    let (number, each) = match written.strip_suffix('h') {
        Some(hours) => (hours, 60 * 60),
        None => (written.strip_suffix('d')?, 24 * 60 * 60),
    };
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number: i64 = number.parse().ok()?;
    number.checked_mul(each)
}

/// Returns the policy that `table`, the table `impact` of the configuration
/// at `file`, states, each selector refused where it names the member in
/// hand, as `empty`, a graph of nothing, shows. Its keys, which the file
/// writes in the order of the paths beside it, are closed with the
/// configuration's before any value is read ([`unknown`]).
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], where a value is not what its key
/// takes, a `ceiling` is above one half or a `fresh_for` above 72 hours, a
/// selector writes none, a path is no path, an entry holds no `why` or a
/// blank one, or one of `everything`, `stands_for` and `inert` holds no
/// `change`.
pub(crate) fn policy(
    file: &str,
    (table, _): (&Tool, &[String]),
    empty: &Graph<'_, Head>,
) -> Result<Policy, Unjudged> {
    let reading = Reading { file, empty };
    let ceiling = match table.get("ceiling") {
        None => None,
        Some(Value::Written(number)) => Some(share(number).ok_or_else(|| {
            reading.invalid("impact.ceiling", "is no share from 0 to one half, 0.5")
        })?),
        Some(_) => {
            return Err(reading.invalid("impact.ceiling", "is no share from 0 to one half, 0.5"));
        }
    };
    let fresh_for = reading
        .text(table, "impact", "fresh_for")?
        .map(|written| {
            span(written)
                .filter(|seconds| *seconds <= LONGEST)
                .ok_or_else(|| {
                    reading.invalid(
                        "impact.fresh_for",
                        "is no whole number of hours or days up to 72 hours, as `24h` or `3d`",
                    )
                })
        })
        .transpose()?;
    let decline = match table.get("decline") {
        None => BTreeSet::new(),
        Some(Value::List(items)) => items
            .iter()
            .map(|item| match item {
                Value::Text(name) => Group::named(name).ok_or_else(|| {
                    reading.invalid(
                        "impact.decline",
                        Why::words("holds `")
                            .quoting(name)
                            .then("`, which is no group of the default inputs"),
                    )
                }),
                Value::Boolean(_) | Value::Written(_) | Value::List(_) | Value::Table(_) => {
                    Err(reading.invalid("impact.decline", "holds a value that is no text"))
                }
            })
            .collect::<Result<_, _>>()?,
        Some(_) => return Err(reading.invalid("impact.decline", "is no list of groups")),
    };
    Ok(Policy {
        suite: reading.selector(table, "impact", "suite")?,
        ceiling,
        fresh_for,
        recording: reading
            .text(table, "impact", "recording")?
            .map(str::to_owned),
        decline,
        everything: reading.entries(table, "everything", Reading::declared)?,
        owes: reading.entries(table, "owes", Reading::owes)?,
        stands_for: reading.entries(table, "stands_for", Reading::stands_for)?,
        inert: reading.entries(table, "inert", Reading::declared)?,
    })
}

/// Returns what of `policy` refuses `impact` on `head`, a sentence for a
/// refusal of its configuration: a `suite` that names no test of the head,
/// among which nothing could be chosen.
pub(crate) fn unmatched(policy: &Policy, head: &Graph<'_, Head>) -> Option<String> {
    let none = policy.suite.is_some() && policy.suite_of(head).is_empty();
    none.then(|| "`impact.suite` names no test of the head".to_owned())
}

/// Returns what of `policy` refuses `check` on `head`: what [`unmatched`]
/// gives, then each `tests` of an entry of `owes` that names no test of the
/// head, a finding of the declarations (7.6 of `docs/spec/impact.md`).
pub(crate) fn unmatched_declarations(policy: &Policy, head: &Graph<'_, Head>) -> Option<String> {
    unmatched(policy, head).or_else(|| {
        let place = policy
            .owes
            .iter()
            .position(|entry| !entry.names_a_test(head))?;
        Some(format!(
            "`impact.owes[{}].tests` names no test of the head",
            place + 1
        ))
    })
}
