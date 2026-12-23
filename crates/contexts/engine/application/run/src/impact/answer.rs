// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change can reach, and why none is answered, in the engine's own words (`docs/spec/impact.md`).

use std::collections::BTreeMap;
use std::path::Path;

use ports::Deprecated;

use crate::check::Unjudged;
use crate::question::{Hop, Sure};
use crate::resolve::{BaseAsked, Unresolved};

/// What a change is asked beyond its folder and its head: the base, the
/// one test asked about, the file of a recording of a run, and whether the
/// answer is made for a decision's record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asking<'a> {
    /// The revision that names the base, where one is given.
    pub base: Option<&'a str>,
    /// The path of the one test asked about, as it was written.
    pub test: Option<&'a str>,
    /// The file of the recording given.
    pub recording: Option<&'a Path>,
    /// Whether the answer is made for a decision's record, as `--out`
    /// writes one: each test owed with its chain, and on a head that is the
    /// working tree, each changed file's digest.
    pub chained: bool,
}

impl<'a> Asking<'a> {
    /// Returns the change asked against the base that `base` names, about
    /// the test that `test` writes, with no recording and no chain asked.
    #[must_use]
    pub const fn of(base: Option<&'a str>, test: Option<&'a str>) -> Self {
        Self {
            base,
            test,
            recording: None,
            chained: false,
        }
    }
}

/// A recording that reads, fresh or not, as the answer names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingRead {
    /// The name that its maker gives it.
    pub name: String,
    /// The commit at which the suite ran, as it names it.
    pub commit: String,
    /// How many loads that it shows, of a file of the graph by a test or a
    /// folder, no static edge explains, where it explains the change.
    pub unmodelled: Option<usize>,
}

/// A recording that a run read whose file states a deprecated version of its format: what a note on standard error names, whatever the run's outcome (6.4 of `docs/spec/impact.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deprecation {
    /// The name that its maker gives it.
    pub recording: String,
    /// The version that its file states, and the release that removes it.
    pub version: Deprecated,
}

/// What a run gives of a change: the tests that it owes, or why it has none, and the recording read of a deprecated version, where the run read one, before or after it was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impacting {
    /// The tests that the change owes, or why it has none.
    pub outcome: Result<Impacted, Unimpacted>,
    /// The recording read, where its file states a deprecated version.
    pub deprecation: Option<Deprecation>,
}

impl From<Result<Impacted, Unimpacted>> for Impacting {
    /// Returns the outcome, of a run that read no recording of a deprecated version.
    fn from(outcome: Result<Impacted, Unimpacted>) -> Self {
        Self {
            outcome,
            deprecation: None,
        }
    }
}

/// The tests that a change owes: the head's commit and whether its working
/// tree was read, the base, every path that the change touches, with the
/// digest of each file that a working tree holds where it was asked, the
/// recording read, why the decision is everything where it is, the suite,
/// the tests owed, what pulls them, and the files that no test reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impacted {
    /// The head's commit.
    pub commit: String,
    /// Whether the head is the working tree's files over `commit`.
    pub working: bool,
    /// The base.
    pub base: BaseAsked,
    /// Whether the change is empty: git lists no difference between the head
    /// and any base (2.10 of `docs/spec/impact.md`).
    pub untouched: bool,
    /// Every path that the change touches against any base, of every kind
    /// of file, in the order of the paths.
    pub changed: Vec<String>,
    /// Where the head is the working tree and the answer is made for a
    /// decision's record: each path of `changed` at which the answer read
    /// bytes, itself or through a link that the tree is read through, with
    /// the SHA-256 of those bytes; none else.
    pub digests: Option<BTreeMap<String, [u8; 32]>>,
    /// The recording given, where it reads, fresh or not.
    pub recording: Option<RecordingRead>,
    /// Each ground on which every test is owed: none where the decision is
    /// narrowed.
    pub grounds: Vec<Ground>,
    /// Each test of the suite, the head's test modules, in the order of
    /// their paths.
    pub suite: Vec<String>,
    /// The tests owed, or owed at least where a ground is given, in the
    /// order of their paths.
    pub tests: Vec<Owed>,
    /// The tests owed only for files that may load any file, with those
    /// files, where there is such a test.
    pub widened: Option<Widened>,
    /// The files that the tests' chains end at, the one that the most end
    /// at first, then by path.
    pub causes: Vec<Cause>,
    /// The file that pulls the most tests, of those of `causes` that the
    /// head holds and that are no test, where one is.
    pub standing: Option<String>,
    /// The Python files that the change touches and no test reaches, test
    /// modules apart, in the order of their paths.
    pub untested: Vec<String>,
    /// The test asked about, where one was.
    pub asked: Option<Sought>,
}

impl Impacted {
    /// Returns the tests that the change surely reaches, in the order in
    /// which to run them: one that it touches, as one with no hop, and each
    /// whose chain is certain, by how many hops it has, and then by path
    /// (3.7 of `docs/spec/impact.md`).
    #[must_use]
    pub fn certain(&self) -> Vec<&Owed> {
        let near = |test: &'_ Owed| match &test.why {
            Owing::Changed => Some(0),
            Owing::Reached { sure, hops, .. } | Owing::Recorded { sure, hops, .. } => {
                (*sure == Sure::Certain).then_some(*hops)
            }
            Owing::Unrecorded | Owing::Stage { .. } => None,
        };
        let mut certain: Vec<(usize, &Owed)> = self
            .tests
            .iter()
            .filter_map(|test| Some((near(test)?, test)))
            .collect();
        // The sort keeps the order of the paths between two as near.
        certain.sort_by_key(|(hops, _)| *hops);
        certain.into_iter().map(|(_, test)| test).collect()
    }
}

/// The tests that a change owes only for files that may load any file (3.8
/// of `docs/spec/impact.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widened {
    /// How many tests are owed so.
    pub tests: usize,
    /// The files, the one that the most of those tests reach first, then by
    /// path.
    pub files: Vec<Widening>,
    /// How many of `files`, from the first, are to be settled before the
    /// count of those tests falls the furthest.
    pub falls: usize,
}

/// A file that may load any file and that a test owed for such files alone
/// reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widening {
    /// The path of the file.
    pub path: String,
    /// Its calls that load a module whose name is not worked out, each its
    /// line and what is called, in the order of the lines; none where the
    /// file is not read whole.
    pub calls: Option<Vec<(std::num::NonZeroU32, String)>>,
    /// How many of those tests reach it.
    pub tests: usize,
    /// How many of those tests are left once it and each file before it are
    /// settled.
    pub left: usize,
}

/// Why every test is owed, whatever the graph says (3.2 of
/// `docs/spec/impact.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ground {
    /// The change touches inputs, which every test may depend on.
    Input {
        /// Each such path, with why it is one, in the order of the paths.
        paths: Vec<(String, Input)>,
    },
    /// The change touches files that the head does not read whole.
    Unparsed {
        /// Each such file, by its path, in the order of the paths.
        files: Vec<String>,
    },
    /// The change touches paths that no graph holds a file at and that no
    /// recorded use explains.
    Unread {
        /// Each such path, in the order of the paths.
        paths: Vec<String>,
    },
    /// The run as a whole used paths that the change touches.
    Recorded {
        /// Each such path, in the order of the paths.
        paths: Vec<String>,
    },
    /// The tests owed pass the ceiling's share of the suite.
    Ceiling {
        /// The share, as a fraction: one half, or the policy's.
        share: (usize, usize),
    },
    /// No fresh recording of a whole run is read, as this says why.
    Unrecorded(Unrecorded),
}

/// Why a path is an input, which every test may depend on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// It is a default input, of the group of this word.
    Default(&'static str),
    /// An entry of the repository's `everything` holds it, as this `why`
    /// says.
    Declared(String),
    /// It holds the repository's policy of selection, which the change
    /// changes.
    Policy,
}

/// Why no recording is read (6.6 of `docs/spec/impact.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unrecorded {
    /// None was given.
    NotGiven,
    /// The one given does not read, as the reader says.
    NotRead(String),
    /// It is of part of the suite.
    Part,
    /// Its commit names one that the history holds, and is not its full id,
    /// as a branch's name or a short id is: the commit as the recording
    /// names it.
    NoCommit(String),
    /// Its commit is not a base or an ancestor of one: the commit, and the
    /// base, by their ids, the commit as the recording names it.
    NoAncestor {
        /// The recording's commit.
        commit: String,
        /// The base.
        base: String,
    },
    /// A base was made more than the hours that it may be after the
    /// recording's commit.
    Stale {
        /// The base, by its id.
        base: String,
        /// How many whole hours after the recording's commit it was made.
        hours: i64,
        /// How many hours a recording stays fresh: 72, or the policy's.
        bound: i64,
    },
}

/// A test that the change owes, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed {
    /// The path of the test module, on the head.
    pub path: String,
    /// Why the change owes it.
    pub why: Owing,
    /// Its chain, from the test, where chains were asked for; none for a
    /// test that the change touches.
    pub chain: Option<Vec<Link>>,
}

/// A hop of a test's chain: an edge of a graph, or a use that a recording
/// shows, which is certain and keeps no line and no hop word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// An edge of the base's graph, or of the head's.
    Edge(Hop),
    /// A use that a recording shows.
    Recorded {
        /// The path of the file that made the use, or that a folder's test
        /// is, from the top.
        file: String,
        /// The path that it used.
        uses: String,
    },
}

/// Why a change owes a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owing {
    /// The change touches the test module itself.
    Changed,
    /// A chain joins the test to a file that can move what it does.
    Reached {
        /// Whether every edge of the chain is certain.
        sure: Sure,
        /// The file that the chain ends at.
        end: End,
        /// How many edges the chain has.
        hops: usize,
    },
    /// A chain joins the test to a file that can move what it does only by
    /// a use that a recording shows.
    Recorded {
        /// Whether every edge of the chain is certain.
        sure: Sure,
        /// The file that the chain ends at.
        end: End,
        /// How many edges the chain has.
        hops: usize,
    },
    /// The recording read does not name the test, so what it uses is not
    /// known.
    Unrecorded,
    /// An entry of the repository's policy owes the test.
    Stage {
        /// The entry's `why`.
        why: String,
    },
}

/// The file that a test's chain ends at, with why it ends there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The change touches it.
    Touched(String),
    /// The change leaves it alone, and what it loads is no longer the same.
    Moved(String),
    /// The change leaves it alone, and it may load any file.
    LoadsAny(String),
    /// The change leaves it alone, and it may load any file: a call of it
    /// loads a module whose name it does not work out (2.86 of
    /// `docs/spec/graph.md`), the first such call by what is called, as
    /// written, and its line.
    UnresolvedCall {
        /// The path of the file.
        path: String,
        /// What the call calls, as written.
        called: String,
        /// The line that the call starts on.
        line: std::num::NonZeroU32,
    },
    /// A folder whose entries the change touches, or `**`, every path.
    Listed(String),
}

impl End {
    /// Returns the path of the file.
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Touched(path)
            | Self::Moved(path)
            | Self::LoadsAny(path)
            | Self::Listed(path)
            | Self::UnresolvedCall { path, .. } => path,
        }
    }
}

/// A file that the chains of some tests end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    /// The path of the file.
    pub start: String,
    /// How many tests' chains end at it, or are the file itself.
    pub tests: usize,
}

/// The one test asked about: its path, and its chain where the change owes
/// it by one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sought {
    /// The path of the test module.
    pub path: String,
    /// The hops of its chain, from the test; none where the change does not
    /// owe it, or touches the test itself.
    pub chain: Option<Vec<Link>>,
}

/// Why a change has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unimpacted {
    /// The folder, the head or the base is refused, as [`Unresolved`] says.
    Unresolved(Unresolved),
    /// The test asked about is given as no one path.
    NoPath {
        /// The byte of the text at which it is refused, counted from 0.
        at: usize,
        /// Why, the words of the text that it quotes cut and its own words
        /// whole.
        why: crate::Because,
    },
    /// The configuration, or the policy that it holds, is refused, as
    /// [`Unjudged`] says.
    Configuration(Unjudged),
    /// No test module of the head stands at the path asked about.
    NoTest {
        /// The path's canonical form.
        selector: String,
        /// The paths of the tests chosen among nearest to it, three at
        /// most, the nearest first.
        nearest: Vec<String>,
    },
    /// A test module of the head stands at the path asked about, and the
    /// policy's `suite` leaves it out, so that no change owes it.
    OutsideSuite {
        /// The path's canonical form.
        selector: String,
        /// The canonical form of the policy's `suite`.
        suite: String,
        /// The paths of the tests chosen among nearest to it, three at
        /// most, the nearest first.
        nearest: Vec<String>,
    },
}

impl From<Unresolved> for Unimpacted {
    fn from(unresolved: Unresolved) -> Self {
        Self::Unresolved(unresolved)
    }
}
