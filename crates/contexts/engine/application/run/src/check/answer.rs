// SPDX-License-Identifier: MIT OR Apache-2.0
//! A check's answer and its refusals, in the engine's own words (`docs/spec/check.md`).

use declarations::{Emptied, Of, RuleChange};
use rules::{Mode, Place, Split, Unmatched};

use crate::calls::UnresolvedCalls;
use crate::profile::Profile;
use crate::question::{Hop, Sure};
use crate::resolve::{BaseAsked, Unresolved};

/// The configuration that a check read (section 3 of `docs/spec/check.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configured {
    /// The file, by its path from the top.
    pub file: String,
    /// The table of it, where the configuration is one table of the file.
    pub table: Option<String>,
    /// The ids of the default rules that it declines, in their order.
    pub declined: Vec<String>,
}

/// How many rules a check judged, and how many breaches of each standing
/// there are over all of them: of each, the check names some (4.1 of
/// `docs/spec/check.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    /// The rules.
    pub rules: usize,
    /// The new breaches.
    pub new: usize,
    /// The owed breaches.
    pub owed: usize,
    /// The owed breaches that no accept takes on, certain and possible
    /// (16.6 of `docs/spec/rules.md`).
    pub unaccepted: Split,
    /// The base's breaches that the head pays.
    pub paid: usize,
}

/// The missing imports of a rule's subject that the rule leaves undecided,
/// each counted once in `total` and under each reason that holds of it
/// (3.4 of `docs/spec/record.md`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Undecided {
    /// How many are left undecided.
    pub total: usize,
    /// How many have a file on their way that reaches a file that
    /// installs names.
    pub installed: usize,
    /// How many are caught.
    pub caught: usize,
    /// How many are looked up in a module.
    pub in_a_module: usize,
    /// How many the tree declares an extension module.
    pub extension_module: usize,
    /// How many stand in a file with no module name.
    pub no_module_name: usize,
    /// The head's files that install names, in the order of their paths.
    pub installers: Vec<String>,
}

/// What a check says of one rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgement {
    /// The rule's id.
    pub id: String,
    /// What it does with its new breaches.
    pub mode: Mode,
    /// Where it is declared; none for a default rule.
    pub place: Option<Place>,
    /// Its verdict on the head; none where it was refused, judged on no
    /// graph.
    pub verdict: Option<Verdict>,
    /// Its breaches of the head that are new.
    pub new: Split,
    /// Its breaches of the head that are owed.
    pub owed: Split,
    /// The base's breaches that the head pays.
    pub paid: Split,
    /// The missing imports that it leaves undecided, where its second set
    /// holds missing names.
    pub undecided: Option<Undecided>,
    /// Why it was refused, where it was.
    pub refused: Option<String>,
    /// Its owed breaches that an accept takes on, where an accept names it
    /// (16.6 of `docs/spec/rules.md`).
    pub accepted: Option<Split>,
    /// How many imports its exceptions mask on the head that are breaches
    /// of it or steps of one, each once, where an exception names it (16.2
    /// and 16.7 of `docs/spec/rules.md`).
    pub masked: Option<usize>,
}

/// An accept that takes on a breach: where it stands, why, and who owes
/// what it takes on (16.5 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepting {
    /// Its file and the line of its table.
    pub place: Place,
    /// Why, in its author's words.
    pub why: String,
    /// Who owes what it takes on.
    pub owner: String,
}

/// Why an exception or an accept sets nothing aside (16.7 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unset {
    /// It names no rule that its file may set aside: the id that it names.
    NamesNoRule(String),
    /// An exception that masks no import on the head that is a breach of
    /// its rule, or a step of one.
    MasksNothing,
    /// An accept that takes on no breach of its rule on the head.
    TakesNothing,
}

/// A rule's verdict on the head (5.3 of `docs/spec/rules.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// No breach.
    Kept,
    /// Possible breaches alone.
    PossiblyBroken,
    /// A certain breach.
    Broken,
}

/// One breach of the head as one diagnostic (section 4 of
/// `docs/spec/record.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The id of the rule that it breaks.
    pub code: String,
    /// What that rule does with its new breaches.
    pub mode: Mode,
    /// Where that rule is declared; none for a default rule.
    pub place: Option<Place>,
    /// Whether it is certain.
    pub sure: Sure,
    /// Whether it is new; owed where it is not.
    pub new: bool,
    /// What was found, as one line.
    pub message: String,
    /// Where the author acts: a file, and its line where the hop there
    /// keeps one.
    pub span: (String, Option<u32>),
    /// Its chain's hops, in the route's order.
    pub chain: Vec<Hop>,
    /// The places in `chain` of its cause's hops, in order, for a new
    /// breach.
    pub cause: Option<Vec<usize>>,
    /// Why the rule holds, where its author says it.
    pub why: Option<String>,
    /// What to do with a breach, where the rule's author says it.
    pub fix: Option<String>,
    /// With `code`, its identity.
    pub fingerprint: [String; 2],
    /// Of a possible breach of a missing name, where the file of its
    /// missing part would stand at a path that the repository's own ignore
    /// rules ignore: that path, and the rule that ignores it.
    pub ignored: Option<IgnoredPath>,
    /// Of an owed breach that an accept takes on, the first accept of its
    /// rule that does (16.6 of `docs/spec/rules.md`).
    pub accepted: Option<Accepting>,
}

/// Where the file of a missing import's missing part would stand, at a
/// path that the repository's own ignore rules ignore, and which rule
/// ignores it (2.68 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgnoredPath {
    /// The path at which the file would stand.
    pub path: String,
    /// The file of the rule that ignores it.
    pub file: String,
    /// The rule's line in that file, from 1.
    pub line: u32,
}

/// A finding of the declarations: what of a declaration is wrong on the
/// head, which no breach says (1.26 and 13.9 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Misdeclared {
    /// The id of the rule that is its subject; or, of a `[[units]]` where
    /// no rule is, the table's match from the top with `//`.
    pub code: String,
    /// Where it is declared.
    pub place: Place,
    /// What is wrong.
    pub what: Wrong,
    /// The rules that it relates beside its own place, each by its id and
    /// where it is declared: of a grant overridden, the rule that overrides
    /// it.
    pub related: Vec<(String, Place)>,
}

/// What a finding of the declarations says is wrong (1.26 and 13.9 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// A pattern of a rule, or the rule, matches nothing.
    Unmatched(Unmatched),
    /// A forbid that the head could never breach, whose second set names
    /// files of no module name alone, into none of which an edge that it
    /// follows comes: the first of them, by its path from the top with
    /// `//`, and whether a root could give it a name (1.39 of
    /// `docs/spec/rules.md`).
    Unimportable(String, bool),
    /// A text of a `[[units]]`'s key `of` that names nothing: what taking
    /// out each such text leaves empty, and the pattern, in its canonical
    /// form.
    NoUnit(Of, Emptied, String),
    /// A child of an exhaustive unit that no layer declares, by its path
    /// from the top, or a unit of an exhaustive match on no level, as
    /// `unit:` and its name; with the words of the declaration's
    /// `why.exhaustive` and `fix.exhaustive`.
    NotExhaustive {
        /// The child, or the unit.
        child: String,
        /// Why it matters, where the declaration says it.
        why: Option<String>,
        /// What to do, where the declaration says it.
        fix: Option<String>,
    },
    /// A name that two units have: the unit, as `unit:` and its name.
    SameName(String),
    /// A unit of a rule's subject that holds another of them: the two, the
    /// outer first, by their names.
    UnitsNest(String, String),
    /// An entry of `publishes` with a `to` through which no file names
    /// another, by its path in its canonical form.
    Unused {
        /// The path.
        path: String,
        /// The `to`.
        to: String,
    },
    /// A grant whose every pair another rule forbids: its key and its text
    /// in its canonical form, and that rule's id.
    Overridden((&'static str, String), Option<String>, String),
    /// A rule that a template gives, by its id in the template, that has no
    /// member in any unit: its every instance matches nothing (1.24, 14.6
    /// of `docs/spec/rules.md`).
    Unmembered(String),
    /// A local file in a folder that is no unit: the folder, from the top
    /// with `//` (15.1 of `docs/spec/rules.md`).
    NotAUnit(String),
    /// A text of a local file's `publishes`, in its canonical form, that
    /// names no file of its unit; or, with none, a rule that speaks for one
    /// unit, of which neither end lies inside it: and the unit's name (15.4,
    /// 15.5 of `docs/spec/rules.md`).
    Outside(Option<String>, String),
    /// A `[tool.ordy]` of a `pyproject.toml` beneath the top, which is not
    /// read: the file, from the top with `//` (15.1 of
    /// `docs/spec/rules.md`).
    BeneathTheTop(String),
    /// An exception that sets nothing aside, and why (16.7 of
    /// `docs/spec/rules.md`).
    ExceptionMatchesNothing(Unset),
    /// An accept that sets nothing aside, and why.
    AcceptMatchesNothing(Unset),
    /// The first exception of a unit's rule past its template's limit, and
    /// the limit (16.3 of `docs/spec/rules.md`).
    OverLimit(declarations::Limited),
}

impl Wrong {
    /// Returns whether the finding makes the check fail: each does but
    /// what a grant is, `unused` and `overridden`.
    #[must_use]
    pub const fn refuses(&self) -> bool {
        match self {
            Self::Unmatched(_)
            | Self::Unimportable(..)
            | Self::NoUnit(..)
            | Self::NotExhaustive { .. }
            | Self::SameName(_)
            | Self::UnitsNest(..)
            | Self::Unmembered(_)
            | Self::NotAUnit(_)
            | Self::Outside(..)
            | Self::BeneathTheTop(_)
            | Self::ExceptionMatchesNothing(_)
            | Self::AcceptMatchesNothing(_)
            | Self::OverLimit(_) => true,
            Self::Unused { .. } | Self::Overridden(..) => false,
        }
    }
}

/// A base's breach that the head pays, by its identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paid {
    /// The id of the rule that it broke.
    pub code: String,
    /// With `code`, its identity.
    pub fingerprint: [String; 2],
}

/// What a check answers: the head's commit and whether its working tree was
/// read, the base, the configuration read, whether it refuses the change,
/// how many rules and breaches there are, those that it names, the
/// findings of the declarations, the head's profile, and whether the top
/// holds import-linter's contracts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// The head's commit.
    pub commit: String,
    /// Whether the head is the working tree's files over `commit`.
    pub working: bool,
    /// The base.
    pub base: BaseAsked,
    /// The configuration read, where one was.
    pub configuration: Option<Configured>,
    /// The local files read, in the order of their paths.
    pub local_files: Vec<LocalFile>,
    /// Whether the check refuses the change (5.1 of `docs/spec/check.md`).
    pub refuses: bool,
    /// How many rules and breaches there are, named below or not.
    pub totals: Totals,
    /// The judgements of the rules named, in the order of their ids.
    pub rules: Vec<Judgement>,
    /// The findings of the declarations, in the order of the rules, and of
    /// one rule its patterns before the rule itself.
    pub declarations: Vec<Misdeclared>,
    /// What the change did to what the base's rule files declare.
    pub rule_changes: RuleChanges,
    /// The new breaches named, in the order of their codes and then their
    /// fingerprints.
    pub new: Vec<Finding>,
    /// The owed breaches named, taken in turn over the rules as the new
    /// ones are, and in the same order.
    pub owed: Vec<Finding>,
    /// The base's breaches that the head pays and that are named, taken in
    /// turn over the rules as the new ones are, and in the same order.
    pub paid: Vec<Paid>,
    /// The head's unresolved calls that stand where a rule that passed on
    /// what is certain follows, each once (4.1 of `docs/spec/check.md`).
    pub unresolved: UnresolvedCalls,
    /// The head's profile.
    pub profile: Profile,
    /// Whether the top holds import-linter's contracts, as `--compat` finds
    /// them, and they read.
    pub contracts: bool,
}

/// What a change did to what the rule files of its base declare (3.12 of
/// `docs/spec/check.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleChanges {
    /// Each rule change, in the order of their codes, then their words,
    /// their keys and their places: none where the change altered nothing
    /// that the base declares.
    Listed(Vec<RuleChange>),
    /// A tree of the base holds a configuration or a local file that does
    /// not read, or is refused, so that no rule change is listed.
    Unread,
}

/// A local file that a check read: its path, the units whose folder holds
/// it, the ids of the rules that it declares there, and how
/// many grants it states (15.1 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFile {
    /// Its path from the top.
    pub file: String,
    /// The units whose folder holds it, by their names, in their order:
    /// none where its folder is no unit's.
    pub units: Vec<String>,
    /// The ids of its rules, in their order.
    pub rules: Vec<String>,
    /// How many grants it states.
    pub grants: usize,
}

/// Why a check gives no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unjudged {
    /// The folder, the head or the base is refused, as [`Unresolved`] says.
    Unresolved(Unresolved),
    /// The top holds both an `ordy.toml` and a `[tool.ordy]` table.
    TwoConfigurations {
        /// The folder asked of.
        folder: String,
    },
    /// The file that may hold the configuration, `ordy.toml` or
    /// `pyproject.toml`, cannot be read for one: it is no TOML, holds
    /// `tool.ordy` in another shape than a table, is a link left out, or,
    /// `ordy.toml`, a folder; or the configuration holds what no rule can
    /// be read from (section 5 of `docs/spec/documents.md`).
    InvalidConfiguration {
        /// The file, by its path from the top.
        file: String,
        /// The line of the file at which it is at fault, from 1; none where
        /// the fault is the file's own, as a link's.
        line: Option<u32>,
        /// Why, in the reader's words, which quote the file's texts.
        why: crate::Because,
    },
    /// The configuration holds a key that its table does not.
    UnknownKey {
        /// The file, by its path from the top.
        file: String,
        /// The first such key, in the file's order, by its path under the
        /// configuration's table.
        key: String,
        /// The key that this version knows nearest to it, by the same path.
        nearest: String,
        /// The line of the key, from 1.
        line: u32,
    },
    /// A file that the change adds or changes, and that a held rule could
    /// judge, is not read whole.
    UnreadChange {
        /// The folder asked of.
        folder: String,
        /// Each such file, by its path, in the order of the paths.
        files: Vec<String>,
    },
}

impl From<Unresolved> for Unjudged {
    fn from(unresolved: Unresolved) -> Self {
        Self::Unresolved(unresolved)
    }
}
