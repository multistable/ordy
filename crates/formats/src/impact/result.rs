// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `impact`: the change, the recording read, why its decision is everything where it is, the tests that it owes, what pulls them, and the files that no test reaches (section 3 of `docs/spec/impact.md`).

use serde_json::{Map, Value, json};

use super::widened::Widened;
use crate::record::{base_value, shown_value};
use crate::{Base, Edge, Hop, Shown, TestedBy, UnnarrowedBy};

/// The version of the format of `impact`'s result, which every such result carries as `format_version`.
///
/// It is also the number in the name of its committed schema.
pub const IMPACT_VERSION: u32 = 1;

/// The word of a decision that owes every test.
pub(super) const EVERYTHING: &str = "everything";

/// The word of a decision that owes the tests that it lists.
pub(super) const NARROWED: &str = "narrowed";

/// The label of the mechanism of a hop that a recording shows (2.7 of
/// `docs/spec/graph.md`).
pub(crate) const RECORDED: &str = "recorded";

/// What `impact` returns: what wrote it, the head and the base, why every test is owed, the suite, the tests that the change can reach, what pulls them, and the changed files that no test reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    /// What wrote the result: the program's name and its version, one space apart.
    pub producer: String,
    /// The head's commit.
    pub commit: String,
    /// Whether the head is the working tree's files over that commit; the
    /// result holds `working` only where it is.
    pub working: bool,
    /// The base.
    pub base: Base,
    /// The recording read, where one was given and reads, fresh or not.
    pub recording: Option<RecordingRead>,
    /// Whether the change is empty, touching no file that git lists; the
    /// result holds `untouched` only where it is.
    pub untouched: bool,
    /// Each ground on which the decision is everything: none where it is
    /// narrowed.
    pub grounds: Vec<Ground>,
    /// The suite, counted.
    pub suite: Suite,
    /// The tests that the change surely reaches, by their paths, the
    /// nearest first; the result holds `first` only where there is one.
    pub first: Shown<String>,
    /// The tests owed, in the order of their paths, or the one asked about.
    pub tests: Shown<Reachable>,
    /// The tests owed only for files that may load any file, with those
    /// files, where there is such a test.
    pub widened: Option<Widened>,
    /// What pulls the tests owed, the most first.
    pub causes: Shown<Pull>,
    /// The files that the change touches, tests apart, and no test reaches, in the order of their paths.
    pub untested: Shown<String>,
}

/// A recording that reads: its name, its commit, and, where it explains the
/// change, how many of its loads no static edge explains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingRead {
    /// The name that its maker gives it.
    pub name: String,
    /// The commit at which the suite ran, as it names it.
    pub commit: String,
    /// How many loads that it shows, of a file of the graph by a test or a
    /// folder, no static edge from that actor explains: a gap in the model,
    /// counted, which widens nothing; none where it explains nothing, being
    /// of part of the suite or not fresh.
    pub unmodelled: Option<u64>,
}

/// A ground on which a decision is everything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    /// Which ground it is.
    pub by: GroundBy,
    /// The ground, in a sentence for a person.
    pub says: String,
    /// What would remove it, in a sentence.
    pub fix: String,
}

/// Which ground keeps a decision from being narrowed, each a word of a decision's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroundBy {
    /// The change touches these paths, which every test may depend on.
    Input(Shown<String>),
    /// The change touches these files, which are not read whole.
    Unparsed(Shown<String>),
    /// The change touches these paths, which nothing explains.
    Unread(Shown<String>),
    /// The run as a whole used these paths, which the change touches.
    Recorded(Shown<String>),
    /// The tests owed pass the ceiling.
    Ceiling,
    /// No fresh recording of a whole run was read.
    Unrecorded,
}

impl GroundBy {
    /// Returns the ground's word, and the paths that it is about, where it
    /// is about paths.
    #[must_use]
    pub const fn parts(&self) -> (UnnarrowedBy, Option<&Shown<String>>) {
        match self {
            Self::Input(paths) => (UnnarrowedBy::Input, Some(paths)),
            Self::Unparsed(paths) => (UnnarrowedBy::Unparsed, Some(paths)),
            Self::Unread(paths) => (UnnarrowedBy::Unread, Some(paths)),
            Self::Recorded(paths) => (UnnarrowedBy::Recorded, Some(paths)),
            Self::Ceiling => (UnnarrowedBy::Ceiling, None),
            Self::Unrecorded => (UnnarrowedBy::Unrecorded, None),
        }
    }
}

/// A suite, counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suite {
    /// How many tests the head holds.
    pub total: u64,
    /// How many of them the change owes.
    pub owed: u64,
    /// How many of those it surely reaches.
    pub certain: u64,
}

/// A test that a change can reach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reachable {
    /// The path of the test module.
    pub path: String,
    /// Why the change owes it.
    pub by: ReachableBy,
    /// The same, in a sentence for a person.
    pub says: String,
}

/// Why a change owes a test, each a word of a decision's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReachableBy {
    /// The change touches the test itself.
    Changed,
    /// A chain joins the test to a file that the change moves, or that may load any file.
    Reached {
        /// `Certain` where each hop of the chain is.
        certainty: Edge,
        /// The path of the file that the chain ends at.
        end: String,
        /// How many hops the chain has.
        length: u64,
        /// The chain, where the test was asked about.
        chain: Option<Vec<Link>>,
    },
    /// A chain joins the test to a path that the change touches only by a
    /// use that a recording shows.
    Recorded {
        /// `Certain` where each hop of the chain is.
        certainty: Edge,
        /// The path that the chain ends at.
        end: String,
        /// How many hops the chain has.
        length: u64,
        /// The chain, where the test was asked about.
        chain: Option<Vec<Link>>,
    },
    /// The recording read does not name the test, so what it uses is not
    /// known.
    Unrecorded,
    /// An entry of the repository's policy owes the test.
    Stage,
}

/// A hop of a test's chain: an edge of a graph, or a use that a recording
/// shows, which is certain and keeps no line and no hop word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// An edge of a graph.
    Edge(Hop),
    /// A use that a recording shows.
    Recorded {
        /// The path of the file that made the use, or the test beneath a
        /// folder that made it.
        file: String,
        /// The path that it used.
        imports: String,
    },
}

impl Link {
    /// Returns the hop as a JSON value: a hop of a record, save that a use
    /// that a recording shows holds no `line` and no `when`, and its
    /// mechanism is `recorded`.
    #[must_use]
    pub fn value(&self) -> Value {
        match self {
            Self::Edge(hop) => hop.value(),
            Self::Recorded { file, imports } => json!({
                "file": file,
                "imports": imports,
                "edge": Edge::Certain.name(),
                "mechanism": RECORDED,
            }),
        }
    }
}

/// A file that the chains of some tests end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pull {
    /// The path of the file.
    pub end: String,
    /// How many tests it pulls.
    pub tests: u64,
}

impl Ground {
    /// Returns the ground as a JSON value.
    fn value(&self) -> Value {
        let (by, paths) = self.by.parts();
        let mut fields = Map::new();
        fields.insert("by".to_owned(), json!(by.name()));
        fields.insert("says".to_owned(), json!(self.says));
        fields.insert("fix".to_owned(), json!(self.fix));
        if let Some(paths) = paths {
            let paths = shown_value(paths, "paths", |path| json!(path));
            fields.insert("paths".to_owned(), paths);
        }
        Value::Object(fields)
    }
}

impl Reachable {
    /// Returns the test as a JSON value.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("path".to_owned(), json!(self.path));
        match &self.by {
            ReachableBy::Changed => {
                fields.insert("by".to_owned(), json!(TestedBy::Changed.name()));
            }
            ReachableBy::Unrecorded => {
                fields.insert("by".to_owned(), json!(TestedBy::Unrecorded.name()));
            }
            ReachableBy::Stage => {
                fields.insert("by".to_owned(), json!(TestedBy::Stage.name()));
            }
            ReachableBy::Reached {
                certainty,
                end,
                length,
                chain,
            }
            | ReachableBy::Recorded {
                certainty,
                end,
                length,
                chain,
            } => {
                let by = match &self.by {
                    ReachableBy::Recorded { .. } => TestedBy::Recorded,
                    ReachableBy::Changed
                    | ReachableBy::Reached { .. }
                    | ReachableBy::Unrecorded
                    | ReachableBy::Stage => TestedBy::Reached,
                };
                fields.insert("by".to_owned(), json!(by.name()));
                fields.insert("certainty".to_owned(), json!(certainty.name()));
                fields.insert("end".to_owned(), json!(end));
                fields.insert("length".to_owned(), json!(length));
                if let Some(chain) = chain {
                    let chain = chain.iter().map(Link::value).collect();
                    fields.insert("chain".to_owned(), Value::Array(chain));
                }
            }
        }
        fields.insert("says".to_owned(), json!(self.says));
        Value::Object(fields)
    }
}

impl Impact {
    /// Returns the result as a JSON value: the fields that the page lists, a field absent where it says so.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_formats::{
    ///     Base, BaseFrom, Ground, GroundBy, Impact, Pull, Reachable, ReachableBy, Shown, Suite,
    /// };
    ///
    /// let impact = Impact {
    ///     producer: "ordy 0.1.0".to_owned(),
    ///     commit: "c2".to_owned(),
    ///     working: false,
    ///     base: Base {
    ///         asked: "origin/main".to_owned(),
    ///         from: BaseFrom::Default,
    ///         commits: vec!["c1".to_owned()],
    ///         shallow: false,
    ///     },
    ///     recording: None,
    ///     untouched: false,
    ///     grounds: vec![Ground {
    ///         by: GroundBy::Unrecorded,
    ///         says: "No recording was read.".to_owned(),
    ///         fix: "Run every test.".to_owned(),
    ///     }],
    ///     suite: Suite { total: 2, owed: 1, certain: 1 },
    ///     first: Shown::of(vec!["test_a.py".to_owned()]),
    ///     tests: Shown::of(vec![Reachable {
    ///         path: "test_a.py".to_owned(),
    ///         by: ReachableBy::Changed,
    ///         says: "The change touches `test_a.py`.".to_owned(),
    ///     }]),
    ///     widened: None,
    ///     causes: Shown::of(vec![Pull { end: "test_a.py".to_owned(), tests: 1 }]),
    ///     untested: Shown::of(Vec::new()),
    /// };
    ///
    /// assert_eq!(
    ///     impact.value()["tests"].to_string(),
    ///     r#"{"count":1,"total":1,"truncated":false,"tests":[{"path":"test_a.py","by":"changed","says":"The change touches `test_a.py`."}]}"#
    /// );
    /// assert_eq!(impact.value()["first"]["tests"][0], "test_a.py");
    /// assert_eq!(impact.value().get("working"), None);
    /// ```
    #[must_use]
    pub fn value(&self) -> Value {
        let grounds: Vec<Value> = self.grounds.iter().map(Ground::value).collect();
        let decision = if self.grounds.is_empty() {
            NARROWED
        } else {
            EVERYTHING
        };
        let mut value = json!({
            "format_version": IMPACT_VERSION,
            "producer": self.producer,
            "commit": self.commit,
            "working": true,
            "base": base_value(&self.base),
            "untouched": true,
            "decision": decision,
            "grounds": grounds,
            "suite": {
                "total": self.suite.total,
                "owed": self.suite.owed,
                "certain": self.suite.certain,
            },
            "first": shown_value(&self.first, "tests", |path| json!(path)),
            "tests": shown_value(&self.tests, "tests", Reachable::value),
            "widened": self.widened.as_ref().map(Widened::value),
            "causes": shown_value(&self.causes, "causes", |pull| {
                json!({ "end": pull.end, "tests": pull.tests })
            }),
            "untested": shown_value(&self.untested, "files", |file| json!(file)),
        });
        let held = [
            ("working", self.working),
            ("untouched", self.untouched),
            ("first", self.first.total() > 0),
            ("widened", self.widened.is_some()),
        ];
        for (field, _) in held.iter().filter(|(_, held)| !held) {
            if let Some(fields) = value.as_object_mut() {
                fields.shift_remove(*field);
            }
        }
        if let (Some(recording), Some(fields)) = (&self.recording, value.as_object_mut()) {
            let mut read = Map::new();
            read.insert("name".to_owned(), json!(recording.name));
            read.insert("commit".to_owned(), json!(recording.commit));
            if let Some(unmodelled) = recording.unmodelled {
                read.insert("unmodelled".to_owned(), json!(unmodelled));
            }
            fields.insert("recording".to_owned(), Value::Object(read));
        }
        value
    }
}
