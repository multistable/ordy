// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests owed for a load alone, with the calls of each file that holds them (3.8 of `docs/spec/impact.md`).

use super::super::{SHOP, asked, with};
use super::plugged::{PLUGINS, plugged};
use crate::impact::{Widened, Widening};

/// The files that hold the tests owed for a load alone are named with their calls, one that is not read whole with none, and what is left after each counts a test that reaches two of them until both are settled.
///
/// Scenario: `shop/plugins.py` loads a module whose name it makes as it runs, on line 3, and `shop/legacy.py` does not read as Python; `tests/test_plugins.py` loads the first, `tests/test_both.py` both. One change edits `docs.md`; another edits `shop/plugins.py` too, by a second such call on line 4.
///
/// Expected behavior:
/// - of the first, two tests are owed for a load alone, `shop/plugins.py` holds both, by its one call, and one is left after it, and `shop/legacy.py` holds one, with no calls named, after which none is left; the count falls as far by the first file as by the second, so that one is named;
/// - of the second, `tests/test_plugins.py` and `tests/test_both.py` reach what the change edits, so that no test is owed for a load alone.
#[test]
fn a_file_that_holds_tests_is_named_with_its_calls_or_as_one_not_read_whole() {
    let base = with(&plugged(), "shop/legacy.py", "def (\n");
    let base = with(&base, "docs.md", "One.\n");
    let base = with(
        &base,
        "tests/test_both.py",
        "import shop.legacy\nimport shop.plugins\n",
    );
    let elsewhere = with(&base, "docs.md", "Two.\n");
    let twice = format!("{PLUGINS}{}", "again = importlib.import_module(name())\n");
    let edited = with(&elsewhere, "shop/plugins.py", &twice);

    let held = asked(&base, &elsewhere, None).widened;
    let none = asked(&base, &edited, None).widened;

    let call = ("importlib.import_module", 3);
    let line = std::num::NonZeroU32::new(call.1).unwrap();
    assert_eq!(
        held,
        Some(Widened {
            tests: 2,
            files: vec![
                Widening {
                    path: "shop/plugins.py".to_owned(),
                    calls: Some(vec![(line, call.0.to_owned())]),
                    tests: 2,
                    left: 1,
                },
                Widening {
                    path: "shop/legacy.py".to_owned(),
                    calls: None,
                    tests: 1,
                    left: 0,
                },
            ],
            falls: 1,
        })
    );
    assert_eq!(none, None);
}

/// The calls of a file stand in the order of their lines, whatever each calls.
///
/// Scenario: `shop/plugins.py` loads modules whose names it makes as it runs, by `importlib.import_module` on line 3, by `__import__` on line 4 and by `importlib.import_module` on line 5; `tests/test_plugins.py` loads it, and the change edits `shop/rates.py`.
///
/// Expected behavior:
/// - `shop/plugins.py` is named with its three calls, those of lines 3, 4 and 5.
#[test]
fn the_calls_of_a_file_stand_in_the_order_of_their_lines() {
    let thrice =
        format!("{PLUGINS}other = __import__(name())\nagain = importlib.import_module(name())\n");
    let base = with(&plugged(), "shop/plugins.py", &thrice);
    let head = with(&base, "shop/rates.py", "RATE = 2\n");

    let answer = asked(&base, &head, None).widened.unwrap();

    let calls = answer.files[0].calls.as_deref().unwrap();
    let by_line: Vec<_> = calls
        .iter()
        .map(|(line, name)| (line.get(), name.as_str()))
        .collect();
    assert_eq!(
        by_line,
        [
            (3, "importlib.import_module"),
            (4, "__import__"),
            (5, "importlib.import_module"),
        ]
    );
}

/// A change that no file that may load any file holds a test of says nothing of such files, one that no test reaches among them.
///
/// Scenario: `shop/plugins.py` may load any file and no test reaches it; the change edits `shop/rates.py`.
///
/// Expected behavior:
/// - no test is owed for a load alone, and no file is named.
#[test]
fn a_file_that_no_test_reaches_is_not_named() {
    let base = with(&SHOP, "shop/plugins.py", PLUGINS);
    let head = with(&base, "shop/rates.py", "RATE = 2\n");

    assert_eq!(asked(&base, &head, None).widened, None);
}
