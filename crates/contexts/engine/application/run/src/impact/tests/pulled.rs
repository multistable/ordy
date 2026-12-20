// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that a profile names as not worked out, each with the tests that reach its file, held to the tests that a change owes for them (2.7 of `docs/spec/impact.md`; section 12 of `docs/spec/profile.md`).

use std::collections::BTreeSet;

use ports::MemoryProjects;

use super::{SHOP, asked, owed, with};
use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine};

/// Each call not worked out is named with how many tests reach its file, a test that reaches two such files counted for each, and together they are the tests that a change that leaves them alone owes for them.
///
/// Scenario: beside `SHOP`, `shop/plugins.py` loads a module by a name that it makes as it runs, on line 3, and `shop/tasks.py` loads `shop.plugins` and another such module, on line 4; `tests/test_plugins.py` loads `shop.plugins` and `tests/test_tasks.py` loads `shop.tasks`; and `shop/legacy.py`, which declares the encoding `latin-1` and so is not admitted, is loaded by `tests/test_legacy.py`. The profile of the head is asked, and the change that adds `shop/unused.py`, which nothing loads, is asked of the same head.
///
/// Expected behavior:
/// - the profile names the call of `shop/plugins.py` with 2 tests, `test_plugins.py` and `test_tasks.py`, and that of `shop/tasks.py` with 1, `test_tasks.py`, in the order of their paths;
/// - the change owes `test_plugins.py` and `test_tasks.py` for the calls not worked out, and no other test for them: the tests that reach the calls' files, together, of which the counts count `test_tasks.py` twice;
/// - beside them it owes `test_legacy.py`, for the file not admitted that it reaches, and no other test.
#[test]
fn each_call_not_worked_out_is_named_with_the_tests_that_every_change_owes_for_it() {
    let base = with(
        &SHOP,
        "shop/plugins.py",
        "import importlib\n\nloaded = importlib.import_module(name())\n",
    );
    let base = with(
        &base,
        "shop/tasks.py",
        "import importlib\nimport shop.plugins\n\nloaded = importlib.import_module(name())\n",
    );
    let base = with(&base, "tests/test_plugins.py", "import shop.plugins\n");
    let base = with(&base, "tests/test_tasks.py", "import shop.tasks\n");
    let base = with(
        &base,
        "shop/legacy.py",
        "# -*- coding: latin-1 -*-\nimport shop.rates\n",
    );
    let base = with(&base, "tests/test_legacy.py", "import shop.legacy\n");
    let head = with(&base, "shop/unused.py", "UNUSED = 1\n");

    let profile = engine(&head, history(&base, &head), MemoryProjects::new())
        .profile(&Asked::at(FOLDER))
        .unwrap();
    let impacted = asked(&base, &head, None);

    let named: Vec<(&str, u32, &str, u64)> = profile
        .unresolved()
        .iter()
        .map(|call| {
            let line = call.line.get();
            (call.path.as_str(), line, call.called.as_str(), call.tests)
        })
        .collect();
    let call = "importlib.import_module";
    assert_eq!(
        named,
        [
            ("shop/plugins.py", 3, call, 2),
            ("shop/tasks.py", 4, call, 1)
        ]
    );
    let owed = owed(&impacted);
    let for_calls: BTreeSet<&str> = owed
        .iter()
        .filter(|(_, why)| why.contains("unresolved"))
        .map(|(test, _)| *test)
        .collect();
    let beside: Vec<&str> = owed
        .iter()
        .filter(|(_, why)| !why.contains("unresolved"))
        .map(|(test, _)| *test)
        .collect();
    assert_eq!(
        for_calls,
        BTreeSet::from(["tests/test_plugins.py", "tests/test_tasks.py"])
    );
    assert_eq!(beside, ["tests/test_legacy.py"]);
}
