// SPDX-License-Identifier: MIT OR Apache-2.0
//! The run's record, a rule's record and a finding's, as a reader holds them, and the hop of a chain, which an answer writes too.

use serde_json::{Map, Value};

use crate::{
    Base, Configuration, Counts, DeclarationFinding, Edge, HopWord, Lines, LocalFile, Mode, Paid,
    Place, RuleChanges, Shown, Split, State, Undecided, Unresolved, Verdict,
};

/// The version of the record's format, which every record carries as `format_version`.
///
/// It is also the number in the name of the record's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const RECORD_VERSION: u32 = 1;

/// What a run judged and what it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// What wrote the record: a program's name and its version.
    pub producer: String,
    /// The revision whose code the run judged: for a working tree, the commit that its files were read over.
    pub commit: String,
    /// Whether the run read a working tree's files over `commit`, work that no commit holds among them.
    pub working: bool,
    /// Whether the run refuses the change that it judged. A rule's mode, its verdict and its counts do not say it by themselves.
    pub refuses: bool,
    /// The base that each finding's state is against, when the run compared its head with one.
    pub base: Option<Base>,
    /// The configuration that the run read, where it read one.
    pub configuration: Option<Configuration>,
    /// The local files that the run read, in the order of their paths: the record's `declarations.files`.
    pub local_files: Vec<LocalFile>,
    /// Each finding of the declarations, in the order of their codes and then their messages: the record's `declarations.findings`.
    pub declarations: Vec<DeclarationFinding>,
    /// What the change did to what the base's rule files declare, where the run compared its head with a base and said it.
    pub rule_changes: Option<RuleChanges>,
    /// The rules that the run was asked to judge, those that it names in the order of their ids.
    pub rules: Shown<RuleRecord>,
    /// The breaches that the run found and that are not owed, those that it names in the order of their codes and then their fingerprints.
    pub findings: Shown<Finding>,
    /// The owed breaches, named in the same order, where the run compared its head with a base.
    pub owed: Option<Shown<Finding>>,
    /// Of the owed breaches of every rule judged, named or not, those that no accept takes on, where the run compared its head with a base and counted them.
    pub unaccepted: Option<Split>,
    /// The base's breaches that the head pays, named in the same order, where the run compared its head with a base.
    pub paid: Option<Shown<Paid>>,
    /// The head's profile in a few lines, where the run is a check.
    pub profile: Option<Lines>,
    /// The unresolved calls that the rules leave unchecked, where the run is a check.
    pub unresolved: Option<Unresolved>,
}

/// One rule that a run was asked to judge, and its verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRecord {
    /// The rule's id.
    pub id: String,
    /// What the rule does with its breaches.
    pub mode: Mode,
    /// Whether the rule, whose mode is then [`Mode::Hold`], refuses a change by a new possible breach too.
    pub holds_possible: bool,
    /// Where the rule is declared, where a file declares it.
    pub declared: Option<Place>,
    /// Whether the rule held, or that the run could not judge it.
    pub verdict: Verdict,
    /// The rule's breaches counted against the base, where the run compared its head with one.
    pub counts: Option<Counts>,
    /// The missing imports of the rule's subject that it leaves undecided, for a rule that judges missing names.
    pub undecided: Option<Undecided>,
    /// Why the run refused the rule, judging it on no graph, as the program says it, where it did.
    pub refused: Option<String>,
    /// Of the rule's owed breaches, those that an accept takes on, where an accept names the rule and the run compared its head with a base.
    pub accepted: Option<Split>,
    /// How many imports that the rule's exceptions mask on the head are breaches of it or steps of one, each once, where an exception names the rule.
    pub masked: Option<u64>,
}

/// One breach that a run found, as one diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The id of the rule that the breach breaks.
    pub code: String,
    /// That rule's mode.
    pub mode: Mode,
    /// Where that rule is declared, where a file declares it.
    pub declared: Option<Place>,
    /// [`Verdict::Broken`] for a certain breach, [`Verdict::PossiblyBroken`] for a possible one.
    pub verdict: Verdict,
    /// Where the breach stands against the base.
    pub state: State,
    /// What was found, as one line that stands alone.
    pub message: String,
    /// Where the author acts.
    pub span: Span,
    /// The breach's chain, one hop for each of its edges.
    pub chain: Vec<Hop>,
    /// Why the rule holds, when its author wrote it.
    pub why: Option<String>,
    /// What to do, when the rule's author wrote it.
    pub fix: Option<String>,
    /// With [`Finding::code`], the breach's identity: the names that its form gives it.
    pub fingerprint: Vec<String>,
    /// For a new breach of a run that compared its head with a base, the places in `chain`, from 0, of the hops whose edges no base holds, in order.
    pub cause: Option<Vec<u64>>,
    /// For a possible breach of a missing name whose missing part's file would stand at a path that the repository's own ignore rules ignore: that path, and the rule that ignores it.
    pub ignored_path: Option<IgnoredPath>,
    /// For an accepted breach, the accept that takes it on.
    pub accept: Option<Accept>,
}

/// An accept that takes on a breach: where it stands, why, and who owes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accept {
    /// The file that holds it, by its path from the repository's top.
    pub file: String,
    /// The line of its table, from 1.
    pub line: u64,
    /// Why, in its author's words.
    pub why: String,
    /// Who owes what it takes on.
    pub owner: String,
}

/// Where the file of a missing import's missing part would stand, at a path that the repository's own ignore rules ignore, and the rule that ignores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgnoredPath {
    /// The path at which the file would stand.
    pub path: String,
    /// The file that holds the rule: a folder's `.gitignore` by its path, or a file of rules outside the folders by its name.
    pub file: String,
    /// The rule's line in that file, from 1.
    pub line: u64,
}

/// A place in a file: its path and a line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// The file's path.
    pub file: String,
    /// The line, from 1, where the hop of the chain that the span is at keeps one.
    pub line: Option<u64>,
}

/// One edge of a chain, the one shape of a hop wherever a chain is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    /// The path of the file that the edge goes from.
    pub file: String,
    /// The line of that file, from 1, that states the edge, where the edge keeps one.
    pub line: Option<u64>,
    /// The path of the file that the edge goes to, or `ext:` and the dotted name of the external package that it goes into.
    pub imports: String,
    /// Whether the edge is surely there.
    pub edge: Edge,
    /// When the edge's target loads, by its hop word.
    pub when: HopWord,
    /// The label of the edge's mechanism.
    pub mechanism: String,
}

impl Hop {
    /// Returns the hop as a JSON value.
    pub(crate) fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("file".to_owned(), Value::from(self.file.as_str()));
        if let Some(line) = self.line {
            fields.insert("line".to_owned(), Value::from(line));
        }
        fields.insert("imports".to_owned(), Value::from(self.imports.as_str()));
        fields.insert("edge".to_owned(), Value::from(self.edge.name()));
        fields.insert("when".to_owned(), Value::from(self.when.name()));
        fields.insert("mechanism".to_owned(), Value::from(self.mechanism.as_str()));
        Value::Object(fields)
    }
}
