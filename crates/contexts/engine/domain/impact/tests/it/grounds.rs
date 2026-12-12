// SPDX-License-Identifier: MIT OR Apache-2.0
//! What runs every test whatever the graph says, as data: the default inputs of each group, the ceiling and how long a recording stays fresh (3.2, 3.6 and 6.6 of `docs/spec/impact.md`).

use ordy_impact::{CEILING, FRESH_FOR, Group, fresh, group, passes};

/// Each default input is in its group in any folder, a name with `*` matching any text and a run of folders every path beneath it, and a path of none is in no group.
///
/// Scenario: paths at the top and beneath folders: lock files, the toolchain's files, the tests' settings and CI's files of each group, and paths that are like them and are none: a requirements file that is no text file, the lock file's name inside another, a file of `.github` outside its two folders, and the documentation of a project.
///
/// Expected behavior:
/// - each of the first is in its group;
/// - none of the others is in a group.
#[test]
fn each_default_input_is_in_its_group_in_any_folder() {
    let held = [
        ("uv.lock", Group::Lock),
        ("api/poetry.lock", Group::Lock),
        ("requirements.txt", Group::Lock),
        ("deps/requirements-dev.txt", Group::Lock),
        ("pylock.toml", Group::Lock),
        ("pylock.dev.toml", Group::Lock),
        ("constraints.txt", Group::Lock),
        ("pyproject.toml", Group::Toolchain),
        ("libs/a/setup.cfg", Group::Toolchain),
        (".python-version", Group::Toolchain),
        ("mise.toml", Group::Toolchain),
        ("pytest.ini", Group::Tests),
        ("sub/tox.ini", Group::Tests),
        ("noxfile.py", Group::Tests),
        (".github/workflows/ci.yml", Group::Ci),
        ("apps/web/.github/actions/setup/action.yml", Group::Ci),
        (".gitlab-ci.yml", Group::Ci),
        (".circleci/config.yml", Group::Ci),
        ("Jenkinsfile", Group::Ci),
    ];
    let none = [
        "requirements/base.in",
        "uv.lock.bak",
        "docs/my-uv.lock",
        ".github/dependabot.yml",
        "docs/pyproject.md",
        "workflows/ci.yml",
    ];

    let grouped: Vec<Option<Group>> = held.iter().map(|(path, _)| group(path)).collect();
    let ungrouped: Vec<Option<Group>> = none.iter().map(|path| group(path)).collect();

    let expected: Vec<Option<Group>> = held.iter().map(|(_, group)| Some(*group)).collect();
    assert_eq!(grouped, expected);
    assert_eq!(ungrouped, [None; 6]);
    assert_eq!(Group::Ci.name(), "ci");
}

/// A selection passes the ceiling where it owes more than half of the suite, and a recording is fresh for a base made at most 72 hours after it.
///
/// Scenario: selections of 3 and of 4 tests of a suite of 6, of none of none, and of one of none; recordings made at 0 for bases made 72 hours after, one second later, and before them.
///
/// Expected behavior:
/// - 4 of 6 and 1 of 0 pass, and 3 of 6 and none of none do not;
/// - a base 72 hours after its recording is fresh, one a second later is not, and one made before it is.
#[test]
fn a_selection_passes_the_ceiling_past_half_the_suite_and_a_recording_stays_fresh_72_hours() {
    let passed = [(3, 6), (4, 6), (0, 0), (1, 0)].map(|(owed, suite)| passes(owed, suite, CEILING));
    let freshness = [(0, FRESH_FOR), (0, FRESH_FOR + 1), (10, 5)]
        .map(|(made, base)| fresh(made, base, FRESH_FOR));

    assert_eq!(passed, [false, true, false, true]);
    assert_eq!(freshness, [true, false, true]);
    assert_eq!((CEILING, FRESH_FOR), ((1, 2), 259_200));
}
