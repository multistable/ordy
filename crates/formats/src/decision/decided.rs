// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record as a reader holds it: the change that a run decided, and what it decided of the change's tests.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::digest;
use crate::record::base_value;
use crate::{Base, Link, TestedBy, UnnarrowedBy};

/// The version of the format of a decision's record, which every such record carries as `format_version`.
///
/// It is also the number in the name of the format's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const DECISION_VERSION: u32 = 1;

/// What a run answers of one change: the change, the recording that it was given, and what it decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// What wrote the record: a program's name and its version.
    pub producer: String,
    /// The base that the change is measured from, as a run's record holds
    /// one: the revision asked, where it came from, each merge base, and
    /// whether the history is cut.
    pub base: Base,
    /// The revision that the change ends at.
    pub commit: String,
    /// Whether the head is the working tree's files over `commit`, rather
    /// than the commit itself; the record holds `working` only where it is.
    pub working: bool,
    /// Each path that differs between the base and the commit, deleted files among them, once each and in the order of the paths.
    pub changed: Vec<String>,
    /// Where the head is the working tree and the record gives them: each
    /// path of `changed` at which the head's answer read bytes, through a
    /// link that the tree is read through, with the SHA-256 of those bytes,
    /// so that a reader tells a working tree that has moved since from the
    /// head decided.
    pub digests: Option<BTreeMap<String, [u8; 32]>>,
    /// The recording of what tests read that the run was given, by its name and the commit that it names, when it was given one that reads.
    pub recording: Option<RecordingGiven>,
    /// The test files that the decision chose among, in the order of their
    /// paths, where the record gives them: a test file that it does not
    /// hold is one that the decision says nothing of.
    pub suite: Option<Vec<String>>,
    /// What the run decided.
    pub decided: Decided,
}

/// The recording that a run was given, as a decision's record names it: as
/// the result of `impact` names the recording read, save for what that says
/// of the change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingGiven {
    /// The name that its maker gives it.
    pub name: String,
    /// The commit at which the suite ran, as it names it.
    pub commit: String,
}

/// What a run decided of a change: the test files that it owes, or every test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decided {
    /// The test files that the change owes, each with why it is owed, in the order of their paths; none for a change that owes no test.
    Narrowed(Vec<Tested>),
    /// Every test, with each ground on which the decision could not be narrowed, in the order of their words and then of what they say, one at least; and the test files owed at least, where the record gives them, in the order of their paths.
    Everything {
        /// Each ground, one at least.
        grounds: Vec<Unnarrowed>,
        /// The test files owed at least, where the record gives them.
        at_least: Option<Vec<Tested>>,
    },
}

/// One test file that a change owes, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tested {
    /// The test file's path.
    pub path: String,
    /// Why the change owes it.
    pub by: TestedBy,
    /// The producer's own sentence, which no comparison reads.
    pub says: String,
    /// Its chain, from the test file, where the record gives it.
    pub chain: Option<Vec<Link>>,
}

/// One ground on which a decision could not be narrowed: a cause, by its word, and the producer's sentence.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unnarrowed {
    /// What kept the decision from being narrowed.
    pub by: UnnarrowedBy,
    /// The producer's own sentence, which no comparison reads.
    pub says: String,
    /// The paths that the ground is about, in the order of the paths: none
    /// where the record gives none.
    pub paths: Vec<String>,
}

impl Tested {
    /// Returns the test's record as a JSON value.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("path".to_owned(), json!(self.path));
        fields.insert("by".to_owned(), json!(self.by.name()));
        fields.insert("says".to_owned(), json!(self.says));
        if let Some(chain) = &self.chain {
            let chain = chain.iter().map(Link::value).collect();
            fields.insert("chain".to_owned(), Value::Array(chain));
        }
        Value::Object(fields)
    }
}

impl Decision {
    /// Returns the record as one line of JSON, with no line feed: the fields
    /// that section 9 of `docs/spec/record.md` lists, in its order, each
    /// optional one where the record holds it, and each digest as 64
    /// hexadecimal digits in small letters.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_formats::{Base, BaseFrom, Decided, Decision, Unnarrowed, UnnarrowedBy};
    ///
    /// let ground = Unnarrowed { by: UnnarrowedBy::Ceiling, says: "Most tests are owed.".to_owned(), paths: Vec::new() };
    /// let base = Base { asked: "origin/main".to_owned(), from: BaseFrom::Default, commits: vec!["c1".to_owned()], shallow: false };
    /// let decision = Decision {
    ///     producer: "ordy 0.1.0".to_owned(),
    ///     base,
    ///     commit: "c2".to_owned(),
    ///     working: false,
    ///     changed: vec!["a.py".to_owned()],
    ///     digests: None,
    ///     recording: None,
    ///     suite: Some(vec!["tests/test_a.py".to_owned()]),
    ///     decided: Decided::Everything { grounds: vec![ground], at_least: None },
    /// };
    ///
    /// assert_eq!(Decision::read(&decision.line()), Ok(decision));
    /// ```
    #[must_use]
    pub fn line(&self) -> String {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(DECISION_VERSION));
        fields.insert("producer".to_owned(), json!(self.producer));
        fields.insert("base".to_owned(), base_value(&self.base));
        fields.insert("commit".to_owned(), json!(self.commit));
        if self.working {
            fields.insert("working".to_owned(), json!(true));
        }
        fields.insert("changed".to_owned(), json!(self.changed));
        if let Some(digests) = &self.digests {
            let digests = digests
                .iter()
                .map(|(path, digest)| (path.clone(), json!(digest::written(digest))));
            fields.insert("digests".to_owned(), Value::Object(digests.collect()));
        }
        if let Some(RecordingGiven { name, commit }) = &self.recording {
            let recording = json!({ "name": name, "commit": commit });
            fields.insert("recording".to_owned(), recording);
        }
        let word = match &self.decided {
            Decided::Narrowed(_) => "narrowed",
            Decided::Everything { .. } => "everything",
        };
        fields.insert("decision".to_owned(), json!(word));
        if let Some(suite) = &self.suite {
            fields.insert("suite".to_owned(), json!(suite));
        }
        let tests = |tests: &[Tested]| Value::Array(tests.iter().map(Tested::value).collect());
        match &self.decided {
            Decided::Narrowed(owed) => {
                fields.insert("tests".to_owned(), tests(owed));
            }
            Decided::Everything { grounds, at_least } => {
                let grounds = grounds.iter().map(|ground| {
                    let mut fields = Map::new();
                    fields.insert("by".to_owned(), json!(ground.by.name()));
                    fields.insert("says".to_owned(), json!(ground.says));
                    if !ground.paths.is_empty() {
                        fields.insert("paths".to_owned(), json!(ground.paths));
                    }
                    Value::Object(fields)
                });
                fields.insert("grounds".to_owned(), Value::Array(grounds.collect()));
                if let Some(at_least) = at_least {
                    fields.insert("at_least".to_owned(), tests(at_least));
                }
            }
        }
        Value::Object(fields).to_string()
    }
}
