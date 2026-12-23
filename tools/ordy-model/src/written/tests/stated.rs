// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots (1.23 to 1.31): the layouts that a build of a project in place puts on Python's path, as measured on the backends' versions that section 5 names, each held as the reading and as the roots found from it. This file holds setuptools and hatchling's packages; `stated/hatchling.rs` hatchling's `dev-mode-dirs` and a project of hatchling away from the top; `stated/others.rs` the four other backends, and a folder read from a project's folder; `stated/forms.rs` each form that is not read; `stated/unread.rs` each invalid file.

use std::collections::BTreeMap;
use std::path::Path;

use super::super::{Beside, Project, Reading, StatedRoot, TOP, Unfound, Value, Why, roots, stated};
use super::itself;

mod forms;
mod hatchling;
mod others;
mod unread;

/// Returns `text` as a value of a file.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the list of `texts` as a value of a file.
fn list(texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|each| text(each)).collect())
}

/// Returns the table of `pairs` as a value of a file.
fn table(pairs: Vec<(&str, Value)>) -> Value {
    Value::Table(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// Puts `value` at `keys` of `fields`, making the tables on the way.
fn put(fields: &mut BTreeMap<String, Value>, keys: &[&str], value: Value) {
    let Some((first, rest)) = keys.split_first() else {
        return;
    };
    if rest.is_empty() {
        fields.insert((*first).to_owned(), value);
        return;
    }
    let inner = fields
        .entry((*first).to_owned())
        .or_insert_with(|| Value::Table(BTreeMap::new()));
    if let Value::Table(inner) = inner {
        put(inner, rest, value);
    }
}

/// A key's path from a file's top, and its value.
type Keyed<'k> = (&'k [&'k str], Value);

/// Returns the file of the project `demo-pkg`, built by `backend` or by none, with each of `keyed` put in it, in its order.
fn file(backend: Option<&str>, keyed: Vec<Keyed<'_>>) -> Value {
    let mut fields = BTreeMap::new();
    put(&mut fields, &["project", "name"], text("demo-pkg"));
    if let Some(backend) = backend {
        put(
            &mut fields,
            &["build-system", "build-backend"],
            text(backend),
        );
    }
    for (keys, value) in keyed {
        put(&mut fields, keys, value);
    }
    Value::Table(fields)
}

/// What a case gives: the reading of the project's file; the roots found from it, or why there are none; why the project is passed over, where it is; and the stated roots dropped, in the order stated.
type Held = (
    Reading,
    Result<Vec<String>, Unfound>,
    Option<Why>,
    Vec<String>,
);

/// Returns what stands beside the file of a project at the tree's top, of `files`: each file that stands in no folder, by its name.
fn beside(files: &[&str]) -> Vec<Beside> {
    files
        .iter()
        .filter(|path| !path.contains('/'))
        .map(|name| Beside::File((*name).to_owned()))
        .collect()
}

/// Returns what a tree whose top is the one project gives, with `file` as its `pyproject.toml` and `files` beside it.
fn held(file: &Value, files: &[&str]) -> Held {
    let mut paths: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
    paths.push("pyproject.toml".to_owned());
    let reading = stated(TOP, Some(file), &paths, &beside(files));
    let codebase: Vec<String> = paths
        .iter()
        .filter(|path| {
            Path::new(path)
                .extension()
                .is_some_and(|ending| ending == "py")
        })
        .cloned()
        .collect();
    let project = Project {
        folder: TOP.to_owned(),
        states: reading.states(),
    };
    let found = roots(&codebase, &[], &[project]);
    let why = found
        .as_ref()
        .ok()
        .and_then(|found| found.passed().into_iter().next())
        .map(|passed| passed.why);
    let dropped = found.as_ref().map_or_else(
        |_| Vec::new(),
        |found| {
            found
                .dropped()
                .into_iter()
                .map(|dropped| dropped.root)
                .collect()
        },
    );
    let folders = found.map(|found| found.roots().into_iter().map(|root| root.folder).collect());
    (reading, folders, why, dropped)
}

/// Returns what each of `cases`, a file with the files beside it, gives.
fn each_held(cases: &[(Value, &[&str])]) -> Vec<Held> {
    cases
        .iter()
        .map(|(file, files)| held(file, files))
        .collect()
}

/// Returns `folders` as the roots that a reading finds.
fn found(folders: &[&str]) -> Vec<String> {
    folders.iter().map(|folder| (*folder).to_owned()).collect()
}

/// Returns what a file that states `folders` gives, where each holds a file: the reading, those folders as the roots, and none dropped.
fn states(folders: &[&str]) -> Held {
    dropping(folders, folders, &[])
}

/// Returns what a file that states `folders` gives, each judged by itself, where those of `dropped` hold no file: the reading, `roots` as the roots found, and those dropped.
fn dropping(folders: &[&str], roots: &[&str], dropped: &[&str]) -> Held {
    (
        Reading::Roots(itself(folders)),
        Ok(found(roots)),
        None,
        found(dropped),
    )
}

/// Returns what a file gives that states each root of `stated` as the folder above a package, the pair's second, which is the path judged for it: the reading; `roots` as the roots found; and `dropped`, the roots dropped, in the order stated.
fn through(stated: &[(&str, &str)], roots: &[&str], dropped: &[&str]) -> Held {
    let stated = stated.iter().map(|(root, judged)| {
        StatedRoot::judged_by(root, judged).expect("a path judged at or under its root")
    });
    (
        Reading::Roots(stated.collect()),
        Ok(found(roots)),
        None,
        found(dropped),
    )
}

/// Returns what a file that states nothing gives: the reading, and `inferred` as the roots.
fn nothing(inferred: &[&str]) -> Held {
    (Reading::Nothing, Ok(found(inferred)), None, Vec::new())
}

/// The package `demo_pkg` under `src`.
const SRC: &[&str] = &["src/demo_pkg/__init__.py"];
/// The package `demo_pkg` in the project's folder.
const FLAT: &[&str] = &["demo_pkg/__init__.py"];
/// The package `demo_pkg` under `lib`.
const LIB: &[&str] = &["lib/demo_pkg/__init__.py"];
/// Three packages, under `b`, `c` and `a`.
const THREE: &[&str] = &[
    "b/demo_pkg/__init__.py",
    "c/two/__init__.py",
    "a/one/__init__.py",
];

/// setuptools' folders by package name.
const PACKAGE_DIR: &[&str] = &["tool", "setuptools", "package-dir"];
/// setuptools' list or table of packages.
const PACKAGES: &[&str] = &["tool", "setuptools", "packages"];
/// The folders where setuptools finds packages.
const WHERE: &[&str] = &["tool", "setuptools", "packages", "find", "where"];
/// setuptools' modules.
const MODULES: &[&str] = &["tool", "setuptools", "py-modules"];

/// Returns setuptools' `package-dir` that gives the empty name `lib`.
fn lib_dir() -> Value {
    table(vec![("", text("lib"))])
}

/// Returns the file of a project of `setuptools.build_meta` with each of `keyed`.
fn st(keyed: Vec<Keyed<'_>>) -> Value {
    file(Some("setuptools.build_meta"), keyed)
}

/// A project of setuptools, or of no backend, is rooted where a build of it in place finds its packages, `find` before `package-dir`.
///
/// Scenario: projects at the tree's top, as setuptools 84.2.1 builds each in place: of `setuptools.build_meta`, no key, the package under `src` and in the folder; `package-dir` giving the empty name `lib`; `where` of `src`; `where` of `b`, `c` and `a`; `where` of `src` and `./src`; a `find` with no `where`, the package under `src`; `packages` listing the package; `py-modules` listing a module; `package-dir` of `lib` beside `where` of `src`, the package under `src` and another under `lib`; `package-dir` of `lib` beside `packages`, and beside `py-modules`; of no backend, no key, and `package-dir` of `lib`; and of `setuptools.build_meta:__legacy__`, `package-dir` of `lib`.
///
/// Expected behavior:
/// - the files with no key state nothing, and are rooted at the top and then `src`, and at the top;
/// - `package-dir` states `lib`; `where` states `src`, `b`, `c` and `a` in the order written, and `src` once for `src` and `./src`; a `find` with no `where` states the top;
/// - `packages` and `py-modules` state the top;
/// - beside `package-dir`, `where` states `src`, and `packages` and `py-modules` state `lib`;
/// - with no backend, nothing and `lib`; with the legacy backend, `lib`.
#[test]
fn a_project_of_setuptools_is_rooted_where_its_build_finds_its_packages() {
    let find = table(vec![("find", table(Vec::new()))]);
    let cases: [(Value, &[&str]); 15] = [
        (st(Vec::new()), SRC),
        (st(Vec::new()), FLAT),
        (st(vec![(PACKAGE_DIR, lib_dir())]), LIB),
        (st(vec![(WHERE, list(&["src"]))]), SRC),
        (st(vec![(WHERE, list(&["b", "c", "a"]))]), THREE),
        (st(vec![(WHERE, list(&["src", "./src"]))]), SRC),
        (st(vec![(PACKAGES, find)]), SRC),
        (st(vec![(PACKAGES, list(&["demo_pkg"]))]), FLAT),
        (st(vec![(MODULES, list(&["demo_mod"]))]), &["demo_mod.py"]),
        (
            st(vec![(PACKAGE_DIR, lib_dir()), (WHERE, list(&["src"]))]),
            &["src/demo_pkg/__init__.py", "lib/other/__init__.py"],
        ),
        (
            st(vec![
                (PACKAGE_DIR, lib_dir()),
                (PACKAGES, list(&["demo_pkg"])),
            ]),
            LIB,
        ),
        (
            st(vec![
                (PACKAGE_DIR, lib_dir()),
                (MODULES, list(&["demo_mod"])),
            ]),
            &["lib/demo_mod.py"],
        ),
        (file(None, Vec::new()), SRC),
        (file(None, vec![(PACKAGE_DIR, lib_dir())]), LIB),
        (
            file(
                Some("setuptools.build_meta:__legacy__"),
                vec![(PACKAGE_DIR, lib_dir())],
            ),
            LIB,
        ),
    ];

    let got = each_held(&cases);

    assert_eq!(got[0..2], [nothing(&[TOP, "src"]), nothing(&[TOP])]);
    assert_eq!(
        got[2..7],
        [
            states(&["lib"]),
            states(&["src"]),
            states(&["b", "c", "a"]),
            states(&["src"]),
            states(&[TOP]),
        ]
    );
    assert_eq!(got[7..9], [states(&[TOP]), states(&[TOP])]);
    assert_eq!(
        got[9..12],
        [states(&["src"]), states(&["lib"]), states(&["lib"])]
    );
    assert_eq!(
        got[12..15],
        [nothing(&[TOP, "src"]), states(&["lib"]), states(&["lib"])]
    );
}

/// hatchling's wheel's packages.
const WHEEL: &[&str] = &["tool", "hatch", "build", "targets", "wheel", "packages"];
/// hatchling's build-level packages.
const BUILD_PACKAGES: &[&str] = &["tool", "hatch", "build", "packages"];
/// hatchling's folders for a build in place.
const DEV_DIRS: &[&str] = &["tool", "hatch", "build", "dev-mode-dirs"];
/// hatchling's files forced into the wheel.
const FORCE_INCLUDE: &[&str] = &[
    "tool",
    "hatch",
    "build",
    "targets",
    "wheel",
    "force-include",
];

/// flit-core's module's name.
const MODULE: &[&str] = &["tool", "flit", "module", "name"];
/// `uv_build`'s folder of modules.
const MODULE_ROOT: &[&str] = &["tool", "uv", "build-backend", "module-root"];
/// poetry-core's packages.
const POETRY_PACKAGES: &[&str] = &["tool", "poetry", "packages"];
/// pdm-backend's folder of packages.
const PDM_DIR: &[&str] = &["tool", "pdm", "build", "package-dir"];

/// Returns the file of a project of hatchling with each of `keyed`.
fn hatch(keyed: Vec<Keyed<'_>>) -> Value {
    file(Some("hatchling.build"), keyed)
}

/// Returns the file of a project of hatchling whose wheel's `packages` are `names`.
fn wheel(names: &[&str]) -> Value {
    hatch(vec![(WHEEL, list(names))])
}

/// A project of hatchling states the folder above each package that it names, with the package as the path judged for it, the packages taken by the number of their parts and then by their paths, and is rooted at each such folder whose package holds a file.
///
/// Scenario: projects of `hatchling.build` at the tree's top, each of whose packages is or holds a file ending in `.py`, so that the folders stated are those that hatchling 1.33.0 puts on the path when it builds the project in place: no key, the package under `src` and in the folder; the wheel's `packages` naming `lib/demo_pkg`; `src`, itself the package; `b/demo_pkg`, `c/two` and `a/one`; `src/core` and `src-extra/plugin`; `src/demo_pkg/.`; `src/demo_pkg/..`; the module file `lib/demo_mod.py`; `a/b/pkg`, of three parts; an empty list, the package under `src`; `src/demo_pkg` with a `force-include`; `src/demo_pkg` and `src-extra/ns/plugin`; `a/b/pkg` and `z/pkg2`; and `.` and `src/..`, the project's folder itself, the package in the folder.
///
/// Expected behavior:
/// - the files with no key state nothing, and are rooted at the top and then `src`, and at the top;
/// - the wheel's packages state `lib`; the top; `a`, `b` and `c`; `src-extra` and then `src`; `src`; the top; `lib`; `a/b`; the top for the empty list; and `src` beside the `force-include`: each with its package as the path judged, `lib/demo_mod.py`, one file, among them, and the top of the empty list judged by itself; and each is a root;
/// - packages of different depths state the shallower first: `src` and then `src-extra/ns`, and `z` and then `a/b`;
/// - a package that is the project's folder states that folder, the top, judged by itself.
#[test]
fn a_project_of_hatchling_is_rooted_above_its_packages() {
    let forced = hatch(vec![
        (WHEEL, list(&["src/demo_pkg"])),
        (
            FORCE_INCLUDE,
            table(vec![("extra/tool.py", text("demo_pkg/tool.py"))]),
        ),
    ]);
    let cases: [(Value, &[&str]); 16] = [
        (hatch(Vec::new()), SRC),
        (hatch(Vec::new()), FLAT),
        (wheel(&["lib/demo_pkg"]), LIB),
        (
            wheel(&["src"]),
            &["src/__init__.py", "src/contexts/__init__.py"],
        ),
        (wheel(&["b/demo_pkg", "c/two", "a/one"]), THREE),
        (
            wheel(&["src/core", "src-extra/plugin"]),
            &["src/core/__init__.py", "src-extra/plugin/__init__.py"],
        ),
        (wheel(&["src/demo_pkg/."]), SRC),
        (wheel(&["src/demo_pkg/.."]), SRC),
        (wheel(&["lib/demo_mod.py"]), &["lib/demo_mod.py"]),
        (wheel(&["a/b/pkg"]), &["a/b/pkg/__init__.py"]),
        (wheel(&[]), SRC),
        (forced, &["src/demo_pkg/__init__.py", "extra/tool.py"]),
        (
            wheel(&["src/demo_pkg", "src-extra/ns/plugin"]),
            &[
                "src/demo_pkg/__init__.py",
                "src-extra/ns/plugin/__init__.py",
            ],
        ),
        (
            wheel(&["a/b/pkg", "z/pkg2"]),
            &["a/b/pkg/__init__.py", "z/pkg2/__init__.py"],
        ),
        (wheel(&["."]), FLAT),
        (wheel(&["src/.."]), FLAT),
    ];

    let got = each_held(&cases);

    let stated: [&[(&str, &str)]; 14] = [
        &[("lib", "lib/demo_pkg")],
        &[(TOP, "src")],
        &[("a", "a/one"), ("b", "b/demo_pkg"), ("c", "c/two")],
        &[("src-extra", "src-extra/plugin"), ("src", "src/core")],
        &[("src", "src/demo_pkg")],
        &[(TOP, "src")],
        &[("lib", "lib/demo_mod.py")],
        &[("a/b", "a/b/pkg")],
        &[(TOP, TOP)],
        &[("src", "src/demo_pkg")],
        &[
            ("src", "src/demo_pkg"),
            ("src-extra/ns", "src-extra/ns/plugin"),
        ],
        &[("z", "z/pkg2"), ("a/b", "a/b/pkg")],
        &[(TOP, TOP)],
        &[(TOP, TOP)],
    ];
    assert_eq!(got[0..2], [nothing(&[TOP, "src"]), nothing(&[TOP])]);
    let rooted = stated.map(|pairs| {
        let roots: Vec<&str> = pairs.iter().map(|(root, _)| *root).collect();
        through(pairs, &roots, &[])
    });
    assert_eq!(got[2..], rooted);
}
