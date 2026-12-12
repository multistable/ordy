// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's policy of selection, read from the table `impact` of its configuration: each key closed, each entry's `why` asked for (section 7 of `docs/spec/impact.md`).

use std::collections::BTreeSet;

use graph::{Graph, Head, Selector};
use impact::{Declared, Group, Owes, Paths, Policy, Stand, StandsFor};
use ports::{Tool, Value};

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

/// What reads a policy: the configuration's file, the empty graph that a
/// selector naming the member in hand is refused on, and the key that
/// holds what is read.
struct Reading<'a> {
    /// The configuration's file, by its path from the top.
    file: &'a str,
    /// A graph of nothing.
    empty: &'a Graph<'a, Head>,
}

impl Reading<'_> {
    /// Returns the refusal of the value at `key`, as `why` says.
    fn invalid(&self, key: &str, why: &str) -> Unjudged {
        Unjudged::InvalidConfiguration {
            file: self.file.to_owned(),
            why: format!("`{key}` {why}"),
        }
    }

    /// Returns the refusal of the first of `table`'s keys, in the order of
    /// their names, that `known` does not hold, named under `at`.
    fn closed(&self, at: &str, table: &Tool, known: &[&str]) -> Result<(), Unjudged> {
        match table.keys().find(|key| !known.contains(&key.as_str())) {
            Some(key) => Err(Unjudged::UnknownKey {
                file: self.file.to_owned(),
                key: format!("{at}.{key}"),
            }),
            None => Ok(()),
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
            .map(str::to_owned)
            .ok_or_else(|| self.invalid(at, "holds no `why`, which every entry gives"))
    }

    /// Returns an entry that holds some changed paths, with why.
    fn declared(&self, table: &Tool, at: &str) -> Result<Declared, Unjudged> {
        self.closed(at, table, &["change", "why"])?;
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
        self.closed(at, table, &["change", "tests", "why"])?;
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
        self.closed(at, table, &["change", "as", "up", "why"])?;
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

/// Returns the share that `written`, a number as TOML writes it, states:
/// from 0 to 1, as a fraction.
fn share(written: &str) -> Option<(usize, usize)> {
    let (whole, part) = written.split_once('.').unwrap_or((written, ""));
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(part) || part.len() > 9 {
        return None;
    }
    let below = 10_usize.checked_pow(u32::try_from(part.len()).ok()?)?;
    let above = format!("{whole}{part}").parse::<usize>().ok()?;
    (above <= below).then_some((above, below))
}

/// Returns the seconds that `written`, a whole number of hours followed by
/// `h` or of days followed by `d`, states.
fn span(written: &str) -> Option<i64> {
    let (number, each) = match written.strip_suffix('h') {
        Some(hours) => (hours, 60 * 60),
        None => (written.strip_suffix('d')?, 24 * 60 * 60),
    };
    let number: i64 = number.parse().ok().filter(|number| *number >= 0)?;
    number.checked_mul(each)
}

/// Returns the policy that `table`, the table `impact` of the configuration
/// at `file`, states, each selector refused where it names the member in
/// hand, as `empty`, a graph of nothing, shows.
///
/// # Errors
///
/// [`Unjudged::UnknownKey`], with the first key that this version does not
/// know, of the table or of an entry, in the order of the keys' names;
/// [`Unjudged::InvalidConfiguration`], where a value is not what its key
/// takes, a selector writes none, a path is no path, an entry holds no
/// `why`, or one of `everything`, `stands_for` and `inert` holds no
/// `change`.
pub(crate) fn policy(
    file: &str,
    table: &Tool,
    empty: &Graph<'_, Head>,
) -> Result<Policy, Unjudged> {
    let reading = Reading { file, empty };
    reading.closed("impact", table, &KEYS)?;
    let ceiling = match table.get("ceiling") {
        None => None,
        Some(Value::Written(number)) => Some(
            share(number)
                .ok_or_else(|| reading.invalid("impact.ceiling", "is no share from 0 to 1"))?,
        ),
        Some(_) => return Err(reading.invalid("impact.ceiling", "is no share from 0 to 1")),
    };
    let fresh_for = reading
        .text(table, "impact", "fresh_for")?
        .map(|written| {
            span(written).ok_or_else(|| {
                reading.invalid(
                    "impact.fresh_for",
                    "is no whole number of hours or days, as `72h` or `3d`",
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
