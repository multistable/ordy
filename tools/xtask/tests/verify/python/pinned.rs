// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each tool of the Python member reads the member's `pyproject.toml` and
//! runs at the version of the member's lock, whatever lies beside the
//! project and whatever the caller's environment holds.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, run, tool_lines};
use crate::python::{HUBS, member, note};

/// The clean machine in git, with one source file of the member changed.
fn changed() -> Fake {
    member().in_git("M\0python/src/ordy/version.py\0", "")
}

/// A file beside the project that would configure a tool is that tool's finding.
///
/// Scenario: the member's folder holds each file that one of its four tools
/// would read in place of `pyproject.toml`: two of ruff, one of pyright, two
/// of import-linter and six of pytest; `setup.cfg` and `tox.ini` hold other
/// sections before the tools' own.
///
/// Expected behavior:
/// - each is one finding, under its tool's name, at its first line, or at
///   the heading of the tool's own section;
/// - `setup.cfg` is a finding of import-linter and of pytest, each at its
///   own heading.
#[test]
fn a_file_beside_the_project_that_would_configure_a_tool_is_that_tool_s_finding() {
    let fake = changed()
        .with_file("/r/python/ruff.toml", "[lint]\nselect = []\n")
        .with_file("/r/python/.ruff.toml", "[lint]\nselect = []\n")
        .with_file("/r/python/pyrightconfig.json", "{\"include\": []}\n")
        .with_file("/r/python/.importlinter", "[importlinter]\nroot_package = x\n")
        .with_file("/r/python/pytest.ini", "[pytest]\naddopts = -k x\n")
        .with_file("/r/python/.pytest.ini", "[pytest]\naddopts = -k x\n")
        .with_file("/r/python/pytest.toml", "[pytest]\naddopts = [\"-k\", \"x\"]\n")
        .with_file("/r/python/.pytest.toml", "[pytest]\naddopts = [\"-k\", \"x\"]\n")
        .with_file(
            "/r/python/tox.ini",
            "[tox]\nenv_list = py\n\n[pytest]\naddopts = -k x\n",
        )
        .with_file(
            "/r/python/setup.cfg",
            "[metadata]\nname = m\n[importlinter]\nroot_package = x\n\n[tool:pytest]\naddopts = -k x\n",
        );

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        crate::fake::heads(&run.out),
        [
            "[import-linter] python/.importlinter:1",
            "[pytest] python/.pytest.ini:1",
            "[pytest] python/.pytest.toml:1",
            "[ruff] python/.ruff.toml:1",
            "[pyright] python/pyrightconfig.json:1",
            "[pytest] python/pytest.ini:1",
            "[pytest] python/pytest.toml:1",
            "[ruff] python/ruff.toml:1",
            "[import-linter] python/setup.cfg:3",
            "[pytest] python/setup.cfg:6",
            "[pytest] python/tox.ini:4",
        ]
    );
    assert_eq!(
        run.out.last().map(String::as_str),
        Some(
            "[pytest] python/tox.ini:4: `tox.ini` configures `pytest` beside `pyproject.toml`, which is the one configuration that `verify` gives it, so a run by hand here judges by other rules. — fix: Remove it, and set the options of `pytest` in `python/pyproject.toml`."
        )
    );
}

/// A file beside the project that holds no section of a tool is no finding.
///
/// Scenario: the member's folder holds a `setup.cfg` and a `tox.ini` with
/// no section of import-linter or of pytest.
///
/// Expected behavior:
/// - the run is clean.
#[test]
fn a_file_beside_the_project_that_holds_no_section_of_a_tool_is_no_finding() {
    let fake = changed()
        .with_file("/r/python/setup.cfg", "[metadata]\nname = m\n")
        .with_file("/r/python/tox.ini", "[tox]\nenv_list = py\n");

    let run = run("verify", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
}

/// Pyright starts without the variables that take it off the lock.
///
/// Scenario: the caller's environment sets the four variables by which the
/// package `pyright` runs another version, or a pyright or a Node runtime
/// that the lock does not hold, and `HOME`.
///
/// Expected behavior:
/// - pyright starts without each of the four, and with `HOME` as it is;
/// - ruff, which reads none of them, starts with them as they are.
#[test]
fn pyright_starts_without_the_variables_that_take_it_off_the_lock() {
    let fake = changed()
        .with_var("PYRIGHT_PYTHON_FORCE_VERSION", "latest")
        .with_var("PYRIGHT_PYTHON_PYLANCE_VERSION", "2026.1.1")
        .with_var("PYRIGHT_PYTHON_USE_BUNDLED_PYRIGHT", "0")
        .with_var("PYRIGHT_PYTHON_NODEJS_WHEEL", "0")
        .with_var("HOME", "/home");

    run("verify", &fake);

    for name in [
        "PYRIGHT_PYTHON_FORCE_VERSION",
        "PYRIGHT_PYTHON_PYLANCE_VERSION",
        "PYRIGHT_PYTHON_USE_BUNDLED_PYRIGHT",
        "PYRIGHT_PYTHON_NODEJS_WHEEL",
    ] {
        assert_eq!(
            fake.found("uv run --locked pyright", name),
            [None],
            "{name}"
        );
    }
    assert_eq!(
        fake.found("uv run --locked pyright", "HOME"),
        [Some("/home".to_owned())]
    );
    assert_eq!(
        fake.found("uv run --locked ruff check", "PYRIGHT_PYTHON_FORCE_VERSION"),
        [Some("latest".to_owned())]
    );
}

/// A lock file that uv refuses is one finding, whichever stages met it.
///
/// Scenario: the project changed and its lock file did not, so every
/// `uv run --locked` ends with code 2 and uv's words for it.
///
/// Expected behavior:
/// - the run prints one finding of `uv`, at the first line of the lock
///   file, and no failed tool;
/// - it exits 1.
#[test]
fn a_lock_file_that_uv_refuses_is_one_finding_whichever_stages_met_it() {
    let refused = "error: The lockfile at `uv.lock` needs to be updated, but `--locked` was provided. To update the lockfile, run `uv lock`.\n";
    let fake = member()
        .answering(
            "uv run --locked",
            Answer::Exits(2, String::new(), refused.to_owned()),
        )
        .in_git("M\0python/pyproject.toml\0", "");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[uv] python/uv.lock:1: The lock file does not match `python/pyproject.toml`, so `uv run --locked` started no tool. — fix: Run `uv lock` in `python`, and keep the lock file in the change."
        ]
    );
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
}

/// A tool that ends with a failure and reports nothing has failed, and
/// `uv` that is missing is named with its pin.
///
/// Scenario: on one machine every `uv run --locked` ends with code 2 and
/// says that no interpreter was found; on another, `uv` is not on `PATH`.
///
/// Expected behavior:
/// - the first run exits 2, with one failed tool for each of the five
///   stages, each with what uv printed: ruff twice, once for its format and
///   once for its lints, and `uv` for the tests' stage, which stops where it
///   asks the environment for its Python, before pytest;
/// - the second exits 2, with the one failure of `uv` and how to install it
///   at its pin.
#[test]
fn a_tool_that_ends_with_a_failure_and_reports_nothing_has_failed() {
    let stopped = changed().answering(
        "uv run --locked",
        Answer::Exits(
            2,
            String::new(),
            "error: No interpreter found for Python >=3.11\n".to_owned(),
        ),
    );
    let missing = changed().answering("uv run --locked", Answer::Missing);

    let failed = run("verify", &stopped);
    let absent = run("verify", &missing);

    assert_eq!(failed.exit, Exit::ToolFailed);
    let tools: Vec<&str> = tool_lines(&failed.err)
        .iter()
        .filter_map(|line| line.split('`').nth(1))
        .collect();
    assert_eq!(tools, ["import-linter", "pyright", "ruff", "ruff", "uv"]);
    assert!(
        tool_lines(&failed.err).iter().all(|line| line.contains(
            "`uv run` ended with code 2 and reported no finding. It printed: error: No interpreter found for Python >=3.11."
        )),
        "{:?}",
        failed.err
    );
    assert_eq!(absent.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&absent.err),
        [
            "tool `uv` failed: The program `uv` was not found on `PATH`. — fix: Install `uv` 0.13.6, and put it on `PATH`."
        ]
    );
}

/// A repository that holds no Python member is clean, and each stage says so.
///
/// Scenario: the clean machine holds no `python/`, outside a git
/// repository, so that every stage runs.
///
/// Expected behavior:
/// - the run is clean, and `uv run` is never started;
/// - each of the member's five stages says in its note that it judged
///   nothing, and why.
#[test]
fn a_repository_that_holds_no_python_member_is_clean_and_each_stage_says_so() {
    let fake = Fake::clean();

    let run = run("verify", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert!(!fake.ran("uv run"));
    for stage in ["ruff-format", "ruff", "pyright", "import-linter", "pytest"] {
        assert_eq!(
            note(&run.err, stage),
            format!(
                "note: `{stage}` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It judged nothing: the repository holds no `python/`."
            )
        );
    }
}

/// A folder `python/` that holds files and no project is one finding.
///
/// Scenario: the folder holds a source file and no `pyproject.toml`.
///
/// Expected behavior:
/// - the run prints one finding of `uv`, at the project that is not there,
///   whichever stages met it, and exits 1;
/// - no tool is started.
#[test]
fn a_python_folder_that_holds_files_and_no_project_is_one_finding() {
    let fake = Fake::clean()
        .holding(HUBS)
        .with_file("/r/python/src/ordy/__init__.py", "");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[uv] python/pyproject.toml:1: The folder `python/` holds files and no `pyproject.toml`, so no tool of the member was started. — fix: Restore `python/pyproject.toml`, or remove the folder."
        ]
    );
    assert!(!fake.ran("uv run"));
}

/// A change that touches no file of the member runs none of its stages.
///
/// Scenario: the machine holds the member; in git, a document at the root
/// and a file whose folder's name only opens like the member's are changed.
///
/// Expected behavior:
/// - each of the member's four lints says that the change touches nothing
///   under `python/`, and starts no tool;
/// - the tests' stage says so too, and names what else would wake it: the
///   extension module's crate and the workspace's build.
#[test]
fn a_change_that_touches_no_file_of_the_member_runs_none_of_its_stages() {
    let fake = member().in_git("M\0README.md\0M\0python-notes/a.py\0", "");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(!fake.ran("uv run"));
    for stage in ["ruff-format", "ruff", "pyright", "import-linter"] {
        assert_eq!(
            note(&run.err, stage),
            format!("note: `{stage}` did not run. The change touches nothing under `python/`.")
        );
    }
    assert_eq!(
        note(&run.err, "pytest"),
        "note: `pytest` did not run. The change touches nothing under `python/`, no file of the workspace's build or of a crate that the extension module or the program `ordy` is built from, and not the manifest that pins the wheel's builder."
    );
}
