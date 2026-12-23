// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change did to what the base's rule files declare: each place of a rule file that it removed, changed, declined or added to, read from the base's documents and the head's, with no direction claimed (3.12 of `docs/spec/check.md`).
//!
//! [`RuleFiles`] are a tree's rule files: the configuration's document and
//! each local file's, with what they declare. [`rule_changes`] compares each
//! tree of the base with the head place by place, in `compared.rs`, each
//! value in its normal form, in `normal.rs`, and lists a [`RuleChange`]
//! where every tree of the base gives it.

mod compared;
mod normal;

use rules::Place;

use crate::aside::{Aside, Taken};
use crate::document::Table;
use crate::read::Declarations;

/// A tree's rule files: the document of the configuration at its top and
/// of each local file beneath it, with what they declare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleFiles {
    /// The configuration at the top, where one stands: its file, by its
    /// path from the top, and its document, the file's whole or its table
    /// `[tool.ordy]`, each line the file's.
    pub root: Option<(String, Table)>,
    /// Each local file, by its path from the top, with its document, in
    /// the order of their paths.
    pub locals: Vec<(String, Table)>,
    /// What they declare.
    pub declarations: Declarations,
}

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
    fn same(&self, other: &Self) -> bool {
        let removed = matches!(self.altered, Altered::Removed);
        self.altered == other.altered
            && self.of == other.of
            && self.code == other.code
            && (removed || self.place == other.place)
    }

    /// Returns the rank of what it says, in the order of the page's words.
    const fn rank(&self) -> u8 {
        match self.altered {
            Altered::Removed => 0,
            Altered::Changed(_) => 1,
            Altered::Declined => 2,
            Altered::Added(_) => 3,
        }
    }
}

impl RuleFiles {
    /// Returns whether the tree holds no rule file.
    #[must_use]
    pub fn none(&self) -> bool {
        self.root.is_none() && self.locals.is_empty()
    }
}

/// Returns each rule change of the head `head` against the trees of the
/// base `bases`, where every one of them gives it, as the first gives it,
/// in the order of their codes, then their words, their keys and their
/// places (3.12 of `docs/spec/check.md`): none where no base is given. A
/// rule that the head adds is none.
#[must_use]
pub fn rule_changes(bases: &[&RuleFiles], head: &RuleFiles) -> Vec<RuleChange> {
    let Some((first, rest)) = bases.split_first() else {
        return Vec::new();
    };
    let others: Vec<Vec<RuleChange>> = rest
        .iter()
        .map(|base| compared::against(base, head))
        .collect();
    let mut changes: Vec<RuleChange> = compared::against(first, head)
        .into_iter()
        .filter(|change| {
            others
                .iter()
                .all(|other| other.iter().any(|each| each.same(change)))
        })
        .collect();
    changes.sort_by(|one, other| {
        let key = |change: &RuleChange| {
            (
                change.code.clone(),
                change.rank(),
                change.key().map(str::to_owned),
                change.place.file.clone(),
                change.place.line,
            )
        };
        key(one).cmp(&key(other))
    });
    changes
}
