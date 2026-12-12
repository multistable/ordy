// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selection: what a change owes against each of its bases, joined, with what pulls the tests and what no test reaches.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Head};

use crate::change::{Change, tests};
use crate::owed::{Chain, Owed, Reason};
#[cfg(doc)]
use crate::policy::Policy;
use crate::policy::Staged;
use crate::untested::untested;

/// What a change owes: its tests, each with why, what pulls them, and what
/// no test would notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    /// How many test modules the head holds.
    pub suite: usize,
    /// The tests owed, in the order of their paths.
    pub tests: Vec<Owed>,
    /// The files that the tests' chains end at, the one that the most end
    /// at first, then by path.
    pub causes: Vec<Cause>,
    /// The files that the change touches, test modules apart, that no test
    /// reaches on any of the graphs, in the order of their paths.
    pub untested: Vec<String>,
    /// The paths that the change touches and that the run as a whole used,
    /// as a recording shows, or that a file that it loaded reaches as a
    /// start, in the order of their paths.
    pub ran: Vec<String>,
    /// The paths that the change touches, against a base, that neither
    /// graph holds a file at and that no use that a recording shows
    /// explains, and those that are no text, in the order of their paths.
    pub unexplained: Vec<String>,
    /// How many loads of a file of the graph by a test or a folder that a
    /// recording shows no static edge explains, against the first base that
    /// a recording is mapped to; none where no recording is given. A count
    /// alone, which widens nothing.
    pub unmodelled: usize,
}

/// A file that the chains of some tests end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    /// The path of the file.
    pub start: String,
    /// How many tests' chains end at it, a test that the change touches,
    /// or that the recording read does not name, among them where it is the
    /// file itself.
    pub tests: usize,
}

/// Whether a selection keeps each test's whole chain, beside why it is owed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chains {
    /// Each test's chain is kept, as a decision's record holds it.
    Kept,
    /// No chain is kept: each test holds why alone.
    Left,
}

/// Returns what the change of `head` against each of its bases owes,
/// `changes` one for each base: each test that it owes against one of them,
/// with the first of its reasons, and of two that are the same the one
/// against the first base; with its chain where `chains` keeps it.
#[must_use]
pub fn select(head: &Graph<'_, Head>, changes: &[Change<'_, '_, '_>], chains: Chains) -> Selection {
    let mut owed: BTreeMap<String, (Reason, usize, Option<Chain>)> = BTreeMap::new();
    let (mut ran, mut unexplained) = (BTreeSet::new(), BTreeSet::new());
    for (against, change) in changes.iter().enumerate() {
        let owing = change.owing(chains);
        for (path, reason, chain) in owing.tests {
            let first = owed
                .entry(path)
                .or_insert_with(|| (reason.clone(), against, chain.clone()));
            if reason.rank() < first.0.rank() {
                *first = (reason, against, chain);
            }
        }
        ran.extend(owing.ran);
        let (base, head) = (change.aligned.base(), change.aligned.head());
        let alone = change.touches.paths().map(|(path, _)| path);
        let alone = alone.filter(|path| base.file(path).is_none() && head.file(path).is_none());
        unexplained.extend(
            alone
                .filter(|path| !owing.explained.contains(*path))
                .chain(change.touches.escaped())
                .map(str::to_owned),
        );
    }
    let tests_owed: Vec<Owed> = owed
        .into_iter()
        .map(|(path, (reason, against, chain))| Owed {
            path,
            reason,
            against,
            chain,
        })
        .collect();
    Selection {
        suite: tests(head).count(),
        causes: causes(&tests_owed),
        tests: tests_owed,
        untested: untested(head, changes),
        ran: ran.into_iter().collect(),
        unexplained: unexplained.into_iter().collect(),
        unmodelled: changes
            .iter()
            .find_map(|change| change.seen.as_ref().map(|seen| seen.unmodelled))
            .unwrap_or_default(),
    }
}

impl Selection {
    /// Returns the selection with what a stage of policy adds, `staged`:
    /// each test that it owes and that no other reason owes, by
    /// [`Reason::Stage`] with its entry's `why`, and the causes counted
    /// again; and each path that it explains taken from the paths that
    /// nothing explains. It takes no test away, so that the stage returns
    /// at least what it was given.
    #[must_use]
    pub fn staged(mut self, staged: &Staged) -> Self {
        let owed: BTreeSet<String> = self.tests.iter().map(|test| test.path.clone()).collect();
        let added = staged
            .tests
            .iter()
            .filter(|(path, _)| !owed.contains(*path))
            .map(|(path, why)| Owed {
                path: path.clone(),
                reason: Reason::Stage { why: why.clone() },
                against: 0,
                chain: None,
            });
        self.tests.extend(added.collect::<Vec<_>>());
        self.tests.sort_by(|one, other| one.path.cmp(&other.path));
        self.causes = causes(&self.tests);
        self.unexplained
            .retain(|path| !staged.explained.contains(path));
        self
    }

    /// Returns the selection kept to `suite`, the paths of the tests that a
    /// policy chooses among, as [`Policy::suite_of`] gives them: its tests
    /// and its count.
    #[must_use]
    pub fn chosen(mut self, suite: &BTreeSet<String>) -> Self {
        self.suite = suite.len();
        self.tests.retain(|test| suite.contains(&test.path));
        self.causes = causes(&self.tests);
        self
    }
}

/// Returns the files that the chains of `owed` end at, each with how many.
fn causes(owed: &[Owed]) -> Vec<Cause> {
    let mut pulled: BTreeMap<&str, usize> = BTreeMap::new();
    for test in owed {
        let start = match &test.reason {
            Reason::Changed | Reason::Unrecorded | Reason::Stage { .. } => test.path.as_str(),
            Reason::Reached { start, .. } | Reason::Recorded { start, .. } => start.path(),
        };
        *pulled.entry(start).or_default() += 1;
    }
    let mut causes: Vec<Cause> = pulled
        .into_iter()
        .map(|(start, tests)| Cause {
            start: start.to_owned(),
            tests,
        })
        .collect();
    // The sort keeps the order of the paths between two of one count.
    causes.sort_by_key(|cause| Reverse(cause.tests));
    causes
}
