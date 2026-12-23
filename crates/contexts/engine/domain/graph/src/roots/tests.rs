// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase by hand, as the three lists read from what is found: given, inferred and stated, the order of the projects, a folder found twice, each project passed over, each stated root dropped, and each refusal with its text; `by_project.rs` holds what is found itself, and `judged.rs` the path judged for a stated root.

use super::{Dropped, Passed, Project, Root, Source, StatedRoot, States, Unfound, Why, roots};

mod by_project;
mod judged;

/// Returns the root `folder`, of the source `source`.
fn root(folder: &str, source: Source) -> Root {
    Root {
        folder: folder.to_owned(),
        source,
    }
}

/// Returns `roots` as a file states them where the path judged for each is the root itself.
fn itself(roots: &[&str]) -> Vec<StatedRoot> {
    roots.iter().map(|root| StatedRoot::itself(root)).collect()
}

/// Returns the project at `folder`, whose file says nothing of its roots.
const fn project(folder: &str) -> Project<'_> {
    Project {
        folder,
        states: States::Nothing,
    }
}

/// The three lists that are read from what finding roots gives: the codebase's roots in their order, the stated roots dropped, and the projects passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Lists {
    /// The roots, in their order.
    roots: Vec<Root>,
    /// The stated roots dropped.
    dropped: Vec<Dropped>,
    /// The projects passed over.
    passed: Vec<Passed>,
}

/// Returns the three lists read from what `roots` finds for `files`, `given` and `projects`, or why it finds none.
fn lists(files: &[&str], given: &[&str], projects: &[Project<'_>]) -> Result<Lists, Unfound> {
    roots(files, given, projects).map(|found| Lists {
        roots: found.roots(),
        dropped: found.dropped(),
        passed: found.passed(),
    })
}

/// Returns the lists where no project is passed over and no root dropped: `roots`, and nothing beside them.
fn alone(roots: Vec<Root>) -> Lists {
    Lists {
        roots,
        dropped: Vec::new(),
        passed: Vec::new(),
    }
}

/// Returns the source of a root that the project at `folder` states.
fn stated(folder: &str) -> Source {
    Source::Stated(format!("{folder}/pyproject.toml"))
}

/// Where roots are given, they are the codebase's roots, in the order given, each once, and no project is read.
///
/// Scenario: a codebase holds `app.py`, `src/kit/tool.py` and `lib/x.py`. The roots `src`, the top, `lib` and `src` again are given, with the project `lib` given twice, its file invalid. Then a codebase whose two files both stand at the top, so that no folder holds a file, is read with the top given.
///
/// Expected behavior:
/// - the roots are `src`, the top and then `lib`, each given, and `src` once;
/// - the project is not read: nothing is refused or passed over, and no root is inferred;
/// - the one root of the second codebase is the top, given.
#[test]
fn where_roots_are_given_they_are_the_roots_in_the_order_given_each_once() {
    let files = ["app.py", "src/kit/tool.py", "lib/x.py"];
    let invalid = Project {
        folder: "lib",
        states: States::Invalid,
    };

    let given = ["src", ".", "lib", "src"];
    let found = lists(&files, &given, &[invalid.clone(), invalid]);
    let at_the_top = lists(&["a.py", "b.py"], &["."], &[]);

    let expected = ["src", ".", "lib"].map(|folder| root(folder, Source::Given));
    assert_eq!(found, Ok(alone(expected.to_vec())));
    assert_eq!(at_the_top, Ok(alone(vec![root(".", Source::Given)])));
}

/// A given root under which no file of the codebase stands is refused, the first of them in the order given.
///
/// Scenario: the members are 5 lists of given roots, for a codebase that holds `src/kit/tool.py` alone, and one for a codebase of no file: `src` and then `lib` and `gone`, neither of which holds a file; `sr`, whose name only opens the folder's; `src/`, written with a slash after it; `src/kit/tool.py`, a file; `src/kit`, a folder under a folder; and the top, for the codebase of no file.
///
/// Expected behavior:
/// - the first list is refused with `lib`, the first of its two;
/// - `sr`, `src/` and the file are each refused, with the root as it was given;
/// - `src/kit` is a root;
/// - the top is refused for the codebase of no file.
#[test]
fn a_given_root_under_which_no_file_stands_is_refused_with_the_first() {
    let files = ["src/kit/tool.py"];
    let given = |given: &[&str]| lists(&files, given, &[]);
    let refused = |root: &str| {
        Err(Unfound::Given {
            root: root.to_owned(),
        })
    };

    assert_eq!(given(&["src", "lib", "gone"]), refused("lib"));
    for none in ["sr", "src/", "src/kit/tool.py"] {
        assert_eq!(given(&[none]), refused(none), "{none}");
    }
    assert_eq!(
        given(&["src/kit"]),
        Ok(alone(vec![root("src/kit", Source::Given)]))
    );
    assert_eq!(lists(&[], &["."], &[]), refused("."));
}

/// Where no root is given, each project's roots are inferred: its own folder, and then its `src` where a file of its own stands under it.
///
/// Scenario: a codebase holds `app.py` at the top; `lib/src/kit/tool.py` and `lib/tests/test_tool.py`; `svc/svc/main.py`, in a folder of its project's own name; `out/a.py` and `out/src/in/x.py`; and no root is given. The projects are given out of their order: `svc`, `out/src/in`, `lib` and `out`. Then a codebase of no file is read, with no project.
///
/// Expected behavior:
/// - the roots are, in this order, the top, `lib`, `lib/src`, `out`, `out/src/in` and `svc`, each inferred: the top first, though it was not given as a project, and then the projects in the order of their paths;
/// - `lib` gives its own folder and then its `src`, under which a file of its own stands;
/// - `svc` gives its own folder, and not the folder of its name;
/// - `out` gives its own folder: the one file under its `src` is of the deeper project, which gives its own folder too;
/// - the codebase of no file has one root, the top, inferred.
#[test]
fn a_project_s_inferred_roots_are_its_folder_and_its_src_where_a_file_of_its_own_stands_under_it() {
    let files = [
        "app.py",
        "lib/src/kit/tool.py",
        "lib/tests/test_tool.py",
        "svc/svc/main.py",
        "out/a.py",
        "out/src/in/x.py",
    ];
    let projects = ["svc", "out/src/in", "lib", "out"].map(project);

    let found = lists(&files, &[], &projects);

    let inferred = |folder| root(folder, Source::Inferred);
    let expected = [".", "lib", "lib/src", "out", "out/src/in", "svc"].map(inferred);
    assert_eq!(found, Ok(alone(expected.to_vec())));
    assert_eq!(lists(&[], &[], &[]), Ok(alone(vec![inferred(".")])));
}

/// The top gives its root first, before a project whose path comes before the top's own name.
///
/// Scenario: a codebase holds `app.py` and `-old/a.py`, and no root is given. The one project is `-old`, whose path, compared character by character, comes before `.`, the name by which the top is written.
///
/// Expected behavior:
/// - the roots are the top and then `-old`, each inferred.
#[test]
fn the_top_gives_its_root_first_before_a_project_whose_path_comes_before_its_name() {
    let files = ["app.py", "-old/a.py"];

    let found = lists(&files, &[], &[project("-old")]);

    let inferred = |folder| root(folder, Source::Inferred);
    assert_eq!(found, Ok(alone(vec![inferred("."), inferred("-old")])));
}

/// The top's own roots are the top and then its `src` where a file of the top stands under it, so that a file beside that folder stands under a root.
///
/// Scenario: a codebase holds `src/kit/tool.py` and `tests/test_tool.py`, with no project but the top, given as a project in one reading and not given in another, and no root given.
///
/// Expected behavior:
/// - in both readings the roots are the top and then `src`, inferred, so `tests/test_tool.py` stands under the top.
#[test]
fn the_top_s_roots_are_the_top_and_its_src_where_a_file_of_the_top_stands_under_it() {
    let files = ["src/kit/tool.py", "tests/test_tool.py"];
    let expected = Ok(alone(vec![
        root(".", Source::Inferred),
        root("src", Source::Inferred),
    ]));

    assert_eq!(lists(&files, &[], &[]), expected);
    assert_eq!(lists(&files, &[], &[project(".")]), expected);
}

/// A project states its roots, each kept with the file that states it, and a folder that is found twice is one root at its first place.
///
/// Scenario: a codebase holds `shared/x.py`, `a/y.py` and `b/src/z.py`, and no root is given. The project `a` states the root `shared`; the project `b` states `shared` and then `b/src`; the top states nothing. Then the same files are read with the top alone given as a project, which states the root `shared`.
///
/// Expected behavior:
/// - the roots are the top, inferred; `shared`, stated by `a/pyproject.toml`, at its first place; and `b/src`, stated by `b/pyproject.toml`;
/// - `shared` is one root, though two projects state it, and `a`, which states its roots, gives none by inference;
/// - where the top states its root, the one root is `shared`, stated by `pyproject.toml`: the top is one project, and nothing is inferred for it beside.
#[test]
fn a_project_states_its_roots_and_a_folder_found_twice_is_one_root_at_its_first_place() {
    let files = ["shared/x.py", "a/y.py", "b/src/z.py"];
    let states = |folder, roots: &[&'static str]| Project {
        folder,
        states: States::Roots(itself(roots)),
    };
    let projects = [states("b", &["shared", "b/src"]), states("a", &["shared"])];

    let found = lists(&files, &[], &projects);
    let of_the_top = lists(&files, &[], &[states(".", &["shared"])]);

    let expected = vec![
        root(".", Source::Inferred),
        root("shared", stated("a")),
        root("b/src", stated("b")),
    ];
    assert_eq!(found, Ok(alone(expected)));
    let by_the_top = Source::Stated("pyproject.toml".to_owned());
    assert_eq!(of_the_top, Ok(alone(vec![root("shared", by_the_top)])));
}

/// Each root that a project states is judged alone, a root that holds no file dropped and kept with its project; a project none of whose stated roots holds a file is rooted where inferred, and a project whose file is invalid or of a form not read is passed over with why.
///
/// Scenario: a codebase holds `a/x.py`, `a/src/y.py` and `b/y.py`, and no root is given. The members are 4 lists of projects: `a` states the roots `a` and `gone`; `a` states `gone` alone; `b` is invalid; and `b` is of a form not read while `a` states `gone` and `none`.
///
/// Expected behavior:
/// - the first roots `a` where it states, after the top, inferred, drops `gone`, and passes nothing over;
/// - the second drops `gone` and roots `a` at `a` and then `a/src`, inferred, passing nothing over;
/// - the third passes `b` over for its invalid file, and roots it at `b`, inferred;
/// - the fourth drops `gone` and `none` from `a`, roots `a` at `a` and then `a/src`, inferred, and passes `b` over for a form not read.
#[test]
fn each_stated_root_is_judged_alone_and_a_project_is_passed_over_only_for_its_file() {
    let files = ["a/src/y.py", "a/x.py", "b/y.py"];
    let a = |roots: &[&'static str]| Project {
        folder: "a",
        states: States::Roots(itself(roots)),
    };
    let b = |states: States| Project {
        folder: "b",
        states,
    };
    let inferred = |folder: &str| root(folder, Source::Inferred);
    let passed = |project: &str, why: Why| Passed {
        project: project.to_owned(),
        why,
    };
    let dropping = |roots: &[&str]| -> Vec<Dropped> {
        roots
            .iter()
            .map(|root| Dropped {
                project: "a".to_owned(),
                root: (*root).to_owned(),
                judged: (*root).to_owned(),
            })
            .collect()
    };

    let first = lists(&files, &[], &[a(&["a", "gone"])]);
    let second = lists(&files, &[], &[a(&["gone"])]);
    let third = lists(&files, &[], &[b(States::Invalid)]);
    let fourth = lists(&files, &[], &[b(States::NotRead), a(&["gone", "none"])]);

    let finding = |roots: Vec<Root>, dropped: Vec<Dropped>, passed: Vec<Passed>| {
        Ok(Lists {
            roots,
            dropped,
            passed,
        })
    };
    assert_eq!(
        first,
        finding(
            vec![inferred("."), root("a", stated("a"))],
            dropping(&["gone"]),
            Vec::new()
        )
    );
    assert_eq!(
        second,
        finding(
            vec![inferred("."), inferred("a"), inferred("a/src")],
            dropping(&["gone"]),
            Vec::new()
        )
    );
    assert_eq!(
        third,
        finding(
            vec![inferred("."), inferred("b")],
            Vec::new(),
            vec![passed("b", Why::Invalid)]
        )
    );
    assert_eq!(
        fourth,
        finding(
            vec![
                inferred("."),
                inferred("a"),
                inferred("a/src"),
                inferred("b")
            ],
            dropping(&["gone", "none"]),
            vec![passed("b", Why::NotRead)]
        )
    );
}

/// A project that drops two of its stated roots keeps both, with the project, in the order stated, and the root that it states and that holds a file.
///
/// Scenario: a codebase holds `a/x.py`, `a/src/y.py` and `b/y.py`, and no root is given. The project `a` states `none`, `a` and `gone`, in that order; `none` and `gone` hold none.
///
/// Expected behavior:
/// - the roots are the top, inferred, and `a`, stated by `a/pyproject.toml`;
/// - `none` and then `gone` are dropped, each kept with `a`, and no project is passed over.
#[test]
fn a_project_that_drops_two_roots_keeps_both_in_the_order_stated() {
    let files = ["a/src/y.py", "a/x.py", "b/y.py"];
    let a = Project {
        folder: "a",
        states: States::Roots(itself(&["none", "a", "gone"])),
    };

    let found = lists(&files, &[], &[a]);

    let dropping = |root: &str| Dropped {
        project: "a".to_owned(),
        root: root.to_owned(),
        judged: root.to_owned(),
    };
    assert_eq!(
        found,
        Ok(Lists {
            roots: vec![root(".", Source::Inferred), root("a", stated("a"))],
            dropped: vec![dropping("none"), dropping("gone")],
            passed: Vec::new(),
        })
    );
}

/// A project's folder given twice is refused, the first in the order of the projects, whatever each states and in whichever order they are given.
///
/// Scenario: a codebase holds `lib/x/a.py` and `svc/b.py`, and no root is given. The members are 4 lists of projects: `lib` stating the root `lib/x` and then `lib` stating nothing; the same two in the other order; the top given twice, with `svc` and `lib` each twice after it; and `svc` twice with `lib` once, `lib` invalid.
///
/// Expected behavior:
/// - the first two are refused as a project given twice, with `lib`, in both orders;
/// - the third is refused with the top, which comes first in the order;
/// - the fourth is refused with `svc`, given twice, and `lib`, which is invalid and comes before it, is not passed over: a project given twice is looked for before any project is read.
#[test]
fn a_project_s_folder_given_twice_is_refused_with_the_first_in_order() {
    let files = ["lib/x/a.py", "svc/b.py"];
    let states = Project {
        folder: "lib",
        states: States::Roots(itself(&["lib/x"])),
    };
    let invalid = Project {
        folder: "lib",
        states: States::Invalid,
    };
    let twice = |project: &str| {
        Err(Unfound::Twice {
            project: project.to_owned(),
        })
    };
    let all = ["svc", "lib", ".", "lib", ".", "svc"].map(project);

    assert_eq!(
        lists(&files, &[], &[states.clone(), project("lib")]),
        twice("lib")
    );
    assert_eq!(lists(&files, &[], &[project("lib"), states]), twice("lib"));
    assert_eq!(lists(&files, &[], &all), twice("."));
    let later = [project("svc"), invalid, project("svc")];
    assert_eq!(lists(&files, &[], &later), twice("svc"));
}

/// Each reason why a codebase has no roots says what happened and what to do.
///
/// Scenario: each of the two reasons is written as text, with a project and a root that differ from one another.
///
/// Expected behavior:
/// - each text is exactly the one below, the project and the root each in its own place, and its last sentence saying what to give or to mend.
#[test]
fn each_reason_why_a_codebase_has_no_roots_says_what_happened_and_what_to_do() {
    let (project, root) = ("svc".to_owned(), "svc/lib".to_owned());
    let reasons = [Unfound::Given { root }, Unfound::Twice { project }];

    let texts = reasons.map(|reason| reason.to_string());

    assert_eq!(
        texts,
        [
            "The root `svc/lib` was given, and no file of the codebase stands under it. Give a folder that holds a file that ends in `.py`, or give no root.",
            "The project `svc` is given twice. Give each project of the tree once.",
        ]
    );
}
