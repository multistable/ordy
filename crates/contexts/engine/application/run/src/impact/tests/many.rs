// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change that thousands of tests reach by long chains: what the published answer names of it, and how long its line is (3.1 and 4.2 of `docs/spec/impact.md`).

use ports::MemoryProjects;

use crate::check::tests::{FOLDER, engine, history};
use crate::engine::Asked;
use crate::impact::Asking;

/// How many tests the suite holds.
const TESTS: usize = 2000;

/// How many modules stand between a test and the module that the change edits.
const DEEP: usize = 150;

/// Returns the files of `tree`, each its path and its text.
fn lent(tree: &[(String, String)]) -> Vec<(&str, &str)> {
    let files = tree.iter();
    files
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect()
}

/// The answer about a change that thousands of tests reach by long chains is one short line: it names twenty tests and no chain but that of the one test asked about.
///
/// Scenario: 151 modules, each of which loads the next, the last of them edited by the change; and 2,000 test modules, each of which loads the first. The change is asked about with no test, and then with the last of the tests.
///
/// Expected behavior:
/// - asked with none, 2,000 tests are owed, each 151 hops from the edited module, which alone pulls them;
/// - 20 of them are named, in the order of their paths, and the answer says that it is cut; and 20 of those that it surely reaches, which are all;
/// - no test holds a chain, and the result is shorter than 8,000 bytes;
/// - asked about the last test, that one alone is named, with its 151 hops.
#[test]
fn a_change_that_thousands_of_tests_reach_is_one_short_line() {
    let mut base: Vec<(String, String)> = (0..DEEP)
        .map(|place| {
            let next = format!("import chain.m{}\n", place + 1);
            (format!("chain/m{place}.py"), next)
        })
        .collect();
    base.extend([
        ("chain/__init__.py".to_owned(), String::new()),
        (format!("chain/m{DEEP}.py"), "x = 1\n".to_owned()),
    ]);
    base.extend((0..TESTS).map(|place| {
        let path = format!("tests/test_{place:04}.py");
        (path, "import chain.m0\n".to_owned())
    }));
    let mut head = base.clone();
    head[DEEP + 1].1 = "x = 2\n".to_owned();
    let (base, head) = (lent(&base), lent(&head));
    let engine = engine(&head, history(&base, &head), MemoryProjects::new());
    let asked = |test| {
        crate::impact(
            &engine,
            &Asked::at(FOLDER),
            &Asking::of(None, test),
            "1.2.3",
        )
        .0
        .unwrap()
    };

    let whole = asked(None).impact;
    let one = asked(Some("tests/test_1999.py")).impact;

    let value = whole.value();
    assert_eq!(
        value["suite"].to_string(),
        r#"{"total":2000,"owed":2000,"certain":2000}"#
    );
    let first = &value["first"];
    assert_eq!(
        (&first["count"], &first["total"]),
        (&20.into(), &2000.into())
    );
    assert_eq!(
        value["causes"]["causes"].to_string(),
        r#"[{"end":"chain/m150.py","tests":2000}]"#
    );
    let tests = &value["tests"];
    assert_eq!(
        (&tests["count"], &tests["truncated"]),
        (&20.into(), &true.into())
    );
    assert_eq!(tests["tests"][19]["path"], "tests/test_0019.py");
    assert_eq!(tests["tests"][19]["length"], 151);
    let line = value.to_string();
    assert!(!line.contains("\"chain\""));
    assert!(line.len() < 8000, "{}", line.len());
    let one = one.value();
    assert_eq!(one["tests"]["total"], 1);
    assert_eq!(
        one["tests"]["tests"][0]["chain"].as_array().unwrap().len(),
        151
    );
}
