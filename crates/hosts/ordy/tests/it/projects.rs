// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program over the files of a repository's projects: each project's `pyproject.toml` read for the roots that it states, a stated root dropped named with the file that states it, and a project passed over named with why; in `projects/roots.rs`, the roots inferred and given.

use std::path::Path;

use formats::{DroppedRoot, Listed, RootSource, Why};

use crate::profile::{fresh, placed, profiled, ran};

mod roots;

/// Makes a repository at `folder` that holds each of `files`, none recorded, as the user whose home is `home`; returns whether `git` made it.
pub(crate) fn repository(
    folder: &Path,
    home: &Path,
    files: &[(&str, &str)],
) -> std::io::Result<bool> {
    for (name, text) in files {
        placed(folder, name, text)?;
    }
    let made = ran("git", &["init", "--quiet"], folder, &[("HOME", home)])?;
    Ok(made.status.success())
}

/// Returns what the program prints when it is asked `profile` of `folder`, as the user whose home is `home`.
///
/// # Errors
///
/// Where the program cannot be started.
pub(crate) fn asked(folder: &Path, home: &Path) -> std::io::Result<std::process::Output> {
    let words = [std::ffi::OsStr::new("profile"), folder.as_os_str()];
    ran(env!("CARGO_BIN_EXE_ordy"), &words, home, &[("HOME", home)])
}

/// Returns the why of a project passed over for a form that is not read, with `detail` as the reader's words.
fn form(detail: &str) -> Why {
    Why::Form {
        detail: detail.to_owned(),
    }
}

/// The first repository's files: a project of hatchling whose package is `src` itself, two of its modules that import each other, and a project of a backend that is not read.
const STATED: [(&str, &str); 5] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"src\"]\n",
    ),
    ("src/__init__.py", ""),
    ("src/a.py", "import src.b\n"),
    ("src/b.py", "import src.a\n"),
    (
        "tools/pyproject.toml",
        "[build-system]\nbuild-backend = \"mesonpy\"\n",
    ),
];

/// The second repository's files: a project of `uv_build` whose root `lib` holds no file.
const ROOTLESS: [(&str, &str); 2] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = \"lib\"\n",
    ),
    ("app.py", ""),
];

/// Returns each root that `profile` uses, by its folder, with its source.
fn used(profile: &formats::Profile) -> Vec<(String, RootSource)> {
    let roots = profile.roots.used.items().iter();
    roots
        .map(|root| (root.folder.clone(), root.source.clone()))
        .collect()
}

/// Returns each project that `profile` passes over, by its file, with why.
fn passed(profile: &formats::Profile) -> Vec<(String, Why)> {
    let projects = profile.roots.passed_over.items().iter();
    projects
        .map(|passed| (passed.file.clone(), passed.why.clone()))
        .collect()
}

/// The program reads each project's file for its roots: the folders that it states and that hold a file are roots, one that holds none is dropped, and a project passed over, for a form that is not read or an invalid file, is rooted where it infers and named with why.
///
/// Scenario: three repositories that `git init` made. The first holds a project of hatchling whose `packages` names `src`, the package itself, whose `src/a.py` imports `src.b` and `src/b.py` imports `src.a`; and the project `tools`, whose backend is `mesonpy`. The second's project is of `uv_build` and names the `module-root` `lib`, which holds no file. The third's `pyproject.toml` is no TOML. The program is asked `profile` of each by its path.
///
/// Expected behavior:
/// - the three repositories are made, and each profile exits `0`;
/// - the first's one cycle holds `src/a.py` and `src/b.py`, under the top, stated by `pyproject.toml`, and `tools`, inferred; its one project passed over is `tools/pyproject.toml`, for a form that is not read, its build backend `mesonpy` named;
/// - the second drops `lib`, stated by `pyproject.toml`, which holds no file, is rooted at the top, inferred, and passes nothing over;
/// - the third is rooted at the top, inferred, and passes `pyproject.toml` over for its invalid file, in the words of the reader of TOML: a `pyproject.toml` that is no TOML holds no configuration for a profile, which reads it for `roots` alone.
#[test]
fn the_program_reads_each_project_s_file_for_its_roots() {
    let (room, home) = fresh("projects").unwrap();
    let (stated, rootless, broken) = (
        room.join("stated"),
        room.join("rootless"),
        room.join("broken"),
    );
    let made = [
        repository(&stated, &home, &STATED).unwrap(),
        repository(&rootless, &home, &ROOTLESS).unwrap(),
        repository(
            &broken,
            &home,
            &[("pyproject.toml", "[project\n"), ("app.py", "")],
        )
        .unwrap(),
    ];
    let ask = |folder: &Path| asked(folder, &home).unwrap();

    let answered = [ask(&stated), ask(&rootless), ask(&broken)];

    assert_eq!(made, [true, true, true]);
    let codes: Vec<Option<i32>> = answered
        .iter()
        .map(|printed| printed.status.code())
        .collect();
    assert_eq!(codes, [Some(0); 3]);
    let [first, second, third] = answered.map(|printed| profiled(&printed).unwrap());
    let largest = first.cycles.largest.as_ref().map(Listed::files);
    let cycle = ["src/a.py".to_owned(), "src/b.py".to_owned()];
    assert_eq!((first.cycles.count, largest), (1, Some(&cycle[..])));
    let stated_by = RootSource::Stated {
        file: "pyproject.toml".to_owned(),
    };
    assert_eq!(
        used(&first),
        [
            (".".to_owned(), stated_by),
            ("tools".to_owned(), RootSource::Inferred)
        ]
    );
    let unread = form("the build backend `mesonpy` is not read");
    assert_eq!(
        passed(&first),
        [("tools/pyproject.toml".to_owned(), unread)]
    );
    let top = [(".".to_owned(), RootSource::Inferred)];
    assert_eq!((used(&second), used(&third)), (top.to_vec(), top.to_vec()));
    assert_eq!(passed(&second), []);
    assert_eq!(
        second.roots.dropped.items(),
        [DroppedRoot {
            folder: "lib".to_owned(),
            file: "pyproject.toml".to_owned(),
            judged: None,
        }]
    );
    let invalid = passed(&third);
    assert!(
        matches!(&invalid[..], [(file, Why::Invalid { detail })] if file == "pyproject.toml" && detail.starts_with("the file is no TOML: ")),
        "{invalid:?}"
    );
}

/// The files of a repository whose project of setuptools finds its packages under `lib` and `plugins`, which holds no file of the codebase.
const DROPPING: [(&str, &str); 5] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"lib\", \"plugins\"]\n",
    ),
    ("lib/shop/__init__.py", ""),
    ("lib/shop/cart.py", "import shop.pricing\n"),
    ("lib/shop/pricing.py", "import shop.cart\n"),
    ("plugins/README.txt", "No plugin yet.\n"),
];

/// The files of a repository whose project of poetry-core names the package `shop` from `lib` and the package `extra` from `plugins`, which holds no file of the codebase.
const POETRY: [(&str, &str); 5] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"poetry.core.masonry.api\"\n[tool.poetry]\npackages = [{include = \"shop\", from = \"lib\"}, {include = \"extra\", from = \"plugins\"}]\n",
    ),
    ("lib/shop/__init__.py", ""),
    ("lib/shop/cart.py", "import shop.pricing\n"),
    ("lib/shop/pricing.py", "import shop.cart\n"),
    ("plugins/extra/README.txt", "No plugin yet.\n"),
];

/// The files of a repository whose project of hatchling names the packages `lib/shop` and `plugins/extra`, of which the second holds no file ending in `.py`, and nor does `plugins`.
const HATCHLING: [(&str, &str); 5] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"lib/shop\", \"plugins/extra\"]\n",
    ),
    ("lib/shop/__init__.py", ""),
    ("lib/shop/cart.py", "import shop.pricing\n"),
    ("lib/shop/pricing.py", "import shop.cart\n"),
    ("plugins/extra/README.txt", "No plugin yet.\n"),
];

/// The program drops each stated root that holds no file, whatever the backend that states it, keeps the project's other stated root, and names the root dropped.
///
/// Scenario: three repositories that `git init` made, each holding `lib/shop/cart.py`, which imports `shop.pricing`, and `lib/shop/pricing.py`, which imports `shop.cart`: one whose project of setuptools has the `where` `lib` and `plugins`, `plugins` holding `README.txt` alone; one whose project of poetry-core names `shop` from `lib` and `extra` from `plugins`, `plugins/extra` holding `README.txt` alone; and one whose project of hatchling names the packages `lib/shop` and `plugins/extra`, which holds `README.txt` alone. The program is asked `profile` of each by its path.
///
/// Expected behavior:
/// - each repository is made, and each profile exits `0`;
/// - in each, the one root is `lib`, stated by `pyproject.toml`, under which the one cycle holds `lib/shop/cart.py` and `lib/shop/pricing.py`;
/// - in each, `plugins` is dropped, stated by `pyproject.toml`, and no project is passed over; the first two name no path judged, which is the root itself, and the third names `plugins/extra`, the package.
#[test]
fn the_program_drops_a_stated_root_that_holds_no_file_and_keeps_the_others() {
    let (room, home) = fresh("dropping").unwrap();
    let (setuptools, poetry, hatchling) = (
        room.join("setuptools"),
        room.join("poetry"),
        room.join("hatchling"),
    );
    let made = [
        repository(&setuptools, &home, &DROPPING).unwrap(),
        repository(&poetry, &home, &POETRY).unwrap(),
        repository(&hatchling, &home, &HATCHLING).unwrap(),
    ];
    let ask = |folder: &Path| asked(folder, &home).unwrap();

    let printed = [ask(&setuptools), ask(&poetry), ask(&hatchling)];

    assert_eq!(made, [true, true, true]);
    for (printed, judged) in printed.into_iter().zip([None, None, Some("plugins/extra")]) {
        assert_eq!(printed.status.code(), Some(0));
        let profile = profiled(&printed).unwrap();
        let used: Vec<(String, RootSource)> = profile
            .roots
            .used
            .items()
            .iter()
            .map(|root| (root.folder.clone(), root.source.clone()))
            .collect();
        let stated = RootSource::Stated {
            file: "pyproject.toml".to_owned(),
        };
        assert_eq!(used, [("lib".to_owned(), stated)]);
        let cycle = [
            "lib/shop/cart.py".to_owned(),
            "lib/shop/pricing.py".to_owned(),
        ];
        let largest = profile.cycles.largest.as_ref().map(Listed::files);
        assert_eq!((profile.cycles.count, largest), (1, Some(&cycle[..])));
        assert_eq!(
            profile.roots.dropped.items(),
            [DroppedRoot {
                folder: "plugins".to_owned(),
                file: "pyproject.toml".to_owned(),
                judged: judged.map(str::to_owned),
            }]
        );
        assert_eq!(profile.roots.passed_over.total(), 0);
    }
}

/// The program drops a root that a project of hatchling states as the folder above a package, where the package holds no file of the codebase, though a file stands under the root: the root is no root, and a module under it is no name at the top.
///
/// Scenario: a repository that `git init` made holds a project of hatchling whose `packages` names `data/assets`, which holds `x.json` alone; `data/tool.py`; and `app.py`, which imports `tool`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - the one root is the top, inferred, and no project is passed over;
/// - `data` is dropped, stated by `pyproject.toml`, with `data/assets` as the path judged for it;
/// - the one statement of `app.py` names the external package `tool`: `data/tool.py` is not read through `data`.
#[test]
fn the_program_drops_a_root_whose_package_holds_no_file_though_a_file_stands_under_it() {
    let (room, home) = fresh("judged").unwrap();
    let files = [
        (
            "pyproject.toml",
            "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"data/assets\"]\n",
        ),
        ("data/assets/x.json", "{}\n"),
        ("data/tool.py", "x = 1\n"),
        ("app.py", "import tool\n"),
    ];
    let made = repository(&room, &home, &files).unwrap();

    let printed = asked(&room, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let used: Vec<(String, RootSource)> = profile
        .roots
        .used
        .items()
        .iter()
        .map(|root| (root.folder.clone(), root.source.clone()))
        .collect();
    assert_eq!(used, [(".".to_owned(), RootSource::Inferred)]);
    assert_eq!(profile.roots.passed_over.total(), 0);
    assert_eq!(
        profile.roots.dropped.items(),
        [DroppedRoot {
            folder: "data".to_owned(),
            file: "pyproject.toml".to_owned(),
            judged: Some("data/assets".to_owned()),
        }]
    );
    let named: Vec<(String, u64)> = profile
        .imports
        .external
        .packages
        .items()
        .iter()
        .map(|package| (package.name.clone(), package.statements))
        .collect();
    assert_eq!(named, [("tool".to_owned(), 1)]);
}

/// The program takes a link named `setup.py` beside a project's file for setuptools' own file, and so passes a project of setuptools over for its form; the reading of a project of another backend does not change for it.
///
/// Scenario: two repositories that `git init` made, each holding `lib/shop/__init__.py` and, at its top, a link `setup.py` that leads to `tools/setup.py`, which is not there: one whose project of setuptools lists the package `shop`, which names no folder, and one whose project of hatchling names the package `lib/shop`. The program is asked `profile` of each by its path.
///
/// Expected behavior:
/// - each repository is made, and each profile exits `0`;
/// - the first is rooted at the top, inferred, and passes `pyproject.toml` over for a form that is not read;
/// - the second is rooted at `lib`, stated by `pyproject.toml`, and passes nothing over;
/// - each leaves the link `setup.py` out, as leading to nothing: its target, `tools/setup.py`, is not there.
#[test]
fn the_program_takes_a_link_for_setuptools_own_file_of_a_project_of_setuptools_alone() {
    let (room, home) = fresh("linked-setup").unwrap();
    let (setuptools, hatchling) = (room.join("setuptools"), room.join("hatchling"));
    let files =
        |pyproject: &'static str| [("pyproject.toml", pyproject), ("lib/shop/__init__.py", "")];
    let made = [
        repository(&setuptools, &home, &files("[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools]\npackages = [\"shop\"]\n")).unwrap(),
        repository(&hatchling, &home, &files("[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"lib/shop\"]\n")).unwrap(),
    ];
    for folder in [&setuptools, &hatchling] {
        std::os::unix::fs::symlink("tools/setup.py", folder.join("setup.py")).unwrap();
    }

    let printed = [
        asked(&setuptools, &home).unwrap(),
        asked(&hatchling, &home).unwrap(),
    ];

    assert_eq!(made, [true, true]);
    let codes: Vec<Option<i32>> = printed
        .iter()
        .map(|printed| printed.status.code())
        .collect();
    assert_eq!(codes, [Some(0); 2]);
    let [first, second] = printed.map(|printed| profiled(&printed).unwrap());
    assert_eq!(used(&first), [(".".to_owned(), RootSource::Inferred)]);
    let beside = form("`setup.py` stands beside the file");
    assert_eq!(passed(&first), [("pyproject.toml".to_owned(), beside)]);
    let stated = RootSource::Stated {
        file: "pyproject.toml".to_owned(),
    };
    assert_eq!(used(&second), [("lib".to_owned(), stated)]);
    assert_eq!(passed(&second), []);
    let link = formats::LeftLink {
        path: "setup.py".to_owned(),
        why: formats::NotThrough::Nothing,
    };
    for profile in [&first, &second] {
        assert_eq!(
            profile.unread.left_out.links.items(),
            std::slice::from_ref(&link)
        );
    }
}

/// A project of setuptools whose file names its folder by `where` is read beside both of setuptools' own files, and its package's own imports are read through that folder.
///
/// Scenario: a repository that `git init` made, whose `pyproject.toml` finds packages under `lib`, with no namespaces, beside a `setup.py` that gives only extensions and a `setup.cfg` that holds no section of setuptools; `lib/shop/orm.py` imports `shop.util.typing`, which `lib/shop/util/typing.py` is. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - it is rooted at `lib`, stated by `pyproject.toml`, and passes nothing over;
/// - the one external package that it names is `setuptools`, which `setup.py` imports: `shop` is the codebase's own.
#[test]
fn a_file_that_names_its_folder_is_read_beside_setuptools_own_files() {
    let (room, home) = fresh("where-beside-setup").unwrap();
    let files = [
        (
            "pyproject.toml",
            "[build-system]\nrequires = [\"setuptools\"]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools]\ninclude-package-data = true\n[tool.setuptools.packages.find]\nwhere = [\"lib\"]\nnamespaces = false\n",
        ),
        (
            "setup.py",
            "from setuptools import setup\n\nsetup(cmdclass={}, ext_modules=[])\n",
        ),
        ("setup.cfg", "[db]\ndefault = sqlite://\n"),
        ("lib/shop/__init__.py", ""),
        ("lib/shop/util/__init__.py", ""),
        ("lib/shop/util/typing.py", "Literal = 1\n"),
        ("lib/shop/orm.py", "from shop.util.typing import Literal\n"),
    ];
    let made = repository(&room, &home, &files).unwrap();

    let printed = asked(&room, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let stated = RootSource::Stated {
        file: "pyproject.toml".to_owned(),
    };
    assert_eq!(used(&profile), [("lib".to_owned(), stated)]);
    assert_eq!(passed(&profile), []);
    let named: Vec<(String, u64)> = profile
        .imports
        .external
        .packages
        .items()
        .iter()
        .map(|package| (package.name.clone(), package.statements))
        .collect();
    assert_eq!(named, [("setuptools".to_owned(), 1)]);
}
