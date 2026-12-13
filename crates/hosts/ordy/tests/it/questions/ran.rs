// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reach of programs that run other programs, a child Python by `-c`
//! or by `-m`, of a dotted name or of one that is none, or code that `exec`
//! runs, held to what `CPython` loaded; and of a child pytest, held to the
//! paths that it is given.

use super::{asked, listed};
use crate::profile::{fresh, placed, ran};

/// A package of tools, with a `__main__`, and one of plugins, a test and its conftest beside a helper, a project of its own in `sub` with a test, and programs: one that runs a child Python by `-c`, one by `-m`, one that `exec`s code, one that runs a child by `asyncio` given its arguments one by one, one that runs a child pytest from the top and one from `sub`, and one that runs a shell.
const RAN: [(&str, &str); 18] = [
    ("app/__init__.py", ""),
    ("app/tools/__init__.py", ""),
    ("app/tools/__main__.py", ""),
    ("app/tools/zip.py", ""),
    ("app/plugins/__init__.py", ""),
    ("app/plugins/csv.py", ""),
    ("tests/conftest.py", ""),
    ("tests/test_zip.py", "import app.tools.zip\n"),
    ("tests/helpers.py", ""),
    ("sub/pyproject.toml", "[project]\nname = \"sub\"\n"),
    ("sub/tests/test_sub.py", ""),
    (
        "run_sub.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"pytest\", \"tests/test_sub.py\"], cwd=\"sub\", check=True)\n",
    ),
    (
        "run_child.py",
        "import subprocess, sys\n\nCODE = \"import app.tools.zip\"\nsubprocess.run([sys.executable, \"-c\", CODE], check=True)\n",
    ),
    (
        "run_main.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"app.tools\"], check=True)\n",
    ),
    ("run_exec.py", "exec(\"from app.plugins import csv\")\n"),
    (
        "run_async.py",
        "import asyncio, sys\n\n\nasync def main():\n    process = await asyncio.create_subprocess_exec(sys.executable, \"-c\", \"import app.tools.zip\")\n    await process.wait()\n\n\nasyncio.run(main())\n",
    ),
    (
        "run_pytest.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"pytest\", \"-q\", \"tests/\"], check=True)\n",
    ),
    (
        "run_shell.py",
        "import subprocess\n\nsubprocess.run([\"sh\", \"-c\", \"python -c 'import app.plugins'\"], check=True)\n",
    ),
];

/// The reach of a program that runs a child Python by `-c` or by `-m`, or that `exec`s code, holds each file that the child or the code loaded when `CPython` ran it, as possible; that of one that runs a child pytest holds the test and the conftest beneath the folder that it is given; a shell's program is not read.
///
/// Scenario: the files of `RAN` are written; `CPython` 3.15.2, offline, under `-B` with the top of the files as its folder, ran each program's child: the code `import app.tools.zip` loaded `app/__init__.py`, `app/tools/__init__.py` and `app/tools/zip.py`; `-m app.tools` loaded `app/__init__.py` and `app/tools/__init__.py`, and ran `app/tools/__main__.py`; importing `run_exec.py` loaded `app/__init__.py`, `app/plugins/__init__.py` and `app/plugins/csv.py`; and the child that `run_async.py` starts by `asyncio.create_subprocess_exec` loaded `app/__init__.py`, `app/tools/__init__.py` and `app/tools/zip.py`. In a folder of its own, `git init` makes a repository of the files, and the program is asked `reach` of each program.
///
/// Expected behavior:
/// - the repository is made;
/// - the reach of `run_child.py`, `run_main.py`, `run_exec.py` and `run_async.py` is the program and each file that its child or its code loaded, possible;
/// - the reach of `run_pytest.py` holds, as possible, `tests/test_zip.py`, `tests/conftest.py`, and what the test imports, and not `tests/helpers.py`;
/// - the reach of `run_sub.py` holds `sub/tests/test_sub.py`, which its path names from the project's folder;
/// - the reach of `run_shell.py` is the program alone.
#[test]
fn the_reach_of_a_program_that_runs_another_holds_what_its_child_loaded() {
    let (top, home) = fresh("questions-ran").unwrap();
    for (path, text) in RAN {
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
    assert_eq!(
        reach("run_child.py"),
        [
            "app/__init__.py possible",
            "app/tools/__init__.py possible",
            "app/tools/zip.py possible",
            "run_child.py certain",
        ]
    );
    assert_eq!(
        reach("run_main.py"),
        [
            "app/__init__.py possible",
            "app/tools/__init__.py possible",
            "app/tools/__main__.py possible",
            "run_main.py certain",
        ]
    );
    assert_eq!(
        reach("run_exec.py"),
        [
            "app/__init__.py possible",
            "app/plugins/__init__.py possible",
            "app/plugins/csv.py possible",
            "run_exec.py certain",
        ]
    );
    assert_eq!(
        reach("run_async.py"),
        [
            "app/__init__.py possible",
            "app/tools/__init__.py possible",
            "app/tools/zip.py possible",
            "run_async.py certain",
        ]
    );
    assert_eq!(
        reach("run_pytest.py"),
        [
            "app/__init__.py possible",
            "app/tools/__init__.py possible",
            "app/tools/zip.py possible",
            "run_pytest.py certain",
            "tests/conftest.py possible",
            "tests/test_zip.py possible",
        ]
    );
    assert_eq!(
        reach("run_sub.py"),
        ["run_sub.py certain", "sub/tests/test_sub.py possible"]
    );
    assert_eq!(reach("run_shell.py"), ["run_shell.py certain"]);
}

/// A tool named with a dash, a module named so in a package, a package named so with a `__main__`, a module that a relative name would name, a module and a package in packages, and programs that each run a child Python by `-m` of a name that is no dotted name: with spaces and with a dash, which no file bears, starting with a dot, empty, each of those that a file bears, and three whose dotted start names a package or a module on the way and then nothing.
const NAMED: [(&str, &str); 19] = [
    ("my-tool.py", ""),
    ("tools.py", ""),
    ("pkg/__init__.py", ""),
    ("pkg/run-it.py", ""),
    ("pkg/sub.py", ""),
    ("a/__init__.py", ""),
    ("a/b/__init__.py", ""),
    ("my-pkg/__init__.py", ""),
    ("my-pkg/__main__.py", ""),
    (
        "run_spaced.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"not slow\"], check=False)\n",
    ),
    (
        "run_dashed.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"no-such-tool\"], check=False)\n",
    ),
    (
        "run_dotted.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \".tools\"], check=False)\n",
    ),
    (
        "run_empty.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"\"], check=False)\n",
    ),
    (
        "run_tool.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"my-tool\"], check=True)\n",
    ),
    (
        "run_inside.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"pkg.run-it\"], check=True)\n",
    ),
    (
        "run_package.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"my-pkg\"], check=True)\n",
    ),
    (
        "run_beyond.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"pkg.nope.run-it\"], check=False)\n",
    ),
    (
        "run_deeper.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"a.b.nope.my-tool\"], check=False)\n",
    ),
    (
        "run_past_module.py",
        "import subprocess, sys\n\nsubprocess.run([sys.executable, \"-m\", \"pkg.sub.nope.run-it\"], check=False)\n",
    ),
];

/// The reach of a program that runs a child Python by `-m` of a name that is no dotted name holds each file that the child loaded when `CPython` ran it, as possible, and nothing where it loaded none.
///
/// Scenario: the files of `NAMED` are written; `CPython` 3.15.2, offline, under `-B` with the top of the files as its folder, ran each program's child: `-m "not slow"` and `-m no-such-tool` found no module, `-m .tools` was refused as a relative name and `-m ""` found none, each loading nothing; `-m my-tool` ran `my-tool.py`; `-m pkg.run-it` loaded `pkg/__init__.py` and ran `pkg/run-it.py`; `-m my-pkg` loaded `my-pkg/__init__.py` and ran `my-pkg/__main__.py`; and, each before failing to find its next part, `-m pkg.nope.run-it` loaded `pkg/__init__.py`, `-m a.b.nope.my-tool` loaded `a/__init__.py` and `a/b/__init__.py`, and `-m pkg.sub.nope.run-it` loaded `pkg/__init__.py` and `pkg/sub.py`. In a folder of its own, `git init` makes a repository of the files, and the program is asked `reach` of each program.
///
/// Expected behavior:
/// - the repository is made;
/// - the reach of `run_spaced.py`, `run_dashed.py`, `run_dotted.py` and `run_empty.py` is the program alone;
/// - the reach of `run_tool.py`, `run_inside.py`, `run_package.py`, `run_beyond.py`, `run_deeper.py` and `run_past_module.py` is the program and each file that its child loaded, possible.
#[test]
fn the_reach_of_a_program_that_runs_a_module_by_a_name_of_no_identifier_holds_what_its_child_loaded()
 {
    let (top, home) = fresh("questions-named").unwrap();
    for (path, text) in NAMED {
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
    for alone in [
        "run_spaced.py",
        "run_dashed.py",
        "run_dotted.py",
        "run_empty.py",
    ] {
        assert_eq!(reach(alone), [format!("{alone} certain")]);
    }
    assert_eq!(
        reach("run_tool.py"),
        ["my-tool.py possible", "run_tool.py certain"]
    );
    assert_eq!(
        reach("run_inside.py"),
        [
            "pkg/__init__.py possible",
            "pkg/run-it.py possible",
            "run_inside.py certain",
        ]
    );
    assert_eq!(
        reach("run_package.py"),
        [
            "my-pkg/__init__.py possible",
            "my-pkg/__main__.py possible",
            "run_package.py certain",
        ]
    );
    assert_eq!(
        reach("run_beyond.py"),
        ["pkg/__init__.py possible", "run_beyond.py certain"]
    );
    assert_eq!(
        reach("run_deeper.py"),
        [
            "a/__init__.py possible",
            "a/b/__init__.py possible",
            "run_deeper.py certain",
        ]
    );
    assert_eq!(
        reach("run_past_module.py"),
        [
            "pkg/__init__.py possible",
            "pkg/sub.py possible",
            "run_past_module.py certain",
        ]
    );
}
