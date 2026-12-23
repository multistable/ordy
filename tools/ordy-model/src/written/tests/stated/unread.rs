// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states where it is invalid (1.30): no root, whatever its other keys give; the project is passed over, and its root inferred (1.19).

use super::super::super::{Reading, TOP, Value, Why, stated};
use super::{
    DEV_DIRS, FLAT, Held, MODULE, MODULE_ROOT, MODULES, PACKAGE_DIR, PACKAGES, PDM_DIR,
    POETRY_PACKAGES, WHEEL, WHERE, each_held, file, hatch, lib_dir, list, st, table, text,
};

/// Returns what an invalid file of the top's project gives, its package in its folder: the reading, the top as the root, inferred, and the project passed over for its invalid file.
fn invalid() -> Held {
    (
        Reading::Invalid,
        Ok(vec![TOP.to_owned()]),
        Some(Why::Invalid),
        Vec::new(),
    )
}

/// An invalid file of setuptools passes its project over, and its root is inferred, whatever its other keys give.
///
/// Scenario: projects of `setuptools.build_meta` at the tree's top, each with its package in its folder, whose `tool` is a text; whose `tool.setuptools` is a list; whose `package-dir` is a list; gives the empty name a number, beside a `where` of `src`; gives the empty name `../x`, above the top; gives `demo_pkg` the folder `/x`, from the system's root; whose `package-dir` gives the empty name `lib` beside a `packages` that is a text; whose `where` is a text; whose `find` is a text; whose `where` is `../x`, beside a `setup.py`; whose `py-modules` lists a number; and whose `packages` is a number.
///
/// Expected behavior:
/// - each of the twelve is read as invalid;
/// - the top's project is passed over for its invalid file, and rooted at the top, inferred.
#[test]
fn an_invalid_file_of_setuptools_passes_its_project_over_and_its_root_is_inferred() {
    let dir = |name: &str, folder: Value| st(vec![(PACKAGE_DIR, table(vec![(name, folder)]))]);
    let cases: [(Value, &[&str]); 12] = [
        (st(vec![(&["tool"], text("x"))]), FLAT),
        (st(vec![(&["tool", "setuptools"], list(&["x"]))]), FLAT),
        (st(vec![(PACKAGE_DIR, list(&["lib"]))]), FLAT),
        (
            st(vec![
                (PACKAGE_DIR, table(vec![("", Value::Other)])),
                (WHERE, list(&["src"])),
            ]),
            FLAT,
        ),
        (dir("", text("../x")), FLAT),
        (dir("demo_pkg", text("/x")), FLAT),
        (
            st(vec![(PACKAGE_DIR, lib_dir()), (PACKAGES, text("x"))]),
            FLAT,
        ),
        (st(vec![(WHERE, text("src"))]), FLAT),
        (st(vec![(PACKAGES, table(vec![("find", text("x"))]))]), FLAT),
        (
            st(vec![(WHERE, list(&["../x"]))]),
            &["demo_pkg/__init__.py", "setup.py"],
        ),
        (st(vec![(MODULES, Value::List(vec![Value::Other]))]), FLAT),
        (st(vec![(PACKAGES, Value::Other)]), FLAT),
    ];

    assert_eq!(each_held(&cases), vec![invalid(); 12]);
}

/// A file of no TOML, or an invalid file of another backend, passes its project over, and its root is inferred, whatever its other keys give.
///
/// Scenario: projects at the tree's top, each with its package in its folder: one whose file is no TOML; whose `build-system` is a text; whose backend is a number; of hatchling, whose `tool.hatch` is a number; whose wheel's `packages` is a text; names `/demo_pkg`, from the system's root; names the empty text; names `..`, above the top; whose `dev-mode-dirs` name the empty text, alone and beside the wheel's `packages` naming `demo_pkg`; name `/x`, from the system's root, beside the wheel's own `dev-mode-dirs`; whose wheel's `sources` stand beside a `packages` that is a text; of `uv_build`, whose `module-root` is a list, `../x`, above the top, and `/x`, from the system's root; of poetry-core, which lists a `packages` item that is no table, and an item whose `from` is a list; of flit-core, which names the module `a..b`, and names it by a list; and of pdm-backend, whose `package-dir` is a list, and `../x`, above the top.
///
/// Expected behavior:
/// - the file that is no TOML is read as invalid;
/// - each of the twenty others is read as invalid, and the top's project is passed over for its invalid file and rooted at the top, inferred.
#[test]
fn an_invalid_file_of_another_backend_passes_its_project_over_and_its_root_is_inferred() {
    let of = |backend: &str, keys: &'static [&'static str], value: Value| {
        file(Some(backend), vec![(keys, value)])
    };
    let poetry = |item: Value| {
        of(
            "poetry.core.masonry.api",
            POETRY_PACKAGES,
            Value::List(vec![item]),
        )
    };
    let sources: &[&str] = &["tool", "hatch", "build", "targets", "wheel", "sources"];
    let wheel_dirs: &[&str] = &[
        "tool",
        "hatch",
        "build",
        "targets",
        "wheel",
        "dev-mode-dirs",
    ];
    let cases: [(Value, &[&str]); 20] = [
        (
            file(None, vec![(&["build-system"], text("setuptools"))]),
            FLAT,
        ),
        (
            file(
                None,
                vec![(&["build-system", "build-backend"], Value::Other)],
            ),
            FLAT,
        ),
        (hatch(vec![(&["tool", "hatch"], Value::Other)]), FLAT),
        (hatch(vec![(WHEEL, text("src"))]), FLAT),
        (hatch(vec![(WHEEL, list(&["/demo_pkg"]))]), FLAT),
        (hatch(vec![(WHEEL, list(&[""]))]), FLAT),
        (hatch(vec![(WHEEL, list(&[".."]))]), FLAT),
        (hatch(vec![(DEV_DIRS, list(&[""]))]), FLAT),
        (
            hatch(vec![(DEV_DIRS, list(&[""])), (WHEEL, list(&["demo_pkg"]))]),
            FLAT,
        ),
        (
            hatch(vec![
                (DEV_DIRS, list(&["/x"])),
                (wheel_dirs, list(&["src"])),
            ]),
            FLAT,
        ),
        (
            hatch(vec![(sources, table(Vec::new())), (WHEEL, text("x"))]),
            FLAT,
        ),
        (of("uv_build", MODULE_ROOT, list(&["src"])), FLAT),
        (of("uv_build", MODULE_ROOT, text("../x")), FLAT),
        (of("uv_build", MODULE_ROOT, text("/x")), FLAT),
        (poetry(text("demo_pkg")), FLAT),
        (
            poetry(table(vec![
                ("include", text("demo_pkg")),
                ("from", list(&["lib"])),
            ])),
            FLAT,
        ),
        (of("flit_core.buildapi", MODULE, text("a..b")), FLAT),
        (of("flit_core.buildapi", MODULE, list(&["demo_pkg"])), FLAT),
        (of("pdm.backend", PDM_DIR, list(&["lib"])), FLAT),
        (of("pdm.backend", PDM_DIR, text("../x")), FLAT),
    ];
    let paths = vec![
        "demo_pkg/__init__.py".to_owned(),
        "pyproject.toml".to_owned(),
    ];

    assert_eq!(stated(TOP, None, &paths, &[]), Reading::Invalid);
    assert_eq!(each_held(&cases), vec![invalid(); 20]);
}

/// An invalid file of maturin passes its project over, and its root is inferred, whatever its other keys give.
///
/// Scenario: projects of `maturin` at the tree's top, each with its package in its folder: whose `python-source` is a list, `../x`, above the top, and `/x`, from the system's root; whose `module-name` is `a..b`, beside a `python-source` of `python` and alone; and whose `module-name` is a list.
///
/// Expected behavior:
/// - each of the six is read as invalid, and the top's project is passed over for its invalid file and rooted at the top, inferred.
#[test]
fn an_invalid_file_of_maturin_passes_its_project_over_and_its_root_is_inferred() {
    let source: &'static [&'static str] = &["tool", "maturin", "python-source"];
    let name: &'static [&'static str] = &["tool", "maturin", "module-name"];
    let maturin = |keyed: Vec<(&'static [&'static str], Value)>| file(Some("maturin"), keyed);
    let cases: [(Value, &[&str]); 6] = [
        (maturin(vec![(source, list(&["python"]))]), FLAT),
        (maturin(vec![(source, text("../x"))]), FLAT),
        (maturin(vec![(source, text("/x"))]), FLAT),
        (
            maturin(vec![(source, text("python")), (name, text("a..b"))]),
            FLAT,
        ),
        (maturin(vec![(name, text("a..b"))]), FLAT),
        (maturin(vec![(name, list(&["demo_pkg"]))]), FLAT),
    ];

    assert_eq!(each_held(&cases), vec![invalid(); 6]);
}
