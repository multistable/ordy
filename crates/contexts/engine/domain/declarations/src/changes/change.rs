// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule change: what a change did to a place of a rule file, what the place belongs to, and its code and its place (2.5 of `docs/spec/record.md`).

use rules::Place;

use crate::aside::{Aside, Taken};

/// What a change did to a place of a rule file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Altered {
    /// The base declares a rule, a `[[units]]` or a template, and the head
    /// does not.
    Removed,
    /// Both declare it, and this key, but `why` and `fix`, holds another
    /// value on the head.
    Changed(String),
    /// The head declines a default rule that the base does not.
    Declined,
    /// The head holds what the base lacks.
    Added(Added),
}

/// What a change added that the base lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    /// A grant: a text of `reads` or of `publishes`, or an entry of
    /// `publishes` with a `to`.
    Grant {
        /// The key that holds it, `reads` or `publishes`.
        key: String,
        /// The text, or the entry's `path`, as written.
        text: String,
        /// The entry's texts of `to`, as written: none of a text.
        to: Vec<String>,
    },
    /// `open`, which the base's table does not state.
    Open,
    /// An exception or an accept that the base does not declare (16.6 of
    /// `docs/spec/rules.md`).
    Aside(Aside),
}

/// What the place of a rule change belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The configuration's top: a default rule that it declines, or an
    /// exception or an accept.
    Top,
    /// A rule that the configuration declares, by its id.
    Rule(String),
    /// A `[[units]]`.
    Units,
    /// A template, by its name.
    Template(String),
    /// A rule that a template gives, by the template's name and its
    /// table's `id`.
    TemplateRule(String, String),
    /// A local file, by its path from the top.
    Local(String),
    /// A rule of a local file, by the file's path from the top and its
    /// table's `id`.
    LocalRule(String, String),
}

/// A place of a rule file that a change altered: a **rule change** (2.5 of
/// `docs/spec/record.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleChange {
    /// What the change did there.
    pub altered: Altered,
    /// What the place belongs to.
    pub of: Part,
    /// The code: a rule's id; a `[[units]]`'s match; of a template and a
    /// rule that it gives, the match of each `[[units]]` that applies it;
    /// of a local file and its rules, its folder from the top with `//`; of
    /// a default rule declined, its id; and of an exception or an accept,
    /// the rule that it names.
    pub code: String,
    /// Where the place stands: on the base, of a rule removed, and on the
    /// head otherwise.
    pub place: Place,
}

impl RuleChange {
    /// Returns the key that the change is about, as the record's `name`
    /// gives it: of a change, the key whose value differs; of an addition,
    /// the key that holds what was added, `exceptions` or `accept` of an
    /// aside; none of a rule removed or declined.
    #[must_use]
    pub fn key(&self) -> Option<&str> {
        match &self.altered {
            Altered::Removed | Altered::Declined => None,
            Altered::Changed(key) | Altered::Added(Added::Grant { key, .. }) => Some(key),
            Altered::Added(Added::Open) => Some("open"),
            Altered::Added(Added::Aside(aside)) => Some(match aside.taken {
                Taken::Exception => "exceptions",
                Taken::Accept { .. } => "accept",
            }),
        }
    }

    /// Returns whether `other` is the same rule change as it, of another
    /// tree of the base: a rule removed, at either's place on its own base.
    pub(super) fn same(&self, other: &Self) -> bool {
        let removed = matches!(self.altered, Altered::Removed);
        self.altered == other.altered
            && self.of == other.of
            && self.code == other.code
            && (removed || self.place == other.place)
    }

    /// Returns the rank of what it says, in the order of a list: `removed`,
    /// `declined`, `changed`, then `added`.
    pub(super) const fn rank(&self) -> u8 {
        match self.altered {
            Altered::Removed => 0,
            Altered::Declined => 1,
            Altered::Changed(_) => 2,
            Altered::Added(_) => 3,
        }
    }
}
