// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's list by project: each project of a repository with its own roots, each with that project's own source and in the order stated, and the roots that it dropped; and a long name cut inside the words of a form that is not read.

use formats::{Bounded, DroppedRoot, Project, RootSource, UsedRoot, Why};

use crate::profile::{fresh, profiled};
use crate::projects::{asked, repository};

/// Returns the project of the list by project whose file is `file`, none for the top that holds none, whose own roots are `used`, in their order, which dropped `dropped`, and was not passed over.
fn listed(
    file: Option<&str>,
    used: &[(&str, RootSource)],
    dropped: &[(&str, Option<&str>)],
) -> Project {
    let by = file.unwrap_or_default();
    let dropped = dropped.iter().map(|(folder, judged)| DroppedRoot {
        folder: (*folder).to_owned(),
        file: by.to_owned(),
        judged: judged.map(str::to_owned),
    });
    Project {
        file: file.map(str::to_owned),
        used: Bounded::of(
            used.iter()
                .map(|(folder, source)| UsedRoot {
                    folder: (*folder).to_owned(),
                    source: source.clone(),
                })
                .collect(),
        ),
        dropped: Bounded::of(dropped.collect()),
        why: None,
    }
}

/// The program lists each project with its own roots: the top that holds no file, with its inferred root, and a project each of whose stated roots is dropped, with its inferred roots and the roots that it drops.
///
/// Scenario: a repository that `git init` made holds `app.py` at its top, which holds no `pyproject.toml`, and the project `svc`, of setuptools, whose `where` names `lib` and `gen`, neither of which is there, beside `svc/src/svc/__init__.py`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - the list by project holds the top's project first, with no file, which is rooted at the top, inferred; and then `svc`'s, which is rooted at `svc` and then `svc/src`, each inferred, and dropped `svc/lib` and `svc/gen`.
#[test]
fn the_program_lists_a_project_whose_stated_roots_are_all_dropped() {
    let (room, home) = fresh("listed").unwrap();
    let folder = room.join("shop");
    let files = [
        ("app.py", "import svc\n"),
        (
            "svc/pyproject.toml",
            "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"lib\", \"gen\"]\n",
        ),
        ("svc/src/svc/__init__.py", "import os\n"),
    ];
    let made = repository(&folder, &home, &files).unwrap();

    let printed = asked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    assert_eq!(
        profile.roots.by_project.items(),
        [
            listed(None, &[(".", RootSource::Inferred)], &[]),
            listed(
                Some("svc/pyproject.toml"),
                &[
                    ("svc", RootSource::Inferred),
                    ("svc/src", RootSource::Inferred)
                ],
                &[("svc/lib", None), ("svc/gen", None)]
            ),
        ]
    );
}

/// The program lists a folder under each project whose root it is, with that project's own source, and under the project that drops it as a root dropped.
///
/// Scenario: a repository that `git init` made holds `main.py` and `shared/kit/__init__.py`; at its top a project of hatchling whose `packages` names `shared/gone`, which is not there; and the projects `b` and `c`, of setuptools, each of whose `where` names `../shared`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - the roots are the top, inferred, and `shared`, stated by `b/pyproject.toml`;
/// - the list by project holds the top's project, which is rooted at the top, inferred, and dropped `shared`, judged by `shared/gone`; `b`'s, which is rooted at `shared`, stated by `b/pyproject.toml`; and `c`'s, which is rooted at `shared`, stated by `c/pyproject.toml`.
#[test]
fn the_program_lists_a_folder_under_each_project_whose_root_it_is() {
    let (room, home) = fresh("shared").unwrap();
    let folder = room.join("shop");
    let setuptools = "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"../shared\"]\n";
    let files = [
        ("b/pyproject.toml", setuptools),
        ("c/pyproject.toml", setuptools),
        ("main.py", "import kit\n"),
        (
            "pyproject.toml",
            "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"shared/gone\"]\n",
        ),
        ("shared/kit/__init__.py", "import os\n"),
    ];
    let made = repository(&folder, &home, &files).unwrap();

    let printed = asked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let stated = |file: &str| RootSource::Stated {
        file: file.to_owned(),
    };
    let used: Vec<(&str, &RootSource)> = profile
        .roots
        .used
        .items()
        .iter()
        .map(|root| (root.folder.as_str(), &root.source))
        .collect();
    assert_eq!(
        used,
        [
            (".", &RootSource::Inferred),
            ("shared", &stated("b/pyproject.toml"))
        ]
    );
    assert_eq!(
        profile.roots.by_project.items(),
        [
            listed(
                Some("pyproject.toml"),
                &[(".", RootSource::Inferred)],
                &[("shared", Some("shared/gone"))]
            ),
            listed(
                Some("b/pyproject.toml"),
                &[("shared", stated("b/pyproject.toml"))],
                &[]
            ),
            listed(
                Some("c/pyproject.toml"),
                &[("shared", stated("c/pyproject.toml"))],
                &[]
            ),
        ]
    );
}

/// The program lists a project's own roots in the order in which its file states them, names the first 100 of them and counts them all.
///
/// Scenario: a repository that `git init` made holds at its top a project of setuptools whose `where` names 101 folders, `m100` down to `m000`, in that order, each of which holds one file, `mod.py`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0` and is read by the format's reader;
/// - the list by project holds one project, of `pyproject.toml`, whose own roots count 101 and name 100: `m100` first and `m001` last, in the order stated, each stated by `pyproject.toml`;
/// - the roots of the codebase count 101 and name the same 100, in the same order.
#[test]
fn the_program_lists_a_project_s_own_roots_in_the_order_stated_and_names_100_of_101() {
    let (room, home) = fresh("ordered").unwrap();
    let folder = room.join("wide");
    let folders: Vec<String> = (0..=100).rev().map(|at| format!("m{at:03}")).collect();
    let stated: Vec<String> = folders.iter().map(|name| format!("\"{name}\"")).collect();
    let project = format!(
        "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [{}]\n",
        stated.join(", ")
    );
    let modules: Vec<String> = folders
        .iter()
        .map(|name| format!("{name}/mod.py"))
        .collect();
    let mut files = vec![("pyproject.toml", project.as_str())];
    files.extend(modules.iter().map(|path| (path.as_str(), "import os\n")));
    let made = repository(&folder, &home, &files).unwrap();

    let printed = asked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let named: Vec<UsedRoot> = folders
        .iter()
        .take(100)
        .map(|name| UsedRoot {
            folder: name.clone(),
            source: RootSource::Stated {
                file: "pyproject.toml".to_owned(),
            },
        })
        .collect();
    let projects = profile.roots.by_project.items();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].file.as_deref(), Some("pyproject.toml"));
    assert_eq!(projects[0].used.total(), 101);
    assert_eq!(projects[0].used.items(), named);
    assert_eq!(profile.roots.used.total(), 101);
    assert_eq!(profile.roots.used.items(), named);
}

/// The program names a long backend cut inside the words of a form that is not read, which stand whole, and writes a backtick of the name so that it ends no backticks of the words.
///
/// Scenario: a repository that `git init` made holds `app.py` and the project `kit`, whose file names a backend of 130 characters: `odd`, a backtick, and 126 times `b`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - `kit`'s project is passed over for a form that is not read, in the words below: `odd`, the backtick as `\x60`, 41 times `b` and `…` between the words' own backticks, and then, whole, that the backend is not read.
#[test]
fn the_program_cuts_a_long_backend_s_name_inside_words_that_stand_whole() {
    let (room, home) = fresh("quoted").unwrap();
    let folder = room.join("shop");
    let kit = format!(
        "[build-system]\nbuild-backend = \"odd`{}\"\n",
        "b".repeat(126)
    );
    let files = [
        ("app.py", "import kit\n"),
        ("kit/pyproject.toml", kit.as_str()),
        ("kit/core.py", "import os\n"),
    ];
    let made = repository(&folder, &home, &files).unwrap();

    let printed = asked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let passed: Vec<Option<&Why>> = profile
        .roots
        .by_project
        .items()
        .iter()
        .map(|project| project.why.as_ref())
        .collect();
    let words = format!(
        "the build backend `odd\\x60{}…` is not read",
        "b".repeat(41)
    );
    assert_eq!(passed, [None, Some(&Why::Form { detail: words })]);
}
