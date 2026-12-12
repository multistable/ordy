// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reach of programs that load modules by a loop over constants, the
//! names that a listing gives, a function that a module re-exports or that
//! a function imports under `global`, or a name that is no identifier, held
//! to what `CPython` loaded.

use super::{asked, listed};
use crate::profile::{fresh, placed, ran};

/// The files of three packages, a module of models and a module of helpers, one of which re-exports `import_module`, beside nine programs, each loading them by a loop over constants, a listing's names, a module's own `__path__`, a function of its own named as a library's, a library's function that another module re-exports or that a function imports under `global`, a patch of a mapping or of a target with a `:`, or a name that is no identifier.
const LOOPED: [(&str, &str); 21] = [
    ("app/__init__.py", ""),
    (
        "app/models.py",
        "REGISTRY = {}\n\n\nclass Thing:\n    attribute = 1\n",
    ),
    ("app/plugins/__init__.py", ""),
    ("app/plugins/csv.py", ""),
    ("app/tools/__init__.py", ""),
    ("app/tools/zip.py", ""),
    ("app/migrations/__init__.py", ""),
    ("app/migrations/0001_initial.py", ""),
    ("other/__init__.py", ""),
    ("other/x.py", ""),
    ("other/loader.py", "from importlib import import_module\n"),
    ("helpers.py", ""),
    (
        "run_loop.py",
        "import importlib\nimport pkgutil\n\nWALKED = (\"app.plugins\", \"app.tools\")\nfor package_name in WALKED:\n    package = importlib.import_module(package_name)\n    for module in pkgutil.walk_packages(package.__path__, f\"{package_name}.\"):\n        importlib.import_module(module.name)\n",
    ),
    (
        "run_path.py",
        "import importlib\nimport pkgutil\nimport app.plugins\n\nfor found in pkgutil.walk_packages(app.plugins.__path__, app.plugins.__name__ + \".\"):\n    importlib.import_module(found.name)\n",
    ),
    (
        "run_local.py",
        "def resolve_name(name):\n    return name.split(\":\")\n\n\nresolve_name(\"app.models:Thing\")\n",
    ),
    (
        "run_dict.py",
        "from unittest import mock\n\nwith mock.patch.dict(\"app.models.REGISTRY\", {\"k\": 1}):\n    pass\n",
    ),
    (
        "run_colon.py",
        "from unittest import mock\n\nwith mock.patch(\"app.models:Thing.attribute\", 2):\n    pass\n",
    ),
    (
        "run_migration.py",
        "import importlib\n\nimportlib.import_module(\"app.migrations.0001_initial\")\n",
    ),
    (
        "run_reexport.py",
        "from other.loader import import_module\n\nimport_module(\"app.tools.zip\")\n",
    ),
    (
        "run_global.py",
        "def _setup():\n    global import_module\n    from importlib import import_module\n\n\n_setup()\nimport_module(\"helpers\")\n",
    ),
    (
        "run_join.py",
        "import importlib\n\nROOTS = {\"app\": 1}\n\n\ndef load(rest):\n    for package, root in ROOTS.items():\n        parts = (package, *rest)\n        importlib.import_module(\".\".join(parts))\n\n\nload((\"tools\", \"zip\"))\n",
    ),
];

/// Each program but the two that patch, with the reach that the test holds it to: the program certain, and the files that only a call names possible.
const REACHED: [(&str, &[&str]); 7] = [
    (
        "run_loop.py",
        &[
            "app/__init__.py possible",
            "app/plugins/__init__.py possible",
            "app/plugins/csv.py possible",
            "app/tools/__init__.py possible",
            "app/tools/zip.py possible",
            "run_loop.py certain",
        ],
    ),
    (
        "run_path.py",
        &[
            "app/__init__.py certain",
            "app/plugins/__init__.py certain",
            "app/plugins/csv.py possible",
            "run_path.py certain",
        ],
    ),
    ("run_local.py", &["run_local.py certain"]),
    (
        "run_migration.py",
        &[
            "app/__init__.py possible",
            "app/migrations/0001_initial.py possible",
            "app/migrations/__init__.py possible",
            "run_migration.py certain",
        ],
    ),
    (
        "run_reexport.py",
        &[
            "app/__init__.py possible",
            "app/tools/__init__.py possible",
            "app/tools/zip.py possible",
            "other/__init__.py certain",
            "other/loader.py certain",
            "run_reexport.py certain",
        ],
    ),
    (
        "run_global.py",
        &["helpers.py possible", "run_global.py certain"],
    ),
    (
        "run_join.py",
        &[
            "app/__init__.py possible",
            "app/migrations/0001_initial.py possible",
            "app/migrations/__init__.py possible",
            "app/models.py possible",
            "app/plugins/__init__.py possible",
            "app/plugins/csv.py possible",
            "app/tools/__init__.py possible",
            "app/tools/zip.py possible",
            "run_join.py certain",
        ],
    ),
];

/// The reach of each program that loads modules by a loop over constants, the names that a listing gives, a module's own `__path__`, a library's function that another module re-exports or that a function imports under `global`, a patch of a mapping or of a target with a `:`, or a name that is no identifier, holds each file that `CPython` loaded when it ran; a function of the program's own named `resolve_name` loads nothing.
///
/// Scenario: the files of `LOOPED` are written, and each program is imported alone by `CPython` 3.15.2, offline, under `python3 -I -B` with the top of the files first on its path; the files that each import added to `sys.modules` are listed. `run_loop.py` loaded `app/__init__.py`, `app/plugins/__init__.py`, `app/plugins/csv.py`, `app/tools/__init__.py` and `app/tools/zip.py`; `run_path.py` loaded `app/__init__.py`, `app/plugins/__init__.py` and `app/plugins/csv.py`; `run_local.py` loaded nothing else; `run_dict.py` and `run_colon.py` each loaded `app/__init__.py` and `app/models.py`; `run_migration.py` loaded `app/__init__.py`, `app/migrations/__init__.py` and `app/migrations/0001_initial.py`; `run_reexport.py`, which imports `import_module` from `other.loader`, loaded `other/__init__.py`, `other/loader.py`, `app/__init__.py`, `app/tools/__init__.py` and `app/tools/zip.py`; `run_global.py`, whose `_setup()` imports `import_module` under `global`, loaded `helpers.py`; and `run_join.py` loaded `app/__init__.py`, `app/tools/__init__.py` and `app/tools/zip.py`. In a folder of its own, `git init` makes a repository of the files, and the program is asked `reach` of each program.
///
/// Expected behavior:
/// - the repository is made;
/// - the reach of each program but `run_join.py` is exactly the program and each file that its run loaded, those that only a call names as possible, `run_local.py` alone in its own;
/// - the reach of `run_join.py` holds what its run loaded and, as possible, every file under `app`, since the names that follow the loop's item are not read.
#[test]
fn the_reach_of_a_loop_a_listing_or_a_name_bound_by_the_program_holds_what_cpython_loaded() {
    let (top, home) = fresh("questions-looped").unwrap();
    for (path, text) in LOOPED {
        placed(&top, path, text).unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let reach = |program: &str| {
        let (output, _) = asked(&["reach", &format!("//{program}")], &top, &home).unwrap();
        listed(&output.unwrap(), "files", "path")
    };

    assert!(made.status.success());
    let models = |program: &str| {
        vec![
            "app/__init__.py possible".to_owned(),
            "app/models.py possible".to_owned(),
            format!("{program} certain"),
        ]
    };
    for (program, files) in REACHED {
        assert_eq!(reach(program), files, "{program}");
    }
    for program in ["run_dict.py", "run_colon.py"] {
        assert_eq!(reach(program), models(program), "{program}");
    }
}
