// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes against one base, each with why, and the whole chain of one.

use std::collections::BTreeSet;

use graph::{Base, Certainty, Edge, FileId, Head, Loads};

use crate::change::{Change, tests};
use crate::selection::Chains;
use crate::walk::{Ended, Near, Next, Walked, nearest};

/// One hop of a chain: the edge that it shows, of the base's graph or of the
/// head's, or a use that a recording shows. Before the last hop of a chain
/// no file's edges differ, so each other hop of a graph is an edge of both,
/// and is given as the base's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// An edge of the base's graph.
    Base(Edge<Base>),
    /// An edge of the head's graph that the base's does not hold.
    Head(Edge<Head>),
    /// An edge of the mechanism `recorded`: a use that a recording shows,
    /// certain, of the path `to` by the file at `from` or, for a folder's,
    /// by a test beneath it.
    Recorded {
        /// The path of the file that made the use.
        from: String,
        /// The path used.
        to: String,
    },
}

impl Step {
    /// Returns how sure the graph is of the edge.
    #[must_use]
    pub const fn certainty(&self) -> Certainty {
        match self {
            Self::Base(edge) => edge.certainty,
            Self::Head(edge) => edge.certainty,
            Self::Recorded { .. } => Certainty::Certain,
        }
    }

    /// Returns the hop word of the edge: `later` for a recorded use, since a
    /// recording does not say when in the run the use came.
    #[must_use]
    pub const fn loads(&self) -> Loads {
        match self {
            Self::Base(edge) => edge.loads,
            Self::Head(edge) => edge.loads,
            Self::Recorded { .. } => Loads::Later,
        }
    }
}

/// The file that a test's chain ends at, by its path, and why it ends there.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Start {
    /// A file that the change touches.
    Touched(String),
    /// A file that the change leaves alone and whose edges differ, none of
    /// those that differ going to a file that the change touches.
    Differing(String),
    /// A file that may load any file, and so one that the change touches.
    LoadsAny(String),
    /// A folder whose entries the change touches, as a recorded list of it
    /// shows, or `**`, every path, which an added or removed one touches.
    Listed(String),
}

impl Start {
    /// Returns the file's path.
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Touched(path)
            | Self::Differing(path)
            | Self::LoadsAny(path)
            | Self::Listed(path) => path,
        }
    }
}

/// Why a change owes a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The change touches the test itself.
    Changed,
    /// The test reaches a start, by a chain.
    Reached {
        /// How sure the chain is: possible where a hop of it is, or where it
        /// ends at a file that may load any file.
        certainty: Certainty,
        /// How many hops the chain has.
        hops: usize,
        /// Where the chain ends.
        start: Start,
    },
    /// The test reaches a start only by a use that a recording shows, by a
    /// chain one of whose hops is such a use.
    Recorded {
        /// How sure the chain is, as for [`Reason::Reached`].
        certainty: Certainty,
        /// How many hops the chain has.
        hops: usize,
        /// Where the chain ends.
        start: Start,
    },
    /// The recording read does not name the test, so what it uses is not
    /// known, and no chain joins it to a start.
    Unrecorded,
    /// An entry of the repository's policy owes the test, as its `why`
    /// says.
    Stage {
        /// The entry's `why`.
        why: String,
    },
}

/// What two reasons of one test are compared by, as [`Reason::rank`] gives
/// it: of a chain, whether a recording shows a hop of it, whether it ends at
/// a file that may load any file, how sure it is, its hops and its end.
pub(crate) type Rank<'a> = (u8, Option<(bool, bool, Certainty, usize, &'a Start)>);

impl Reason {
    /// Returns what two reasons of one test are compared by, the first
    /// before the other: that the change touches it; then a chain of the
    /// graph before one that a recording shows; then a chain to a start
    /// before one to a file that may load any file; then, as of one base, a
    /// certain chain, the shorter; then one that ends at a file that the
    /// change touches before one that ends at a file that it leaves alone,
    /// as [`Start`]'s order has them; then the one whose end comes first by
    /// path (2.8 of `docs/spec/impact.md`); then that the recording does
    /// not name it; and last that the repository's policy owes it.
    pub(crate) fn rank(&self) -> Rank<'_> {
        let (recorded, certainty, hops, start) = match self {
            Self::Changed => return (0, None),
            Self::Unrecorded => return (2, None),
            Self::Stage { .. } => return (3, None),
            Self::Reached {
                certainty,
                hops,
                start,
            } => (false, certainty, hops, start),
            Self::Recorded {
                certainty,
                hops,
                start,
            } => (true, certainty, hops, start),
        };
        let any = matches!(start, Start::LoadsAny(_));
        (1, Some((recorded, any, *certainty, *hops, start)))
    }
}

/// A test that a change owes, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed {
    /// The path of the test module.
    pub path: String,
    /// Why the change owes it.
    pub reason: Reason,
    /// The place, in the list that [`select`](crate::select) was given, of
    /// the change against the base that the reason is read against.
    pub against: usize,
    /// The whole chain, where it was asked for and the test has one.
    pub chain: Option<Chain>,
}

/// The chain from a test to the start that it ends at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// Its hops, from the test on: none where the test is the start.
    pub steps: Vec<Step>,
    /// Where it ends.
    pub start: Start,
}

impl Chain {
    /// Returns how sure the chain is: possible where a hop of it is, or
    /// where it ends at a file that may load any file.
    #[must_use]
    pub fn certainty(&self) -> Certainty {
        match self.start {
            Start::LoadsAny(_) => Certainty::Possible,
            Start::Touched(_) | Start::Differing(_) | Start::Listed(_) => self
                .steps
                .iter()
                .map(Step::certainty)
                .max()
                .unwrap_or(Certainty::Certain),
        }
    }
}

/// The walks that a change's tests are owed by, in the order of the stages:
/// to the starts and to the files that may load any file on the graph, and
/// the same with the edges that a recording shows, where one is given.
struct Walks {
    /// Each walk, with whether it walks a recording's edges and whether it
    /// ends at files that may load any file.
    walked: Vec<(Walked, bool, bool)>,
}

impl Walks {
    /// Returns the first walk that finds a chain of `file`, with it.
    fn find(&self, file: FileId<Base>) -> Option<(&Walked, Near, bool, bool)> {
        self.walked.iter().find_map(|(walked, recorded, any)| {
            walked.of(file).map(|near| (walked, near, *recorded, *any))
        })
    }

    /// Returns the first walk that ends at the starts and finds a chain of
    /// `file`, with it: on the graph, then with a recording's edges; never
    /// one to a file that may load any file, which so hides no chain of a
    /// recording.
    fn started(&self, file: FileId<Base>) -> Option<(&Walked, Near)> {
        let mut starts = self.walked.iter().filter(|(_, _, any)| !any);
        starts.find_map(|(walked, _, _)| walked.of(file).map(|near| (walked, near)))
    }
}

/// What a change owes against one base: each test with why, and its chain
/// where it was asked for; the paths that the run as a whole touched; and
/// the paths that the change touches that no graph holds and that a
/// recorded use explains.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Owing {
    /// Each test owed, with why and, where asked, its chain.
    pub(crate) tests: Vec<(String, Reason, Option<Chain>)>,
    /// Each path that the run as a whole touched, or that a file that it
    /// loaded reaches as a start.
    pub(crate) ran: BTreeSet<String>,
    /// Each touched path that no graph holds and that a recorded use
    /// explains.
    pub(crate) explained: BTreeSet<String>,
}

impl Change<'_, '_, '_> {
    /// Returns each test of the head that the change owes against this base,
    /// with why, in the order of their paths, from one walk on the base's
    /// graph: before the first start of a route no file's edges differ, so a
    /// route to a start on either graph is, up to there, on both (2.4 of
    /// `docs/spec/impact.md`). A test that only a recording joins to a start
    /// is owed by [`Reason::Recorded`], and one that a recording read does
    /// not name, and that nothing else owes, by [`Reason::Unrecorded`].
    #[must_use]
    pub fn owed(&self) -> Vec<(String, Reason)> {
        let owing = self.owing(Chains::Left);
        owing
            .tests
            .into_iter()
            .map(|(path, reason, _)| (path, reason))
            .collect()
    }

    /// Returns what [`Change::owed`] gives, each test with its whole chain,
    /// as [`Change::chain`] gives it; with the paths that the run as a whole
    /// touched and those that a recorded use explains.
    pub(crate) fn owing(&self, chains: Chains) -> Owing {
        let (base, head) = (self.aligned.base(), self.aligned.head());
        let asked: Vec<(FileId<Base>, &str)> = tests(&head)
            .filter(|(_, path)| !self.touched.contains(path))
            .filter_map(|(file, path)| Some((self.aligned.base_file(file)?, path)))
            .collect();
        let mut files: Vec<FileId<Base>> = asked.iter().map(|(file, _)| *file).collect();
        if let Some(seen) = &self.seen {
            files.extend(&seen.run_loads);
        }
        let walks = self.walks(&base, &files);
        let reached = asked.iter().filter_map(|(file, path)| {
            let (walked, near, recorded, any) = walks.find(*file)?;
            let chain = self.chained(*file, (walked, near, any));
            let (certainty, hops, start) =
                (chain.certainty(), chain.steps.len(), chain.start.clone());
            let reason = if recorded {
                Reason::Recorded {
                    certainty,
                    hops,
                    start,
                }
            } else {
                Reason::Reached {
                    certainty,
                    hops,
                    start,
                }
            };
            Some((
                (*path).to_owned(),
                reason,
                (chains == Chains::Kept).then_some(chain),
            ))
        });
        let changed = tests(&head)
            .filter(|(_, path)| self.touched.contains(path))
            .map(|(_, path)| (path.to_owned(), Reason::Changed, None));
        let mut tests_owed: Vec<(String, Reason, Option<Chain>)> = reached.chain(changed).collect();
        let Some(seen) = &self.seen else {
            tests_owed.sort_by(|(one, ..), (other, ..)| one.cmp(other));
            return Owing {
                tests: tests_owed,
                ..Owing::default()
            };
        };
        let owed: BTreeSet<String> = tests_owed.iter().map(|(path, ..)| path.clone()).collect();
        let unnamed = tests(&head)
            .map(|(_, path)| path)
            .filter(|path| !owed.contains(*path) && !seen.named.contains(*path))
            .map(|path| (path.to_owned(), Reason::Unrecorded, None));
        tests_owed.extend(unnamed);
        tests_owed.sort_by(|(one, ..), (other, ..)| one.cmp(other));
        let mut ran = seen.ran.clone();
        for file in &seen.run_loads {
            if let Some((walked, near)) = walks.started(*file) {
                let chain = self.chained(*file, (walked, near, false));
                ran.insert(chain.start.path().to_owned());
            }
        }
        Owing {
            tests: tests_owed,
            ran,
            explained: seen.explained.clone(),
        }
    }

    /// Returns the whole chain of the test at `path`, whose ends, hops and
    /// certainty [`Change::owed`] gives; none for a test that the change
    /// touches, does not owe or that the base does not hold.
    #[must_use]
    pub fn chain(&self, path: &str) -> Option<Chain> {
        if self.touched.contains(path) {
            return None;
        }
        let base = self.aligned.base();
        let file = base.file(path)?;
        let walks = self.walks(&base, &[file]);
        let (walked, near, _, any) = walks.find(file)?;
        Some(self.chained(file, (walked, near, any)))
    }

    /// Returns the walks that the tests of `asked` are owed by, as
    /// [`Walks`] orders them.
    fn walks(&self, base: &graph::Graph<'_, Base>, asked: &[FileId<Base>]) -> Walks {
        let mut walked = vec![(nearest(base, &self.starts(), asked, None), false, false)];
        if !self.loads_any.is_empty() {
            walked.push((nearest(base, &self.loads_any, asked, None), false, true));
        }
        if let Some(seen) = &self.seen {
            let starts = nearest(base, &self.starts(), asked, Some((seen, true)));
            walked.push((starts, true, false));
            if !self.loads_any.is_empty() {
                let any = nearest(base, &self.loads_any, asked, Some((seen, false)));
                walked.push((any, true, true));
            }
        }
        Walks { walked }
    }

    /// Returns the chain of `file` that `walked` found, `near` its end,
    /// `any` whether it ends at a file that may load any file: its hops as
    /// the walk took them, then the hop that goes on from its start where
    /// [`Change::ended`] gives one.
    fn chained(&self, file: FileId<Base>, (walked, near, any): (&Walked, Near, bool)) -> Chain {
        let mut at = self.named(file);
        let mut steps: Vec<Step> = Vec::with_capacity(near.hops + 1);
        for next in walked.hops(file) {
            let (step, to) = match next {
                Next::Edge(edge) => (Step::Base(edge), self.named(edge.to)),
                Next::Recorded(to) => {
                    let to = self.named(to);
                    (
                        Step::Recorded {
                            from: at.clone(),
                            to: to.clone(),
                        },
                        to,
                    )
                }
                Next::Beyond(index) => {
                    let to = self.beyond(index).0.to_owned();
                    (
                        Step::Recorded {
                            from: at.clone(),
                            to: to.clone(),
                        },
                        to,
                    )
                }
            };
            steps.push(step);
            at = to;
        }
        let start = match near.end {
            Ended::File(end) if any => Start::LoadsAny(self.named(end)),
            Ended::File(end) => {
                let (further, start) = self.ended(end);
                steps.extend(further);
                start
            }
            Ended::Beyond(index) => match self.beyond(index) {
                (path, true) => Start::Listed(path.to_owned()),
                (path, false) => Start::Touched(path.to_owned()),
            },
        };
        Chain { steps, start }
    }

    /// Returns the path that a recording's use at `index` among the paths
    /// that the base holds no file at names, and whether it is a list.
    fn beyond(&self, index: usize) -> (&str, bool) {
        let found = self.seen.as_ref().and_then(|seen| seen.beyond.get(index));
        found.map_or(("", false), |(path, _, listed)| (path.as_str(), *listed))
    }

    /// Returns where a chain that comes to the start `end` ends, with the
    /// hop that it goes on by: at `end` where the change touches it; else
    /// at the file that the change touches which an edge of `end` that
    /// differs goes to; and at `end` where none does (2.6 of
    /// `docs/spec/impact.md`).
    fn ended(&self, end: FileId<Base>) -> (Option<Step>, Start) {
        let Some(further) = self.differing.get(&end) else {
            return (None, Start::Touched(self.named(end)));
        };
        let Some(step) = further else {
            return (None, Start::Differing(self.named(end)));
        };
        let path = match step {
            Step::Base(edge) => self.aligned.base().path(edge.to),
            Step::Head(edge) => self.aligned.head().path(edge.to),
            Step::Recorded { to, .. } => Some(to.as_str()),
        };
        let path = path.unwrap_or_default().to_owned();
        (Some(step.clone()), Start::Touched(path))
    }

    /// Returns the path of `file`, a file of the base.
    fn named(&self, file: FileId<Base>) -> String {
        let path = self.aligned.base().path(file);
        path.unwrap_or_default().to_owned()
    }
}
