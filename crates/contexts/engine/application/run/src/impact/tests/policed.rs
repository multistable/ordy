// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's policy as `impact` reads it and the bar that it keeps: every key closed before a value is read, each refusal of the policy before the history's, the values that it may take, and an entry that narrows only where it says which tests use a path or that none does (section 7 of `docs/spec/impact.md`).

use ports::{MemoryProjects, MemoryRevisions, Revision, Tool, TreePath, Value};

use super::policy::{OWN, asked, entries, projects, table, text};
use super::{SHOP, owed, these, with};
use crate::Because;
use crate::check::Unjudged;
use crate::check::tests::{FOLDER, commit, engine, engine_of, history, tree};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Ground, Unimpacted, Unrecorded};

/// Returns the refusal of the configuration `ordy.toml` for `why`.
fn invalid(why: &str) -> Unimpacted {
    Unimpacted::Configuration(Unjudged::InvalidConfiguration {
        file: "ordy.toml".to_owned(),
        line: None,
        why: Because::words(why),
    })
}

/// Returns the refusal of the key `key` of `ordy.toml`, `nearest` the known key nearest to it, at the line of `impact`, the first, where the reader of these tests writes it.
fn unknown(key: &str, nearest: &str) -> Unimpacted {
    Unimpacted::Configuration(Unjudged::UnknownKey {
        file: "ordy.toml".to_owned(),
        key: key.to_owned(),
        nearest: nearest.to_owned(),
        line: 1,
    })
}

/// The bytes of an `ordy.toml` whose `owes` entry holds `tset` and whose `inert` entry, written after it, holds `xx`.
const TWO: &str = "[[impact.owes]]\ntests = \"//tests\"\ntset = \"x\"\nwhy = \"All.\"\n\n[[impact.inert]]\nchange = \"//docs\"\nxx = \"x\"\nwhy = \"Prose.\"\n";

/// The bytes of an `ordy.toml` whose `owes` entry holds no `why` and whose `inert` entry, written after it, holds `xx`.
const UNSAID: &str = "[[impact.owes]]\ntests = \"//tests\"\n\n[[impact.inert]]\nchange = \"//docs\"\nxx = \"x\"\nwhy = \"Prose.\"\n";

/// Every key is closed before any value is read, the first unknown one in the order that the file writes the keys; an entry of `owes` is closed and gives its `why`, which no blank text is.
///
/// Scenario: policies refused in turn: [`TWO`], an `owes` entry that holds `tset` before an `inert` entry that holds `xx`; [`UNSAID`], an `owes` entry with no `why` before an `inert` entry that holds `xx`; each with its keys in the order in which its bytes write them, as the reader of the project's files gives them (`the_keys_beneath_a_table_come_in_the_file_s_order_each_name_apart_from_its_path` in `project-files`); an `owes` entry that holds `test`; one with no `why`; one whose `why` is blank.
///
/// Expected behavior:
/// - the first at `impact.owes[1].tset`, the first unknown key in the file, though `inert` comes first by name;
/// - the second at `impact.inert[1].xx`, the first unknown key, though the `owes` entry comes first and lacks its `why`;
/// - the third at `impact.owes[1].test`, nearest `impact.owes[1].tests`;
/// - the last two as an `owes` entry that holds no `why`.
#[test]
fn every_key_is_closed_before_a_value_is_read() {
    let tree = with(&SHOP, "ordy.toml", OWN);
    let refused = |policy: Tool| asked(&tree, &tree, projects(&[(OWN, &policy)])).unwrap_err();
    let written = |own: &str, policy: Tool, paths: &[&str]| {
        let tree = with(&SHOP, "ordy.toml", own);
        let read = projects(&[(own, &policy)]).with_paths(own.as_bytes(), &["impact"], paths);
        asked(&tree, &tree, read).unwrap_err()
    };
    let inert = || {
        entries(&[&[
            ("change", text("//docs")),
            ("xx", text("x")),
            ("why", text("Prose.")),
        ]])
    };
    let after = ["inert", "inert[1].change", "inert[1].xx", "inert[1].why"];

    let two = written(
        TWO,
        table(&[
            (
                "owes",
                entries(&[&[
                    ("tests", text("//tests")),
                    ("tset", text("x")),
                    ("why", text("All.")),
                ]]),
            ),
            ("inert", inert()),
        ]),
        &[
            &["owes", "owes[1].tests", "owes[1].tset", "owes[1].why"][..],
            &after,
        ]
        .concat(),
    );
    let unsaid = written(
        UNSAID,
        table(&[
            ("owes", entries(&[&[("tests", text("//tests"))]])),
            ("inert", inert()),
        ]),
        &[&["owes", "owes[1].tests"][..], &after].concat(),
    );
    let misspelt = refused(table(&[(
        "owes",
        entries(&[&[("test", text("//tests")), ("why", text("All."))]]),
    )]));
    let no_why = refused(table(&[(
        "owes",
        entries(&[&[("tests", text("//tests"))]]),
    )]));
    let blank = refused(table(&[(
        "owes",
        entries(&[&[("tests", text("//tests")), ("why", text("  "))]]),
    )]));

    assert_eq!(two, unknown("impact.owes[1].tset", "impact.owes[1].tests"));
    assert_eq!(unsaid, unknown("impact.inert[1].xx", "impact.inert[1].why"));
    assert_eq!(
        misspelt,
        unknown("impact.owes[1].test", "impact.owes[1].tests")
    );
    let why = invalid("`impact.owes[1]` holds no `why`, which every entry gives");
    assert_eq!((no_why, blank), (why.clone(), why));
}

/// A key whose name holds a dot is one key, closed as any other, whatever its parts would name: the table's own, an entry's, and one in the project's file.
///
/// Scenario: an `ordy.toml` whose `[impact]` holds `"cei.ling" = 0.1`; one whose `inert` entry holds `change`, `why` and `"why.not"`; a `pyproject.toml` whose `[tool.ordy.impact]` holds `"fresh.for" = "1h"`; each read with its keys as the reader of the project's files writes them, a name that is no bare key quoted.
///
/// Expected behavior:
/// - each is refused `unknown_key` at its key as TOML quotes it, `impact."cei.ling"`, `impact.inert[1]."why.not"` and `impact."fresh.for"`, nearest `impact.ceiling`, `impact.inert[1].why` and `impact.fresh_for`.
#[test]
fn a_name_that_holds_a_dot_is_one_key_closed_as_any_other() {
    let refused = |own: &str, policy: Tool| {
        let tree = with(&SHOP, "ordy.toml", own);
        asked(&tree, &tree, projects(&[(own, &policy)])).unwrap_err()
    };
    let project = "[tool.ordy.impact]\n\"fresh.for\" = \"1h\"\n";
    let at = ["tool", "ordy", "impact"];
    let read = MemoryProjects::new()
        .with_keys(
            project.as_bytes(),
            &at[..2],
            Ok(Some(vec!["impact".to_owned()])),
        )
        .with_keys(
            project.as_bytes(),
            &at,
            Ok(Some(vec!["fresh.for".to_owned()])),
        )
        .with_table(project.as_bytes(), &at, table(&[("fresh.for", text("1h"))]));
    let tree = with(&SHOP, "pyproject.toml", project);

    let dotted = refused(
        "[impact]\n\"cei.ling\" = 0.1\n",
        table(&[("cei.ling", Value::Written("0.1".to_owned()))]),
    );
    let entry = refused(
        "[[impact.inert]]\nchange = \"//data\"\nwhy = \"b\"\n\"why.not\" = \"x\"\n",
        table(&[(
            "inert",
            entries(&[&[
                ("change", text("//data")),
                ("why", text("b")),
                ("why.not", text("x")),
            ]]),
        )]),
    );
    let tool = asked(&tree, &tree, read).unwrap_err();

    assert_eq!(dotted, unknown("impact.\"cei.ling\"", "impact.ceiling"));
    assert_eq!(
        entry,
        unknown("impact.inert[1].\"why.not\"", "impact.inert[1].why")
    );
    let fresh = Unjudged::UnknownKey {
        file: "pyproject.toml".to_owned(),
        key: "impact.\"fresh.for\"".to_owned(),
        nearest: "impact.fresh_for".to_owned(),
        line: 1,
    };
    assert_eq!(tool, Unimpacted::Configuration(fresh));
}

/// The ceiling and the bound of freshness may only tighten the page's: a share past one half and a bound past 72 hours are refused, as is a bound with a sign; a share is read as TOML writes a number.
///
/// Scenario: policies whose ceiling is `0.6`, whose `fresh_for` is `100h`, whose `fresh_for` is `+3h`, and whose ceiling is `5e-1`.
///
/// Expected behavior:
/// - the first three are refused, each naming its key;
/// - the last is read.
#[test]
fn the_ceiling_and_the_bound_may_only_tighten() {
    let tree = with(&SHOP, "ordy.toml", OWN);
    let answered = |policy: Tool| asked(&tree, &tree, projects(&[(OWN, &policy)]));

    let high = answered(table(&[("ceiling", Value::Written("0.6".to_owned()))]));
    let long = answered(table(&[("fresh_for", text("100h"))]));
    let signed = answered(table(&[("fresh_for", text("+3h"))]));
    let written = answered(table(&[("ceiling", Value::Written("5e-1".to_owned()))]));

    assert_eq!(
        high.unwrap_err(),
        invalid("`impact.ceiling` is no share from 0 to one half, 0.5")
    );
    let bound = invalid(
        "`impact.fresh_for` is no whole number of hours or days up to 72 hours, as `24h` or `3d`",
    );
    assert_eq!(
        (long.unwrap_err(), signed.unwrap_err()),
        (bound.clone(), bound)
    );
    assert!(written.is_ok(), "{written:?}");
}

/// A refusal of the policy comes before the history's.
///
/// Scenario: a policy that holds the key `celling`, in a history whose remote names no default branch.
///
/// Expected behavior:
/// - the command is refused at `impact.celling`, not for the history.
#[test]
fn a_refusal_of_the_policy_comes_before_the_history_s() {
    let tree = with(&SHOP, "ordy.toml", OWN);
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &tree))
        .named("HEAD", "c1");
    let policy = table(&[("celling", Value::Written("0.5".to_owned()))]);

    let refused = engine(&tree, history, projects(&[(OWN, &policy)]))
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap_err();

    assert_eq!(refused, unknown("impact.celling", "impact.ceiling"));
}

/// A suite that names no test is refused: nothing could be chosen among.
///
/// Scenario: a policy whose suite is `//test`, which names no test.
///
/// Expected behavior:
/// - the command is refused as an invalid configuration, the suite naming no test of the head.
#[test]
fn a_suite_that_names_no_test_is_refused() {
    let tree = with(&SHOP, "ordy.toml", OWN);
    let policy = table(&[("suite", text("//test"))]);

    let refused = asked(&tree, &tree, projects(&[(OWN, &policy)])).unwrap_err();

    assert_eq!(refused, invalid("`impact.suite` names no test of the head"));
}

/// An entry of `owes` or `stands_for` explains a path only where it owes a test of the suite for it: else the path stays unread.
///
/// Scenario: the change edits `data/settings.yaml`; policies whose `owes` on `data` names no test; whose `stands_for` lets `data` stand for its own folder, beneath which no test stands; whose suite is `tests/test_orders.py` and whose `owes` on `data` names `tests/test_alone.py`; and, the control, whose `owes` on `data` names `tests/test_orders.py`.
///
/// Expected behavior:
/// - the first three leave `data/settings.yaml` unread;
/// - the control owes `tests/test_orders.py` by the stage and leaves no path unread.
#[test]
fn an_entry_explains_a_path_only_where_it_owes_a_test_of_the_suite() {
    let base = with(
        &with(&SHOP, "ordy.toml", OWN),
        "data/settings.yaml",
        "a: 1\n",
    );
    let head = with(&base, "data/settings.yaml", "a: 2\n");
    let owes = |tests: &str| {
        (
            "owes",
            entries(&[&[
                ("change", text("//data")),
                ("tests", text(tests)),
                ("why", text("They read it.")),
            ]]),
        )
    };
    let unread = |policy: Tool| {
        let impacted = asked(&base, &head, projects(&[(OWN, &policy)])).unwrap();
        impacted.grounds.iter().any(
            |ground| matches!(ground, Ground::Unread { paths } if paths == &["data/settings.yaml"]),
        )
    };
    let folder = (
        "stands_for",
        entries(&[&[
            ("change", text("//data")),
            ("as", text("folder")),
            ("why", text("Beside it.")),
        ]]),
    );

    let named_none = unread(table(&[owes("//tests/settings")]));
    let stood_none = unread(table(&[folder]));
    let outside = unread(table(&[
        ("suite", text("//tests/test_orders.py")),
        owes("//tests/test_alone.py"),
    ]));
    let control = asked(
        &base,
        &head,
        projects(&[(OWN, &table(&[owes("//tests/test_orders.py")]))]),
    )
    .unwrap();

    assert_eq!((named_none, stood_none, outside), (true, true, true));
    assert_eq!(
        owed(&control),
        these(&[("tests/test_orders.py", "stage They read it.")])
    );
    assert!(
        !control
            .grounds
            .iter()
            .any(|ground| matches!(ground, Ground::Unread { .. }))
    );
}

/// A path of a group that the policy declines is unread, a Python file among them, until an entry holds it.
///
/// Scenario: the shop beside `setup.py` and `ordy.toml`; the change edits `setup.py`; a policy that declines the group `toolchain`, then one that also holds `setup.py` as inert.
///
/// Expected behavior:
/// - the first leaves `setup.py` unread, and no input;
/// - the second leaves it neither unread nor an input.
#[test]
fn a_declined_group_s_path_is_unread_until_an_entry_holds_it() {
    let base = with(&with(&SHOP, "ordy.toml", OWN), "setup.py", "x = 1\n");
    let head = with(&base, "setup.py", "x = 2\n");
    let decline = || ("decline", Value::List(vec![text("toolchain")]));
    let inert = (
        "inert",
        entries(&[&[
            ("change", text("//setup.py")),
            ("why", text("It builds nothing that a test reads.")),
        ]]),
    );

    let declined = asked(&base, &head, projects(&[(OWN, &table(&[decline()]))])).unwrap();
    let holding = asked(
        &base,
        &head,
        projects(&[(OWN, &table(&[decline(), inert]))]),
    )
    .unwrap();

    let unread = Ground::Unread {
        paths: vec!["setup.py".to_owned()],
    };
    assert_eq!(
        declined.grounds,
        [unread, Ground::Unrecorded(Unrecorded::NotGiven)]
    );
    assert_eq!(holding.grounds, [Ground::Unrecorded(Unrecorded::NotGiven)]);
}

/// A path that is no text stays unread whatever the policy says, and a file not read whole stays a ground under an entry of `inert`.
///
/// Scenario: a policy that holds `docs` and `shop` as inert; one change adds `docs/` and the byte `0xff` and `.md`; another edits `shop/rates.py` into a text that the grammar refuses.
///
/// Expected behavior:
/// - the first is unread at `docs/\\xff.md`;
/// - the second holds the ground of a file not read whole.
#[test]
fn a_path_that_is_no_text_and_a_file_not_read_whole_stay_grounds() {
    let base = with(&SHOP, "ordy.toml", OWN);
    let policy = table(&[(
        "inert",
        entries(&[&[
            ("change", Value::List(vec![text("//docs"), text("//shop")])),
            ("why", text("Prose.")),
        ]]),
    )]);
    let odd = TreePath::new(b"docs/\xff.md".to_vec()).unwrap();
    let working = tree(Revision::Working, &base).with_file(odd, "x").unwrap();

    let escaped = engine_of(working, history(&base, &base), projects(&[(OWN, &policy)]))
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();
    let broken = asked(
        &base,
        &with(&base, "shop/rates.py", "def (\n"),
        projects(&[(OWN, &policy)]),
    )
    .unwrap();

    let unread = Ground::Unread {
        paths: vec!["docs/\\xff.md".to_owned()],
    };
    assert_eq!(escaped.grounds.first(), Some(&unread));
    let unparsed = Ground::Unparsed {
        files: vec!["shop/rates.py".to_owned()],
    };
    assert!(broken.grounds.contains(&unparsed), "{:?}", broken.grounds);
}

/// A policy in `[tool.ordy]` of the top's `pyproject.toml` is read as one in `ordy.toml` is.
///
/// Scenario: a `pyproject.toml` whose `[tool.ordy.impact]` owes `tests/test_alone.py` on every change; the change edits `shop/rates.py`.
///
/// Expected behavior:
/// - `tests/test_alone.py` is owed by the stage, beside `tests/test_orders.py` by its chain.
#[test]
fn a_policy_in_the_project_s_file_is_read() {
    let project = "[tool.ordy.impact]\n";
    let base = with(&SHOP, "pyproject.toml", project);
    let head = with(&base, "shop/rates.py", "RATE = 2\n");
    let policy = table(&[(
        "owes",
        entries(&[&[
            ("tests", text("//tests/test_alone.py")),
            ("why", text("It reads everything.")),
        ]]),
    )]);
    let read = MemoryProjects::new()
        .with_keys(
            project.as_bytes(),
            &["tool", "ordy"],
            Ok(Some(vec!["impact".to_owned()])),
        )
        .with_keys(
            project.as_bytes(),
            &["tool", "ordy", "impact"],
            Ok(Some(vec!["owes".to_owned()])),
        )
        .with_table(project.as_bytes(), &["tool", "ordy", "impact"], policy);

    let impacted = asked(&base, &head, read).unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[
            ("tests/test_alone.py", "stage It reads everything."),
            ("tests/test_orders.py", "2 shop/rates.py")
        ])
    );
}
