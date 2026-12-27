// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `profile` through the public surface: every check of the census on the program's tree over a stand-in, its goldens in both forms, the page's example lines, and the bounds of its refusal.
//!
//! [`program`] is the program's tree over the stand-in that every test of
//! the tree uses. `goldens/profile/json/<case>.json` holds the one line and
//! `goldens/profile/human/<case>.txt` the rendering, written again only on
//! purpose, with `GOLDENS=overwrite`.

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::Arc;

use formats::{OUTPUT_SCHEMA, Outcome};
use ordy_cli::{Form, Stream, Tree, answer, tree};
use run::{
    Affected, Because, Cycle, Dropped, Files, Imports, InMemory, LeftOut, Passed, Profile, Project,
    Quartiles, Root, Roots, Source, Typical, Unanswered, Unread, UnresolvedCall, Why,
};
use serde_json::Value;

use crate::census::{declarations, depths, met, next_actions, refusals, results};

/// The specification's page on the profile, whose two example lines are goldens.
const PAGE: &str = include_str!("../../../../../docs/spec/profile.md");

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns `names` as owned paths.
fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the profile of the current folder: 6 source files and 1 test file; the root `src`, which the top's `pyproject.toml` states beside `plugins`, which holds no file and is dropped, and `tools`, inferred for the project `tools`, passed over for a form that is not read; 3 statements into `requests` and `os`, the second of the standard library, and 2 statements writing 2 missing imports; a cycle of three files and one of two, each under `src`; one file under `src` that the grammar does not admit; the link `venv` left out; one call on line 9 of `src/billing/totals.py` whose name its file does not work out, which the test file reaches; and 60 changes, a typical one affecting the one test.
fn here() -> Profile {
    let cycles: Vec<Cycle> = [
        Cycle::of(paths(&["src/w.py", "src/x.py"])),
        Cycle::of(paths(&[
            "src/billing/totals.py",
            "src/billing/invoice.py",
            "src/billing/ledger.py",
        ])),
    ]
    .into_iter()
    .flatten()
    .collect();
    let left_out = LeftOut::new(
        [("venv".to_owned(), run::NotThrough::Outside)],
        Vec::new(),
        Vec::new(),
    );
    let unread = Unread::new(paths(&["src/legacy/old.py"]), Vec::new()).with_left_out(left_out);
    let roots = Roots::new(
        vec![
            Root {
                folder: "src".to_owned(),
                source: Source::Stated("pyproject.toml".to_owned()),
            },
            Root {
                folder: "tools".to_owned(),
                source: Source::Inferred,
            },
        ],
        [Passed {
            file: "tools/pyproject.toml".to_owned(),
            why: Why::Form("the build backend `mesonpy` is not read".to_owned()),
        }],
    )
    .with_dropped([Dropped {
        folder: "plugins".to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: None,
    }])
    .with_by_project([
        Project {
            file: Some("pyproject.toml".to_owned()),
            used: vec![Root {
                folder: "src".to_owned(),
                source: Source::Stated("pyproject.toml".to_owned()),
            }],
            dropped: vec![Dropped {
                folder: "plugins".to_owned(),
                file: "pyproject.toml".to_owned(),
                judged: None,
            }],
            why: None,
        },
        Project {
            file: Some("tools/pyproject.toml".to_owned()),
            used: vec![Root {
                folder: "tools".to_owned(),
                source: Source::Inferred,
            }],
            dropped: Vec::new(),
            why: Some(Why::Form(
                "the build backend `mesonpy` is not read".to_owned(),
            )),
        },
    ]);
    let imports = Imports::new(3, [("requests".to_owned(), 2), ("os".to_owned(), 1)], 2, 2)
        .with_standard_library(1);
    Profile::working(
        [0x5d; 32],
        Files {
            source: 6,
            test: 1,
            through_links: 0,
        },
        cycles,
        unread,
    )
    .with_roots(roots)
    .with_imports(imports)
    .with_unresolved(vec![opened()])
    .with_impact(TYPICAL)
}

/// What [`here`] says of a typical change: of 60 changes, each quartile but the lower affects the one test, which loads a change's file as soon as it loads at the upper quartile alone.
const TYPICAL: Typical = Typical {
    changes: 60,
    tests: 1,
    affect: Ok(Affected {
        loaded: Quartiles {
            lower: 0,
            median: 1,
            upper: 1,
            sum: 40,
        },
        at_import: Quartiles {
            lower: 0,
            median: 0,
            upper: 1,
            sum: 20,
        },
    }),
};

/// Returns the call of [`here`] whose name its file does not work out: on line 9 of `src/billing/totals.py`, reached by the one test file.
fn opened() -> UnresolvedCall {
    UnresolvedCall {
        path: "src/billing/totals.py".to_owned(),
        line: NonZeroU32::MIN.saturating_add(8),
        called: "importlib.import_module".to_owned(),
        tests: 1,
    }
}

/// Returns the program's tree over a stand-in that holds the current folder, read as its files stand, with the profile that [`here`] gives, and `/work/shop`, with nothing in it. The leaf's examples name the current folder alone, and its refusing lines none of the two, so that each runs as written over the real engine on the tree that the host's tests prepare; `/work/shop` is named by the next action after `inside_repository` alone, which the census runs over this stand-in, and the real engine refuses it on that tree, which holds no such folder. It answers each folder that a refusal of `profile` names: `/tmp` is in no repository, `shop/billing` lies inside the repository whose top is `/work/shop`, `shop.git` has no working tree, `locked` cannot be read, `twofold` holds an `ordy.toml` and a `[tool.ordy]` table, `garbled`'s `ordy.toml` is no TOML, and `odd` gives no graph; and the refusals of a revision, as [`at_revisions`] says. It answers the questions that [`crate::questions::planted`] and [`crate::query::planted`] hold, the checks that [`crate::check::planted`] holds, the changes that [`crate::impact::planted`] holds, the migrations that [`crate::migrate::planted`] holds, the drafts that [`crate::init::planted`] holds and the freezings that [`crate::freeze::planted`] holds.
pub(crate) fn program() -> Tree {
    let folder = |folder: &str| folder.to_owned();
    let engine = InMemory::new()
        .with_profile(".", here())
        .with_profile(
            "/work/shop",
            Profile::working([0; 32], Files::default(), Vec::new(), Unread::default()),
        )
        .with_unanswered(
            "/tmp",
            Unanswered::NoRepository {
                folder: folder("/tmp"),
            },
        )
        .with_unanswered(
            "shop/billing",
            Unanswered::InsideRepository {
                folder: folder("/work/shop/billing"),
                top: folder("/work/shop"),
                resolved: true,
            },
        )
        .with_unanswered(
            "shop.git",
            Unanswered::BareRepository {
                folder: folder("/work/shop.git"),
            },
        )
        .with_unanswered(
            "locked",
            Unanswered::Unreadable {
                folder: folder("/work/locked"),
                why: folder("permission denied"),
            },
        )
        .with_unanswered(
            "torn",
            Unanswered::NotATree {
                folder: folder("/work/torn"),
                path: folder("pkg/core.py"),
                twice: true,
            },
        )
        .with_unanswered(
            "twofold",
            Unanswered::TwoConfigurations {
                folder: folder("twofold"),
            },
        )
        .with_unanswered(
            "garbled",
            Unanswered::InvalidConfiguration {
                folder: folder("garbled"),
                file: folder("ordy.toml"),
                line: Some(1),
                why: Because::words("invalid table header"),
            },
        )
        .with_unanswered(
            "odd",
            Unanswered::Unbuilt {
                folder: folder("/work/odd"),
                why: folder("a file is given as a source file and as a test file"),
            },
        );
    let engine = crate::questions::query::planted(crate::questions::planted(at_revisions(engine)));
    let engine = crate::migrate::planted(crate::impact::planted(crate::check::planted(engine)));
    tree(Arc::new(crate::freeze::planted(crate::init::planted(
        engine,
    ))))
}

/// Returns `engine`, answering too the refusals of a revision that the leaf's lines name: the current folder's history holds no revision `nope`, `cut`'s history is cut, `thin` lacks the objects beneath its revision, and `hand`'s revision records a path that no checkout can hold.
fn at_revisions(engine: InMemory) -> InMemory {
    let folder = |folder: &str| folder.to_owned();
    engine
        .with_unanswered_at(
            ".",
            "nope",
            Unanswered::NoSuchRevision {
                folder: folder("."),
                revision: folder("nope"),
            },
        )
        .with_unanswered(
            "cut",
            Unanswered::ShallowHistory {
                folder: folder("cut"),
                revision: folder("HEAD~1"),
            },
        )
        .with_unanswered(
            "thin",
            Unanswered::MissingObjects {
                folder: folder("thin"),
                revision: folder("0123456789abcdef0123456789abcdef01234567"),
                path: Some(folder("app.py")),
            },
        )
        .with_unanswered(
            "hand",
            Unanswered::InvalidPath {
                folder: folder("hand"),
                revision: folder("0123456789abcdef0123456789abcdef01234567"),
                path: folder(".GIT"),
                why: folder("a part is named `.git`, a repository's own folder"),
            },
        )
}

/// Returns `line` as the words of a command line.
fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/profile");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// The leaf `profile`, on the program's tree, passes every check of the census.
///
/// Scenario: every check of the census runs on the program's tree over a stand-in that holds the current folder, which both of the leaf's examples name, and answers each folder that a refusal of the leaf names.
///
/// Expected behavior:
/// - no check finds anything: the leaf's declarations are in the page's form, its two examples are answered with results that meet its schemas, each refusal that it lists is provoked by the command line that it states, it lists each reason that a command line to it can meet, each next action runs as it is written, and no line nests deeper than the format goes;
/// - the tree's paths are `check`, `impact`, `init`, `why`, `reach`, `dependents`, `query`, `profile`, `rules migrate`, `rules freeze` and `describe`.
#[test]
fn the_leaf_profile_planted_on_the_program_s_tree_passes_every_check_of_the_census() {
    let tree = program();

    let found = [
        declarations(&tree),
        results(&tree),
        refusals(&tree),
        met(&tree),
        next_actions(&tree),
        depths(&tree),
    ]
    .concat();

    assert_eq!(found, Vec::<String>::new());
    let listed: Vec<&str> = tree
        .commands()
        .iter()
        .map(|command| command.leaf().path.as_str())
        .collect();
    assert_eq!(
        listed,
        [
            "check",
            "impact",
            "init",
            "why",
            "reach",
            "dependents",
            "query",
            "profile",
            "rules migrate",
            "rules freeze",
            "describe"
        ]
    );
}

/// Every answer of the leaf is its golden, in the form of the line and in the rendering, with the exit and the stream that the page gives.
///
/// Scenario: on the program's tree, five cases are answered twice, as they are and with `--human`: `profile`, `profile /work/shop`, whose profile holds nothing, `profile nope`, `describe profile` and `describe`; each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/profile/json/`, and the rendering the golden under `goldens/profile/human/`, to the byte;
/// - the exit is `0` for the four results and `3` for the folder that is not there, in both forms;
/// - the line goes to standard output, and the rendering to standard output for a result and to standard error for the refusal.
#[test]
fn every_answer_of_the_leaf_is_its_golden_in_both_forms() {
    let tree = program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let cases: [(&str, &[&str], u8, bool); 5] = [
        ("counted", &["profile"], 0, false),
        ("clean", &["profile", "/work/shop"], 0, false),
        ("unknown-folder", &["profile", "nope"], 3, true),
        ("described", &["describe", "profile"], 0, false),
        ("tree", &["describe"], 0, false),
    ];
    let mut differ = Vec::new();

    for (case, line, exit, refusal) in cases {
        for form in [Form::Json, Form::Human] {
            let mut line = words(line);
            if form == Form::Human {
                line.push("--human".to_owned());
            }
            let answered = answer(&tree, &line, None, AT);
            let stream = if form == Form::Human && refusal {
                Stream::Error
            } else {
                Stream::Output
            };
            assert_eq!(
                (answered.exit(), answered.stream()),
                (exit, stream),
                "{case}"
            );
            let path = golden(case, form);
            if overwrite {
                std::fs::write(&path, answered.text()).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref()
                != Some(answered.text().as_str())
            {
                differ.push(path.display().to_string());
            }
        }
    }

    assert!(
        differ.is_empty(),
        "These goldens differ from what the leaf answers: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
}

/// Each refusal of the leaf that an engine gives for a working tree exits with its code's class.
///
/// Scenario: on the program's tree, `profile` is answered for `/tmp`, in no repository; `shop/billing`, inside a repository; `shop.git`, with no working tree; `locked`, which cannot be read; `torn`, whose tree lists entries that are no tree's; and `odd`, which gives no graph.
///
/// Expected behavior:
/// - they are refused `no_repository`, `inside_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree` and `unbuilt_graph`, in that order;
/// - they exit `3`, `6`, `6`, `1`, `1` and `1`: each its code's class.
#[test]
fn each_refusal_of_the_leaf_for_a_working_tree_exits_with_its_code_s_class() {
    let tree = program();

    let folders = ["/tmp", "shop/billing", "shop.git", "locked", "torn", "odd"];
    let refused: Vec<(String, u8)> = folders
        .into_iter()
        .map(|folder| {
            let answered = answer(&tree, &words(&["profile", folder]), None, AT);
            let reason = match answered.output().outcome() {
                Outcome::Refusal { refusal, .. } => refusal.reason().to_owned(),
                Outcome::Result { .. } => String::new(),
            };
            (reason, answered.exit())
        })
        .collect();

    let reasons = |pairs: [(&str, u8); 6]| pairs.map(|(reason, exit)| (reason.to_owned(), exit));
    assert_eq!(
        refused,
        reasons([
            ("no_repository", 3),
            ("inside_repository", 6),
            ("bare_repository", 6),
            ("unreadable_folder", 1),
            ("not_a_tree", 1),
            ("unbuilt_graph", 1),
        ])
    );
}

/// The two example lines of the profile's page are the goldens of their cases.
///
/// Scenario: the page's example of a result and its example of a refusal are sought in the goldens of `ordy profile` and of `ordy profile nope`.
///
/// Expected behavior:
/// - each golden is one line, ended by its line feed;
/// - the page holds the golden line of `counted`, whole;
/// - the page holds the golden line of `unknown-folder`, whole;
/// - the result of `counted` is read back by the format's reader, so that the page's example is a profile that holds together.
#[test]
fn the_two_example_lines_of_the_profile_s_page_are_the_goldens_of_their_cases() {
    for case in ["counted", "unknown-folder"] {
        let line = std::fs::read_to_string(golden(case, Form::Json)).unwrap();

        assert_eq!(line.find('\n'), Some(line.len() - 1), "{case}");
        assert!(
            PAGE.contains(line.as_str()),
            "the page does not hold the line of `{case}`"
        );
    }
    let counted: Value =
        serde_json::from_str(&std::fs::read_to_string(golden("counted", Form::Json)).unwrap())
            .unwrap();
    let read = formats::Profile::read(&counted["result"]);
    assert!(read.is_ok(), "{read:?}");
}

/// The refusal of a folder holds at most 4,096 bytes whatever the caller gives, and no next action carries a word of the caller's.
///
/// Scenario: on the program's tree, `profile` is answered with a folder of 200,000 characters, with a folder of 5,000 words, and with a folder of 300 delete characters. Each word of the caller's holds the marker `zq`.
///
/// Expected behavior:
/// - each is refused `unknown_folder`, with a line that holds at most 4,096 bytes with its line feed, which is its one line feed and its last byte;
/// - the line meets the committed schema of an output;
/// - no next action holds the marker.
#[test]
fn the_refusal_of_a_folder_holds_at_most_4096_bytes_whatever_the_caller_gives() {
    let tree = program();
    let schema: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let leaf = || "profile".to_owned();
    let hostile: [Vec<String>; 3] = [
        vec![leaf(), "zq".repeat(100_000)],
        std::iter::once(leaf())
            .chain(vec!["zq".to_owned(); 5_000])
            .collect(),
        vec![leaf(), format!("zq{}", "\u{7f}".repeat(300))],
    ];

    for line in hostile {
        let answered = answer(&tree, &line, None, AT);
        let text = answered.text();

        let Outcome::Refusal { refusal, .. } = answered.output().outcome() else {
            panic!("the line is answered with a result");
        };
        assert_eq!(refusal.reason(), "unknown_folder");
        assert!(text.len() <= 4_096, "{} bytes", text.len());
        assert_eq!(text.find('\n'), Some(text.len() - 1));
        assert!(validator.is_valid(&answered.output().value()));
        for next in answered.output().next_actions() {
            assert!(!next.command.contains("zq"), "{}", next.command);
        }
    }
}
