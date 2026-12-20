// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--out` writes of the tests that a change owes: the engine's answer as a decision's record, and the tests to run (1.6 of `docs/spec/impact.md`, and section 9 of `docs/spec/record.md`).

use formats::{
    Decided, Decision, Ground, PROGRAM, Reachable, ReachableBy, RecordingGiven, Tested, TestedBy,
    Unnarrowed,
};

use super::impact::{ground, test};
use super::native::base;
use crate::impact::{self, Impacted, Owed};

/// What `--out` writes: the decision's record, as one line, and the tests to
/// run, a path on each line: those owed where the decision is narrowed, and
/// every test of the suite where it is everything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The decision's record, as `decision.json` holds it.
    pub decision: String,
    /// The tests to run, as `tests.txt` holds them.
    pub tests: String,
}

impl Written {
    /// Returns what `--out` writes of `impacted`, as the program at
    /// `version` writes it.
    pub(super) fn of(impacted: &Impacted, version: &str) -> Self {
        let run: Vec<&str> = if impacted.grounds.is_empty() {
            impacted
                .tests
                .iter()
                .map(|test| test.path.as_str())
                .collect()
        } else {
            impacted.suite.iter().map(String::as_str).collect()
        };
        Self {
            decision: format!("{}\n", decision(impacted, version).line()),
            tests: run.iter().fold(String::new(), |mut tests, path| {
                tests.push_str(path);
                tests.push('\n');
                tests
            }),
        }
    }
}

/// Returns `impacted` as a decision's record, as the program at `version`
/// writes it: its base and its recording as the result names them, its
/// digests, its suite whole; narrowed, each test owed with
/// its chain, where it gives no ground; else everything, each ground with
/// its paths, and the tests owed at least.
fn decision(impacted: &Impacted, version: &str) -> Decision {
    let tested = |owed: &Owed| {
        let Reachable { path, by, says } = test(owed, owed.chain.as_deref());
        let (by, chain) = match by {
            ReachableBy::Changed => (TestedBy::Changed, None),
            ReachableBy::Reached { chain, .. } => (TestedBy::Reached, chain),
            ReachableBy::Recorded { chain, .. } => (TestedBy::Recorded, chain),
            ReachableBy::Unrecorded => (TestedBy::Unrecorded, None),
            ReachableBy::Stage => (TestedBy::Stage, None),
        };
        Tested {
            path,
            by,
            says,
            chain,
        }
    };
    let tests: Vec<Tested> = impacted.tests.iter().map(tested).collect();
    let decided = if impacted.grounds.is_empty() {
        Decided::Narrowed(tests)
    } else {
        let grounds = impacted.grounds.iter().map(|given| {
            let Ground { by, says, .. } = ground(given);
            let paths = match given {
                impact::Ground::Input { paths } => {
                    paths.iter().map(|(path, _)| path.clone()).collect()
                }
                impact::Ground::Unparsed { files: paths }
                | impact::Ground::Unread { paths }
                | impact::Ground::Recorded { paths } => paths.clone(),
                impact::Ground::Ceiling { .. } | impact::Ground::Unrecorded(_) => Vec::new(),
            };
            Unnarrowed {
                by: by.parts().0,
                says,
                paths,
            }
        });
        Decided::Everything {
            grounds: grounds.collect(),
            at_least: Some(tests),
        }
    };
    Decision {
        producer: format!("{PROGRAM} {version}"),
        base: base(&impacted.base),
        commit: impacted.commit.clone(),
        working: impacted.working,
        changed: impacted.changed.clone(),
        digests: impacted.digests.clone(),
        recording: impacted.recording.as_ref().map(|read| RecordingGiven {
            name: read.name.clone(),
            commit: read.commit.clone(),
        }),
        suite: Some(impacted.suite.clone()),
        decided,
    }
}
