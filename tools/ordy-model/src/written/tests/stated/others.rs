// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of flit-core, `uv_build`, poetry-core, pdm-backend or maturin states of its roots (1.27, 1.28), and a folder read from a project's folder (1.24).

use super::super::super::{Reading, StatedRoot, TOP, Value, stated};
use super::{
    FLAT, Keyed, LIB, MODULE, MODULE_ROOT, PDM_DIR, POETRY_PACKAGES, SRC, THREE, each_held, file,
    nothing, states, table, text, through,
};

/// The four other backends.
const BACKENDS: [&str; 4] = [
    "flit_core.buildapi",
    "uv_build",
    "poetry.core.masonry.api",
    "pdm.backend",
];

/// Returns the file of a project of `backend` with the one key `keyed`.
fn one(backend: &str, keyed: Keyed<'_>) -> Value {
    file(Some(backend), vec![keyed])
}

/// Returns the file of a project of poetry-core whose `packages` include each name of `froms` from its folder, or from none where it is empty.
fn poetry(froms: &[(&str, &str)]) -> Value {
    let items = froms
        .iter()
        .map(|(include, from)| {
            let mut item = vec![("include", text(include))];
            if !from.is_empty() {
                item.push(("from", text(from)));
            }
            table(item)
        })
        .collect();
    one(
        "poetry.core.masonry.api",
        (POETRY_PACKAGES, Value::List(items)),
    )
}

/// The package `demo_pkg` in the project's folder, and a module under `src`: the root inferred would be `src`.
const FLAT_AND_SRC: &[&str] = &["demo_pkg/__init__.py", "src/tool.py"];

/// A project of flit-core is rooted at the folder, `src` or its own, under which the module that it names stands.
///
/// Scenario: projects of `flit_core.buildapi` at the tree's top, as flit-core 4.2.0 builds each in place, whose `module.name` is `other_mod`, a package under `src`; `demo_pkg`, a package in the project's folder beside a module under `src`; `demo_mod`, a file `src/demo_mod.py`; and `demo_pkg.sub`, a package under `src/demo_pkg`.
///
/// Expected behavior:
/// - the first states `src`; the second the top, which no inference gives where a file stands under `src`; the third `src`; and the fourth `src`.
#[test]
fn a_project_of_flit_core_is_rooted_where_its_module_stands() {
    let flit = |name: &str| one("flit_core.buildapi", (MODULE, text(name)));
    let cases: [(Value, &[&str]); 4] = [
        (flit("other_mod"), &["src/other_mod/__init__.py"]),
        (flit("demo_pkg"), FLAT_AND_SRC),
        (flit("demo_mod"), &["src/demo_mod.py"]),
        (flit("demo_pkg.sub"), &["src/demo_pkg/sub/__init__.py"]),
    ];

    assert_eq!(
        each_held(&cases),
        [
            states(&["src"]),
            states(&[TOP]),
            states(&["src"]),
            states(&["src"]),
        ]
    );
}

/// A project of `uv_build`, poetry-core or pdm-backend is rooted at the folder that its key names.
///
/// Scenario: projects at the tree's top, as the `uv_build` of uv 0.13.6, poetry-core 2.5.0 and pdm-backend 2.5.0 build each in place: of `uv_build`, whose `module-root` is the empty text and `lib`; of poetry-core, whose `packages` take `demo_pkg` from `lib`; three packages from `b`, `c` and `a`; `demo_pkg` from no folder, beside a module under `src`; and none, its package under `src`; and of pdm-backend, whose `package-dir` is `lib`.
///
/// Expected behavior:
/// - `uv_build`'s state the top and `lib`;
/// - poetry-core's state `lib`; `a`, `b` and `c`, in the order of their paths; the top alone, where inference would give `src` after it; and, for its empty `packages`, nothing, the roots inferred at the top and then `src`;
/// - pdm-backend's states `lib`.
#[test]
fn a_project_of_uv_build_poetry_core_or_pdm_backend_is_rooted_where_its_key_says() {
    let cases: [(Value, &[&str]); 7] = [
        (one("uv_build", (MODULE_ROOT, text(""))), FLAT),
        (one("uv_build", (MODULE_ROOT, text("lib"))), LIB),
        (poetry(&[("demo_pkg", "lib")]), LIB),
        (
            poetry(&[("demo_pkg", "b"), ("two", "c"), ("one", "a")]),
            THREE,
        ),
        (poetry(&[("demo_pkg", "")]), FLAT_AND_SRC),
        (poetry(&[]), SRC),
        (one("pdm.backend", (PDM_DIR, text("lib"))), LIB),
    ];

    let got = each_held(&cases);

    assert_eq!(got[0..2], [states(&[TOP]), states(&["lib"])]);
    assert_eq!(
        got[2..6],
        [
            states(&["lib"]),
            states(&["a", "b", "c"]),
            states(&[TOP]),
            nothing(&[TOP, "src"]),
        ]
    );
    assert_eq!(got[6], states(&["lib"]));
}

/// maturin's folder of the Python sources.
const PYTHON_SOURCE: &[&str] = &["tool", "maturin", "python-source"];
/// maturin's name of the module that it builds.
const MODULE_NAME: &[&str] = &["tool", "maturin", "module-name"];

/// A project of maturin is rooted at the folder that its `python-source` names, judged by the package that its `module-name` names under it, where it names one.
///
/// Scenario: projects of `maturin` at the tree's top, as maturin 1.16.0 builds each in place: whose `python-source` is `python` and `module-name` `demo_pkg._native`, its package `python/demo_pkg`; the same keys, with `python/other` the one package; `python-source` `python` alone, its package `python/demo_pkg`; `module-name` `demo_pkg._native` alone, its package in its folder; `python-source` `./src/` and `module-name` `demo_pkg`, its package under `src`; and no key, its package under `src`.
///
/// Expected behavior:
/// - the first states `python`, judged by `python/demo_pkg`, and is rooted there;
/// - the second states the same, and drops `python`, where its package holds no file, so that it is rooted at the top, inferred;
/// - the third states `python`, judged by itself;
/// - the fourth states nothing, and is rooted at the top, inferred;
/// - the fifth states `src`, judged by `src/demo_pkg`;
/// - the last states nothing, and is rooted at the top and then `src`, inferred.
#[test]
fn a_project_of_maturin_is_rooted_at_its_python_source() {
    let maturin = |keyed: Vec<Keyed<'_>>| file(Some("maturin"), keyed);
    let named = || (MODULE_NAME, text("demo_pkg._native"));
    let python = || (PYTHON_SOURCE, text("python"));
    let cases: [(Value, &[&str]); 6] = [
        (
            maturin(vec![python(), named()]),
            &["python/demo_pkg/__init__.py"],
        ),
        (
            maturin(vec![python(), named()]),
            &["python/other/__init__.py"],
        ),
        (maturin(vec![python()]), &["python/demo_pkg/__init__.py"]),
        (maturin(vec![named()]), FLAT),
        (
            maturin(vec![
                (PYTHON_SOURCE, text("./src/")),
                (MODULE_NAME, text("demo_pkg")),
            ]),
            SRC,
        ),
        (maturin(Vec::new()), SRC),
    ];

    let got = each_held(&cases);

    let judged = [("python", "python/demo_pkg")];
    assert_eq!(
        got[0..2],
        [
            through(&judged, &["python"], &[]),
            through(&judged, &[TOP], &["python"]),
        ]
    );
    assert_eq!(
        got[2..],
        [
            states(&["python"]),
            nothing(&[TOP]),
            through(&[("src", "src/demo_pkg")], &["src"], &[]),
            nothing(&[TOP, "src"]),
        ]
    );
}

/// A project of one of the four other backends that states no key states nothing, and its roots are inferred.
///
/// Scenario: projects of flit-core, `uv_build`, poetry-core and pdm-backend at the tree's top, each with no key, its package under `src` and then in its folder.
///
/// Expected behavior:
/// - each states nothing, and is rooted at the top and then `src` where its package stands under `src`, and at the top alone where it stands in its folder.
#[test]
fn a_project_of_the_four_other_backends_with_no_key_is_rooted_where_it_is_inferred() {
    let cases: Vec<(Value, &[&str])> = BACKENDS
        .iter()
        .flat_map(|backend| {
            [
                (file(Some(backend), Vec::new()), SRC),
                (file(Some(backend), Vec::new()), FLAT),
            ]
        })
        .collect();

    let inferred: Vec<_> = BACKENDS
        .iter()
        .flat_map(|_| [nothing(&[TOP, "src"]), nothing(&[TOP])])
        .collect();
    assert_eq!(each_held(&cases), inferred);
}

/// A folder that a key names is read from the project's folder.
///
/// Scenario: a project at `p`, of `uv_build`, names its `module-root` as `./src/`, `src/.`, `.`, the empty text and `../shared`; the tree holds `p/pyproject.toml` alone.
///
/// Expected behavior:
/// - the first two state `p/src`, the next two `p`, and the last `shared`, the folder beside `p`.
#[test]
fn a_folder_that_a_key_names_is_read_from_the_project_s_folder() {
    let paths = vec!["p/pyproject.toml".to_owned()];
    let module_root = |root: &str| {
        let file = one("uv_build", (MODULE_ROOT, text(root)));
        stated("p", Some(&file), &paths, &[])
    };

    let readings: Vec<Reading> = ["./src/", "src/.", ".", "", "../shared"]
        .into_iter()
        .map(module_root)
        .collect();

    let stating = |folder: &str| Reading::Roots(vec![StatedRoot::itself(folder)]);
    assert_eq!(
        readings,
        [
            stating("p/src"),
            stating("p/src"),
            stating("p"),
            stating("p"),
            stating("shared"),
        ]
    );
}
