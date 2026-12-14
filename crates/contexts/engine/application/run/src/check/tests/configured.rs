// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of a check at the top alone, read through a link as the tree reads one, its keys, its refusals, and the next action that the top's contracts allow (3.2 to 3.9 and 4.5 of `docs/spec/check.md`).

use declarations::{Entry, Table, Value};
use ports::{MemoryProjects, NoDocument, Revision, TreePath};

use super::{Checking, FOLDER, engine, engine_of, history, judged, tree};
use crate::Because;
use crate::check::{Configured, Judged, Unjudged};

/// A package of one file, beside which each test sets its configuration.
const CODE: [(&str, &str); 2] = [("shop/__init__.py", ""), ("shop/a.py", "x = 1\n")];

/// The bytes of a `pyproject.toml` with an empty `[tool.ordy]`.
const TABLE: &str = "[tool.ordy]\n";

/// The bytes of a `pyproject.toml` with no `[tool.ordy]`.
const PROJECT: &str = "[project]\nname = \"shop\"\n";

/// Returns the engine over `CODE` with `files` beside it in the working tree and both commits, whose projects' files `projects` reads.
fn with(files: &[(&'static str, &'static str)], projects: MemoryProjects) -> Checking {
    let mut code = CODE.to_vec();
    code.extend_from_slice(files);
    engine(&code, history(&code, &code), projects)
}

/// Returns the reader of projects that reads `document` at the top of the `ordy.toml` of `own` bytes, and the `pyproject.toml`s of `TABLE` and of `PROJECT` with an empty `[tool.ordy]`, and none.
fn projects(own: &str, document: Result<Option<Table>, NoDocument>) -> MemoryProjects {
    let empty = Ok(Some(Table::default()));
    MemoryProjects::new()
        .with_document(own.as_bytes(), &[], document)
        .with_document(TABLE.as_bytes(), &["tool", "ordy"], empty)
        .with_document(PROJECT.as_bytes(), &["tool", "ordy"], Ok(None))
}

/// Returns the table whose keys are `keys`, each with its line, and each of the value 1.
fn keyed_table(keys: &[(&str, u32)]) -> Table {
    Table {
        line: 1,
        entries: keys
            .iter()
            .map(|(key, line)| Entry {
                key: (*key).to_owned(),
                line: *line,
                value: Value::Whole(1),
            })
            .collect(),
    }
}

/// Returns the configuration that a check read.
fn read(judged: Result<Judged, Unjudged>) -> Result<Option<Configured>, Unjudged> {
    judged.map(|judged| judged.configuration)
}

/// The configuration is `ordy.toml` or the table `[tool.ordy]` of `pyproject.toml` at the top; an empty one is read and the default rules hold as with none.
///
/// Scenario: the top holds an empty `ordy.toml`; then a `pyproject.toml` with an empty `[tool.ordy]`; then one with no such table; then neither. The check is asked of each.
///
/// Expected behavior:
/// - `ordy.toml` is read, with no table, and `pyproject.toml` with the table `tool.ordy`;
/// - with no such table, and with neither file, no configuration is read;
/// - each judges the two default rules.
#[test]
fn the_configuration_is_one_file_at_the_top_and_an_empty_one_is_read() {
    let own = with(
        &[("ordy.toml", "")],
        projects("", Ok(Some(Table::default()))),
    );
    let table = with(&[("pyproject.toml", TABLE)], projects("", Ok(None)));
    let project = with(&[("pyproject.toml", PROJECT)], projects("", Ok(None)));
    let neither = with(&[], projects("", Ok(None)));

    let configured = |file: &str, table: Option<&str>| {
        Ok(Some(Configured {
            file: file.to_owned(),
            table: table.map(str::to_owned),
            declined: Vec::new(),
        }))
    };
    assert_eq!(read(judged(&own)), configured("ordy.toml", None));
    assert_eq!(
        read(judged(&table)),
        configured("pyproject.toml", Some("tool.ordy"))
    );
    assert_eq!(read(judged(&project)), Ok(None));
    assert_eq!(read(judged(&neither)), Ok(None));
    for engine in [own, table, project, neither] {
        assert_eq!(judged(&engine).unwrap().rules.len(), 2);
    }
}

/// Both files refuse the check `two_configurations`; a file that is no TOML refuses it `invalid_configuration`; a key that the configuration does not hold refuses it `unknown_key`, the first in the file's order, with its line and the key that it may be.
///
/// Scenario: the top holds `ordy.toml` and a `pyproject.toml` with `[tool.ordy]`; then an `ordy.toml` that is no TOML; then an `ordy.toml` whose keys are `forbit`, on line 1, and `base`; then a `[tool.ordy]` whose key is `units`, on line 2, with no `ordy.toml`.
///
/// Expected behavior:
/// - the first is refused as two configurations of the folder;
/// - the second as an invalid configuration, `ordy.toml`, with the reader's line and words;
/// - the third as an unknown key `forbit` of line 1 of `ordy.toml`, with `forbid` as the nearest, and the fourth as `units` of line 2 of `pyproject.toml`, a table that this version does not read, with `decline` as the nearest.
#[test]
fn two_files_a_file_that_is_no_toml_and_a_key_each_refuse_the_check() {
    let both = with(
        &[("ordy.toml", ""), ("pyproject.toml", TABLE)],
        projects("", Ok(Some(Table::default()))),
    );
    let broken = with(
        &[("ordy.toml", "[")],
        projects(
            "[",
            Err(NoDocument {
                line: 1,
                why: "expected a table".to_owned(),
            }),
        ),
    );
    let keyed = with(
        &[("ordy.toml", "forbit = 1\nbase = 1\n")],
        projects(
            "forbit = 1\nbase = 1\n",
            Ok(Some(keyed_table(&[("forbit", 1), ("base", 2)]))),
        ),
    );
    let under = "[tool.ordy]\nunits = 1\n";
    let tabled = with(
        &[("pyproject.toml", under)],
        MemoryProjects::new().with_document(
            under.as_bytes(),
            &["tool", "ordy"],
            Ok(Some(keyed_table(&[("units", 2)]))),
        ),
    );

    let unknown = |file: &str, (key, line): (&str, u32), nearest: &str| {
        Err(Unjudged::UnknownKey {
            file: file.to_owned(),
            key: key.to_owned(),
            nearest: nearest.to_owned(),
            line,
        })
    };
    assert_eq!(
        read(judged(&both)),
        Err(Unjudged::TwoConfigurations {
            folder: FOLDER.to_owned(),
        })
    );
    assert_eq!(
        read(judged(&broken)),
        Err(Unjudged::InvalidConfiguration {
            file: "ordy.toml".to_owned(),
            line: Some(1),
            why: Because::words("expected a table"),
        })
    );
    assert_eq!(
        read(judged(&keyed)),
        unknown("ordy.toml", ("forbit", 1), "forbid")
    );
    assert_eq!(
        read(judged(&tabled)),
        unknown("pyproject.toml", ("units", 2), "decline")
    );
}

/// A configuration that holds the table `impact`, the policy of selection, is read by the check; a key beside it is still refused, the nearest known key named.
///
/// Scenario: an `ordy.toml` whose one key is `impact`; then one whose keys are `rules` and `impact`, in that order.
///
/// Expected behavior:
/// - the first is read as `ordy.toml`, and the two default rules are judged;
/// - the second is refused as an unknown key `rules` of line 1, the nearest known key `decline`, the first of the top's keys at its distance.
#[test]
fn the_policy_s_table_is_read_and_a_key_beside_it_is_still_refused() {
    let (own, beside) = ("[impact]\n", "rules = 1\n[impact]\n");
    let read_by = |bytes: &str, keys: &[&str]| {
        let keys = keys.iter().map(|key| (*key).to_owned()).collect();
        projects(bytes, Ok(None))
            .with_keys(bytes.as_bytes(), &[], Ok(Some(keys)))
            .with_keys(bytes.as_bytes(), &["impact"], Ok(Some(Vec::new())))
    };
    let policed = with(&[("ordy.toml", own)], read_by(own, &["impact"]));
    let keyed = with(
        &[("ordy.toml", beside)],
        read_by(beside, &["rules", "impact"]),
    );

    let judged_policed = judged(&policed);

    assert_eq!(
        judged_policed
            .as_ref()
            .map(|judged| (judged.configuration.clone(), judged.rules.len())),
        Ok((
            Some(Configured {
                file: "ordy.toml".to_owned(),
                table: None,
                declined: Vec::new(),
            }),
            2
        ))
    );
    assert_eq!(
        read(judged(&keyed)),
        Err(Unjudged::UnknownKey {
            file: "ordy.toml".to_owned(),
            key: "rules".to_owned(),
            nearest: "decline".to_owned(),
            line: 1,
        })
    );
}

/// The check reads the policy as `impact` does: a suite or an `owes` whose `tests` names no test of the head is a finding of the declarations, which refuses it.
///
/// Scenario: an `ordy.toml` whose policy's `owes` names `//tests/nope.py`; then one whose suite does.
///
/// Expected behavior:
/// - each is refused as an invalid configuration of `ordy.toml`, saying which key names no test.
#[test]
fn a_policy_that_names_no_test_refuses_the_check() {
    let own = "[impact]\n";
    let policed = |table: ports::Tool| {
        let keys = table.keys().cloned().collect();
        let given = projects(own, Ok(None))
            .with_keys(own.as_bytes(), &[], Ok(Some(vec!["impact".to_owned()])))
            .with_keys(own.as_bytes(), &["impact"], Ok(Some(keys)))
            .with_table(own.as_bytes(), &["impact"], table);
        read(judged(&with(&[("ordy.toml", own)], given)))
    };
    let text = |text: &str| ports::Value::Text(text.to_owned());
    let entry = std::collections::BTreeMap::from([
        ("tests".to_owned(), text("//tests/nope.py")),
        ("why".to_owned(), text("It was removed.")),
    ]);
    let owes = std::collections::BTreeMap::from([(
        "owes".to_owned(),
        ports::Value::List(vec![ports::Value::Table(entry)]),
    )]);
    let suite = std::collections::BTreeMap::from([("suite".to_owned(), text("//tests/nope.py"))]);

    let (owing, chosen) = (policed(owes), policed(suite));

    let invalid = |why: &str| {
        Err(Unjudged::InvalidConfiguration {
            file: "ordy.toml".to_owned(),
            line: None,
            why: Because::words(why),
        })
    };
    assert_eq!(
        owing,
        invalid("`impact.owes[1].tests` names no test of the head")
    );
    assert_eq!(chosen, invalid("`impact.suite` names no test of the head"));
}

/// The settings that the links of the top's tests lead to.
const SETTINGS: [(&str, &str); 2] = [("settings/own.toml", ""), ("settings/project.toml", TABLE)];

/// Returns the engine over `CODE` and `SETTINGS`, in both commits and in the working tree, where the working tree holds beside them `files` and the links `links`, each a path and its target, and whose projects' files `projects` reads.
fn linked(files: &[(&str, &str)], links: &[(&str, &str)], projects: MemoryProjects) -> Checking {
    let code: Vec<(&str, &str)> = CODE.iter().chain(&SETTINGS).copied().collect();
    let mut working = code.clone();
    working.extend_from_slice(files);
    let working = links
        .iter()
        .fold(tree(Revision::Working, &working), |tree, (path, target)| {
            tree.with_link(TreePath::new(*path).unwrap(), *target)
                .unwrap()
        });
    engine_of(working, history(&code, &code), projects)
}

/// A configuration that is a link is read as the tree reads a link: through, to the file inside the tree that it leads to.
///
/// Scenario: the top's `ordy.toml` is a link to `settings/own.toml`, an empty file; then the top's `pyproject.toml` is a link to `settings/project.toml`, which holds an empty `[tool.ordy]`.
///
/// Expected behavior:
/// - the first reads `ordy.toml`, and the second `pyproject.toml` with the table `tool.ordy`, each by the bytes that its link leads to.
#[test]
fn a_configuration_that_is_a_link_inside_the_tree_is_read_through_it() {
    let own = linked(
        &[],
        &[("ordy.toml", "settings/own.toml")],
        projects("", Ok(Some(Table::default()))),
    );
    let project = linked(
        &[],
        &[("pyproject.toml", "settings/project.toml")],
        projects("", Ok(None)),
    );

    let configured = |file: &str, table: Option<&str>| {
        Ok(Some(Configured {
            file: file.to_owned(),
            table: table.map(str::to_owned),
            declined: Vec::new(),
        }))
    };
    assert_eq!(read(judged(&own)), configured("ordy.toml", None));
    assert_eq!(
        read(judged(&project)),
        configured("pyproject.toml", Some("tool.ordy"))
    );
}

/// A configuration that is a link the tree leaves out, or an `ordy.toml` that is a folder or a nested tree, refuses the check `invalid_configuration` with why; a `pyproject.toml` that is a folder holds no configuration.
///
/// Scenario: the top's `ordy.toml` is a link to `../outside.toml`, beyond the top; then a link to `settings/gone.toml`, which nothing stands at; then the top's `pyproject.toml` is such a link; then `ordy.toml` is a folder that holds `notes.txt`; then a nested tree; then `pyproject.toml` is a folder.
///
/// Expected behavior:
/// - the first is refused as a link of `ordy.toml` that leads outside the tree, and the second as one that leads to nothing; the third as one of `pyproject.toml` that leads to nothing;
/// - the folder `ordy.toml`, and the nested tree, are each refused as a folder, not a file;
/// - the folder `pyproject.toml` is no configuration, and the check reads none.
#[test]
fn a_configuration_that_is_a_link_left_out_or_a_folder_refuses_the_check() {
    let none = || projects("", Ok(None));
    let outside = linked(&[], &[("ordy.toml", "../outside.toml")], none());
    let dangling = linked(&[], &[("ordy.toml", "settings/gone.toml")], none());
    let project = linked(&[], &[("pyproject.toml", "settings/gone.toml")], none());
    let folder = linked(&[("ordy.toml/notes.txt", "")], &[], none());
    let code: Vec<(&str, &str)> = CODE.iter().chain(&SETTINGS).copied().collect();
    let working = tree(Revision::Working, &code).with_nested(TreePath::new("ordy.toml").unwrap());
    let nested = engine_of(working.unwrap(), history(&code, &code), none());
    let projects_folder = linked(&[("pyproject.toml/notes.txt", "")], &[], none());

    let invalid = |file: &str, why: &str| {
        Err(Unjudged::InvalidConfiguration {
            file: file.to_owned(),
            line: None,
            why: Because::words(why),
        })
    };
    assert_eq!(
        read(judged(&outside)),
        invalid(
            "ordy.toml",
            "`ordy.toml` is a link that leads outside the tree"
        )
    );
    assert_eq!(
        read(judged(&dangling)),
        invalid("ordy.toml", "`ordy.toml` is a link that leads to nothing")
    );
    assert_eq!(
        read(judged(&project)),
        invalid(
            "pyproject.toml",
            "`pyproject.toml` is a link that leads to nothing"
        )
    );
    assert_eq!(
        read(judged(&folder)),
        invalid("ordy.toml", "`ordy.toml` is a folder, not a file")
    );
    assert_eq!(
        read(judged(&nested)),
        invalid("ordy.toml", "`ordy.toml` is a folder, not a file")
    );
    assert_eq!(read(judged(&projects_folder)), Ok(None));
}

/// The check says whether the top holds import-linter's contracts, so that its next action may offer the compatible reading.
///
/// Scenario: the top holds `.importlinter` with its contracts' section; then it holds none.
///
/// Expected behavior:
/// - the first says that the top holds contracts, and the second that it holds none.
#[test]
fn the_check_says_whether_the_top_holds_import_linter_s_contracts() {
    let contracts = "[importlinter]\nroot_package = shop\n";
    let held = with(&[(".importlinter", contracts)], projects("", Ok(None)));
    let none = with(&[], projects("", Ok(None)));

    assert!(judged(&held).unwrap().contracts);
    assert!(!judged(&none).unwrap().contracts);
}
