// SPDX-License-Identifier: MIT OR Apache-2.0
//! The findings of the declarations about units: what each says, of which key, and where it stands (13.9, 13.12 and 13.13 of `docs/spec/rules.md`).

use rules::Place;

use crate::aside::Limited;
use crate::places::matched_code;
use crate::resolve::Grants;
use crate::units::Units;

/// What a finding of the declarations about units says (13.9 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Says {
    /// A text of the key `of` names nothing on the head: the pattern, in its
    /// canonical form.
    MatchesNothing(Of, String),
    /// A child of an exhaustive unit that is no layer and holds none, or a
    /// unit of an exhaustive match on no level: its path, from the top with
    /// `//`, or `unit:` and its name.
    NotExhaustive(String),
    /// Two units of one name: the unit, as `unit:` and its name.
    SameName(String),
    /// An entry of `publishes` with a `to` through which no file names
    /// another: its path and its `to`, each in its canonical form.
    Unused {
        /// The path.
        path: String,
        /// The `to`.
        to: String,
    },
    /// A grant whose every pair another rule forbids, in this unit: the
    /// entry, its text in its canonical form, and that rule's id.
    Overridden {
        /// The entry, as written.
        grant: Grants,
        /// Its text in its canonical form, read from the match.
        echoed: String,
        /// Its `to`, in its canonical form, where it has one.
        to: Option<String>,
        /// The id of the rule that forbids its pairs.
        by: String,
        /// Where that rule is declared; none of a rule that the program
        /// declares.
        place: Option<Place>,
    },
    /// A local file in a folder that is no unit: the folder, from the top
    /// with `//` (15.1 of `docs/spec/rules.md`).
    NotAUnit(String),
    /// A text of a local file's `publishes`, or a `path`, in its canonical
    /// form, that names no file of its unit; or, with none, a rule that
    /// speaks for one unit and of which neither end lies inside it: and the
    /// unit's name (15.4, 15.5 of `docs/spec/rules.md`).
    Outside(Option<String>, String),
    /// More exceptions of a unit's rule than its template's limit, told at
    /// the first past it: the limit (16.3 of `docs/spec/rules.md`).
    OverLimit(Limited),
}

/// The key of a `[[units]]` whose text names nothing, each spelled as it
/// takes its texts (13.9 of `docs/spec/rules.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Of {
    /// `match`: a folder or a module from the top, a package by its folder
    /// and a module without `.py`.
    Match,
    /// `layers`: a folder or a module inside the unit, a package by its
    /// folder and a module without `.py`.
    Layer,
    /// `levels`: a unit of the match, by its name.
    Level,
    /// `reads`: a selector, a module by its file.
    Reads,
    /// A text of `publishes`: a selector, a module by its file.
    Publishes,
    /// The `path` of an entry of `publishes`: a selector, a module by its
    /// file, which the entry cannot hold without.
    Path,
    /// A `to`: a folder, or `unit:` and a unit's name, never a file.
    To,
    /// `exhaustive.except`: a child of a unit, as `layers` names it.
    Except,
    /// A rule that a template gives: a path, a glob or a unit of one of its
    /// sets, read from each unit's folder.
    Rule,
}

/// What taking out each text of a key that names nothing would leave
/// empty, so that a fix says what to take out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Emptied {
    /// Nothing: another text of its level, or of its key, names something.
    Nothing,
    /// Its level of `layers` or `levels`: no text of that level names
    /// anything, while one of another level does.
    Level,
    /// Its key: no text of the key names anything.
    Key,
}

/// A finding of the declarations about units: what it is about, what it
/// says, where it is declared, and the words that its declaration gives it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// Where it is declared.
    pub place: Place,
    /// The id of the rule that is its subject; or, where no rule is, the
    /// table's match, each path from the top with `//` (6.9 of
    /// `docs/spec/record.md`).
    pub code: String,
    /// What it says.
    pub says: Says,
    /// Why it matters, where the declaration says it.
    pub why: Option<String>,
    /// What to do, where the declaration says it.
    pub fix: Option<String>,
    /// Of a text that names nothing, what taking out each text that names
    /// nothing would leave empty.
    pub alone: Emptied,
}

impl Found {
    /// Returns the finding of `units` that says `says`, of no rule: its
    /// code is the table's match, and it has no words of its own.
    pub(crate) fn of(units: &Units, says: Says) -> Self {
        Self {
            place: units.place.clone(),
            code: matched_code(units),
            says,
            why: None,
            fix: None,
            alone: Emptied::Nothing,
        }
    }

    /// Returns the finding of `units` that its key `of` names nothing at
    /// `pattern`, which taking out leaves `alone` empty.
    pub(crate) fn nothing(units: &Units, (of, alone): (Of, Emptied), pattern: String) -> Self {
        Self {
            alone,
            ..Self::of(units, Says::MatchesNothing(of, pattern))
        }
    }
}
