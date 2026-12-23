// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lists of the roots still show of each other where one of them is truncated, and the edges of what a reader holds of them: the order of the projects' folders by code point, the totals beside a truncated list, a project with one root more than the codebase, a root given beside others, and a root dropped twice (2.8 to 2.10 and 2.13 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use super::example::{expected_at, planted, whole};
use super::flat::{ADDS, FIRST, WITHIN, counting, name_100_of_150, run_of};
use super::projects::{DROPS, GIVEN, ORDER, inferred, project, projects, said, stated};
use crate::Profile;

/// Gives `profile`, the example's, three more projects, `a`, `a-b` and `a/b`, each rooted at its own folder, inferred, in the list by project in the order `order` and in `roots.used`.
fn nested_beside(profile: &mut Value, order: [&str; 3]) {
    let used = json!([
        stated("src", "pyproject.toml"),
        inferred("a"),
        inferred("a-b"),
        inferred("a/b"),
        inferred("tools")
    ]);
    profile["roots"]["used"] = whole("roots", &used);
    let listed = projects(profile).as_array().cloned().unwrap_or_default();
    let more = order.map(|folder| {
        project(
            &format!("{folder}/pyproject.toml"),
            &json!([inferred(folder)]),
            &json!([]),
        )
    });
    let all: Vec<Value> = listed
        .iter()
        .take(1)
        .cloned()
        .chain(more)
        .chain(listed.iter().skip(1).cloned())
        .collect();
    profile["roots"]["by_project"] = whole("projects", &json!(all));
}

/// The projects stand in the order of their folders' paths compared by code point, so that a folder whose name holds a character below `/` stands before a folder nested in the one that its name begins with.
///
/// Scenario: the example's profile is read with three more projects, of the folders `a`, `a-b` and `a/b`, each rooted at its own folder: listed `a`, `a-b`, `a/b`, as the paths compare by code point, `-` standing before `/`; and listed `a`, `a/b`, `a-b`, as they would stand folder by folder.
///
/// Expected behavior:
/// - the first is read, its projects' files in that order after the top's;
/// - the second is refused at `roots.by_project`, for the order of the projects.
#[test]
fn the_projects_stand_in_the_order_of_their_folders_paths_by_code_point() {
    let by_code_point = planted(|profile| nested_beside(profile, ["a", "a-b", "a/b"]));

    let read = Profile::read(&by_code_point).map(|profile| {
        let listed = profile.roots.by_project.items().iter();
        listed
            .filter_map(|project| project.file.clone())
            .collect::<Vec<_>>()
    });

    assert_eq!(
        read,
        Ok([
            "pyproject.toml",
            "a/pyproject.toml",
            "a-b/pyproject.toml",
            "a/b/pyproject.toml",
            "tools/pyproject.toml"
        ]
        .map(str::to_owned)
        .to_vec())
    );
    assert_eq!(
        said(|profile| nested_beside(profile, ["a", "a/b", "a-b"])),
        Some(ORDER)
    );
}

/// Where the list by project names every project, a reader holds the total of `roots.dropped` to what the projects drop, also where `roots.dropped` itself is truncated.
///
/// Scenario: the example's profile is read with its top's project dropping 101 roots, `d000` to `d100`, of which its `dropped` names 100, and with `roots.dropped` naming the same 100: counting 101, and then counting 102.
///
/// Expected behavior:
/// - with `roots.dropped` counting 101, the profile is read;
/// - with it counting 102, one more than the projects drop, it is refused at `roots.by_project`, for the totals.
#[test]
fn the_total_of_the_roots_dropped_is_held_to_the_projects_where_that_list_is_truncated() {
    let dropping = |total: usize| {
        move |profile: &mut Value| {
            let dropped: Vec<Value> = (0..100)
                .map(|at| json!({ "folder": format!("d{at:03}"), "file": "pyproject.toml" }))
                .collect();
            projects(profile)[0]["dropped"] = counting("roots", &dropped, 101);
            profile["roots"]["dropped"] = counting("roots", &dropped, total);
        }
    };

    let read = Profile::read(&planted(dropping(101))).map(|profile| profile.roots.dropped.total());

    assert_eq!(read, Ok(101));
    assert_eq!(said(dropping(102)), Some(ADDS));
}

/// A project that counts one root more than `roots.used` counts is refused, and one that counts as many is read.
///
/// Scenario: the example's profile, whose `roots.used` counts 2 roots, is read with its top's project stating three roots of its own, `src`, `lib` and `kit`; and then with `roots.used` counting those three and `tools`, 4, and the top's project the same three.
///
/// Expected behavior:
/// - the project of three roots beside a `roots.used` of two is refused at `roots.by_project`, as a project that counts more roots than `roots.used`;
/// - beside a `roots.used` of four, it is read.
#[test]
fn a_project_that_counts_one_root_more_than_the_codebase_is_refused() {
    let own = || {
        json!([
            stated("src", "pyproject.toml"),
            stated("lib", "pyproject.toml"),
            stated("kit", "pyproject.toml")
        ])
    };
    let three = move |profile: &mut Value| projects(profile)[0]["used"] = whole("roots", &own());
    let four = move |profile: &mut Value| {
        three(profile);
        let mut used = own().as_array().cloned().unwrap_or_default();
        used.push(inferred("tools"));
        profile["roots"]["used"] = whole("roots", &json!(used));
    };

    assert_eq!(said(three), Some(WITHIN));
    let read = Profile::read(&planted(four)).map(|profile| profile.roots.used.total());
    assert_eq!(read, Ok(4));
}

/// A root that is `given` beside roots that are not is refused where a project is listed, though the other roots are the projects' own.
///
/// Scenario: the example's profile is read with a third project, of `web/pyproject.toml`, which states `src` as the top's does, and with `roots.used` naming the root `ext`, given, before `src` and `tools`, the projects' own, as they are written.
///
/// Expected behavior:
/// - it is refused at `roots`, for a project beside a root that is given.
#[test]
fn a_root_given_beside_roots_of_the_projects_own_is_refused() {
    let mixed = |profile: &mut Value| {
        let web = project(
            "web/pyproject.toml",
            &json!([stated("src", "web/pyproject.toml")]),
            &json!([]),
        );
        projects(profile).as_array_mut().unwrap().push(web);
        profile["roots"]["by_project"]["count"] = json!(3);
        profile["roots"]["by_project"]["total"] = json!(3);
        let used = json!([
            { "folder": "ext", "source": "given" },
            stated("src", "pyproject.toml"),
            inferred("tools")
        ]);
        profile["roots"]["used"] = whole("roots", &used);
    };

    assert_eq!(expected_at("roots", mixed), Some(GIVEN));
}

/// Where the list by project is truncated, a reader still holds the roots of `roots.used` to the roots that its projects name, as far as both go: a root written otherwise than its first project writes it, roots that are none of the projects', and a whole `roots.used` that lacks a root of a project named.
///
/// Scenario: the example's profile is read with its list by project counting 150 projects and naming 100, its two and `v000` to `v097`, each rooted at its own folder, inferred. `roots.used` counts 150 and names the 100 roots that those projects name, in the list's order: as they are written; with `src`, which the top's file states, written as inferred; and naming `x000` to `x099`, which no project named has. Then `roots.used` is the example's own, which names every root, two, and lacks the roots of the 98.
///
/// Expected behavior:
/// - the roots as the projects write them are read;
/// - `src` written as inferred, and the roots that are none of the projects', are each refused at `roots.by_project`, for the roots as the projects' own in the list's order;
/// - the whole `roots.used` that lacks roots of the projects named is refused there too.
#[test]
fn a_truncated_list_by_project_still_holds_the_roots_that_its_projects_name() {
    let named = |first: Value| {
        move |profile: &mut Value| {
            name_100_of_150(profile);
            profile["roots"]["used"]["roots"][0] = first;
        }
    };
    let strangers = |profile: &mut Value| {
        name_100_of_150(profile);
        let used: Vec<Value> = (0..100).map(|at| inferred(&format!("x{at:03}"))).collect();
        profile["roots"]["used"] = counting("roots", &used, 150);
    };

    let read = Profile::read(&planted(named(stated("src", "pyproject.toml"))));

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(said(named(inferred("src"))), Some(FIRST));
    assert_eq!(said(strangers), Some(FIRST));
    let whole_and_short = |profile: &mut Value| {
        let own = profile["roots"]["used"].clone();
        name_100_of_150(profile);
        profile["roots"]["used"] = own;
    };
    assert_eq!(said(whole_and_short), Some(FIRST));
}

/// Where a project names the first 100 of more roots of its own, a reader holds the roots of `roots.used` to those that it names, and, where `roots.used` names every root, to each root that a later project names as its own.
///
/// Scenario: the example's profile is read with its top's project stating 150 roots, `r000` to `r149`, of which its `used` names 100, and `roots.used` counting 151, with `tools`, and naming the same 100: as they are written; and with `r005` written as inferred. Then the example's own profile is read with its second project, of `tools`, rooted at `kit`, inferred, where `roots.used` names every root, `src` and `tools`, and the top's project is said to count 101 roots of its own while it names one.
///
/// Expected behavior:
/// - the 100 roots as the project writes them are read;
/// - `r005` written as inferred is refused at `roots.by_project`, for the roots as the projects' own;
/// - no profile whose top's project counts more roots than it names is read: a list names the lesser of its total and 100.
#[test]
fn a_project_that_names_the_first_of_its_roots_still_holds_the_roots_that_it_names() {
    let stating = |fifth: Value| {
        move |profile: &mut Value| {
            let mut own = run_of("r", 100, "pyproject.toml");
            projects(profile)[0]["used"] = counting("roots", &own, 150);
            own[5] = fifth;
            profile["roots"]["used"] = counting("roots", &own, 151);
        }
    };
    let short = |profile: &mut Value| projects(profile)[0]["used"]["total"] = json!(101);

    let read = Profile::read(&planted(stating(stated("r005", "pyproject.toml"))));

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(said(stating(inferred("r005"))), Some(FIRST));
    assert!(said(short).is_some());
}

/// Where `roots.used` names every root, 100 of them, a reader refuses a root that a project names as its own and that `roots.used` lacks.
///
/// Scenario: the example's profile is read with its top's project stating 99 roots, `r000` to `r098`, each named, and `roots.used` naming those 99 and `tools`, 100 in all, every one. Then the project of `tools` is rooted at `tools` and then at `tools/src`, inferred, the second of which `roots.used` lacks.
///
/// Expected behavior:
/// - the first is read;
/// - the second is refused at `roots.by_project`, for the roots as the projects' own.
#[test]
fn a_whole_list_of_roots_holds_each_root_that_a_project_names_as_its_own() {
    let hundred = |profile: &mut Value| {
        let own = run_of("r", 99, "pyproject.toml");
        projects(profile)[0]["used"] = whole("roots", &json!(own));
        let mut used = own;
        used.push(inferred("tools"));
        profile["roots"]["used"] = whole("roots", &json!(used));
    };
    let lacked = move |profile: &mut Value| {
        hundred(profile);
        let own = [inferred("tools"), inferred("tools/src")];
        projects(profile)[1]["used"] = whole("roots", &json!(own));
    };

    let read = Profile::read(&planted(hundred));

    assert!(read.is_ok(), "{read:?}");
    assert_eq!(said(lacked), Some(FIRST));
}

/// A root dropped twice for one file with one path judged is refused, in `roots.dropped` and in a project's own list, and one dropped for two paths judged is read.
///
/// Scenario: the example's profile, whose top's file drops `plugins`, is read with that root dropped twice, in `roots.dropped` and under the top's project: twice alike; and once judged by `plugins/a` and once by `plugins/b`. Then with the root twice alike in `roots.dropped` alone, the project's list naming it once and counting two.
///
/// Expected behavior:
/// - the root dropped twice alike is refused at `roots.dropped`, as a root dropped once for a file and a path judged;
/// - the root dropped for two paths judged is read, counted twice;
/// - twice alike under the project is refused at `roots.by_project`, for the roots that a project drops.
#[test]
fn a_root_dropped_twice_for_one_path_judged_is_refused() {
    let plugins = |judged: Option<&str>| {
        let mut root = json!({ "folder": "plugins", "file": "pyproject.toml" });
        if let Some(judged) = judged {
            root["judged"] = json!(judged);
        }
        root
    };
    let both = |first: Value, second: Value| {
        move |profile: &mut Value| {
            let dropped = json!([first, second]);
            profile["roots"]["dropped"] = whole("roots", &dropped);
            projects(profile)[0]["dropped"] = whole("roots", &dropped);
        }
    };
    let under = |profile: &mut Value| {
        let dropped = json!([plugins(None), plugins(None)]);
        projects(profile)[0]["dropped"] = whole("roots", &dropped);
        profile["roots"]["dropped"] =
            whole("roots", &json!([plugins(None), plugins(Some("plugins/a"))]));
    };

    let alike = expected_at("roots.dropped", both(plugins(None), plugins(None)));
    let judged = both(plugins(Some("plugins/a")), plugins(Some("plugins/b")));
    let read = Profile::read(&planted(judged)).map(|profile| profile.roots.dropped.total());

    assert_eq!(
        alike,
        Some("roots dropped each once for a file and a path judged")
    );
    assert_eq!(read, Ok(2));
    assert_eq!(said(under), Some(DROPS));
}
