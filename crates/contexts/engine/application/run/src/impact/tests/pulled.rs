// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that a profile names as not worked out, each with the tests that reach its file, held to the tests that a change owes for them; and the declarations that settle such a call (2.7 of `docs/spec/impact.md`; section 12 of `docs/spec/profile.md`; 2.86 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use impact::{Actor, Ran, Recorded, Recording};
use ports::{MemoryProjects, Revision};

use super::recorded::asked_of;
use super::{SHOP, asked, owed, with};
use crate::check::tests::{FOLDER, engine, history, tree};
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

/// Returns each ground of the change of `base` into `head`, and each test that it owes with why, given a recording of a whole run at the base an hour old that names each test of `base` and no use.
fn after_a_whole_run(base: &[(&str, &str)], head: &[(&str, &str)]) -> Vec<String> {
    let test = |path: &&str| path.contains("tests/test_");
    let tests = base.iter().map(|(path, _)| *path).filter(test);
    let recorded = Recorded {
        name: "r1".to_owned(),
        revision: "c0".to_owned(),
        ran: Ran::Whole,
        actors: tests.map(|path| Actor::Test(path.to_owned())).collect(),
    };
    let whole = Recording::new(recorded, []);
    let working = tree(Revision::Working, head);
    let impacted = asked_of(base, working, 1, Some(Ok(whole)));
    let grounds = impacted.grounds.iter().map(|ground| format!("{ground:?}"));
    let owed = owed(&impacted).into_iter();
    grounds
        .chain(owed.map(|(test, why)| format!("{test} {why}")))
        .collect()
}

/// A declaration that holds a missing name, or a text that is no dotted name, leaves the call on its line not worked out, so that a fresh whole recording leaves out no test that reaches it; one that lists nothing, or whose names each give a module or name an outside package, settles it.
///
/// Scenario: in the shop, beside three tests that load nothing, `tests/test_alone.py` loads a module by a name that it makes as it runs, on line 3, beside a declaration of loads; the change edits `shop/rates.py`, and a recording of a whole run an hour before the base names the five tests. The members are eight declarations: `shop.rate`, a slip for `shop.rates`; `<module>`, the hint's placeholder pasted as it stands; `shop..rates`; `shop, shop.rate`, whose first name gives a package; and then no name, `yaml`, an outside package, `shop.orders` and `shop.rates`.
///
/// Expected behavior:
/// - each answer is narrowed, with no ground, and owes `tests/test_orders.py`, which reaches the file edited;
/// - under each of the first four `tests/test_alone.py` is owed too, possibly, by its call on line 3;
/// - under no name and `yaml` it is not owed; under `shop.orders` and `shop.rates` it is owed by its chain to the file edited.
#[test]
fn a_declaration_that_holds_a_missing_name_leaves_its_call_not_worked_out() {
    let owed_under = |names: &str| {
        let call = format!(
            "import importlib\n\nloaded = importlib.import_module(name())  # ordy: loads({names})\n"
        );
        let mut base = with(&SHOP, "tests/test_alone.py", &call);
        base.extend(["tests/test_a.py", "tests/test_b.py", "tests/test_c.py"].map(|it| (it, "")));
        let head = with(&base, "shop/rates.py", "RATE = 2\n");
        after_a_whole_run(&base, &head)
    };
    let orders = "tests/test_orders.py 2 shop/rates.py";
    let by_its_call =
        "tests/test_alone.py possible 0 unresolved tests/test_alone.py:3 importlib.import_module";

    for slip in ["shop.rate", "<module>", "shop..rates", "shop, shop.rate"] {
        assert_eq!(owed_under(slip), [by_its_call, orders], "{slip}");
    }
    for settled in ["", "yaml"] {
        assert_eq!(owed_under(settled), [orders], "{settled}");
    }
    let one = "tests/test_alone.py 1 shop/rates.py";
    assert_eq!(owed_under("shop.rates"), [one, orders]);
    let two = "tests/test_alone.py 2 shop/rates.py";
    assert_eq!(owed_under("shop.orders"), [two, orders]);
}

/// A declaration of a slip below a name that another folder of tests holds leaves its call not worked out, so that a fresh whole recording leaves out no test that reaches it.
///
/// Scenario: `tests` and `other/tests` hold a `conftest.py` each and no `__init__.py`; `other/tests` holds `shared.py` and the package `kit`, which holds `part.py`. `tests/test_alone.py` loads a module by a name that it makes as it runs, on line 3, beside a declaration of loads, and three tests load nothing; a recording of a whole run an hour before the base names the four. The members are a file that the change edits and the declaration: `other/tests/shared.py` under `shared.tpyo`, and `other/tests/kit/part.py` under `kit.prt`; and, for each right name, the file that it does not name: `other/tests/kit/part.py` under `shared`, and `other/tests/shared.py` under `kit.part`.
///
/// Expected behavior:
/// - each answer has no ground and owes no test but `tests/test_alone.py`;
/// - under each slip it is owed for its call on line 3; under each right name it is not owed, its call settled on a file that the change leaves alone.
#[test]
fn a_slip_below_a_name_that_another_folder_of_tests_holds_leaves_its_call_not_worked_out() {
    let owed_under = |edited: &str, name: &str| {
        let call = format!(
            "import importlib\n\nloaded = importlib.import_module(name())  # ordy: loads({name})\n"
        );
        let base = [
            ("tests/conftest.py", ""),
            ("tests/test_alone.py", call.as_str()),
            ("tests/test_a.py", ""),
            ("tests/test_b.py", ""),
            ("other/tests/conftest.py", ""),
            ("other/tests/shared.py", "SHARED = 1\n"),
            ("other/tests/kit/__init__.py", ""),
            ("other/tests/kit/part.py", "PART = 1\n"),
            ("other/tests/test_c.py", ""),
        ];
        let head = with(&base, edited, "EDITED = 2\n");
        after_a_whole_run(&base, &head)
    };
    let (shared, part) = ("other/tests/shared.py", "other/tests/kit/part.py");

    let slips = [
        owed_under(shared, "shared.tpyo"),
        owed_under(part, "kit.prt"),
    ];
    let right = [owed_under(part, "shared"), owed_under(shared, "kit.part")];

    let by_its_call =
        "tests/test_alone.py possible 0 unresolved tests/test_alone.py:3 importlib.import_module";
    assert_eq!(slips, [[by_its_call], [by_its_call]]);
    assert_eq!(right, [Vec::<String>::new(), Vec::new()]);
}

/// A declaration of a slip below a package that stands beside `src` leaves its call not worked out, whether the tests' folder is its own basedir or a package whose basedir is the project's folder; the name spelled right settles it.
///
/// Scenario: the project's inferred roots are its folder and `src`, which holds the package `shop`; the package `lib`, beside `src`, holds `thing.py`. `tests/test_alone.py` loads a module by a name that it makes as it runs, on line 3, beside a declaration of loads, and two tests load nothing; a recording of a whole run an hour before the base names the three. The members are the declaration with the file that the change edits: `lib.tpyo` with `lib/thing.py`, and `lib.thing` with `src/shop/rates.py`, which it does not name; each with `tests` holding no `__init__.py` and holding one.
///
/// Expected behavior:
/// - each answer has no ground and owes no test but `tests/test_alone.py`;
/// - under `lib.tpyo` it is owed for its call on line 3, and under `lib.thing` it is not owed, its call settled on `lib/thing.py`, which the change leaves alone, either way.
#[test]
fn a_slip_below_a_package_beside_src_leaves_its_call_not_worked_out() {
    let owed_under = |(edited, name): (&str, &str), package: bool| {
        let call = format!(
            "import importlib\n\nloaded = importlib.import_module(name())  # ordy: loads({name})\n"
        );
        let mut base = vec![
            ("src/shop/__init__.py", ""),
            ("src/shop/rates.py", "RATE = 1\n"),
            ("lib/__init__.py", ""),
            ("lib/thing.py", "THING = 1\n"),
            ("tests/test_alone.py", call.as_str()),
            ("tests/test_a.py", ""),
            ("tests/test_b.py", ""),
        ];
        base.extend(package.then_some(("tests/__init__.py", "")));
        let head = with(&base, edited, "EDITED = 2\n");
        after_a_whole_run(&base, &head)
    };
    let (slip, right) = (
        ("lib/thing.py", "lib.tpyo"),
        ("src/shop/rates.py", "lib.thing"),
    );

    let slips = [owed_under(slip, false), owed_under(slip, true)];
    let right = [owed_under(right, false), owed_under(right, true)];

    let by_its_call =
        "tests/test_alone.py possible 0 unresolved tests/test_alone.py:3 importlib.import_module";
    assert_eq!(slips, [[by_its_call], [by_its_call]]);
    assert_eq!(right, [Vec::<String>::new(), Vec::new()]);
}
