// SPDX-License-Identifier: MIT OR Apache-2.0
//! A fault of a configuration that its text alone shows, with its line: why the configuration is refused before any graph is asked (section 5 of `docs/spec/documents.md`).

use std::fmt::{self, Display, Formatter};

use crate::keys::Keyed;
use crate::read::{BEFORE, VERSION};

/// How many characters of a text of the file a fault's words quote, at most, where their writer asks for no fewer.
pub const QUOTED: usize = 48;

/// A fault of a configuration, at its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    /// The line at which the fault stands, from 1.
    pub line: u32,
    /// What the fault is.
    pub reason: Reason,
}

/// What a fault of a configuration is. Its text says what the file holds,
/// and then what to write; a long text of the file is cut where the words
/// quote it, so that what to write stands whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// A key that its table does not hold.
    UnknownKey {
        /// The table.
        table: Keyed,
        /// The key, by its path under the configuration's top.
        path: String,
        /// The key of the table spelled nearest to it, by its path.
        nearest: String,
    },
    /// A key whose value is of another shape than the key's.
    Shape {
        /// The key, after the name of its table.
        key: String,
        /// What the key holds.
        wants: &'static str,
        /// The shape of the value written.
        holds: &'static str,
    },
    /// A table that lacks a key that it must hold.
    Lacks {
        /// The table.
        table: Keyed,
        /// The key.
        key: &'static str,
    },
    /// An id that is not one part of lower-case letters, digits and `-`.
    Id {
        /// The id.
        id: String,
    },
    /// An id that a later version gives to rules of its own.
    Reserved {
        /// The id.
        id: String,
    },
    /// An id that an earlier rule of the configuration has.
    SameId {
        /// The id.
        id: String,
        /// The line of the earlier rule's id.
        first: u32,
    },
    /// A text that writes no selector.
    Selector {
        /// The key, after the name of its table.
        key: String,
        /// The text.
        text: String,
        /// Why it writes none, and at which byte.
        refusal: graph::Refusal,
    },
    /// A list or a text that holds nothing, where it must hold something.
    Empty {
        /// The key, after the name of its table.
        key: String,
    },
    /// A universe that follows edges, or names no file.
    Universe,
    /// A rule that says both `tests` and `universe`.
    TwoUniverses,
    /// A value that is none of those that its key takes.
    Unknown {
        /// The key, after the name of its table.
        key: String,
        /// The value.
        value: String,
        /// The values that the key takes.
        takes: &'static [&'static str],
    },
    /// A rule that holds its possible breaches and reports its certain ones.
    PossibleUnderReport,
    /// A match that writes no path: a text that is no path or glob.
    Match {
        /// The text.
        text: String,
    },
    /// A `name` with more `*` than its match, or an empty part.
    Name {
        /// The name.
        name: String,
    },
    /// A layer, or a path that needs no layer, that is no path inside its
    /// unit.
    Layer {
        /// The text.
        text: String,
    },
    /// A text of a `to` of `publishes` that names no unit and no folder.
    Consumer {
        /// The text.
        text: String,
    },
    /// A version of the format that this version does not read.
    Version {
        /// The version that the file states.
        stated: i64,
    },
    /// A layer, or a level's name, that its key writes twice.
    Twice {
        /// The key, after the name of its table.
        key: String,
        /// The text written twice.
        text: String,
    },
    /// A fault of a template, or of what a `[[units]]` says beside one.
    Template(Templated),
    /// A key of the configuration's top that a local file holds, which
    /// stands in the root alone.
    RootAlone {
        /// The key.
        key: String,
    },
    /// An end of an exception or an accept named by a set that follows
    /// edges or names the member in hand, or, of its first end, an
    /// external package or a missing name.
    Ends {
        /// The key, after the name of its table.
        key: String,
        /// Whether it is the second end, which may name external packages
        /// and missing names.
        to: bool,
    },
    /// An exception that marks itself: an exception is design by being
    /// one, and debt is an accept's (16.2 of `docs/spec/rules.md`).
    Marked {
        /// The key, after the name of its table.
        key: String,
        /// Whether it marks itself as debt.
        debt: bool,
    },
}

/// A fault of a template's text, or of what a `[[units]]` says beside its
/// template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Templated {
    /// A template's name that is not one part of lower-case letters,
    /// digits and `-`.
    Name {
        /// The name.
        name: String,
    },
    /// A `template` that names no template of the file.
    Undeclared {
        /// The name.
        name: String,
    },
    /// A template that no `[[units]]` applies.
    Unapplied {
        /// The template's name.
        name: String,
    },
    /// A key of a `[[units]]` that its template states too, which would
    /// replace the template's.
    Replaces {
        /// The key, after the name of its table.
        key: String,
        /// The template's name.
        template: String,
    },
    /// A limit of exceptions below 0.
    Limit {
        /// The key, after the name of its table.
        key: String,
        /// The number written.
        stated: i64,
    },
    /// A key of a `[[units]]` that loosens what its template says of it,
    /// stated or left at its default.
    Loosens {
        /// The key, after the name of its table.
        key: String,
        /// The template's name.
        template: String,
        /// What the template says of the key.
        value: String,
    },
}

impl Display for Fault {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for Fault {}

impl Reason {
    /// Returns the fault of this reason at `line`.
    pub(crate) const fn at(self, line: u32) -> Fault {
        Fault { line, reason: self }
    }
}

/// Returns `text`, a text of the file, as the words of a fault quote it:
/// its first `most` characters, [`QUOTED`] where nothing asks for fewer, and
/// `…` after them where it holds more; the words around it are never cut.
#[must_use]
pub fn quoted(text: &str, most: usize) -> String {
    let mut characters = text.chars();
    let mut quoted: String = characters.by_ref().take(most).collect();
    if characters.next().is_some() {
        quoted.push('…');
    }
    quoted
}

/// Returns why a selector is refused, each text of it that `reason`
/// quotes, a word that is not known or the two readings of operators side
/// by side, quoted by its first `most` characters as [`quoted`] quotes it,
/// and the words around them whole.
#[must_use]
pub fn unwritten(reason: &graph::Reason, most: usize) -> String {
    let mut reason = reason.clone();
    if let graph::Reason::Unknown { word, .. } = &mut reason {
        *word = quoted(word, most);
    }
    if let graph::Reason::Mixed { left, right } = &mut reason {
        *left = quoted(left, most);
        *right = quoted(right, most);
    }
    reason.to_string()
}

/// Writes `words`, each in backticks, one `, ` between each two.
fn listed(formatter: &mut Formatter<'_>, words: &[&str]) -> fmt::Result {
    for (place, word) in words.iter().enumerate() {
        let between = if place == 0 { "" } else { ", " };
        write!(formatter, "{between}`{word}`")?;
    }
    Ok(())
}

/// The words of a `match` that is no path, before and after its text.
const MATCH: [&str; 2] = [
    "`match` holds `",
    "`, which is no path. Write the folders or the modules of the units by their paths, with `*` for any part.",
];

/// The words of a `name` at fault, before and after its text.
const NAME: [&str; 2] = [
    "`name` holds `",
    "`, which has more `*` than its match or an empty part. Write a `*` for each `*` of the match that the name takes, in their order.",
];

/// The words of a path that is no path inside its unit, before and after
/// it.
const LAYER: [&str; 2] = [
    "`",
    "` is no path inside its unit. Write a path from the unit's folder, with no `//`, `..` or `*`.",
];

/// The words of a text of a `to` that names no unit and no folder, before
/// and after it.
const CONSUMER: [&str; 2] = [
    "`to` holds `",
    "`, which names no unit and no folder. Write a folder's path or `unit:` and a name, never a file's path.",
];

/// The words that a second end may name beside paths, units and kinds.
const SECOND: &str = ", and external packages by `ext:` and missing names by `missing:`";

/// Writes the words of an end of `key` named by a set that it may not
/// name by, with `more` that it may name.
fn ends(formatter: &mut Formatter<'_>, key: &str, more: &str) -> fmt::Result {
    write!(
        formatter,
        "`{key}` names an end by a set that follows edges, names the member in hand, or names what no import starts from. Name it by paths, units and kinds{more}."
    )
}

/// The words, after its key, of an exception that marks itself as debt.
const AS_DEBT: &str = "marks an exception as debt, and an exception is design alone: debt is taken on by an accept. Write in its place an `[[accept]]` with `rule`, `from`, `to`, `why` and `owner`, which takes on the breaches whose two ends it names.";

/// The words, after its key, of an exception that marks itself otherwise.
const AS_DESIGN: &str = "marks an exception, which is design by being one. Take `mark` out.";

/// Writes `text` between the two halves of `words`.
fn around(formatter: &mut Formatter<'_>, [before, after]: [&str; 2], text: &str) -> fmt::Result {
    write!(formatter, "{before}{text}{after}")
}

/// Writes the fault's words, each text of the file that they quote by its
/// first [`QUOTED`] characters, or by as many as a precision gives, as
/// `{:.24}` does: so a refusal that must give way writes them again with
/// fewer.
impl Display for Reason {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let most = formatter.precision().unwrap_or(QUOTED);
        match self {
            Self::UnknownKey {
                table,
                path,
                nearest,
            } => write!(
                formatter,
                "No key of {} is `{}`. The nearest is `{nearest}`.",
                table.named(),
                quoted(path, most)
            ),
            Self::Shape { key, wants, holds } => {
                write!(formatter, "`{key}` is {holds}. It holds {wants}.")
            }
            Self::Lacks { table, key } => {
                write!(formatter, "{} states no `{key}`, which it must hold.", table.named())
            }
            Self::Id { id } => write!(
                formatter,
                "`{}` is no rule's id. Write one part of lower-case letters, digits and `-`, that opens with a letter or a digit.",
                quoted(id, most)
            ),
            Self::Reserved { id } => write!(
                formatter,
                "The id `{id}` is kept for a later version. Give the rule another."
            ),
            Self::SameId { id, first } => write!(
                formatter,
                "The id `{}` is the one of the rule at line {first} too. Give each rule an id of its own.",
                quoted(id, most)
            ),
            Self::Selector { key, text, refusal } => write!(
                formatter,
                "`{key}` holds `{}`, which is refused at its byte {}: {}",
                quoted(text, most),
                refusal.at,
                unwritten(&refusal.reason, most)
            ),
            Self::Empty { key } => write!(
                formatter,
                "`{key}` holds nothing. Write one at least, or leave the key out where it may be."
            ),
            Self::Universe => formatter.write_str(
                "`universe` names a set that follows edges, or that holds no file. Name it by paths, units and kinds alone."
            ),
            Self::TwoUniverses => formatter.write_str(
                "The rule states both `tests` and `universe`. Keep one of the two."
            ),
            Self::Unknown { key, value, takes } => {
                write!(formatter, "`{key}` holds `{}`. It takes ", quoted(value, most))?;
                listed(formatter, takes)?;
                formatter.write_str(".")
            }
            Self::PossibleUnderReport => formatter.write_str(
                "The rule states `possible = \"hold\"` under `mode = \"report\"`, which would refuse a possible breach and let a certain one through. Keep one of the two."
            ),
            Self::Match { text } => around(formatter, MATCH, &quoted(text, most)),
            Self::Name { name } => around(formatter, NAME, &quoted(name, most)),
            Self::Layer { text } => around(formatter, LAYER, &quoted(text, most)),
            Self::Consumer { text } => around(formatter, CONSUMER, &quoted(text, most)),
            Self::Version { stated } => write!(
                formatter,
                "The file states `format_version = {stated}`, and this version reads `{VERSION}`, and `{BEFORE}` as it reads `{VERSION}`."
            ),
            Self::Twice { key, text } => write!(
                formatter,
                "`{key}` holds `{}` twice. Write each once.",
                quoted(text, most)
            ),
            Self::Template(templated) => Display::fmt(templated, formatter),
            Self::RootAlone { key } => write!(
                formatter,
                "`{key}` stands in the configuration at the codebase's top alone, never in a file beneath it. Move it there, or take it out."
            ),
            Self::Ends { key, to } => ends(formatter, key, if *to { SECOND } else { "" }),
            Self::Marked { key, debt } => {
                write!(formatter, "`{key}` {}", if *debt { AS_DEBT } else { AS_DESIGN })
            }
        }
    }
}

/// Writes the fault's words, each text of the file that they quote cut as
/// [`Reason`]'s are.
impl Display for Templated {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let most = formatter.precision().unwrap_or(QUOTED);
        match self {
            Self::Name { name } => write!(
                formatter,
                "`{}` is no template's name. Write one part of lower-case letters, digits and `-`, that opens with a letter or a digit.",
                quoted(name, most)
            ),
            Self::Undeclared { name } => write!(
                formatter,
                "`template` holds `{}`, which no `[templates.<name>]` of the file declares. Write the name of one, or declare it.",
                quoted(name, most)
            ),
            Self::Unapplied { name } => write!(
                formatter,
                "No `[[units]]` applies the template `{}`. Write `template = \"{}\"` on the `[[units]]` of its units, or take the template out.",
                quoted(name, most),
                quoted(name, most)
            ),
            Self::Replaces { key, template } => write!(
                formatter,
                "`{key}` is stated by the template `{}` too, and no key of a `[[units]]` replaces its template's. Take it out of one of the two.",
                quoted(template, most)
            ),
            Self::Limit { key, stated } => write!(
                formatter,
                "`{key}` holds {stated}. Write how many exceptions an instance may have: 0 or more."
            ),
            Self::Loosens {
                key,
                template,
                value,
            } => write!(
                formatter,
                "`{key}` loosens the template `{}`, which says `{value}`, stated or by default. A `[[units]]` may only tighten its template: write what holds as much at least, or take the key out.",
                quoted(template, most)
            ),
        }
    }
}
