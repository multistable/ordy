// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parts of a record that a check writes beside its rules and its findings: the base and where it came from, the configuration read, each rule's counts and the missing imports that it left undecided, the shape of a bounded part, and the head's profile in a few lines.

use crate::{Altered, Bounded, Cycles, Files, Listed, Missing, UsedRoot};

/// How many items [`Shown::of`] names at most: it counts the rest. A reader holds no part to it, since how many a record names is its producer's choice.
pub const SHOWN: usize = 20;

/// The base that a run compared its head with: the name asked, where it came from, each merge base and whether the history is cut (section 2 of `docs/spec/record.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    /// The revision whose merge bases with the head are the base, as it was asked, or as the program named the remote's default branch.
    pub asked: String,
    /// Where that revision came from.
    pub from: BaseFrom,
    /// The id of each merge base, in the order of the ids: one at least.
    pub commits: Vec<String>,
    /// Whether the repository's history is cut, as a shallow clone's is.
    pub shallow: bool,
}

/// Where the revision of a base came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseFrom {
    /// The caller named it.
    Option,
    /// It is the default branch of the history's remote.
    Default,
}

impl BaseFrom {
    /// Every word, in order.
    pub const ALL: [Self; 2] = [Self::Option, Self::Default];

    /// Returns the word that a record spells it as.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Option => "option",
            Self::Default => "default",
        }
    }

    /// Returns the member that a record spells `name`, or `None`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|from| from.name() == name)
    }
}

/// The configuration that a run read: its file, and the table of it, where the configuration is one table of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// The file, by its path from the repository's top.
    pub file: String,
    /// The table, where the configuration is one table of the file, as `tool.ordy` of `pyproject.toml`.
    pub table: Option<String>,
    /// The ids of the default rules that it declines, in their order.
    pub declined: Vec<String>,
}

/// A local file that a run read, an item of the record's `declarations.files`: an `ordy.toml` in a folder beneath the top, the units whose folder holds it, the rules that it declares there and how many grants it states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFile {
    /// The file, by its path from the repository's top.
    pub file: String,
    /// The units whose folder holds it, by their names, in their order: none where its folder is no unit's, and two where two units stand at its folder.
    pub units: Vec<String>,
    /// The ids of the rules that it declares, in their order.
    pub rules: Vec<String>,
    /// How many grants it states: each text of its `reads` and its `publishes`, and each entry of `publishes` with a `to`.
    pub grants: u64,
}

/// A place that a finding of the declarations relates, beside its own: a rule, where it is declared, and why it matters, as the rule that overrides a grant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Related {
    /// The id of the rule.
    pub code: String,
    /// Where the rule is declared.
    pub declared: Place,
    /// What it has to do with the finding, as one line.
    pub message: String,
}

/// Where a rule is declared: the configuration's file and a line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file, by its path from the repository's top.
    pub file: String,
    /// The line, from 1.
    pub line: u64,
}

/// A finding of the declarations: what of a declared rule is wrong on the head, which no breach says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclarationFinding {
    /// The id of the rule.
    pub code: String,
    /// The word of what is wrong, such as [`MATCHES_NOTHING`]: the words may grow.
    pub says: String,
    /// The pattern that is wrong, in its canonical form: a path, or a unit
    /// as `unit:<name>`; none where the rule itself is.
    pub name: Option<String>,
    /// Where the rule is declared.
    pub declared: Place,
    /// What was found, as one line that stands alone.
    pub message: String,
    /// What to do.
    pub fix: String,
    /// Whether the finding refuses the change.
    pub refuses: bool,
    /// The places that it relates beside its own, in their order: of an `overridden`, the rule that overrides the grant.
    pub related: Vec<Related>,
}

/// The word of a finding of the declarations where a pattern of a rule, or the rule, matches nothing on the head.
pub const MATCHES_NOTHING: &str = "matches_nothing";

/// The word of a finding of the declarations where a forbid's second set
/// names files of no module name alone on the head.
pub const UNIMPORTABLE: &str = "unimportable";

/// What a finding of the declarations says where a child of an exhaustive
/// unit is on no layer, or a unit of an exhaustive match on no level.
pub const NOT_EXHAUSTIVE: &str = "not_exhaustive";

/// What a finding of the declarations says where two units have one name.
pub const SAME_NAME: &str = "same_name";

/// What a finding of the declarations says where a rule's members are
/// units that nest.
pub const UNITS_NEST: &str = "units_nest";

/// The finding of the declarations of an entry of `publishes` with a `to`
/// through which no file names another: a grant that nothing uses.
pub const UNUSED: &str = "unused";

/// The finding of the declarations of a grant whose every pair another rule
/// forbids: a grant that a constraint overrides.
pub const OVERRIDDEN: &str = "overridden";

/// The finding of the declarations of a local file whose folder is no unit.
pub const NOT_A_UNIT: &str = "not_a_unit";

/// The finding of the declarations of a local file's text, or a rule that
/// speaks for one unit, that speaks of pairs with no end in its unit.
pub const OUTSIDE: &str = "outside";

/// The finding of the declarations of a `[tool.ordy]` of a `pyproject.toml`
/// beneath the top, which is not read.
pub const BENEATH_THE_TOP: &str = "beneath_the_top";

/// The finding of the declarations of an exception that masks no import of
/// its rule on the head, or names no rule that its file may except.
pub const EXCEPTION_MATCHES_NOTHING: &str = "exception_matches_nothing";

/// The finding of the declarations of the first exception of a unit's rule
/// past the limit that its template sets.
pub const OVER_LIMIT: &str = "over_limit";

/// The finding of the declarations of an accept that takes on no breach of
/// its rule on the head, or names no rule that its file may accept a
/// breach of.
pub const ACCEPT_MATCHES_NOTHING: &str = "accept_matches_nothing";

/// A rule change, an item of the record's `rule_changes`: a place of a
/// rule file of the base that the change altered (2.5 of
/// `docs/spec/record.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleChange {
    /// What the change did there.
    pub says: Altered,
    /// The rule, the `[[units]]`, the template, the local file or the
    /// default rule that the place belongs to, as the page codes it.
    pub code: String,
    /// The key that it is about: of a change, the key whose value differs,
    /// and of an addition, the key that holds what was added.
    pub name: Option<String>,
    /// Where the place stands: on the base, of [`Altered::Removed`], and on
    /// the head otherwise.
    pub place: Place,
    /// What was altered, as one line that stands alone.
    pub message: String,
}

/// The record's `rule_changes`: what a change did to what the base's rule
/// files declare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleChanges {
    /// Whether a tree of the base holds a configuration or a local file that
    /// does not read, so that no rule change is counted.
    pub unread: bool,
    /// The rule changes, those that it names in the order of their words,
    /// `removed`, `declined`, `changed` and `added`, then their places,
    /// their codes and their names.
    pub changes: Shown<RuleChange>,
}

/// How many breaches of one standing a rule has: certain and possible.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Split {
    /// How many are certain.
    pub certain: u64,
    /// How many are possible.
    pub possible: u64,
}

impl Split {
    /// Returns how many there are in all.
    #[must_use]
    pub const fn total(self) -> u64 {
        self.certain.saturating_add(self.possible)
    }
}

/// How many unresolved calls an answer leaves unchecked, and in how many files: those that stand where a load that one might make could change the answer (4.1 of `docs/spec/check.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unresolved {
    /// How many calls.
    pub calls: u64,
    /// How many files hold them.
    pub files: u64,
}

impl Unresolved {
    /// Returns the part as a JSON value: `calls`, then `files`.
    #[must_use]
    pub fn value(self) -> serde_json::Value {
        serde_json::json!({ "calls": self.calls, "files": self.files })
    }
}

/// A rule's breaches against the base, counted: the head's new and owed ones, and the base's that the head pays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The head's new breaches.
    pub new: Split,
    /// The head's owed breaches.
    pub owed: Split,
    /// The base's breaches that the head pays.
    pub paid: Split,
}

/// The missing imports of a rule's subject that the rule leaves undecided, each counted once in `total` and under each reason that holds of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undecided {
    /// How many missing imports are left undecided.
    pub total: u64,
    /// How many have a file on their way that reaches a file that installs names.
    pub installed: u64,
    /// How many are caught.
    pub caught: u64,
    /// How many are looked up in a module.
    pub in_a_module: u64,
    /// How many the tree declares an extension module.
    pub extension_module: u64,
    /// How many stand in a file with no module name.
    pub no_module_name: u64,
    /// The files of the head that install names, in the order of their paths.
    pub installers: Shown<String>,
}

/// A breach of the base that the head pays, by its identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paid {
    /// The id of the rule that the breach broke.
    pub code: String,
    /// With `code`, the breach's identity.
    pub fingerprint: Vec<String>,
}

/// A bounded part of a record: how many items there are, and those that it names, in the part's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown<T> {
    total: u64,
    items: Vec<T>,
}

impl<T> Shown<T> {
    /// Returns the part that counts each of `items`, given in the part's order, and names the first [`SHOWN`] of them.
    #[must_use]
    pub fn of(items: Vec<T>) -> Self {
        let total = u64::try_from(items.len()).unwrap_or(u64::MAX);
        Self {
            total,
            items: items.into_iter().take(SHOWN).collect(),
        }
    }

    /// Returns the part that counts `total` items and names `items`, some of them in the part's order: a part never counts fewer than it names.
    #[must_use]
    pub fn naming(total: u64, items: Vec<T>) -> Self {
        let named = u64::try_from(items.len()).unwrap_or(u64::MAX);
        Self {
            total: total.max(named),
            items,
        }
    }

    /// Returns the part as a record carried it, or `None` where it names another number of items than `count`, or more than `total`.
    pub(crate) fn read(count: u64, total: u64, items: Vec<T>) -> Option<Self> {
        let named = u64::try_from(items.len()).ok()?;
        (named == count && count <= total).then_some(Self { total, items })
    }

    /// Returns the part with its items in the order of what `key` gives of each.
    pub(crate) fn ordered<K: Ord>(mut self, key: impl Fn(&T) -> K) -> Self {
        self.items.sort_by_key(key);
        self
    }

    /// Returns how many items the part counts in all.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total
    }

    /// Returns the items that the part names.
    #[must_use]
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// Returns how many items the part names.
    #[must_use]
    pub fn count(&self) -> u64 {
        u64::try_from(self.items.len()).unwrap_or(u64::MAX)
    }

    /// Returns whether the part counts more items than it names.
    #[must_use]
    pub fn truncated(&self) -> bool {
        self.total > self.count()
    }
}

/// The head's profile in a few lines, each part in the shape that it has in a profile (1.6 of `docs/spec/profile.md`'s fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    /// How many files of each kind the graph holds.
    pub files: Files,
    /// The graph's cycles at import.
    pub cycles: Cycles,
    /// The codebase's missing imports, counted two ways.
    pub missing: Missing,
    /// The roots that the graph was read under.
    pub roots: Bounded<UsedRoot>,
    /// The files that are not admitted.
    pub not_admitted: Listed,
    /// The capped files.
    pub capped: Listed,
    /// The environments, whose files are not read.
    pub environments: Listed,
}
