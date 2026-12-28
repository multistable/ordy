// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes, joined: what the domain's selection says of the head and each base, with what a fresh recording shows, and the grounds on which every test is owed (`docs/spec/impact.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use graph::{Alignment, Graph, Head, Selector};
use impact::{
    Chains, Change, Group, Policy, Reason, Recording, Selection, Staged, Start, Step, Touch,
    Touches, passes, select,
};

use crate::build::Said;
use crate::question::{hop, sure};
use crate::resolve::Resolved;

use super::answer::{
    Cause, End, Ground, Impacted, Input, Link, Owed, Owing, RecordingRead, Unimpacted, Unrecorded,
    Widened, Widening,
};
use super::asked;

/// One base of a change: its graph aligned with the head's, the Python files
/// of a codebase that the change touches against it, every path that it
/// touches, and the files of the base's codebase that it does not read whole.
pub(crate) type Against<'base, 'head> = (
    Alignment<'base, 'head>,
    BTreeSet<String>,
    Touches,
    BTreeSet<String>,
);

/// A recording as it was given: the one read, where the file given reads,
/// and why it explains nothing, where it does not (6.6 of
/// `docs/spec/impact.md`).
#[derive(Clone, Debug)]
pub(crate) struct Given {
    /// The recording, where one was given and reads.
    pub(crate) read: Option<Recording>,
    /// Why no recording explains the change, where none does.
    pub(crate) unrecorded: Option<Unrecorded>,
}

impl Given {
    /// Returns whether a recording explains the change: it reads, is of the
    /// whole suite and is fresh.
    pub(crate) const fn explains(&self) -> bool {
        self.read.is_some() && self.unrecorded.is_none()
    }
}

/// Returns why a test is owed, in the engine's own words, where `said`
/// names the calls whose names their files do not work out.
fn owing(reason: &Reason, said: &Said) -> Owing {
    let end = |start: &Start| match start {
        Start::Touched(path) => End::Touched(path.clone()),
        Start::Differing(path) => End::Moved(path.clone()),
        Start::LoadsAny(path) => said
            .unresolved
            .iter()
            .find(|each| &each.file == path)
            .map_or_else(
                || End::LoadsAny(path.clone()),
                |each| End::UnresolvedCall {
                    path: path.clone(),
                    called: each.called.clone(),
                    line: each.line,
                },
            ),
        Start::Listed(path) => End::Listed(path.clone()),
    };
    match reason {
        Reason::Changed => Owing::Changed,
        Reason::Reached {
            certainty,
            start,
            hops,
        } => Owing::Reached {
            sure: sure(*certainty),
            end: end(start),
            hops: *hops,
        },
        Reason::Recorded {
            certainty,
            start,
            hops,
        } => Owing::Recorded {
            sure: sure(*certainty),
            end: end(start),
            hops: *hops,
        },
        Reason::Unrecorded => Owing::Unrecorded,
        Reason::Stage { why } => Owing::Stage { why: why.clone() },
    }
}

/// Returns a step of a chain as a link, in the words of the graph that
/// holds it: the base's of `change`, or `head`'s for an edge that the change
/// brought; or the use that a recording shows.
pub(super) fn link(head: &Graph<'_, Head>, change: &Change<'_, '_, '_>, step: &Step) -> Link {
    match step {
        Step::Base(edge) => Link::Edge(hop(&change.base(), &graph::Hop::File(*edge))),
        Step::Head(edge) => Link::Edge(hop(head, &graph::Hop::File(*edge))),
        Step::Recorded { from, to } => Link::Recorded {
            file: from.clone(),
            uses: to.clone(),
        },
    }
}

/// The repository's policy of selection as one change meets it: the
/// policy, what it adds to the change, and the file of the configuration
/// whose policy the change changes, where it does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Policed<'a> {
    /// The policy.
    pub(crate) policy: &'a Policy,
    /// What it adds to the change.
    pub(crate) staged: &'a Staged,
    /// The file whose policy the change changes, where it does.
    pub(crate) moved: Option<&'a str>,
}

/// Returns the tests chosen among, every test of `head` where the change
/// moves the policy, `moved` naming its file, else those of the policy's
/// suite; and what `policy` adds to the change against `bases`, read
/// against each changed path that is text, since no policy names a path
/// that is none.
fn stage(
    head: &Graph<'_, Head>,
    bases: &[Against<'_, '_>],
    (policy, moved): (&Policy, Option<&str>),
) -> (BTreeSet<String>, Staged) {
    let suite = match moved {
        Some(_) => impact::suite(head).into_iter().collect(),
        None => policy.suite_of(head),
    };
    let spelt: BTreeSet<String> = bases
        .iter()
        .flat_map(|(_, _, touches, _)| touches.paths().map(|(path, _)| path.to_owned()))
        .collect();
    let staged = policy.staged(head, &spelt, &suite);
    (suite, staged)
}

/// Returns the file that pulls the most tests, of `causes` that `head`
/// holds and that are no test, where one is.
fn standing(head: &Graph<'_, Head>, causes: &[impact::Cause]) -> Option<String> {
    causes
        .iter()
        .map(|cause| cause.start.as_str())
        .find(|start| head.file(start).is_some() && !graph::test_module(start))
        .map(str::to_owned)
}

impl From<impact::Cause> for Cause {
    fn from(cause: impact::Cause) -> Self {
        let impact::Cause { start, tests } = cause;
        Self { start, tests }
    }
}

/// Returns every path that the change touches against any of `bases`, of
/// every kind of file, a path that is no text as the tree writes it.
fn changed(bases: &[Against<'_, '_>]) -> BTreeSet<String> {
    bases
        .iter()
        .flat_map(|(_, _, touches, _)| {
            touches
                .paths()
                .map(|(path, _)| path)
                .chain(touches.escaped())
        })
        .map(str::to_owned)
        .collect()
}

/// Returns the paths of `changed` that are named as default inputs and are
/// none, modules of a package (3.6 of `docs/spec/impact.md`): each tree
/// that holds one, as each base's touches say, the head's and each of
/// `bases`, reads it whole, as `unread` says of the head's files and each
/// base of its own, and holds it as a module.
fn modules<'a>(
    changed: &BTreeSet<&'a str>,
    unread: &BTreeSet<&str>,
    bases: &[Against<'_, '_>],
) -> BTreeSet<&'a str> {
    let Some((aligned, ..)) = bases.first() else {
        return BTreeSet::new();
    };
    let head = aligned.head();
    let modules = changed.iter().copied().filter(|path| {
        let kept = bases
            .iter()
            .all(|(_, _, touches, _)| touches.touch(path) != Some(Touch::Removed));
        (!kept || !unread.contains(path) && impact::module(&head, path))
            && bases.iter().all(|(aligned, _, touches, was)| {
                let holds = match touches.touch(path) {
                    Some(Touch::Added) => false,
                    Some(Touch::Edited | Touch::Removed) => true,
                    None => kept,
                };
                !holds || !was.contains(*path) && impact::module(&aligned.base(), path)
            })
    });
    modules.collect()
}

/// Returns each path of `grouped`, the changed paths that are default
/// inputs, each with its group, that is an input, with why, in the order
/// of the paths, as `policed` reads them: one of a group that the policy
/// does not decline; a path that an entry of `everything` holds; and the
/// configuration's file, where the change changes its policy, so that no
/// change narrows its own run.
fn inputs(grouped: &BTreeMap<&str, Group>, policed: Policed<'_>) -> Vec<(String, Input)> {
    let mut inputs: BTreeMap<String, Input> = BTreeMap::new();
    for (path, group) in grouped {
        if !policed.policy.declines(*group) {
            inputs.insert((*path).to_owned(), Input::Default(group.name()));
        }
    }
    for (path, why) in &policed.staged.everything {
        inputs
            .entry(path.clone())
            .or_insert_with(|| Input::Declared(why.clone()));
    }
    if let Some(file) = policed.moved {
        inputs.entry(file.to_owned()).or_insert(Input::Policy);
    }
    inputs.into_iter().collect()
}

/// Returns the grounds on which every test is owed, in the order of the
/// page: the inputs that the change touches against any of `bases`, as
/// [`inputs`] reads them, [`modules`] none; the files of `unread` that it
/// touches, those that the head does not read whole; the paths that
/// `selection` finds nothing explains, and those of a group that the
/// policy declines and that no
/// entry of it holds, Python files among them, the inputs apart; those
/// that the run as a whole used; the
/// ceiling, the policy's share or one half, where the tests owed pass it;
/// and why no recording is read, where none is.
fn grounds(
    (unread, bases): (&BTreeSet<&str>, &[Against<'_, '_>]),
    selection: &Selection,
    recorded: Option<&Unrecorded>,
    policed: Policed<'_>,
) -> Vec<Ground> {
    let touched = |path: &&str| {
        bases
            .iter()
            .any(|(_, touched, _, _)| touched.contains(*path))
    };
    let files: Vec<String> = unread
        .iter()
        .copied()
        .filter(touched)
        .map(str::to_owned)
        .collect();
    let changed = changed(bases);
    let changed: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let modules = modules(&changed, unread, bases);
    let grouped: BTreeMap<&str, Group> = changed
        .iter()
        .filter(|path| !modules.contains(*path))
        .filter_map(|path| Some((*path, impact::group(path)?)))
        .collect();
    let inputs = inputs(&grouped, policed);
    let held: BTreeSet<&str> = inputs.iter().map(|(path, _)| path.as_str()).collect();
    let declined = grouped.iter().filter_map(|(path, group)| {
        let declined = policed.policy.declines(*group);
        (declined && !policed.staged.explained.contains(*path)).then_some(*path)
    });
    let paths: BTreeSet<String> = selection
        .unexplained
        .iter()
        .map(String::as_str)
        .chain(declined)
        .filter(|path| !held.contains(path))
        .map(str::to_owned)
        .collect();
    let paths: Vec<String> = paths.into_iter().collect();
    let mut grounds = Vec::new();
    grounds.extend((!inputs.is_empty()).then_some(Ground::Input { paths: inputs }));
    grounds.extend((!files.is_empty()).then_some(Ground::Unparsed { files }));
    grounds.extend((!paths.is_empty()).then_some(Ground::Unread { paths }));
    let ran = selection.ran.clone();
    grounds.extend((!ran.is_empty()).then_some(Ground::Recorded { paths: ran }));
    let ceiling = policed.policy.ceiling.unwrap_or(impact::CEILING);
    let passed = passes(selection.tests.len(), selection.suite, ceiling);
    grounds.extend(passed.then_some(Ground::Ceiling { share: ceiling }));
    grounds.extend(recorded.cloned().map(Ground::Unrecorded));
    grounds
}

/// Returns each test of a selection in the engine's own words, with its
/// chain as links, against the change of `changes` that owes it, where it
/// holds one; `said` names the calls whose names their files do not work
/// out.
fn owed(
    tests: Vec<impact::Owed>,
    (head, said): (&Graph<'_, Head>, &Said),
    changes: &[Change<'_, '_, '_>],
) -> Vec<Owed> {
    tests
        .into_iter()
        .map(|test| {
            let chain = test.chain.as_ref().zip(changes.get(test.against));
            let chain = chain.map(|(chain, change)| {
                chain
                    .steps
                    .iter()
                    .map(|step| link(head, change, step))
                    .collect()
            });
            Owed {
                why: owing(&test.reason, said),
                path: test.path,
                chain,
            }
        })
        .collect()
}

/// Returns the tests of `selection` that are owed only for files that may load
/// any file, with those files, each that is read whole, as `unread` says which
/// is not, with the calls of it that `said` names.
fn widened(
    selection: &Selection,
    changes: &[Change<'_, '_, '_>],
    (said, unread): (&Said, &BTreeSet<&str>),
) -> Option<Widened> {
    let widened = selection.widened(changes)?;
    let mut calls: BTreeMap<&str, Vec<(NonZeroU32, String)>> = BTreeMap::new();
    for call in &said.unresolved {
        let calls = calls.entry(call.file.as_str()).or_default();
        calls.push((call.line, call.called.clone()));
    }
    let files = widened.files.into_iter().map(|file| Widening {
        calls: (!unread.contains(file.path.as_str()))
            .then(|| calls.remove(file.path.as_str()).unwrap_or_default()),
        path: file.path,
        tests: file.tests,
        left: file.left,
    });
    Some(Widened {
        tests: widened.tests,
        files: files.collect(),
        falls: widened.falls,
    })
}

/// Returns what an answer names of the recording `read`, where one was read: its name and commit, and `unmodelled`, its count of loads that no edge explains, where it explains the change.
fn named(read: Option<Recording>, unmodelled: Option<usize>) -> Option<RecordingRead> {
    read.map(|recording| RecordingRead {
        name: recording.recorded().name.clone(),
        commit: recording.recorded().revision.clone(),
        unmodelled,
    })
}

/// Returns the tests that the change of `head` against each of `bases` owes,
/// with what `said` says of the head's codebase: each file of it not read
/// whole that the change leaves alone is one that may load any file, and so
/// is each file with a call that loads a module whose name it does not work
/// out (2.86 of `docs/spec/graph.md`), which no change of it owes every test
/// for; and with what `recording` shows, where it explains the change, or why
/// it does not, naming it wherever it reads. `resolved` holds the commits,
/// `working` whether the head is the working tree, `untouched` whether the
/// change is empty, so that the selection is given no change and the policy
/// alone owes a test, and no ground is asked (2.10 of
/// `docs/spec/impact.md`), `test` the test asked about, where one is, and
/// `chained` whether each test owed is given with its chain.
///
/// # Errors
///
/// [`Unimpacted::NoTest`], where no test module stands at the path asked
/// about; [`Unimpacted::OutsideSuite`], where one stands there that the
/// policy's `suite` leaves out.
pub(crate) fn impacted(
    (head, said): (&Graph<'_, Head>, &Said),
    bases: &[Against<'_, '_>],
    (resolved, working, untouched): (Resolved, bool, bool),
    (test, chained): (Option<&Selector>, bool),
    (recording, (policy, moved)): (Given, (&Policy, Option<&str>)),
) -> Result<Impacted, Unimpacted> {
    let unread: BTreeSet<&str> = said
        .not_admitted
        .iter()
        .chain(&said.capped)
        .map(String::as_str)
        .collect();
    let explains = recording.explains() && !untouched;
    let Given {
        read, unrecorded, ..
    } = recording;
    let explaining = read.as_ref().filter(|_| explains);
    let loads_any: BTreeSet<&str> = unread
        .iter()
        .copied()
        .chain(said.unresolved.iter().map(|each| each.file.as_str()))
        .collect();
    let changes: Vec<Change<'_, '_, '_>> = bases
        .iter()
        .filter(|_| !untouched)
        .map(|(aligned, touched, touches, _)| {
            let touched = touched.iter().map(String::as_str);
            let change = Change::new(aligned, touched, loads_any.iter().copied());
            change.recorded(touches.clone(), explaining)
        })
        .collect();
    let chains = if chained { Chains::Kept } else { Chains::Left };
    let every = changed(bases);
    let (suite, staged) = stage(head, bases, (policy, moved));
    let selection = select(head, &changes, chains)
        .staged(&staged)
        .chosen(&suite);
    let asked = test
        .map(|test| {
            let chosen = asked::Chosen {
                tests: &suite,
                by: policy.suite.as_ref(),
            };
            asked::sought(test, (head, chosen), &changes, &selection)
        })
        .transpose()?;
    let policed = Policed {
        policy,
        staged: &staged,
        moved,
    };
    let grounds = if untouched {
        Vec::new()
    } else {
        grounds((&unread, bases), &selection, unrecorded.as_ref(), policed)
    };
    let widened = widened(&selection, &changes, (said, &unread));
    let Selection {
        tests,
        causes,
        untested,
        unmodelled,
        ..
    } = selection;
    let standing = standing(head, &causes);
    let tests = owed(tests, (head, said), &changes);
    Ok(Impacted {
        commit: resolved.head,
        working,
        base: resolved.base,
        untouched,
        changed: every.into_iter().collect(),
        digests: None,
        recording: named(read, explains.then_some(unmodelled)),
        grounds,
        suite: suite.into_iter().collect(),
        tests,
        widened,
        causes: causes.into_iter().map(Cause::from).collect(),
        standing,
        untested,
        asked,
    })
}
