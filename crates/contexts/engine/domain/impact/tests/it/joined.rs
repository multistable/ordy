// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a recording joins to the walk past the uses of a touched file: the run's loads followed past a file that may load any file, a folder that the change adds or removes, a file that a test reaches only by a recorded load, and a test that the recording does not name (2.9 and 3.2 of `docs/spec/impact.md`).

use graph::Certainty;
use ordy_impact::{Actor, Reason, Start, Touch};

use crate::asked::{
    Asked, frozen, reasons, recorded, recording, selected, selected_beside, touched,
};

/// The run's loads are followed to the starts before any file that may load any file, so that such a file never hides the chain that the recording shows; a run's load that reaches only such a file gives no path.
///
/// Scenario: `shop/plugin.py` may load any file, by a call whose module it does not name; `tests/test_b.py` imports `shop/helpers.py`, and `tests/test_a.py` and `tests/test_c.py` import nothing; a recording that names the three tests, in which the run as a whole loaded `shop/plugin.py`, and in one of its two forms the file `shop/plugin.py` loaded `shop/helpers.py`; the change edits `shop/helpers.py`.
///
/// Expected behavior:
/// - where the plugin loaded the helpers, the run touched `shop/helpers.py`, though the plugin is itself a file that may load any file;
/// - where it did not, the run's load reaches only such a file, and the run touched nothing;
/// - in both, `tests/test_b.py` alone is owed, by its edge.
#[test]
fn the_run_s_loads_are_followed_past_a_file_that_may_load_any_file() {
    let paths = [
        "shop/helpers.py",
        "shop/plugin.py",
        "tests/test_a.py",
        "tests/test_b.py",
        "tests/test_c.py",
    ];
    let graph = frozen(&paths, &[("tests/test_b.py", "shop/helpers.py")]);
    let actors = || {
        let tests = paths
            .iter()
            .skip(2)
            .map(|test| Actor::Test((*test).to_owned()));
        let others = [Actor::Run, Actor::File("shop/plugin.py".to_owned())];
        tests.chain(others).collect::<Vec<Actor>>()
    };
    let asked = Asked {
        graph: &graph,
        touched: &["shop/helpers.py"],
        touches: &[("shop/helpers.py", Touch::Edited)],
        held: &[],
    };
    let ask = |used: &[(&str, [&[u32]; 4])]| {
        let selection = selected_beside(&asked, &recording(actors(), used), &["shop/plugin.py"]);
        let owed: Vec<String> = selection
            .tests
            .iter()
            .map(|test| test.path.clone())
            .collect();
        (owed, selection.ran)
    };

    let loaded = ask(&[
        ("shop/helpers.py", [&[], &[4], &[], &[]]),
        ("shop/plugin.py", [&[], &[3], &[], &[]]),
    ]);
    let alone = ask(&[("shop/plugin.py", [&[], &[3], &[], &[]])]);

    let test_b = vec!["tests/test_b.py".to_owned()];
    assert_eq!(loaded, (test_b.clone(), vec!["shop/helpers.py".to_owned()]));
    assert_eq!(alone, (test_b, Vec::new()));
}

/// A folder that the change adds or removes, the side that lacks it holding no folder of its path, is touched for each use of it, as a path added or removed is.
///
/// Scenario: a recording in which `tests/test_alone.py` checked `data/sub`, `tests/test_orders.py` listed `data`, and `tests/test_t.py` checked `shop/extra`; one change removes `data/sub/a.json`, the head holding `data` and not `data/sub`; another adds `shop/extra/rates.yaml`, the base holding `shop` and not `shop/extra`.
///
/// Expected behavior:
/// - the removal owes `tests/test_alone.py` by its check of `data/sub`, and `tests/test_orders.py` by its list of `data`;
/// - the addition owes `tests/test_t.py` by its check of `shop/extra`.
#[test]
fn a_folder_that_the_change_adds_or_removes_is_touched_for_each_use() {
    let tests = [
        "tests/test_alone.py",
        "tests/test_orders.py",
        "tests/test_t.py",
    ];
    let graph = frozen(&tests, &[]);
    let actors = tests
        .iter()
        .map(|test| Actor::Test((*test).to_owned()))
        .collect();
    let recording = recording(
        actors,
        &[
            ("data", [&[], &[], &[1], &[]]),
            ("data/sub", [&[], &[], &[], &[0]]),
            ("shop/extra", [&[], &[], &[], &[2]]),
        ],
    );
    let ask = |path: &str, touch: Touch, held: &[&str]| {
        let touches = [(path, touch)];
        let asked = Asked {
            graph: &graph,
            touched: &[],
            touches: &touches,
            held,
        };
        let selection = selected(&asked, &recording);
        let owed: Vec<(String, Reason)> = reasons(&selection)
            .into_iter()
            .map(|(path, reason)| (path.to_owned(), reason.clone()))
            .collect();
        owed
    };

    let removed = ask("data/sub/a.json", Touch::Removed, &["data"]);
    let added = ask("shop/extra/rates.yaml", Touch::Added, &["shop"]);

    let listed = recorded(1, Start::Listed("data".to_owned()));
    assert_eq!(
        removed,
        [
            (
                "tests/test_alone.py".to_owned(),
                recorded(1, touched("data/sub"))
            ),
            ("tests/test_orders.py".to_owned(), listed),
        ]
    );
    assert_eq!(
        added,
        [(
            "tests/test_t.py".to_owned(),
            recorded(1, touched("shop/extra"))
        )]
    );
}

/// A file that a test reaches only by a load that the recording shows owes that test, and so explains the path that it used.
///
/// Scenario: `tests/test_a.py` and `tests/test_b.py`, which nothing joins to `shop/helper.py`; a recording that names both, in which `tests/test_a.py` loaded `shop/helper.py`, and the file `shop/helper.py` opened `data.json`; the change edits `data.json`.
///
/// Expected behavior:
/// - `tests/test_a.py` is owed by the recording, by two hops, its load then the file's use;
/// - `data.json` is explained, and so is no ground `unread`.
#[test]
fn a_file_that_a_test_reaches_by_a_recorded_load_explains_its_use() {
    let paths = ["shop/helper.py", "tests/test_a.py", "tests/test_b.py"];
    let graph = frozen(&paths, &[]);
    let actors = vec![
        Actor::Test("tests/test_a.py".to_owned()),
        Actor::Test("tests/test_b.py".to_owned()),
        Actor::File("shop/helper.py".to_owned()),
    ];
    let recording = recording(
        actors,
        &[
            ("data.json", [&[2], &[], &[], &[]]),
            ("shop/helper.py", [&[], &[0], &[], &[]]),
        ],
    );
    let asked = Asked {
        graph: &graph,
        touched: &[],
        touches: &[("data.json", Touch::Edited)],
        held: &[],
    };

    let selection = selected(&asked, &recording);

    assert_eq!(
        reasons(&selection),
        [("tests/test_a.py", &recorded(2, touched("data.json")))]
    );
    assert_eq!(selection.unexplained, Vec::<String>::new());
}

/// A test of the head that the recording does not name is owed, by `unrecorded`, where no other reason owes it, and counts as its own cause.
///
/// Scenario: `tests/test_c.py` imports `shop/rates.py`; a recording made before `tests/test_new.py` and `tests/test_c.py` were written, which names `tests/test_a.py` and `tests/test_b.py`, and in which `tests/test_a.py` opened `data.json`; the change edits `data.json` and `shop/rates.py`.
///
/// Expected behavior:
/// - `tests/test_a.py` is owed by the recording, and `tests/test_b.py`, which it names and which used nothing touched, is not;
/// - `tests/test_c.py`, which it does not name, is owed by its edge, the reason before `unrecorded`;
/// - `tests/test_new.py`, which it does not name and nothing else owes, is owed by `unrecorded`, its own cause.
#[test]
fn a_test_that_the_recording_does_not_name_is_owed() {
    let paths = [
        "shop/rates.py",
        "tests/test_a.py",
        "tests/test_b.py",
        "tests/test_c.py",
        "tests/test_new.py",
    ];
    let graph = frozen(&paths, &[("tests/test_c.py", "shop/rates.py")]);
    let actors = vec![
        Actor::Test("tests/test_a.py".to_owned()),
        Actor::Test("tests/test_b.py".to_owned()),
    ];
    let recording = recording(actors, &[("data.json", [&[0], &[], &[], &[]])]);
    let asked = Asked {
        graph: &graph,
        touched: &["shop/rates.py"],
        touches: &[
            ("data.json", Touch::Edited),
            ("shop/rates.py", Touch::Edited),
        ],
        held: &[],
    };

    let selection = selected(&asked, &recording);

    let reached = Reason::Reached {
        certainty: Certainty::Certain,
        hops: 1,
        start: touched("shop/rates.py"),
    };
    assert_eq!(
        reasons(&selection),
        [
            ("tests/test_a.py", &recorded(1, touched("data.json"))),
            ("tests/test_c.py", &reached),
            ("tests/test_new.py", &Reason::Unrecorded),
        ]
    );
    let new = selection
        .causes
        .iter()
        .find(|cause| cause.start == "tests/test_new.py");
    assert_eq!(new.map(|cause| cause.tests), Some(1));
}
