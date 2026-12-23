// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list by project against the other lists of the roots: what a reader refuses of the two together, whichever list is truncated, and the checks that stop at a truncated list (2.10 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use super::example::{planted, whole};
use super::projects::{inferred, project, projects, said, stated};
use crate::Profile;

/// What the reader says that it expected where a root that a project's file states is not held by that project.
pub(super) const HELD_USED: &str = "each root of `roots.used` that a project's `file` states, held by that project's `used` as it is written";
/// What it says where the roots dropped of one file are not the first of that file's project.
pub(super) const HELD_DROPPED: &str = "the roots of `roots.dropped` that name a project's `file`, in their order, as the first roots of that project's `dropped`";
/// What it says where a project passed over is not carried so by the project of its file.
pub(super) const HELD_PASSED: &str = "each project of `roots.passed_over` that names a project's `file`, with the `why` and the `detail` that this project carries";
/// What it says where a project counts more roots than the codebase has.
pub(super) const WITHIN: &str =
    "projects none of whose `used` counts more roots than `roots.used` counts";
/// What it says where the projects do not add up to the other lists' totals.
pub(super) const ADDS: &str = "projects that drop together as many roots as `roots.dropped` counts, of which as many carry `why` as `roots.passed_over` counts, and whose `used` count together as many roots as `roots.used` counts or more";
/// What it says where a flat list names the file of no project, the list naming every project.
const NAMED: &str = "a project for the `file` of each `stated` root of `roots.used`, of each root of `roots.dropped` and of each project of `roots.passed_over`, where the list names every project";
/// What it says where the roots of the codebase are not the projects' own, in the list's order.
pub(super) const FIRST: &str = "the roots of `roots.used` that are not `given` as the projects' own roots, taken in the list's order, each folder once, as the first project that has it writes it";

/// Returns `items`, a JSON list of 100 items at most, as a list of a profile that counts `total` items and names those under `key`.
pub(super) fn counting(key: &str, items: &[Value], total: usize) -> Value {
    json!({ "count": items.len(), "total": total, "truncated": total > items.len(), key: items })
}

/// Returns `count` roots, `<stem>000` onwards, each stated by `file`.
pub(super) fn run_of(stem: &str, count: usize, file: &str) -> Vec<Value> {
    (0..count)
        .map(|at| stated(&format!("{stem}{at:03}"), file))
        .collect()
}

/// Says that the list by project of `profile`, the example's, counts 150 projects, and names 100: its two and 98 more, `v000` to `v097`, each with its inferred root; and that `roots.used` counts 150 roots, and names the 100 that those projects name, in the list's order.
pub(super) fn name_100_of_150(profile: &mut Value) {
    let mut used = profile["roots"]["used"]["roots"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    used.extend((0..98).map(|at| inferred(&format!("v{at:03}"))));
    profile["roots"]["used"] = counting("roots", &used, 150);
    let more = (0..98).map(|at| {
        let folder = format!("v{at:03}");
        project(
            &format!("{folder}/pyproject.toml"),
            &json!([inferred(&folder)]),
            &json!([]),
        )
    });
    let mut named = projects(profile).as_array().cloned().unwrap_or_default();
    named.extend(more);
    profile["roots"]["by_project"] = counting("projects", &named, 150);
}

/// A reader refuses an item of a flat list whose file is that of no project, where the list by project names every project: a root dropped, a project passed over and a stated root.
///
/// Scenario: the example's profile, whose list by project names its two projects, of `pyproject.toml` and of `tools/pyproject.toml`, is read with a flat list changed one way at a time, every total as it was: its one root dropped said to be stated by `docs/pyproject.toml`; its one project passed over said to be that of `docs/pyproject.toml`; and its root `src` said to be stated by `docs/pyproject.toml`.
///
/// Expected behavior:
/// - each of the three is refused at `roots.by_project`, for a file that is that of no project of the list.
#[test]
fn a_reader_refuses_an_item_of_a_flat_list_whose_file_is_that_of_no_project() {
    let elsewhere = json!("docs/pyproject.toml");

    let dropped =
        said(|profile| profile["roots"]["dropped"]["roots"][0]["file"] = elsewhere.clone());
    let passed = said(|profile| {
        profile["roots"]["passed_over"]["projects"][0]["file"] = elsewhere.clone();
    });
    let used = said(|profile| profile["roots"]["used"]["roots"][0]["file"] = elsewhere.clone());

    assert_eq!([dropped, passed, used], [Some(NAMED); 3]);
}

/// A reader refuses roots dropped of one file that are not, in their order, the first of that file's project: one that stands twice beside a project that drops it once, and two in the other order; and it reads them as the project has them.
///
/// Scenario: the example's profile is given a third project, of `web/pyproject.toml`, with its inferred root `web` and one root dropped, `web/old`, and its top's project drops `plugins` and then `extras`. It is read three times, `roots.dropped` counting three roots each time: holding the three as the projects have them; holding `plugins` of `pyproject.toml` twice, in the place of `plugins` and `extras`; and holding `extras` before `plugins`.
///
/// Expected behavior:
/// - the first is read;
/// - the second is refused at `roots.dropped`, where a root is dropped once for a file and a path judged;
/// - the third is refused at `roots.by_project`, for roots dropped that are not the first of their project's.
#[test]
fn a_reader_refuses_roots_dropped_of_one_file_that_are_not_the_first_of_its_project_s() {
    let of_top = |folder: &str| json!({ "folder": folder, "file": "pyproject.toml" });
    let old = json!({ "folder": "web/old", "file": "web/pyproject.toml" });
    let three = |flat: Value| {
        let (of_top, old) = (&of_top, old.clone());
        move |profile: &mut Value| {
            let roots = json!([
                stated("src", "pyproject.toml"),
                inferred("tools"),
                inferred("web")
            ]);
            profile["roots"]["used"] = whole("roots", &roots);
            profile["roots"]["dropped"] = whole("roots", &flat);
            let own = json!([of_top("plugins"), of_top("extras")]);
            projects(profile)[0]["dropped"] = whole("roots", &own);
            let web = project(
                "web/pyproject.toml",
                &json!([inferred("web")]),
                &json!([old]),
            );
            let mut named = projects(profile).as_array().cloned().unwrap_or_default();
            named.push(web);
            profile["roots"]["by_project"] = whole("projects", &json!(named));
        }
    };

    let held = Profile::read(&planted(three(json!([
        of_top("plugins"),
        of_top("extras"),
        old
    ]))));
    let twice = super::example::expected_at(
        "roots.dropped",
        three(json!([of_top("plugins"), of_top("plugins"), old])),
    );
    let swapped = said(three(json!([of_top("extras"), of_top("plugins"), old])));

    assert!(held.is_ok(), "{held:?}");
    assert_eq!(
        twice,
        Some("roots dropped each once for a file and a path judged")
    );
    assert_eq!(swapped, Some(HELD_DROPPED));
}

/// A reader refuses a root that a listed project's file is said to state where that project has the folder as its inferred root, though the list by project is truncated.
///
/// Scenario: the example's profile is read with its list by project counting 150 projects and naming 100, its two and 98 more, each with its inferred root: once so, and once with `tools` among the roots as stated by `tools/pyproject.toml`, the file of the project that the list names as passed over, with `tools` inferred.
///
/// Expected behavior:
/// - the first is read;
/// - the second is refused at `roots.by_project`, for a root that its file's project does not hold as it is written.
#[test]
fn a_reader_refuses_a_stated_root_that_its_project_infers_though_the_list_is_truncated() {
    let alone = Profile::read(&planted(name_100_of_150));
    let restated = said(|profile| {
        name_100_of_150(profile);
        profile["roots"]["used"]["roots"][1] = stated("tools", "tools/pyproject.toml");
    });

    assert!(alone.is_ok(), "{alone:?}");
    assert_eq!(restated, Some(HELD_USED));
}

/// A reader refuses a project passed over whose `detail` is not the one that the list by project carries for its file, and one whose project carries no `why`.
///
/// Scenario: the example's profile, whose project of `tools/pyproject.toml` is passed over for `form` with the words that its backend `mesonpy` is not read, is read changed one way at a time: `roots.passed_over` giving that project the same `why` with the words that `setup.py` stands beside the file; and the list by project naming that project with neither `why` nor `detail`.
///
/// Expected behavior:
/// - each of the two is refused at `roots.by_project`, for a project passed over that its project does not carry so.
#[test]
fn a_reader_refuses_a_project_passed_over_whose_detail_is_not_its_project_s() {
    let reworded = said(|profile| {
        profile["roots"]["passed_over"]["projects"][0]["detail"] =
            json!("`setup.py` stands beside the file");
    });
    let uncarried = said(|profile| {
        let tools = projects(profile)[1].as_object_mut().unwrap();
        tools.remove("why");
        tools.remove("detail");
    });

    assert_eq!([reworded, uncarried], [Some(HELD_PASSED); 2]);
}

/// Where `roots.used` is truncated and the list by project is not, a reader reads the roots that it names where they are the projects' own first roots in their order (2.13 of `docs/spec/profile.md`), and still holds each root that a listed project's file states to that project.
///
/// Scenario: the example's profile is given 151 roots: its top's project states 75, `a000` to `a074`, in the place of `src`; `tools`' has `tools`, inferred; and a third project, of `web/pyproject.toml`, states 75, `b000` to `b074`. `roots.used` counts the 151 and names the first 100 in the projects' order: the top's 75, `tools`, and `b000` to `b023`. It is read so, and with the first root that it names said to be `zzz`, stated by `pyproject.toml`, which the top's project does not have.
///
/// Expected behavior:
/// - the first is read;
/// - the second is refused at `roots.by_project`, for a root that its file's project does not hold as it is written.
#[test]
fn a_truncated_list_of_roots_is_read_beside_a_whole_list_by_project() {
    let wide = |profile: &mut Value| {
        let (top, web) = (
            run_of("a", 75, "pyproject.toml"),
            run_of("b", 75, "web/pyproject.toml"),
        );
        let mut named = top.clone();
        named.push(inferred("tools"));
        named.extend(web.iter().take(24).cloned());
        profile["roots"]["used"] = counting("roots", &named, 151);
        projects(profile)[0]["used"] = whole("roots", &json!(top));
        let third = project("web/pyproject.toml", &json!(web), &json!([]));
        let mut listed = projects(profile).as_array().cloned().unwrap_or_default();
        listed.push(third);
        profile["roots"]["by_project"] = whole("projects", &json!(listed));
    };

    let read = Profile::read(&planted(wide));
    let unheld = said(|profile| {
        wide(profile);
        profile["roots"]["used"]["roots"][0] = stated("zzz", "pyproject.toml");
    });

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(unheld, Some(HELD_USED));
}

/// A project's own `used` past 100 roots stops no check of a root that its file states, and a project that counts more roots than `roots.used` counts is refused.
///
/// Scenario: the example's profile is given a top's project that states 150 roots, `r000` to `r149`, whose `used` names the first 100. It is read three ways: with `roots.used` counting 151, those and `tools`, and naming `r000` to `r099`; the same with the sixth root that `roots.used` names said to be `elsewhere`, stated by `pyproject.toml`; and, with no project `tools` and nothing passed over, with `roots.used` counting and naming `r000` to `r099` alone, 100 roots where the top's project counts 150.
///
/// Expected behavior:
/// - the first is read;
/// - the second is refused at `roots.by_project`, for a root that its file's project does not hold as it is written;
/// - the third is refused there, for a project that counts more roots than `roots.used` counts.
#[test]
fn a_project_s_own_roots_past_100_are_held_to_the_roots_named_and_to_their_total() {
    let hundred = run_of("r", 100, "pyproject.toml");
    let long = |profile: &mut Value| {
        profile["roots"]["used"] = counting("roots", &hundred, 151);
        projects(profile)[0]["used"] = counting("roots", &hundred, 150);
    };

    let read = Profile::read(&planted(long));
    let unheld = said(|profile| {
        long(profile);
        profile["roots"]["used"]["roots"][5] = stated("elsewhere", "pyproject.toml");
    });
    let short = said(|profile| {
        long(profile);
        profile["roots"]["used"] = counting("roots", &hundred, 100);
        profile["roots"]["passed_over"] = whole("projects", &json!([]));
        let top = projects(profile)[0].clone();
        profile["roots"]["by_project"] = whole("projects", &json!([top]));
    });

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(unheld, Some(HELD_USED));
    assert_eq!(short, Some(WITHIN));
}

/// A project's own `dropped` past 100 roots stops no check of the roots dropped that name its file: those that `roots.dropped` names are held to the first that the project names.
///
/// Scenario: the example's profile is given a top's project that drops 150 roots, `gone/d000` to `gone/d149`, whose `dropped` names the first 100, with `roots.dropped` counting the 150 and naming the same 100. It is read so, and with the fortieth root that `roots.dropped` names said to be `gone/other`.
///
/// Expected behavior:
/// - the first is read;
/// - the second is refused at `roots.by_project`, for roots dropped that are not the first of their project's.
#[test]
fn a_project_s_own_roots_dropped_past_100_are_held_to_the_roots_dropped_named() {
    let hundred: Vec<Value> = (0..100)
        .map(|at| json!({ "folder": format!("gone/d{at:03}"), "file": "pyproject.toml" }))
        .collect();
    let long = |profile: &mut Value| {
        profile["roots"]["dropped"] = counting("roots", &hundred, 150);
        projects(profile)[0]["dropped"] = counting("roots", &hundred, 150);
    };

    let read = Profile::read(&planted(long));
    let other = said(|profile| {
        long(profile);
        profile["roots"]["dropped"]["roots"][39]["folder"] = json!("gone/other");
    });

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(other, Some(HELD_DROPPED));
}

/// A reader refuses roots that stand in another order than the one in which the projects have them.
///
/// Scenario: the example's profile, whose list by project names the top's project, which has `src`, before that of `tools`, which has `tools`, is read with its two roots in the other order: `tools`, inferred, before `src`, stated by `pyproject.toml`.
///
/// Expected behavior:
/// - it is refused at `roots.by_project`, for the roots as the projects' own in the list's order.
#[test]
fn a_reader_refuses_roots_out_of_the_order_in_which_the_projects_have_them() {
    let swapped = said(|profile| {
        let roots = json!([inferred("tools"), stated("src", "pyproject.toml")]);
        profile["roots"]["used"] = whole("roots", &roots);
    });

    assert_eq!(swapped, Some(FIRST));
}
