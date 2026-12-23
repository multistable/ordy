// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check` on the program's tree: the checks that the stand-in answers in both readings, its goldens in both forms and its exits, and the page's two example lines.

use std::path::PathBuf;
use std::sync::Arc;

use ordy_cli::{Form, Stream, Tree, answer, tree};
use run::compat::{Checked as Contract, Nominated, Pair, Report, Verdict};
use run::judged::{
    BaseAsked, Finding, Judged, Judgement, Mode, RuleChanges, Side, Split, Totals, Undecided,
    Unjudged, Unresolved, Verdict as Judging,
};
use run::{
    Because, Checked, Cycle, Files, Hop, HopWord, InMemory, Profile, Root, Roots, Source, Sure,
    Unanswered, Unchecked, Unread,
};

/// The page of the check, whose two example lines are goldens.
const PAGE: &str = include_str!("../../../../../docs/spec/check.md");

/// The version of the program in these tests: a stand-in, since the host gives the real one.
pub(crate) const AT: &str = "1.2.3";

/// Returns a contract `id` of the type `kind`, with the verdict `verdict` and nothing else.
fn contract(id: &str, kind: &str, verdict: Verdict) -> Contract {
    Contract {
        id: id.to_owned(),
        name: format!("The {id} contract"),
        kind: kind.to_owned(),
        verdict,
        pairs: Vec::new(),
        cycles: Vec::new(),
        undeclared: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    }
}

/// Returns the check of `.importlinter` whose report holds `contracts`, with `twice` given twice.
fn checked(contracts: Vec<Contract>, twice: &[&str]) -> Checked {
    Checked {
        file: ".importlinter".to_owned(),
        report: Report {
            files: 7,
            dependencies: 9,
            contracts,
            twice: twice.iter().map(|id| (*id).to_owned()).collect(),
        },
    }
}

/// Returns a check whose contracts are broken: a `layers` contract by one pair with one chain and two children that no layer declares, having left out an import, and an `acyclic_siblings` contract by one nominated import; and a custom one, not judged.
fn broken() -> Checked {
    let mut layers = contract("layered", "layers", Verdict::Broken);
    layers.ignored = 1;
    layers.undeclared = vec!["shop.jobs".to_owned(), "shop.misc".to_owned()];
    layers.pairs.push(Pair {
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        chains: vec![vec![
            "shop.db.rows".to_owned(),
            "shop.core".to_owned(),
            "shop.web.views".to_owned(),
        ]],
    });
    let mut siblings = contract("siblings", "acyclic_siblings", Verdict::Broken);
    siblings.cycles.push(Nominated {
        package: "shop".to_owned(),
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        imports: vec![("shop.db.rows".to_owned(), "shop.web.views".to_owned())],
    });
    let custom =
        Verdict::NotJudged("its type, `shop.Custom`, is no type of import-linter's own".to_owned());
    checked(
        vec![layers, siblings, contract("mine", "shop.Custom", custom)],
        &[],
    )
}

/// Returns `engine`, answering the checks that the leaf's examples and refusing lines ask, and `/work/broken` and `/work/twice`: the current folder's contracts are kept, whether `.importlinter` is named or not; `shop` holds no file of contracts; `app.py`, named, does not read as one; `/work/broken` gives [`broken`]; and `/work/twice` gives one id to two kept contracts.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let kept = || checked(vec![contract("alone", "independence", Verdict::Kept)], &[]);
    let looked = "setup.cfg .importlinter pyproject.toml";
    let twice = || contract("one", "forbidden", Verdict::Kept);
    let engine = engine
        .with_check(".", None, Ok(kept()))
        .with_check(".", Some(".importlinter"), Ok(kept()))
        .with_check(
            "shop",
            None,
            Err(Unchecked::NoFile {
                folder: "shop".to_owned(),
                file: looked.to_owned(),
            }),
        )
        .with_check(
            ".",
            Some("app.py"),
            Err(Unchecked::Unread {
                file: "app.py".to_owned(),
                why: "File contains no section headers.".to_owned(),
            }),
        )
        .with_check("/work/broken", None, Ok(broken()))
        .with_check(
            "/work/twice",
            None,
            Ok(checked(vec![twice(), twice()], &["one"])),
        );
    native(engine)
}

/// Returns the judgement of the rule `id` with `verdict`, `new` breaches certain, and the missing imports that it leaves undecided where it counts them.
fn rule(id: &str, verdict: Judging, new: usize, undecided: Option<Undecided>) -> Judgement {
    Judgement {
        id: id.to_owned(),
        mode: Mode::Hold,
        place: None,
        verdict: Some(verdict),
        new: Split {
            certain: new,
            possible: 0,
        },
        owed: Split::default(),
        paid: Split::default(),
        undecided,
        refused: None,
        accepted: None,
        masked: None,
    }
}

/// Returns the check of the page's example: the working tree over `5e1f9b2…` against the default branch `origin/main`, whose one merge base is `9a0b1c2…`, in which `shop/vouchers.py` and `shop/wallet.py` now load each other at import, the first hop added by the change; the missing rule kept, leaving nothing undecided; and the profile of three source files under the inferred top.
fn example() -> Judged {
    let hop = |file: &str, imports: &str| Hop {
        file: file.to_owned(),
        line: Some(1),
        imports: imports.to_owned(),
        sure: Sure::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    };
    let (vouchers, wallet) = ("shop/vouchers.py", "shop/wallet.py");
    let [cycle, missing] = rules_defaults();
    let finding = Finding {
        code: cycle.0.to_owned(),
        mode: Mode::Hold,
        place: None,
        sure: Sure::Certain,
        new: true,
        message: format!("{vouchers} and {wallet} now load each other at import."),
        span: (vouchers.to_owned(), Some(1)),
        chain: vec![hop(vouchers, wallet), hop(wallet, vouchers)],
        cause: Some(vec![0]),
        why: Some(cycle.1.to_owned()),
        fix: Some(cycle.2.to_owned()),
        fingerprint: [vouchers.to_owned(), wallet.to_owned()],
        ignored: None,
        accepted: None,
    };
    let files = Files {
        source: 3,
        test: 0,
        through_links: 0,
    };
    let cycles = Cycle::of(vec![vouchers.to_owned(), wallet.to_owned()])
        .into_iter()
        .collect();
    let roots = Roots::new(
        vec![Root {
            folder: ".".to_owned(),
            source: Source::Inferred,
        }],
        [],
    );
    Judged {
        commit: "5e1f9b2c0d4a6e8f1b3c5d7e9f0a2b4c6d8e0f1a".to_owned(),
        working: true,
        base: BaseAsked {
            asked: "origin/main".to_owned(),
            default: true,
            commits: vec!["9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b".to_owned()],
            shallow: false,
        },
        configuration: None,
        local_files: Vec::new(),
        refuses: true,
        totals: Totals {
            rules: 2,
            new: 1,
            owed: 0,
            unaccepted: Split::default(),
            paid: 0,
        },
        declarations: Vec::new(),
        rule_changes: RuleChanges::Listed(Vec::new()),
        rules: vec![
            rule(cycle.0, Judging::Broken, 1, None),
            rule(missing.0, Judging::Kept, 0, Some(Undecided::default())),
        ],
        new: vec![finding],
        owed: Vec::new(),
        paid: Vec::new(),
        profile: Profile::working([0; 32], files, cycles, Unread::default()).with_roots(roots),
        contracts: false,
    }
}

/// Returns the id, the why and the fix of each default rule, as the page states them.
const fn rules_defaults() -> [(&'static str, &'static str, &'static str); 2] {
    [
        (
            "ordy/no-cycle-at-import",
            "A cycle at import makes the order in which modules are first imported decide whether the program starts.",
            "Move what both files need into a module that imports neither, or import it where it is used.",
        ),
        (
            "ordy/no-missing-import",
            "An import of a name that does not exist fails when the statement runs.",
            "Import a module that exists, or add the file that the name names.",
        ),
    ]
}

/// A line's folder, and the revision and the base that it asks, as the stand-in is asked them.
pub(crate) type Asked = (&'static str, (Option<&'static str>, Option<&'static str>));

/// Returns the page's example as the current folder's change against `HEAD~1`, whose base owes the example's cycle, with contracts at the top.
pub(crate) fn owing() -> Judged {
    let mut kept = example();
    if let Some(cycle) = kept.rules.first_mut() {
        cycle.new = Split::default();
        cycle.owed.certain = 1;
    }
    let mut owed = kept.new.remove(0);
    owed.new = false;
    owed.cause = None;
    owed.message = owed.message.replace(" now", "");
    kept.owed.push(owed);
    kept.refuses = false;
    (kept.totals.new, kept.totals.owed) = (0, 1);
    kept.totals.unaccepted.certain = 1;
    kept.contracts = true;
    "HEAD~1".clone_into(&mut kept.base.asked);
    kept.base.default = false;
    kept
}

/// Returns the refusal of `unanswered`, on the side `side`.
const fn unanswered(unanswered: Unanswered, side: Side) -> Unresolved {
    Unresolved::Unanswered { unanswered, side }
}

/// Returns the refusals of a change whose revisions do not answer, by what a line of `check` or of `impact` asks: no default branch, no such revision, no merge base, a cut history, a missing object and a name that some checkout refuses.
pub(crate) fn unanswering() -> Vec<(Asked, Unresolved)> {
    let empty = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    vec![
        (
            ("lone", (None, None)),
            Unresolved::NoDefaultBase {
                folder: "lone".to_owned(),
                remote: "origin".to_owned(),
                branches: Vec::new(),
            },
        ),
        (
            (".", (None, Some("nope"))),
            unanswered(
                Unanswered::NoSuchRevision {
                    folder: ".".to_owned(),
                    revision: "nope".to_owned(),
                },
                Side::Base,
            ),
        ),
        (
            (".", (None, Some("orphan"))),
            Unresolved::NoMergeBase {
                folder: ".".to_owned(),
                revision: "orphan".to_owned(),
            },
        ),
        (
            ("cut", (None, Some("HEAD~1"))),
            unanswered(
                Unanswered::ShallowHistory {
                    folder: "cut".to_owned(),
                    revision: "HEAD~1".to_owned(),
                },
                Side::Base,
            ),
        ),
        (
            ("thin", (Some("HEAD"), Some("HEAD"))),
            unanswered(
                Unanswered::MissingObjects {
                    folder: "thin".to_owned(),
                    revision: empty.to_owned(),
                    path: Some("app.py".to_owned()),
                },
                Side::Head,
            ),
        ),
        (
            ("hand", (Some("HEAD"), Some("HEAD"))),
            unanswered(
                Unanswered::InvalidPath {
                    folder: "hand".to_owned(),
                    revision: empty.to_owned(),
                    path: ".GIT".to_owned(),
                    why: "a name that a file system which folds case reads as `.git`".to_owned(),
                },
                Side::Head,
            ),
        ),
    ]
}

/// Returns the refusals of the native lines whose configuration or change does not read, by what each line asks: two configurations, one that is no TOML, one with a key that it does not know, and a changed file not read whole.
pub(crate) fn unreadable() -> Vec<(Asked, Unjudged)> {
    vec![
        (
            ("twofold", (None, None)),
            Unjudged::TwoConfigurations {
                folder: "twofold".to_owned(),
            },
        ),
        (
            ("garbled", (None, None)),
            Unjudged::InvalidConfiguration {
                file: "ordy.toml".to_owned(),
                line: Some(1),
                why: Because::words("invalid table header"),
            },
        ),
        (
            ("keyed", (None, None)),
            Unjudged::UnknownKey {
                file: "ordy.toml".to_owned(),
                line: 2,
                key: "rules".to_owned(),
                nearest: "decline".to_owned(),
            },
        ),
        (
            ("unread", (None, Some("HEAD"))),
            Unjudged::UnreadChange {
                folder: "unread".to_owned(),
                files: vec!["bad.py".to_owned()],
            },
        ),
    ]
}

/// Returns `engine`, answering too the checks in the native reading that the leaf's example and refusing lines ask: the current folder's change against `HEAD~1`, as [`owing`] gives it; and each refusal of a native line, as the leaf's own list says.
fn native(engine: InMemory) -> InMemory {
    let unanswering = unanswering().into_iter();
    let unanswering = unanswering.map(|(asked, refusal)| (asked, Unjudged::from(refusal)));
    let refused = unanswering.chain(unreadable());
    refused.fold(
        engine.with_judged(".", (None, Some("HEAD~1")), Ok(owing())),
        |engine, ((folder, asked), refusal)| engine.with_judged(folder, asked, Err(refusal)),
    )
}

/// Returns the tree over a stand-in that answers the current folder's change, against the default branch, as `answer` says: the trees of the page's two example lines.
fn of_the_page(answer: Result<Judged, Unjudged>) -> Tree {
    tree(Arc::new(InMemory::new().with_judged(
        ".",
        (None, None),
        answer,
    )))
}

/// Returns `line` as the words of a command line.
pub(crate) fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/check");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer of the leaf `check` is its golden, in the form of the line and in its rendering, and exits as its reading says.
///
/// Scenario: eight cases are answered twice, as they are and with `--human`: `check` on the tree of the page's example result, a new cycle at import, and on that of its example refusal, no default branch; and on the program's tree, `check --base HEAD~1`, nothing new; `check --compat`, whose one contract is kept; `check --compat /work/broken`, two contracts broken, one of them by two children that no layer declares, and one not judged; `check --compat /work/twice`, one id given to two kept contracts; `check --compat shop`, which holds no file of contracts; and `describe check`; each text is compared with its golden.
///
/// Expected behavior:
/// - the line is the golden under `goldens/check/json/`, and the rendering the golden under `goldens/check/human/`, to the byte;
/// - the exit is `4` for the new cycle, though it is a result, `3` with no default branch and for the repository with no file of contracts, `0` where nothing is new and where every contract is kept, and `1` for `/work/broken` and `/work/twice`, in both forms;
/// - the line goes to standard output, and the rendering to standard output for a result and to standard error for the refusal.
#[test]
fn every_answer_of_the_leaf_check_is_its_golden_and_exits_as_its_reading_says() {
    let program = crate::profile::program();
    let new = of_the_page(Ok(example()));
    let no_base = of_the_page(Err(Unjudged::Unresolved(Unresolved::NoDefaultBase {
        folder: ".".to_owned(),
        remote: "origin".to_owned(),
        branches: vec!["origin/main".to_owned()],
    })));
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let cases: [(&str, &Tree, &[&str], u8, bool); 9] = [
        ("new", &new, &["check"], 4, false),
        ("no-default-base", &no_base, &["check"], 3, true),
        ("native", &program, &["check", "--base", "HEAD~1"], 0, false),
        ("kept", &program, &["check", "--compat"], 0, false),
        (
            "broken",
            &program,
            &["check", "--compat", "/work/broken"],
            1,
            false,
        ),
        (
            "twice",
            &program,
            &["check", "--compat", "/work/twice"],
            1,
            false,
        ),
        (
            "no-contract-file",
            &program,
            &["check", "--compat", "shop"],
            3,
            true,
        ),
        ("described", &program, &["describe", "check"], 0, false),
        ("help", &program, &["check", "--help"], 0, false),
    ];
    let mut differ = Vec::new();

    for (case, tree, line, exit, refusal) in cases {
        for form in [Form::Json, Form::Human] {
            let mut line = words(line);
            if form == Form::Human {
                line.push("--human".to_owned());
            }
            let answered = answer(tree, &line, None, AT);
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

/// The two example lines of the check's page are the goldens of their cases.
///
/// Scenario: the page's example of a result and its example of a refusal are sought in the goldens of `new` and of `no-default-base`.
///
/// Expected behavior:
/// - each golden is one line, ended by its line feed, and the page holds it whole;
/// - the result of `new` is read back by the record's reader, so that the page's example is a record that holds together.
#[test]
fn the_two_example_lines_of_the_check_s_page_are_the_goldens_of_their_cases() {
    for case in ["new", "no-default-base"] {
        let line = std::fs::read_to_string(golden(case, Form::Json)).unwrap();

        assert_eq!(line.find('\n'), Some(line.len() - 1), "{case}");
        assert!(
            PAGE.contains(line.as_str()),
            "the page does not hold the line of `{case}`"
        );
    }
    let new: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(golden("new", Form::Json)).unwrap()).unwrap();
    let read = formats::Record::read(&new["result"].to_string());
    assert!(read.is_ok(), "{read:?}");
}
