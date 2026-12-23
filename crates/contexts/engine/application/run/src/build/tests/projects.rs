// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list by project of a codebase as read: each project with its own roots, each with the source by which that project found it, the roots that its file states and that are dropped, and why it was passed over; in the order in which the projects give their roots; and none where roots are given (9.7 to 9.9 of `docs/spec/profile.md`). With it, the statements that name a package of the standard library, counted by statement.

use ports::{MemoryProjects, Reading, StatedRoot};

use super::{profile_of, reading_with};
use crate::profile::{Dropped, Project, Root, Source, Why};

/// Returns the reading that states `folders`, each judged by itself, in their order.
fn stating(folders: &[&str]) -> Reading {
    Reading::Roots(
        folders
            .iter()
            .map(|folder| StatedRoot::itself(folder))
            .collect(),
    )
}

/// Returns the root `folder`, inferred.
fn inferred(folder: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Inferred,
    }
}

/// Returns the root `folder`, stated by `file`.
fn stated(folder: &str, file: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Stated(file.to_owned()),
    }
}

/// Returns the root `folder` dropped, stated by `file`, with `judged` as the path judged for it where that is not the root.
fn dropped(folder: &str, file: &str, judged: Option<&str>) -> Dropped {
    Dropped {
        folder: folder.to_owned(),
        file: file.to_owned(),
        judged: judged.map(str::to_owned),
    }
}

/// Returns the project of `file`, none for the top that holds none, whose own roots are `used`, which dropped `dropped`, and was not passed over.
fn project(file: Option<&str>, used: Vec<Root>, dropped: Vec<Dropped>) -> Project {
    Project {
        file: file.map(str::to_owned),
        used,
        dropped,
        why: None,
    }
}

/// Each project is listed with its own roots: the top that holds no file with its inferred root and no file, a project that states roots with those that hold a file and those dropped, and a project that states nothing with its inferred roots.
///
/// Scenario: a tree holds `app.py` at its top, which holds no `pyproject.toml`; `a/src/x.py`, with `a/pyproject.toml`, which the reader reads as stating `a/src` and `a/gone`, under which no file stands; and `b/src/y.py`, with `b/pyproject.toml`, read as stating nothing. It is read and linked with no root given.
///
/// Expected behavior:
/// - the list by project holds three projects, the top first;
/// - the top's has no file, is rooted at the top, inferred, and dropped nothing;
/// - `a`'s is rooted at `a/src`, stated by `a/pyproject.toml`, and dropped `a/gone`, stated by that file;
/// - `b`'s is rooted at `b` and then `b/src`, each inferred, and dropped nothing;
/// - none carries a why.
#[test]
fn each_project_is_listed_with_its_own_roots() {
    let projects = MemoryProjects::new().with(b"[a]\n", stating(&["a/src", "a/gone"]));
    let read = reading_with(
        &[
            (b"a/pyproject.toml", "[a]\n"),
            (b"a/src/x.py", "x = 1\n"),
            (b"app.py", "y = 2\n"),
            (b"b/pyproject.toml", "[b]\n"),
            (b"b/src/y.py", "z = 3\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    assert_eq!(
        profile.roots().by_project(),
        [
            project(None, vec![inferred(".")], Vec::new()),
            project(
                Some("a/pyproject.toml"),
                vec![stated("a/src", "a/pyproject.toml")],
                vec![dropped("a/gone", "a/pyproject.toml", None)]
            ),
            project(
                Some("b/pyproject.toml"),
                vec![inferred("b"), inferred("b/src")],
                Vec::new()
            ),
        ]
    );
}

/// A project that states several roots is listed with each that holds a file, in the order stated, whatever the order of their paths, and the roots of the codebase keep that order.
///
/// Scenario: a tree holds `svc/pyproject.toml`, which the reader reads as stating `svc/web`, `svc/core`, `svc/none` and `svc/api`, in that order, with a file under each but `svc/none`: `svc/api/a.py`, `svc/core/c.py` and `svc/web/w.py`. It is read and linked with no root given.
///
/// Expected behavior:
/// - `svc`'s project has `svc/web`, `svc/core` and `svc/api`, in the order stated, each stated by `svc/pyproject.toml`, and drops `svc/none`;
/// - the roots of the codebase are the top, inferred for the top's project, and then those three, in the same order.
#[test]
fn a_project_that_states_several_roots_is_listed_with_each_in_the_order_stated() {
    let by = "svc/pyproject.toml";
    let stated_roots = stating(&["svc/web", "svc/core", "svc/none", "svc/api"]);
    let projects = MemoryProjects::new().with(b"[svc]\n", stated_roots);
    let read = reading_with(
        &[
            (b"svc/api/a.py", "a = 1\n"),
            (b"svc/core/c.py", "c = 1\n"),
            (b"svc/pyproject.toml", "[svc]\n"),
            (b"svc/web/w.py", "w = 1\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    let three = vec![
        stated("svc/web", by),
        stated("svc/core", by),
        stated("svc/api", by),
    ];
    assert_eq!(
        profile.roots().by_project().get(1),
        Some(&project(
            Some(by),
            three.clone(),
            vec![dropped("svc/none", by, None)]
        ))
    );
    let mut all = vec![inferred(".")];
    all.extend(three);
    assert_eq!(profile.roots().used(), all);
}

/// A project each of whose stated roots is dropped is listed with its inferred roots and with every root that it drops, in the order stated, its own inferred root among them where its file states that folder.
///
/// Scenario: a tree holds `app.py`; `svc/src/svc/x.py`, with `svc/pyproject.toml`, which the reader reads as stating `svc/lib` and `svc/gen`, under neither of which a file stands; and `kit/pyproject.toml`, read as stating `kit` through the package `kit/core`, where no file stands, beside `kit/tool.py`. It is read and linked with no root given.
///
/// Expected behavior:
/// - `svc`'s project is rooted at `svc` and then `svc/src`, each inferred, and dropped `svc/lib` and then `svc/gen`, each stated by `svc/pyproject.toml`;
/// - `kit`'s project is rooted at `kit`, inferred, and dropped `kit`, stated by `kit/pyproject.toml` and judged by `kit/core`.
#[test]
fn a_project_whose_stated_roots_are_all_dropped_is_listed_with_its_inferred_roots() {
    let through = Reading::Roots(vec![StatedRoot::judged_by("kit", "kit/core").unwrap()]);
    let projects = MemoryProjects::new()
        .with(b"[svc]\n", stating(&["svc/lib", "svc/gen"]))
        .with(b"[kit]\n", through);
    let read = reading_with(
        &[
            (b"app.py", "x = 1\n"),
            (b"kit/pyproject.toml", "[kit]\n"),
            (b"kit/tool.py", "y = 2\n"),
            (b"svc/pyproject.toml", "[svc]\n"),
            (b"svc/src/svc/x.py", "z = 3\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    let by_project = profile.roots().by_project();
    assert_eq!(
        by_project.get(2),
        Some(&project(
            Some("svc/pyproject.toml"),
            vec![inferred("svc"), inferred("svc/src")],
            vec![
                dropped("svc/lib", "svc/pyproject.toml", None),
                dropped("svc/gen", "svc/pyproject.toml", None),
            ]
        ))
    );
    assert_eq!(
        by_project.get(1),
        Some(&project(
            Some("kit/pyproject.toml"),
            vec![inferred("kit")],
            vec![dropped("kit", "kit/pyproject.toml", Some("kit/core"))]
        ))
    );
}

/// A project passed over is listed with its inferred roots, with no root dropped, and with why, in the words of what read its file, for a form that is not read and for an invalid file alike.
///
/// Scenario: a tree holds `old/src/x.py`, with `old/pyproject.toml`, which the reader reads as of a form that is not read, `setup.py` standing beside the file; and `bad/y.py`, with `bad/pyproject.toml`, which it reads as invalid, the file being no TOML. It is read and linked with no root given.
///
/// Expected behavior:
/// - `bad`'s project is rooted at `bad`, inferred, dropped nothing, and carries the why of an invalid file, with the reader's words;
/// - `old`'s project is rooted at `old` and then `old/src`, each inferred, dropped nothing, and carries the why of a form that is not read, with the reader's words;
/// - the projects passed over are the same two, each with the same why.
#[test]
fn a_project_passed_over_is_listed_with_its_inferred_roots_and_why() {
    let (beside, broken) = ("`setup.py` stands beside the file", "the file is no TOML");
    let projects = MemoryProjects::new()
        .with(b"[old]\n", Reading::NotRead(beside.to_owned()))
        .with(b"[bad]\n", Reading::Invalid(broken.to_owned()));
    let read = reading_with(
        &[
            (b"bad/pyproject.toml", "[bad]\n"),
            (b"bad/y.py", "y = 2\n"),
            (b"old/pyproject.toml", "[old]\n"),
            (b"old/src/x.py", "x = 1\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    let invalid = Why::Invalid(broken.to_owned());
    let form = Why::Form(beside.to_owned());
    let passed = |file: &str, roots: &[&str], why: &Why| Project {
        file: Some(file.to_owned()),
        used: roots.iter().map(|root| inferred(root)).collect(),
        dropped: Vec::new(),
        why: Some(why.clone()),
    };
    assert_eq!(
        profile.roots().by_project().get(1),
        Some(&passed("bad/pyproject.toml", &["bad"], &invalid))
    );
    assert_eq!(
        profile.roots().by_project().get(2),
        Some(&passed("old/pyproject.toml", &["old", "old/src"], &form))
    );
    let flat: Vec<(&str, &Why)> = profile
        .roots()
        .passed()
        .iter()
        .map(|passed| (passed.file.as_str(), &passed.why))
        .collect();
    assert_eq!(
        flat,
        [
            ("bad/pyproject.toml", &invalid),
            ("old/pyproject.toml", &form)
        ]
    );
}

/// A folder that is a root of two projects is listed under each, with the source by which that project found it, and stands once among the codebase's roots, with the source of the first of them; a project that drops the same folder lists it as dropped.
///
/// Scenario: a tree holds `main.py` and `shared/kit/__init__.py`; the top's `pyproject.toml`, which the reader reads as stating `shared` through the package `shared/gone`, where no file stands; and `b/pyproject.toml` and `c/pyproject.toml`, each read as stating `shared`. It is read and linked with no root given.
///
/// Expected behavior:
/// - the codebase's roots are the top, inferred, and `shared`, stated by `b/pyproject.toml`;
/// - the top's project is rooted at the top, inferred, and dropped `shared`, judged by `shared/gone`;
/// - `b`'s project is rooted at `shared`, stated by `b/pyproject.toml`;
/// - `c`'s project is rooted at `shared`, stated by `c/pyproject.toml`, the file that the flat lists name nowhere.
#[test]
fn a_folder_that_is_a_root_of_two_projects_is_listed_under_each_with_its_own_source() {
    let through = Reading::Roots(vec![
        StatedRoot::judged_by("shared", "shared/gone").unwrap(),
    ]);
    let projects = MemoryProjects::new()
        .with(b"[top]\n", through)
        .with(b"[b]\n", stating(&["shared"]))
        .with(b"[c]\n", stating(&["shared"]));
    let read = reading_with(
        &[
            (b"b/pyproject.toml", "[b]\n"),
            (b"c/pyproject.toml", "[c]\n"),
            (b"main.py", "x = 1\n"),
            (b"pyproject.toml", "[top]\n"),
            (b"shared/kit/__init__.py", "y = 2\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    assert_eq!(
        profile.roots().used(),
        [inferred("."), stated("shared", "b/pyproject.toml")]
    );
    assert_eq!(
        profile.roots().by_project(),
        [
            project(
                Some("pyproject.toml"),
                vec![inferred(".")],
                vec![dropped("shared", "pyproject.toml", Some("shared/gone"))]
            ),
            project(
                Some("b/pyproject.toml"),
                vec![stated("shared", "b/pyproject.toml")],
                Vec::new()
            ),
            project(
                Some("c/pyproject.toml"),
                vec![stated("shared", "c/pyproject.toml")],
                Vec::new()
            ),
        ]
    );
}

/// Roots that are given leave the list by project empty: no project is read beside them.
///
/// Scenario: a tree holds `lib/x.py` and `app.py`, with a `pyproject.toml` at its top that the reader reads as stating `lib`. It is read and linked with the root `lib` given.
///
/// Expected behavior:
/// - the one root is `lib`, given;
/// - the list by project is empty.
#[test]
fn roots_that_are_given_leave_the_list_by_project_empty() {
    let projects = MemoryProjects::new().with(b"[top]\n", stating(&["lib"]));
    let read = reading_with(
        &[
            (b"app.py", "x = 1\n"),
            (b"lib/x.py", "y = 2\n"),
            (b"pyproject.toml", "[top]\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &["lib"]).unwrap();

    assert_eq!(
        profile.roots().used(),
        [Root {
            folder: "lib".to_owned(),
            source: Source::Given,
        }]
    );
    assert_eq!(profile.roots().by_project(), []);
}

/// The projects stand the top first and then in the order of their folders' paths, which is another order than that of their files' paths.
///
/// Scenario: a tree holds a `pyproject.toml`, each read as of a form that is not read, at its top, in `a`, in `a-x` and in `a/b`, with one file beside each. It is read and linked with no root given.
///
/// Expected behavior:
/// - the list by project names the top's file, then `a`'s, then `a-x`'s, then `a/b`'s: a folder before the folders under it;
/// - the projects passed over stand in the order of their files' paths: `a-x`'s, `a/b`'s, `a`'s, and the top's last.
#[test]
fn the_projects_stand_the_top_first_and_then_by_their_folders() {
    let not_read = |bytes: &[u8]| (bytes.to_vec(), Reading::NotRead("its backend".to_owned()));
    let projects = [
        not_read(b"[top]\n"),
        not_read(b"[a]\n"),
        not_read(b"[a-x]\n"),
        not_read(b"[a/b]\n"),
    ]
    .into_iter()
    .fold(MemoryProjects::new(), |projects, (bytes, reading)| {
        projects.with(&bytes, reading)
    });
    let read = reading_with(
        &[
            (b"a-x/pyproject.toml", "[a-x]\n"),
            (b"a-x/w.py", "w = 1\n"),
            (b"a/b/pyproject.toml", "[a/b]\n"),
            (b"a/b/z.py", "z = 1\n"),
            (b"a/pyproject.toml", "[a]\n"),
            (b"a/y.py", "y = 1\n"),
            (b"pyproject.toml", "[top]\n"),
            (b"x.py", "x = 1\n"),
        ],
        &projects,
    );

    let profile = profile_of(&read, &[]).unwrap();

    let listed: Vec<Option<&str>> = profile
        .roots()
        .by_project()
        .iter()
        .map(|project| project.file.as_deref())
        .collect();
    let passed: Vec<&str> = profile
        .roots()
        .passed()
        .iter()
        .map(|passed| passed.file.as_str())
        .collect();
    assert_eq!(
        listed,
        [
            Some("pyproject.toml"),
            Some("a/pyproject.toml"),
            Some("a-x/pyproject.toml"),
            Some("a/b/pyproject.toml"),
        ]
    );
    assert_eq!(
        passed,
        [
            "a-x/pyproject.toml",
            "a/b/pyproject.toml",
            "a/pyproject.toml",
            "pyproject.toml",
        ]
    );
}

/// The statements that name a package of the standard library are counted by statement, and its packages by their import roots.
///
/// Scenario: a tree holds `one.py`, whose one statement imports `os`, `sys` and `requests`; `two.py`, whose one statement imports `json` and `numpy`; and `three.py`, whose one statement imports `requests`. It is read and linked with no root given.
///
/// Expected behavior:
/// - three statements name an external package, and the packages are five;
/// - three packages are of the standard library, `json`, `os` and `sys`;
/// - two statements name one of them: the statement of `one.py`, which names two, is counted once, and that of `three.py` names none.
#[test]
fn the_statements_that_name_the_standard_library_are_counted_once_each() {
    let read = reading_with(
        &[
            (b"one.py", "import os\nimport sys\nimport requests\n"),
            (b"three.py", "import requests\n"),
            (b"two.py", "import json\nimport numpy\n"),
        ],
        &MemoryProjects::new(),
    );

    let profile = profile_of(&read, &[]).unwrap();

    let imports = profile.imports();
    assert_eq!((imports.external(), imports.packages().len()), (3, 5));
    assert_eq!(imports.standard_library_packages(), 3);
    assert_eq!(imports.standard_library_statements(), 2);
}
