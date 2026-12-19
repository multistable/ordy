// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change's file has its form (`CHANGE-001`).
//!
//! A change's file is everything directly under `changes/` whose name does
//! not open with `.`. Its form is the one that `docs/versioning.md` gives:
//!
//! - its name is lower-case words joined by `-`, ended with `.toml`;
//! - its first line is the licence line, [`LICENCE`];
//! - it is TOML that holds the four keys of [`KEYS`], and no other;
//! - `kind` is one of [`KINDS`], and `breaks` is `true` or `false`;
//! - `surfaces` is a list of one name at least, each given once and each a
//!   row of the table of surfaces ([`held`]);
//! - `text` is a text of one line that ends with a full stop, and holds no
//!   bare address outside a code span ([`crate::changelog::text`]).
//!
//! Each fault is one finding, at its line. A key that is not one of the four
//! names the nearest of them in its fix; a key that the file lacks is not
//! reported when such a key is nearest to it, since that finding says how to
//! spell it.
//!
//! A file of the kind `removed` may name a surface that has left the table.
//! Where the base of the change is known and the change brings the file, the
//! name is one that the base's table held; a file that waits, or one read
//! with no base, is not held again, since the table that it was written
//! against is not to hand.
//!
//! Not judged: that `text` is one sentence, that `kind` and `breaks` say what
//! the change did, and that the surfaces named are the ones it touched,
//! which a person reads.

use toml::de::{DeTable, DeValue};

use crate::changelog::nearest::nearest;
use crate::changelog::surfaces::{PAGE, Table, entry};
use crate::changelog::text::address;
use crate::finding::Finding;
use crate::map::table::line_of;

/// The id of a change's file that has not its form.
pub const LINT: &str = "CHANGE-001";

/// The folder that holds a file for each change, from the root.
pub const FOLDER: &str = "changes";

/// The first line of a change's file. The tag is written in two parts, as
/// `reuse` reads the whole tag anywhere in a file as that file's own licence.
pub const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0");

/// The keys that a change's file holds, and no other.
pub const KEYS: [&str; 4] = ["kind", "breaks", "surfaces", "text"];

/// The kinds of change.
pub const KINDS: [&str; 6] = [
    "added",
    "changed",
    "deprecated",
    "removed",
    "fixed",
    "security",
];

/// The kind of a change that takes a surface out of the table.
pub const REMOVED: &str = "removed";

/// Holds what a change's file says: the value of each of its four keys, as
/// far as each reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    /// Its `kind`, when that is a text.
    pub kind: Option<String>,
    /// Its `breaks`, when that is `true` or `false`.
    pub breaks: Option<bool>,
    /// Each text of its `surfaces`, a row of the table or not, once.
    pub surfaces: Vec<String>,
    /// Its `text`, when that is a text.
    pub text: Option<String>,
}

impl Said {
    /// Returns what the file says as a reader reads it: its `text` in lower
    /// case, with each run of white space as one space and none at its ends,
    /// and its `surfaces` in the order of their spelling. Two files that say
    /// the same so say one thing.
    #[must_use]
    pub fn as_read(&self) -> Self {
        let mut surfaces = self.surfaces.clone();
        surfaces.sort_unstable();
        Self {
            kind: self.kind.clone(),
            breaks: self.breaks,
            surfaces,
            text: self.text.as_ref().map(|text| {
                text.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase()
            }),
        }
    }
}

/// Holds a change's file, once read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// What it says.
    pub said: Said,
    /// The line of each name of `said.surfaces`, counted from 1.
    pub lines: Vec<u32>,
    /// One finding for each fault of its form, sorted.
    pub faults: Vec<Finding>,
}

/// Names what is known of the surfaces that have left the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left<'a> {
    /// These names left it against the base of the change.
    Known(&'a [String]),
    /// Nothing is known: no base is to hand, or the file was not brought by
    /// the change.
    Unknown,
}

/// Returns whether `name` is lower-case words joined by `-` and ended with
/// `.toml`: each word is letters from `a` to `z` and digits, one at least.
#[must_use]
pub fn well_named(name: &str) -> bool {
    name.strip_suffix(".toml").is_some_and(|stem| {
        stem.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9'))
        })
    })
}

/// Returns the name of the change's file at `path`, from the repository's
/// root: what lies directly under `changes/` and does not open with `.`. A
/// name that opens with `.` is a file that a system or an editor leaves in a
/// folder, and any other path is no change's file.
#[must_use]
pub fn file_name(path: &str) -> Option<&str> {
    path.strip_prefix(FOLDER)?
        .strip_prefix('/')
        .filter(|name| !name.is_empty() && !name.contains('/') && !name.starts_with('.'))
}

/// Returns the finding for what lies under `changes/` and cannot be read. It
/// says nothing of the system's own reason, whose words differ from one
/// machine to the next.
#[must_use]
pub fn unread(path: &str) -> Finding {
    Finding::new(
        LINT,
        path,
        1,
        &format!("`{path}` is not a file of UTF-8 text, so it is no change's file."),
        "Write it as a TOML file in UTF-8, or remove it; everything directly under `changes/` is a change's file.",
    )
}

/// Returns the finding for a symbolic link under `changes/`: it is never
/// read through, so that no path gives a second change.
#[must_use]
pub fn linked(path: &str) -> Finding {
    Finding::new(
        LINT,
        path,
        1,
        &format!("`{path}` is a symbolic link, and a change's file is never read through a link."),
        "Put the file itself at this path, or remove the link.",
    )
}

/// Reads the change's file at `path`, from its text: what it says, and a
/// finding for each fault of its form but the names of its surfaces, which
/// [`held`] holds to the table.
#[must_use]
pub fn read(path: &str, text: &str) -> Read {
    let mut reader = Reader {
        path,
        text,
        faults: Vec::new(),
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    if !well_named(name) {
        reader.refuse(
            0,
            &format!(
                "The name `{name}` is not lower-case words joined by `-` and ended with `.toml`."
            ),
            "Rename the file for the change, in lower-case letters and digits, with `-` between its words and `.toml` at its end.",
        );
    }
    if text.lines().next() != Some(LICENCE) {
        reader.refuse(
            0,
            &format!("The file's first line is not `{LICENCE}`."),
            "Put that line first, exactly as it is written here, and the four keys below it.",
        );
    }
    let (said, lines) = match DeTable::parse(text) {
        Ok(document) => reader.keys(document.get_ref()),
        Err(error) => {
            reader.refuse(
                error.span().map_or(0, |span| span.start),
                &format!(
                    "The file is not TOML that can be read: {}",
                    error.message().trim()
                ),
                "Correct the TOML at this line.",
            );
            (Said::default(), Vec::new())
        }
    };
    reader.faults.sort();
    Read {
        said,
        lines,
        faults: reader.faults,
    }
}

/// Returns a finding for each name of the file's `surfaces` that the table
/// does not hold, at the name's line. A file of the kind `removed` may also
/// name a surface that has left the table, as far as `left` knows of them.
#[must_use]
pub fn held(path: &str, read: &Read, table: &Table, left: Left<'_>) -> Vec<Finding> {
    let rows = table.names();
    let removes = read.said.kind.as_deref() == Some(REMOVED);
    read.said
        .surfaces
        .iter()
        .zip(&read.lines)
        .filter(|(name, _)| !rows.contains(&name.as_str()))
        .filter(|(name, _)| {
            !removes
                || match left {
                    Left::Known(gone) => !gone.contains(name),
                    Left::Unknown => false,
                }
        })
        .map(|(name, line)| {
            let fix = nearest(name, &rows).map_or_else(
                || {
                    format!(
                        "Add the surface's row to `{}` and to the table of `{PAGE}`; the table holds no row.",
                        table.path
                    )
                },
                |near| format!("Name the surface as the table spells it; the nearest is `{near}`."),
            );
            Finding::new(
                LINT,
                path,
                *line,
                &format!(
                    "`surfaces` names `{name}`, which is no surface of `{}`.",
                    table.path
                ),
                &fix,
            )
        })
        .collect()
}

/// What to do about a key that is missing or holds what it may not.
fn fix_of(key: &str) -> String {
    match key {
        "kind" => "Give `kind` one of `added`, `changed`, `deprecated`, `removed`, `fixed` and `security`, as a text.".to_owned(),
        "breaks" => "Give `breaks` `true` when the change breaks a stable surface or retires a format, whatever its tier, and `false` when it does not, with no quotes.".to_owned(),
        "surfaces" => format!(
            "Give `surfaces` a list of the surfaces that the change touches, one at least, each by its name in the table of `{PAGE}`."
        ),
        _ => "Give `text` one sentence for a person, as a text on one line that ends with a full stop.".to_owned(),
    }
}

/// Gathers a finding for each fault of one change's file.
struct Reader<'t> {
    path: &'t str,
    text: &'t str,
    faults: Vec<Finding>,
}

type Value<'t, 'i> = (usize, &'t DeValue<'i>);

impl Reader<'_> {
    fn refuse(&mut self, at: usize, message: &str, fix: &str) {
        let line = line_of(self.text, at);
        self.faults
            .push(Finding::new(LINT, self.path, line, message, fix));
    }

    /// Holds the file to its four keys, and returns what it says, with the
    /// line of each surface it names.
    fn keys(&mut self, table: &DeTable<'_>) -> (Said, Vec<u32>) {
        let mut meant = Vec::new();
        for key in table.keys() {
            let spelt = key.get_ref().as_ref();
            if KEYS.contains(&spelt) {
                continue;
            }
            let near = nearest(spelt, &KEYS).unwrap_or_default();
            meant.push(near);
            self.refuse(
                key.span().start,
                &format!("A change's file has no key `{spelt}`."),
                &format!(
                    "Spell it `{near}`, the nearest of the four keys, or remove it; a change's file holds `kind`, `breaks`, `surfaces` and `text`, and nothing else."
                ),
            );
        }
        for key in KEYS {
            if entry(table, key).is_none() && !meant.contains(&key) {
                self.refuse(0, &format!("The file states no `{key}`."), &fix_of(key));
            }
        }
        let (surfaces, lines) =
            entry(table, "surfaces").map_or_else(Default::default, |value| self.surfaces(value));
        let said = Said {
            kind: entry(table, "kind").and_then(|value| self.kind(value)),
            breaks: entry(table, "breaks").and_then(|value| self.breaks(value)),
            surfaces,
            text: entry(table, "text").and_then(|value| self.sentence(value)),
        };
        (said, lines)
    }

    /// Holds `kind` to the six kinds, and returns it when it is a text.
    fn kind(&mut self, (at, value): Value<'_, '_>) -> Option<String> {
        let (said, message) = match value {
            DeValue::String(kind) if KINDS.contains(&kind.as_ref()) => {
                return Some(kind.to_string());
            }
            DeValue::String(kind) => (
                Some(kind.to_string()),
                format!("`kind` is `{kind}`, which is no kind of change."),
            ),
            DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => (None, "`kind` is not a text.".to_owned()),
        };
        self.refuse(at, &message, &fix_of("kind"));
        said
    }

    /// Holds `breaks` to `true` or `false`, and returns it when it is one.
    fn breaks(&mut self, (at, value): Value<'_, '_>) -> Option<bool> {
        match value {
            DeValue::Boolean(breaks) => Some(*breaks),
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => {
                self.refuse(
                    at,
                    "`breaks` is neither `true` nor `false`.",
                    &fix_of("breaks"),
                );
                None
            }
        }
    }

    /// Holds `text` to one line that ends with a full stop and holds no
    /// bare address, and returns it when it is a text.
    fn sentence(&mut self, (at, value): Value<'_, '_>) -> Option<String> {
        let fix = fix_of("text");
        let DeValue::String(said) = value else {
            self.refuse(at, "`text` is not a text.", &fix);
            return None;
        };
        if said.contains(['\n', '\r']) {
            self.refuse(at, "`text` runs over more than one line.", &fix);
        }
        if !said.ends_with('.') {
            self.refuse(at, "`text` does not end with a full stop.", &fix);
        }
        if let Some(address) = address(said) {
            self.refuse(
                at,
                &format!(
                    "`text` holds the bare address `{address}`, which a renderer of the changelog makes a link."
                ),
                "Write the address in a code span, between backticks: the page then shows it as text, and no renderer makes it a link.",
            );
        }
        Some(said.to_string())
    }

    /// Holds `surfaces` to a list of one text at least, each given once, and
    /// returns each text of it with its line.
    fn surfaces(&mut self, (at, value): Value<'_, '_>) -> (Vec<String>, Vec<u32>) {
        let fix = fix_of("surfaces");
        let DeValue::Array(entries) = value else {
            self.refuse(at, "`surfaces` is not a list.", &fix);
            return Default::default();
        };
        if entries.is_empty() {
            self.refuse(at, "`surfaces` names no surface.", &fix);
        }
        let (mut names, mut lines) = (Vec::new(), Vec::new());
        for entry in entries {
            match entry.get_ref() {
                DeValue::String(name) if names.iter().any(|named| named == name.as_ref()) => {
                    self.refuse(
                        entry.span().start,
                        &format!("`surfaces` names `{name}` twice."),
                        "Name each surface once.",
                    );
                }
                DeValue::String(name) => {
                    names.push(name.to_string());
                    lines.push(line_of(self.text, entry.span().start));
                }
                DeValue::Integer(_)
                | DeValue::Float(_)
                | DeValue::Boolean(_)
                | DeValue::Datetime(_)
                | DeValue::Array(_)
                | DeValue::Table(_) => {
                    self.refuse(
                        entry.span().start,
                        "`surfaces` holds a value that is not a text.",
                        &fix,
                    );
                }
            }
        }
        (names, lines)
    }
}

#[cfg(test)]
mod tests;
