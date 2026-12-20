// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of the tests that a change owes: the engine's answer, as the published result of `impact` and as a decision's record, each ground and each test with its sentence (section 3 of `docs/spec/impact.md`).

use formats::{
    Decided, Decision, Ground, GroundBy, Link, PROGRAM, Pull, Reachable, ReachableBy, Refusal,
    Shown, Suite, Tested, TestedBy, Unnarrowed, echo,
};

use super::native::base;
use super::question::{edge, hop};
use super::refused::{Refused, quoting};
use crate::engine::{Asked, Engine};
use crate::impact::{self, Asking, End, Impacted, Input, Owed, Owing, Unimpacted, Unrecorded};
use crate::question::Sure;

/// The option that names the one test asked about.
const TEST: &str = "--test";

/// What to do of a ground of no recording.
const RUN_ALL: &str = "Give `--recording`, or the policy's `recording`, a fresh recording of a whole run of the suite, as the workflow that makes one writes it; until then run every test, `tests` and `causes` saying which the change owes at least, to run first.";

/// What to do of a ground of changed files that are not read whole.
const MEND: &str = "Mend each file of `paths` so that the whole of it reads as Python: `ordy profile` lists it under `unread`, as not admitted or capped.";

/// What to do of a ground that is the answer itself.
const NOTHING: &str = "Nothing is to mend: run every test.";

/// What a face is handed of the tests that a change owes: the result in the
/// published language, the files that `--out` writes where they were asked
/// for, the file that a next action may ask about, and the notes for
/// standard error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaching {
    /// The result.
    pub impact: formats::Impact,
    /// The decision's record and the tests to run, where they were asked
    /// for.
    pub decided: Option<Written>,
    /// The file that pulls the most tests, of the causes that the head holds
    /// and that are no test, where one is.
    pub standing: Option<String>,
    /// Each note for standard error, never part of the result, each one
    /// line: one where the recording read states a deprecated version of its
    /// format, which names the release that removes it (1.4 of
    /// `docs/spec/output.md`, 6.4 of `docs/spec/impact.md`).
    pub notes: Vec<String>,
}

/// Returns the notes for standard error of what `impacted` read: one where
/// its recording's file states a deprecated version, naming the release
/// that removes it, and none else.
fn notes(impacted: &Impacted) -> Vec<String> {
    let read = impacted.recording.as_ref();
    let noted = read.and_then(|read| Some((&read.name, read.deprecated.as_ref()?)));
    noted
        .map(|(name, deprecated)| {
            let ports::Deprecated {
                version,
                removed_in,
            } = deprecated;
            format!(
                "note: the recording `{name}` is of version {version} of its format, `recording.v{version}`, which is deprecated and which {removed_in} removes. Write it at version {}, whose fields are the same.",
                formats::RECORDING_VERSION
            )
        })
        .into_iter()
        .collect()
}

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
    fn of(impacted: &Impacted, version: &str) -> Self {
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

/// Returns `count` as the published language writes a number.
fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Returns what a ground of no recording says, as `unrecorded` says why.
fn unrecorded(unrecorded: &Unrecorded) -> String {
    let why = match unrecorded {
        Unrecorded::NotGiven => "No recording of a run of the suite is given".to_owned(),
        Unrecorded::NotRead(said) => format!("The recording given does not read: {}", echo(said)),
        Unrecorded::Part => "The recording given is of part of the suite".to_owned(),
        Unrecorded::NoCommit(commit) => format!(
            "The recording given names `{}` as its commit, which is no full commit id",
            echo(commit)
        ),
        Unrecorded::NoAncestor { commit, base } => format!(
            "The recording given is of `{}`, which is neither the base `{base}` nor an ancestor of it",
            echo(commit)
        ),
        Unrecorded::Stale { base, hours, bound } => format!(
            "The base `{base}` was made {hours} hours after the recording's commit, more than the {bound} that a recording stays fresh"
        ),
    };
    format!(
        "{why}, so what a test uses besides the modules that it loads, such as a data file that it opens, is not known."
    )
}

/// Returns what a ground of inputs says, `touches` the sentence's start,
/// as many paths as `paths` holds: the groups of the default inputs among
/// them, each entry of the policy's `everything` by its `why`, and the
/// policy itself where the change changes it.
fn inputs(touches: &str, paths: &[(String, Input)]) -> String {
    let mut groups: Vec<&str> = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    for (_, input) in paths {
        match input {
            Input::Default(group) if !groups.contains(group) => groups.push(group),
            Input::Default(_) => {}
            Input::Declared(why) => {
                parts.push(format!(
                    "an entry of `[[impact.everything]]` holds it: {}",
                    echo(why.trim_end_matches('.'))
                ));
            }
            Input::Policy => parts.push(
                "it holds the repository's policy of selection, which the change changes, and no change narrows its own run".to_owned(),
            ),
        }
    }
    groups.sort_unstable();
    if parts.is_empty() {
        return format!(
            "{touches} of the default inputs, `{}`, which every test may depend on.",
            groups.join("`, `")
        );
    }
    if !groups.is_empty() {
        parts.insert(
            0,
            format!("of the default inputs, `{}`", groups.join("`, `")),
        );
    }
    parts.dedup();
    let touches = touches.trim_end_matches(", one");
    format!(
        "{touches}, which every test may depend on: {}.",
        parts.join("; ")
    )
}

/// Returns the share `share`, a fraction whose denominator divides a
/// billion, as a ground says it: `half` for one half, and else as a
/// decimal, as `0.4`, or `0`.
fn shared((above, below): (usize, usize)) -> String {
    if (above, below) == (1, 2) {
        return "half".to_owned();
    }
    let scale = 1_000_000_000_usize.checked_div(below).unwrap_or(0);
    let digits = format!("{:09}", above.saturating_mul(scale));
    let digits = digits.trim_end_matches('0');
    if digits.is_empty() {
        "0".to_owned()
    } else {
        format!("0.{digits}")
    }
}

/// Returns `ground` in the published language.
fn ground(ground: &impact::Ground) -> Ground {
    let some = |paths: &[String], one: &str, many: &str| match paths.len() {
        1 => one.replace("{}", &paths.join("")),
        count => many.replace("{}", &count.to_string()),
    };
    match ground {
        impact::Ground::Input { paths } => {
            let files: Vec<String> = paths.iter().map(|(path, _)| path.clone()).collect();
            let touches = some(&files, "The change touches `{}`, one", "The change touches {} paths");
            Ground {
                says: inputs(&touches, paths),
                by: GroundBy::Input(Shown::of(files)),
                fix: NOTHING.to_owned(),
            }
        }
        impact::Ground::Unparsed { files } => Ground {
            by: GroundBy::Unparsed(Shown::of(files.clone())),
            says: match files.len() {
                1 => "The change touches a file that is not read whole, so what it loads is not known.".to_owned(),
                many => format!("The change touches {many} files that are not read whole, so what they load is not known."),
            },
            fix: MEND.to_owned(),
        },
        impact::Ground::Unread { paths } => Ground {
            by: GroundBy::Unread(Shown::of(paths.clone())),
            says: some(paths, "Nothing says which tests use `{}`, which the change touches.", "Nothing says which tests use {} paths that the change touches."),
            fix: "Record the suite again, so that the recording shows who uses each path of `paths`; or state in the policy's `[[impact.owes]]` which tests use it, or in `[[impact.inert]]` that none does.".to_owned(),
        },
        impact::Ground::Recorded { paths } => Ground {
            by: GroundBy::Recorded(Shown::of(paths.clone())),
            says: some(paths, "The run as a whole used `{}`, which the change touches, so every test may.", "The run as a whole used {} paths that the change touches, so every test may."),
            fix: NOTHING.to_owned(),
        },
        impact::Ground::Ceiling { share } => Ground {
            by: GroundBy::Ceiling,
            says: format!("The change owes more than {} of the suite.", shared(*share)),
            fix: "Read `causes`: the file that pulls the most tests is where the change reaches widest.".to_owned(),
        },
        impact::Ground::Unrecorded(why) => Ground {
            by: GroundBy::Unrecorded,
            says: unrecorded(why),
            fix: RUN_ALL.to_owned(),
        },
    }
}

/// Returns the sentence of the test at `path`, whose chain of `hops` hops
/// ends at `end`, as surely as `sure` says.
fn reaches(path: &str, sure: Sure, end: &End, hops: usize) -> String {
    let reaches = match sure {
        Sure::Certain => "reaches",
        Sure::Possible => "may reach",
    };
    match (end, hops) {
        (End::Touched(end), _) => {
            format!("`{path}` {reaches} `{end}`, which the change touches.")
        }
        (End::Moved(_), 0) => {
            format!("The change leaves `{path}` alone and moves what it loads.")
        }
        (End::Moved(end), _) => format!(
            "`{path}` {reaches} `{end}`, which the change leaves alone and whose imports it moves."
        ),
        (End::LoadsAny(_), 0) => {
            format!("`{path}` is not read whole, so it may load any file.")
        }
        (End::LoadsAny(end), _) => {
            format!("`{path}` {reaches} `{end}`, which is not read whole, so it may load any file.")
        }
        (End::Listed(end), _) => {
            format!("`{path}` {reaches} a list of `{end}`, whose entries the change touches.")
        }
        (End::UnresolvedCall { called, line, .. }, 0) => format!(
            "`{path}` calls `{called}` on line {line} with a module's name that is not worked out, so it may load any file; `# ordy: loads(<module>)` on that call's lines would say what it loads."
        ),
        (
            End::UnresolvedCall {
                path: end,
                called,
                line,
            },
            _,
        ) => format!(
            "`{path}` {reaches} `{end}`, whose call of `{called}` on line {line} loads a module whose name is not worked out, so it may load any file; `# ordy: loads(<module>)` on that call's lines would say what it loads."
        ),
    }
}

/// Returns a link of a chain in the published language.
fn link(link: &impact::Link) -> Link {
    match link {
        impact::Link::Edge(edge) => Link::Edge(hop(edge)),
        impact::Link::Recorded { file, uses } => Link::Recorded {
            file: file.clone(),
            imports: uses.clone(),
        },
    }
}

/// Returns `test` in the published language, with `chain` where it was asked
/// about.
fn test(test: &Owed, chain: Option<&[impact::Link]>) -> Reachable {
    let chain = || chain.map(|chain| chain.iter().map(link).collect());
    let (by, says) = match &test.why {
        Owing::Changed => (
            ReachableBy::Changed,
            format!("The change touches `{}`.", test.path),
        ),
        Owing::Reached { sure, end, hops } => (
            ReachableBy::Reached {
                certainty: edge(*sure),
                start: end.path().to_owned(),
                hops: counted(*hops),
                chain: chain(),
            },
            reaches(&test.path, *sure, end, *hops),
        ),
        Owing::Recorded { sure, end, hops } => (
            ReachableBy::Recorded {
                certainty: edge(*sure),
                start: end.path().to_owned(),
                hops: counted(*hops),
                chain: chain(),
            },
            format!(
                "{} A recording of a run shows the use.",
                reaches(&test.path, *sure, end, *hops)
            ),
        ),
        Owing::Stage { why } => (
            ReachableBy::Stage,
            format!(
                "An entry of the repository's policy owes `{}`: {}",
                test.path,
                echo(why)
            ),
        ),
        Owing::Unrecorded => (
            ReachableBy::Unrecorded,
            format!(
                "The recording read does not name `{}`, so what it uses is not known.",
                test.path
            ),
        ),
    };
    Reachable {
        path: test.path.clone(),
        by,
        says,
    }
}

/// Returns the tests of `impacted` that the result names: the one asked
/// about, where the change owes it, or each one owed.
fn tests(impacted: &Impacted) -> Vec<Reachable> {
    let Some(asked) = &impacted.asked else {
        return impacted.tests.iter().map(|owed| test(owed, None)).collect();
    };
    impacted
        .tests
        .iter()
        .filter(|owed| owed.path == asked.path)
        .map(|owed| test(owed, asked.chain.as_deref()))
        .collect()
}

/// Returns `impacted` as the published result, as the program at `version`
/// writes it.
fn spelled(impacted: &Impacted, version: &str) -> formats::Impact {
    formats::Impact {
        producer: format!("{PROGRAM} {version}"),
        commit: impacted.commit.clone(),
        working: impacted.working,
        base: base(&impacted.base),
        recording: impacted
            .recording
            .as_ref()
            .map(|read| formats::RecordingRead {
                name: read.name.clone(),
                commit: read.commit.clone(),
                unmodelled: read.unmodelled.map(counted),
            }),
        grounds: impacted.grounds.iter().map(ground).collect(),
        suite: Suite {
            total: counted(impacted.suite.len()),
            owed: counted(impacted.tests.len()),
        },
        tests: Shown::of(tests(impacted)),
        causes: Shown::of(
            impacted
                .causes
                .iter()
                .map(|cause| Pull {
                    start: cause.start.clone(),
                    tests: counted(cause.tests),
                })
                .collect(),
        ),
        untested: Shown::of(impacted.untested.clone()),
    }
}

/// Returns `impacted` as a decision's record, as the program at `version`
/// writes it: its digests, its suite whole; narrowed, each test owed with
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
        base: impacted.base.commits.first().cloned().unwrap_or_default(),
        commit: impacted.commit.clone(),
        working: impacted.working,
        changed: impacted.changed.clone(),
        digests: impacted.digests.clone(),
        recording: impacted.recording.as_ref().map(|read| read.name.clone()),
        suite: Some(impacted.suite.clone()),
        decided,
    }
}

/// Returns the refusal of a change of `folder` that has no answer, as
/// `unimpacted` says why, each text of the caller's that it carries cut as an
/// output cuts one, and the program's own words whole.
fn refused(folder: &str, unimpacted: Unimpacted) -> Refused {
    match unimpacted {
        Unimpacted::Unresolved(unresolved) => Refused::unresolved(folder, unresolved),
        Unimpacted::Configuration(unjudged) => Refused::unjudged(folder, unjudged),
        Unimpacted::NoPath { at, why } => Refused::alone(Refusal::invalid_selector(
            TEST,
            &at.to_string(),
            quoting(&why),
        )),
        Unimpacted::NoTest { selector, nearest } => Refused {
            nearest,
            ..Refused::alone(Refusal::names_nothing(
                TEST,
                &echo(&selector),
                &echo(&selector),
            ))
        },
        Unimpacted::OutsideSuite {
            selector,
            suite,
            nearest,
        } => Refused {
            nearest,
            ..Refused::alone(Refusal::outside_suite(
                TEST,
                &echo(&selector),
                &echo(&suite),
            ))
        },
    }
}

/// Returns what `engine` answers of which tests the change that `asked`
/// names owes, against the base that `asking` names, or the default branch
/// of the history's remote, as the program at `version` writes it: with
/// what the recording that it names shows, with the chain of the test at the
/// path that it writes, where it gives one, and, where it asks for chains,
/// the decision's record and the list of tests to run (`docs/spec/impact.md`).
///
/// # Errors
///
/// The refusal, in the published language: `invalid_selector`, where `test`
/// writes no one path; those of [`native`](crate::native()) that the folder,
/// the head, the base, the configuration and a graph give; `names_nothing`,
/// where no test stands at that path; and `outside_suite`, where one stands
/// there that the policy's `suite` leaves out; each of the last two with the
/// tests chosen among that are nearest to it. A refusal is handed in a box,
/// with the test's canonical form where `test` reads as one path.
pub fn impact(
    engine: &dyn Engine,
    asked: &Asked,
    asking: &Asking<'_>,
    version: &str,
) -> Result<Reaching, Box<Refused>> {
    engine
        .impact(asked, asking)
        .map(|impacted| Reaching {
            impact: spelled(&impacted, version),
            decided: asking.chained.then(|| Written::of(&impacted, version)),
            notes: notes(&impacted),
            standing: impacted.standing,
        })
        .map_err(|unimpacted| {
            let test = asking.test.and_then(|test| impact::path(test).ok());
            Box::new(Refused {
                test: test.map(|test| test.to_string()),
                ..refused(asked.folder(), unimpacted)
            })
        })
}
