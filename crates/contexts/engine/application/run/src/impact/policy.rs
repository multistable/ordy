// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's policy of selection, read from the table `impact` of its configuration: each key closed, each entry's `why` asked for (section 7 of `docs/spec/impact.md`).

use std::collections::BTreeSet;

use graph::{Graph, Head, Selector};
use impact::{Declared, Group, Owes, Paths, Policy, Stand, StandsFor};
use ports::{Tool, Value};

use spelling::distance;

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

/// Returns the keys that the key at `path`, a path beneath the table
/// `impact` as [`ports::Projects::paths`] writes one, may be, where they
/// are known: the table's own for a key of it, and an entry's for a key of
/// an entry of a list; none for a key deeper, whose value is refused as
/// its key's.
fn known(path: &str) -> Option<&'static [&'static str]> {
    let Some((above, _)) = path.rsplit_once('.') else {
        return Some(&KEYS);
    };
    let (list, place) = above.split_once('[')?;
    let counted = place
        .strip_suffix(']')?
        .bytes()
        .all(|byte| byte.is_ascii_digit());
    let keys = ENTRIES.iter().find(|(name, _)| *name == list)?.1;
    counted.then_some(keys)
}

/// Returns the refusal of the first key of `paths`, the keys beneath the
/// table `impact` in the order that they come in, that this version does
/// not know, with the known key nearest to it, where one is.
///
/// # Errors
///
/// [`Unjudged::UnknownKey`], at that key.
fn closed(file: &str, paths: &[String]) -> Result<(), Unjudged> {
    for path in paths {
        let Some(keys) = known(path) else {
            continue;
        };
        let name = path
            .rsplit_once('.')
            .map_or(path.as_str(), |(_, name)| name);
        if keys.contains(&name) {
            continue;
        }
        let nearest = keys
            .iter()
            .min_by_key(|key| distance(name, key))
            .map_or_else(String::new, |key| {
                let above = path.rsplit_once('.').map(|(above, _)| above);
                above.map_or_else(
                    || format!("impact.{key}"),
                    |above| format!("impact.{above}.{key}"),
                )
            });
        return Err(Unjudged::UnknownKey {
            file: file.to_owned(),
            key: format!("impact.{path}"),
            nearest,
        });
    }
    Ok(())
}

impl Reading<'_> {
    /// Returns the refusal of the value at `key`, as `why` says.
    fn invalid(&self, key: &str, why: &str) -> Unjudged {
        Unjudged::InvalidConfiguration {
            file: self.file.to_owned(),
            why: format!("`{key}` {why}"),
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
            self.invalid(&named, &format!("writes no selector: {}", refusal.reason))
        })?;
        let followed = graph::Followed::up_to(graph::Point::Mentioned);
        read.set(self.empty, strict(&followed), None)
            .map_err(|unbound| self.invalid(&named, &format!("writes no selector: {unbound}")))?;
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
                        &format!("holds `{text}`, which is no path, folder or glob"),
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
/// at `file`, states, its keys `paths` in the order that the file writes
/// them, each selector refused where it names the member in hand, as
/// `empty`, a graph of nothing, shows. Every key is closed before any value
/// is read.
///
/// # Errors
///
/// [`Unjudged::UnknownKey`], with the first key that this version does not
/// know, of the table or of an entry, in the order of `paths`, and the
/// known key nearest to it; [`Unjudged::InvalidConfiguration`], where a
/// value is not what its key takes, a `ceiling` is above one half or a
/// `fresh_for` above 72 hours, a selector writes none, a path is no path,
/// an entry holds no `why` or a blank one, or one of `everything`,
/// `stands_for` and `inert` holds no `change`.
pub(crate) fn policy(
    file: &str,
    (table, paths): (&Tool, &[String]),
    empty: &Graph<'_, Head>,
) -> Result<Policy, Unjudged> {
    closed(file, paths)?;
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
                        &format!("holds `{name}`, which is no group of the default inputs"),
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
