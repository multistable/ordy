// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stand-ins of these tests answer about a change: the page's example, a change of each kind that a golden shows, and what the census asks of each line that the leaf states.

use std::num::NonZeroU32;

use run::impacted::{
    BaseAsked, Cause, End, Ground, Impacted, Link, Owed, Owing, RecordingRead, Sought, Unimpacted,
    Unrecorded, Widened, Widening,
};
use run::{Because, Hop, HopWord, InMemory, Sure};

/// Returns the working tree's change against `asked`, the remote's default branch where it is `origin/main`, of a suite of `suite` tests, that reaches none of them.
pub(super) fn idle(asked: &str, suite: usize) -> Impacted {
    Impacted {
        commit: "5e1f9b2c0d4a6e8f1b3c5d7e9f0a2b4c6d8e0f1a".to_owned(),
        working: true,
        base: BaseAsked {
            asked: asked.to_owned(),
            default: asked == "origin/main",
            commits: vec!["9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b".to_owned()],
            shallow: false,
        },
        untouched: false,
        changed: Vec::new(),
        digests: None,
        recording: None,
        grounds: vec![Ground::Unrecorded(Unrecorded::NotGiven)],
        suite: (0..suite)
            .map(|at| format!("tests/test_{at:04}.py"))
            .collect(),
        tests: Vec::new(),
        widened: None,
        causes: Vec::new(),
        standing: None,
        untested: Vec::new(),
        asked: None,
    }
}

/// Returns the test at `path`, joined to `end` by a chain of `hops` hops, as surely as `sure` says.
fn reached(path: &str, sure: Sure, end: End, hops: usize) -> Owed {
    Owed {
        path: path.to_owned(),
        why: Owing::Reached { sure, end, hops },
        chain: None,
    }
}

/// Returns the page's example: a change that edits `shop/rates.py`, whose new text the grammar refuses, and `tests/test_fees.py`, and adds `shop/vouchers.py`, which nothing loads, against the default branch.
pub(super) fn example() -> Impacted {
    let rates = || End::Touched("shop/rates.py".to_owned());
    let cause = |start: &str, tests: usize| Cause {
        start: start.to_owned(),
        tests,
    };
    Impacted {
        grounds: vec![
            Ground::Unparsed {
                files: vec!["shop/rates.py".to_owned()],
            },
            Ground::Unrecorded(Unrecorded::NotGiven),
        ],
        tests: vec![
            Owed {
                path: "tests/test_fees.py".to_owned(),
                why: Owing::Changed,
                chain: None,
            },
            reached("tests/test_orders.py", Sure::Certain, rates(), 2),
            reached("tests/test_prices.py", Sure::Possible, rates(), 1),
        ],
        causes: vec![cause("shop/rates.py", 2), cause("tests/test_fees.py", 1)],
        standing: Some("shop/rates.py".to_owned()),
        untested: vec!["shop/vouchers.py".to_owned()],
        ..idle("origin/main", 214)
    }
}

/// Returns [`example`] asked about `tests/test_orders.py`, with its chain of two hops.
pub(super) fn chained() -> Impacted {
    let hop = |file: &str, line: u32, imports: &str, when: HopWord| {
        Link::Edge(Hop {
            file: file.to_owned(),
            line: Some(line),
            imports: imports.to_owned(),
            sure: Sure::Certain,
            when,
            mechanism: "import statement".to_owned(),
        })
    };
    Impacted {
        asked: Some(Sought {
            path: "tests/test_orders.py".to_owned(),
            chain: Some(vec![
                hop(
                    "tests/test_orders.py",
                    3,
                    "shop/orders.py",
                    HopWord::AtImport,
                ),
                hop("shop/orders.py", 12, "shop/rates.py", HopWord::Later),
            ]),
        }),
        ..example()
    }
}

/// Returns the file at `path`, whose calls stand on `lines`, or that is not read whole where they are none, with how many tests reach it and how many are left after it.
fn holding(path: &str, lines: Option<&[u32]>, (tests, left): (usize, usize)) -> Widening {
    let called = |line: &u32| {
        let line = NonZeroU32::MIN.saturating_add(line - 1);
        (line, "importlib.import_module".to_owned())
    };
    Widening {
        path: path.to_owned(),
        calls: lines.map(|lines| lines.iter().map(called).collect()),
        tests,
        left,
    }
}

/// Returns an empty change against the default branch, of which the policy owes one test on every change.
pub(super) fn empty() -> Impacted {
    let clock = "tests/test_clock.py".to_owned();
    Impacted {
        untouched: true,
        grounds: Vec::new(),
        tests: vec![Owed {
            path: clock.clone(),
            why: Owing::Stage {
                why: "It reads the clock.".to_owned(),
            },
            chain: None,
        }],
        causes: vec![Cause {
            start: clock,
            tests: 1,
        }],
        ..idle("origin/main", 214)
    }
}

/// Returns a change that a recording narrows, against the default branch: it surely reaches one test, and owes three more for loads alone, which 22 files hold, the first of them by 21 calls, so that the first two are to be settled before the count falls the furthest.
pub(super) fn narrowed() -> Impacted {
    let rates = || "shop/rates.py".to_owned();
    let any = |path: &str| {
        let end = End::UnresolvedCall {
            path: "shop/hub.py".to_owned(),
            called: "importlib.import_module".to_owned(),
            line: NonZeroU32::MIN,
        };
        reached(path, Sure::Possible, end, 1)
    };
    let calls: Vec<u32> = (1..=21).collect();
    let mut files = vec![
        holding("shop/hub.py", Some(&calls), (3, 3)),
        holding("shop/plugins.py", Some(&[7, 9]), (3, 1)),
    ];
    let rest = (0..20).map(|at| {
        let left = usize::from(at < 19);
        holding(&format!("shop/task_{at:02}.py"), Some(&[4]), (1, left))
    });
    files.extend(rest);
    Impacted {
        recording: Some(RecordingRead {
            name: "r7".to_owned(),
            commit: "9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b".to_owned(),
            unmodelled: Some(0),
        }),
        grounds: Vec::new(),
        tests: vec![
            any("tests/test_app.py"),
            any("tests/test_cli.py"),
            any("tests/test_jobs.py"),
            reached(
                "tests/test_rates.py",
                Sure::Certain,
                End::Touched(rates()),
                1,
            ),
        ],
        widened: Some(Widened {
            tests: 3,
            files,
            falls: 2,
        }),
        causes: vec![
            Cause {
                start: "shop/hub.py".to_owned(),
                tests: 3,
            },
            Cause {
                start: rates(),
                tests: 1,
            },
        ],
        standing: Some("shop/hub.py".to_owned()),
        ..idle("origin/main", 214)
    }
}

/// Returns a change whose lists are longer than the answer names, against `main`, in a cut history: 25 tests, each two hops from a file of its own that the change leaves alone, one that may load any file, one whose call loads a module whose name it does not work out, or itself, the test's own such call among them; and 22 files that no test reaches.
pub(super) fn long() -> Impacted {
    let tests: Vec<Owed> = (0..25)
        .map(|at| {
            let path = format!("tests/test_{at:02}.py");
            let (end, hops) = match at {
                0 => (End::Moved(path.clone()), 0),
                1 => (End::LoadsAny(path.clone()), 0),
                2 => (End::LoadsAny("shop/legacy.py".to_owned()), 1),
                3 => (
                    End::UnresolvedCall {
                        path: "shop/plugins.py".to_owned(),
                        called: "importlib.import_module".to_owned(),
                        line: NonZeroU32::MIN.saturating_add(6),
                    },
                    1,
                ),
                4 => (
                    End::UnresolvedCall {
                        path: path.clone(),
                        called: "__import__".to_owned(),
                        line: NonZeroU32::MIN.saturating_add(2),
                    },
                    0,
                ),
                _ => (End::Moved(format!("shop/part_{at:02}.py")), 2),
            };
            let sure = match end {
                End::LoadsAny(_) | End::UnresolvedCall { .. } => Sure::Possible,
                End::Moved(_) | End::Touched(_) | End::Listed(_) => Sure::Certain,
            };
            reached(&path, sure, end, hops)
        })
        .collect();
    let mut impacted = idle("main", 900);
    impacted.base.shallow = true;
    impacted.working = false;
    impacted.causes = tests
        .iter()
        .filter_map(|test| match &test.why {
            Owing::Changed | Owing::Unrecorded | Owing::Stage { .. } => None,
            Owing::Reached { end, .. } | Owing::Recorded { end, .. } => Some(Cause {
                start: end.path().to_owned(),
                tests: 1,
            }),
        })
        .collect();
    impacted.tests = tests;
    impacted.widened = Some(Widened {
        tests: 4,
        files: vec![
            holding("shop/legacy.py", None, (1, 3)),
            holding("shop/plugins.py", Some(&[7]), (1, 2)),
            holding("tests/test_01.py", None, (1, 1)),
            holding("tests/test_04.py", Some(&[3]), (1, 0)),
        ],
        falls: 1,
    });
    impacted.untested = (0..22).map(|at| format!("shop/new_{at:02}.py")).collect();
    impacted
}

/// Returns `engine`, answering too what the leaf's examples and refusing lines ask: the current folder's change against `HEAD~1`, which reaches no test of a suite of one, as it is and asked about that test; each refusal of a revision; `tag:core`, which names no path; `nope.py`, at which no test stands; `lone`'s `tests/slow/test_slow.py`, which its suite `//tests/unit` leaves out; and the three configurations that are refused, as `check`'s are.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let before = Some("HEAD~1");
    let quiet = || idle("HEAD~1", 1);
    let asked = Impacted {
        asked: Some(Sought {
            path: "test_app.py".to_owned(),
            chain: None,
        }),
        ..quiet()
    };
    let no_path = Unimpacted::NoPath {
        at: 0,
        why: Because::words("the prefix `tag:` is kept for a later version"),
    };
    let no_test = Unimpacted::NoTest {
        selector: "//nope.py".to_owned(),
        nearest: vec!["test_app.py".to_owned()],
    };
    let outside = Unimpacted::OutsideSuite {
        selector: "//tests/slow/test_slow.py".to_owned(),
        suite: "//tests/unit".to_owned(),
        nearest: vec!["tests/unit/test_app.py".to_owned()],
    };
    let lone = (Some("HEAD"), Some("HEAD"), Some("tests/slow/test_slow.py"));
    let engine = engine
        .with_impact(".", (None, before, None), Ok(quiet()))
        .with_impact("lone", lone, Err(outside))
        .with_impact(".", (None, before, Some("test_app.py")), Ok(asked))
        .with_impact(".", (None, None, Some("tag:core")), Err(no_path))
        .with_impact(".", (None, before, Some("nope.py")), Err(no_test));
    let engine = crate::check::unanswering().into_iter().fold(
        engine,
        |engine, ((folder, (at, base)), refusal)| {
            engine.with_impact(folder, (at, base, None), Err(refusal.into()))
        },
    );
    let configurations = crate::check::unreadable().into_iter().take(3);
    configurations.fold(engine, |engine, ((folder, (at, base)), refusal)| {
        engine.with_impact(
            folder,
            (at, base, None),
            Err(Unimpacted::Configuration(refusal)),
        )
    })
}
