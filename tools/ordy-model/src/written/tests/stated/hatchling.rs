// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of hatchling states of its roots by its `dev-mode-dirs`, and by its packages where it does not stand at the tree's top (1.26).

use super::super::super::{Reading, StatedRoot, TOP, Value, stated};
use super::{
    BUILD_PACKAGES, DEV_DIRS, Keyed, LIB, THREE, WHEEL, each_held, hatch, list, nothing, states,
    table, text, through, wheel,
};

/// A project of hatchling is rooted at its `dev-mode-dirs` where it gives them, in the order of their paths, and else above its build-level `packages` where the wheel's target names none.
///
/// Scenario: projects of `hatchling.build` at the tree's top, as hatchling 1.33.0 builds each in place: `dev-mode-dirs` of `b`, `c` and `a`; of `.` and `-x`; of `b`, `c` and `a` beside the wheel's `packages` naming `b/demo_pkg`; of `lib` beside the wheel's `packages` naming `data/assets`, which holds a JSON file alone; the build-level `packages` naming `lib/demo_pkg`; and both, the wheel's naming `src/demo_pkg`, a package under each.
///
/// Expected behavior:
/// - `dev-mode-dirs` state `a`, `b` and `c`; the top and then `-x`; `a`, `b` and `c`; and `lib`, whatever the wheel's `packages` say;
/// - the build-level `packages` state `lib`, judged by `lib/demo_pkg`, and the wheel's win over them, `src`, judged by `src/demo_pkg`.
#[test]
fn a_project_of_hatchling_is_rooted_at_its_dev_mode_dirs_and_else_above_its_build_s_packages() {
    let cases: [(Value, &[&str]); 6] = [
        (hatch(vec![(DEV_DIRS, list(&["b", "c", "a"]))]), THREE),
        (
            hatch(vec![(DEV_DIRS, list(&[".", "-x"]))]),
            &["demo_pkg/__init__.py", "-x/y.py"],
        ),
        (
            hatch(vec![
                (DEV_DIRS, list(&["b", "c", "a"])),
                (WHEEL, list(&["b/demo_pkg"])),
            ]),
            THREE,
        ),
        (
            hatch(vec![
                (DEV_DIRS, list(&["lib"])),
                (WHEEL, list(&["data/assets"])),
            ]),
            &["lib/demo_pkg/__init__.py", "data/assets/x.json"],
        ),
        (hatch(vec![(BUILD_PACKAGES, list(&["lib/demo_pkg"]))]), LIB),
        (
            hatch(vec![
                (BUILD_PACKAGES, list(&["lib/demo_pkg"])),
                (WHEEL, list(&["src/demo_pkg"])),
            ]),
            &["lib/demo_pkg/__init__.py", "src/demo_pkg/__init__.py"],
        ),
    ];

    let got = each_held(&cases);

    assert_eq!(
        got[0..4],
        [
            states(&["a", "b", "c"]),
            states(&[TOP, "-x"]),
            states(&["a", "b", "c"]),
            states(&["lib"]),
        ]
    );
    assert_eq!(
        got[4..6],
        [
            through(&[("lib", "lib/demo_pkg")], &["lib"], &[]),
            through(&[("src", "src/demo_pkg")], &["src"], &[]),
        ]
    );
}

/// A project of hatchling whose `dev-mode-dirs` name a folder is rooted at those folders whatever its other keys give, and one whose `dev-mode-dirs` name none is read by its packages.
///
/// Scenario: projects of `hatchling.build` at the tree's top, each with its package under `lib`, as hatchling 1.33.0 builds each in place, whose `dev-mode-dirs` are `lib` beside each of: the wheel's `packages` naming the empty text; a build-level `packages` that is a text; the wheel's `packages` naming `.`; the wheel's `sources`; the wheel's `only-include`; `dev-mode-exact`; and the build's `sources`; and whose `dev-mode-dirs` are empty, alone and beside the wheel's `packages` naming `lib/demo_pkg`.
///
/// Expected behavior:
/// - each of the seven beside `dev-mode-dirs` states `lib`, as the build puts it;
/// - the empty `dev-mode-dirs` alone state nothing, rooted at the top, inferred, and beside the wheel's `packages` state `lib`, judged by `lib/demo_pkg`.
#[test]
fn a_project_of_hatchling_with_dev_mode_dirs_is_rooted_there_whatever_else_its_file_states() {
    let beside = |keyed: Keyed<'static>| hatch(vec![(DEV_DIRS, list(&["lib"])), keyed]);
    let sources: &'static [&'static str] =
        &["tool", "hatch", "build", "targets", "wheel", "sources"];
    let only: &'static [&'static str] =
        &["tool", "hatch", "build", "targets", "wheel", "only-include"];
    let exact: &'static [&'static str] = &["tool", "hatch", "build", "dev-mode-exact"];
    let build_sources: &'static [&'static str] = &["tool", "hatch", "build", "sources"];
    let cases: [(Value, &[&str]); 9] = [
        (beside((WHEEL, list(&[""]))), LIB),
        (beside((BUILD_PACKAGES, text("x"))), LIB),
        (beside((WHEEL, list(&["."]))), LIB),
        (beside((sources, table(vec![("lib", text(""))]))), LIB),
        (beside((only, list(&["lib/demo_pkg"]))), LIB),
        (beside((exact, Value::Other)), LIB),
        (beside((build_sources, table(vec![("lib", text(""))]))), LIB),
        (hatch(vec![(DEV_DIRS, list(&[]))]), LIB),
        (
            hatch(vec![
                (DEV_DIRS, list(&[])),
                (WHEEL, list(&["lib/demo_pkg"])),
            ]),
            LIB,
        ),
    ];

    let got = each_held(&cases);

    assert_eq!(got[0..7], vec![states(&["lib"]); 7]);
    let packaged = through(&[("lib", "lib/demo_pkg")], &["lib"], &[]);
    assert_eq!(got[7..9], [nothing(&[TOP]), packaged]);
}

/// A project of hatchling that does not stand at the tree's top is rooted from its own folder.
///
/// Scenario: a project at `p`, of `hatchling.build`, its package `demo_pkg` in its folder and under `src`, whose wheel's `packages` name `.`, the project's folder; `demo_pkg`; and `src/demo_pkg`.
///
/// Expected behavior:
/// - the first states `p`, the project's folder, judged by itself; the second `p`, judged by `p/demo_pkg`; and the last `p/src`, judged by `p/src/demo_pkg`.
#[test]
fn a_project_of_hatchling_away_from_the_top_is_rooted_from_its_folder() {
    let paths = vec![
        "p/demo_pkg/__init__.py".to_owned(),
        "p/src/demo_pkg/__init__.py".to_owned(),
        "p/pyproject.toml".to_owned(),
    ];
    let reading = |names: &[&str]| {
        let file = hatch(vec![(WHEEL, list(names))]);
        stated("p", Some(&file), &paths, &[])
    };

    let readings = [
        reading(&["."]),
        reading(&["demo_pkg"]),
        reading(&["src/demo_pkg"]),
    ];

    let stating = |root: &str, judged: &str| {
        Reading::Roots(vec![StatedRoot::judged_by(root, judged).unwrap()])
    };
    assert_eq!(
        readings,
        [
            stating("p", "p"),
            stating("p", "p/demo_pkg"),
            stating("p/src", "p/src/demo_pkg"),
        ]
    );
}

/// A package of hatchling states the folder above it whatever stands at its path, and is the path judged for that folder: the folder is a root where the package holds a file of the codebase, and is dropped where it holds none, whatever else stands under the folder.
///
/// Scenario: projects of `hatchling.build` at the tree's top whose wheel's `packages` name a package that neither is nor holds a file of the codebase. Six name one that holds no file ending in `.py`, for which hatchling 1.33.0 puts no folder on the path when it builds the project in place: `lib/demo_pkg` and `data/assets`, which holds a JSON file alone; `lib/shop` and `nowhere/other`, where no folder `nowhere` stands; `data/assets` alone, beside `app.py` at the top; `data/assets`, beside `data/tool.py`; `lib/demo_pkg` and `src/demo`, where `src/demo_extra` stands and `src/demo` does not; and `lib/demo`, beside the package `lib/demo_pkg`. The seventh names `pkg`, which holds `pkg/.py` alone, a file named `.py` alone and so no file of the codebase (1.13), beside a package under `lib`.
///
/// Expected behavior:
/// - the first states `data` and then `lib`, each judged by its package, is rooted at `lib`, and drops `data`; the second states `lib` and then `nowhere`, is rooted at `lib`, and drops `nowhere`;
/// - the third states `data`, drops it, and is rooted at the top, inferred, and not passed over;
/// - the fourth states `data` and drops it, though `data/tool.py` stands under it: its package `data/assets` holds no file, and the project is rooted at the top, inferred;
/// - the fifth states `lib` and then `src`, is rooted at `lib`, and drops `src`, under which `src/demo_extra` stands; the sixth states `lib` and drops it, rooted at the top, inferred; and the seventh states the top, judged by `pkg`, and drops it, rooted at the top, inferred.
#[test]
fn a_package_of_hatchling_that_holds_no_python_file_states_the_folder_above_it() {
    let cases: [(Value, &[&str]); 7] = [
        (
            wheel(&["lib/demo_pkg", "data/assets"]),
            &["lib/demo_pkg/__init__.py", "data/assets/x.json"],
        ),
        (
            wheel(&["lib/shop", "nowhere/other"]),
            &["lib/shop/__init__.py", "lib/shop/cart.py"],
        ),
        (wheel(&["data/assets"]), &["data/assets/x.json", "app.py"]),
        (
            wheel(&["data/assets"]),
            &["data/assets/x.json", "data/tool.py"],
        ),
        (
            wheel(&["lib/demo_pkg", "src/demo"]),
            &["lib/demo_pkg/__init__.py", "src/demo_extra/__init__.py"],
        ),
        (wheel(&["lib/demo"]), LIB),
        (wheel(&["pkg"]), &["lib/demo_pkg/__init__.py", "pkg/.py"]),
    ];

    let got = each_held(&cases);

    let assets = ("data", "data/assets");
    assert_eq!(
        got[0..2],
        [
            through(&[assets, ("lib", "lib/demo_pkg")], &["lib"], &["data"]),
            through(
                &[("lib", "lib/shop"), ("nowhere", "nowhere/other")],
                &["lib"],
                &["nowhere"]
            ),
        ]
    );
    assert_eq!(got[2], through(&[assets], &[TOP], &["data"]));
    assert_eq!(got[3], through(&[assets], &[TOP], &["data"]));
    assert_eq!(
        got[4..7],
        [
            through(
                &[("lib", "lib/demo_pkg"), ("src", "src/demo")],
                &["lib"],
                &["src"]
            ),
            through(&[("lib", "lib/demo")], &[TOP], &["lib"]),
            through(&[(TOP, "pkg")], &[TOP], &[TOP]),
        ]
    );
}

/// A folder above several packages is stated with each of them, and is a root where any of them holds a file; where none does, it is dropped once for each.
///
/// Scenario: projects of `hatchling.build` at the tree's top whose wheel's `packages` name two packages under `lib`, `lib/empty` and `lib/shop`: one beside `lib/shop/__init__.py` alone; one beside `lib/empty/__init__.py` alone; and one beside `lib/other.py` alone, neither package holding a file.
///
/// Expected behavior:
/// - each states `lib` twice, judged by `lib/empty` and then by `lib/shop`;
/// - the first and the second are rooted at `lib`, once, and drop nothing: one package that holds a file is enough, whichever it is;
/// - the third drops `lib` twice, once for each package, and is rooted at the top, inferred.
#[test]
fn a_folder_above_several_packages_of_hatchling_is_a_root_where_any_of_them_holds_a_file() {
    let file = wheel(&["lib/shop", "lib/empty"]);
    let cases: [(Value, &[&str]); 3] = [
        (file.clone(), &["lib/shop/__init__.py"]),
        (file.clone(), &["lib/empty/__init__.py"]),
        (file, &["lib/other.py"]),
    ];

    let got = each_held(&cases);

    let both = [("lib", "lib/empty"), ("lib", "lib/shop")];
    assert_eq!(
        got,
        [
            through(&both, &["lib"], &[]),
            through(&both, &["lib"], &[]),
            through(&both, &[TOP], &["lib", "lib"]),
        ]
    );
}

/// A package whose path, once each part `..` is taken with the part before it, still begins with `..` leaves its project's folder and makes the file invalid (1.30); a path that climbs inside the folder and comes back is read (1.26).
///
/// Scenario: a project of `hatchling.build` at `team/api` is read six times, its wheel's `packages` naming in turn `..`, `../common`, `handlers/../../common`, `./../api2`, `handlers/..` and `handlers/../models`.
///
/// Expected behavior:
/// - each of the first four is invalid;
/// - `handlers/..` states `team/api`, judged by itself, and `handlers/../models` states it judged by `team/api/models`.
#[test]
fn a_package_of_hatchling_that_leaves_its_project_s_folder_makes_the_file_invalid() {
    let reading = |name: &str| stated("team/api", Some(&wheel(&[name])), &[], &[]);

    let above = ["..", "../common", "handlers/../../common", "./../api2"].map(reading);
    let (back, inside) = (reading("handlers/.."), reading("handlers/../models"));

    assert_eq!(above.to_vec(), vec![Reading::Invalid; 4]);
    assert_eq!(back, Reading::Roots(vec![StatedRoot::itself("team/api")]));
    assert_eq!(
        inside,
        Reading::Roots(vec![
            StatedRoot::judged_by("team/api", "team/api/models").unwrap()
        ])
    );
}

/// A package that leaves its project's folder and comes back into it by the folder's own name makes the file invalid (1.30): its path, once each part `..` is taken with the part before it, still begins with `..`.
///
/// Scenario: a project of `hatchling.build` at `team/api` is read, its wheel's `packages` naming `../api/models`, a path that stands under the project's folder once it is read from there.
///
/// Expected behavior:
/// - the file is invalid.
#[test]
fn a_package_that_leaves_its_project_s_folder_and_comes_back_by_its_name_is_invalid() {
    let reading = stated("team/api", Some(&wheel(&["../api/models"])), &[], &[]);

    assert_eq!(reading, Reading::Invalid);
}
