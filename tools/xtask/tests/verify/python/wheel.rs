// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wheel that the tests' stage builds and installs before it runs a
//! test: what it starts and in which order, what wakes it, and what each
//! step that stops becomes. Three cases are recorded from real runs: an
//! error in the extension module's crate, a version in that crate that the
//! Python package refuses, and a project that maturin cannot build. Here
//! too is what an earlier run left, on a machine that holds files as a disk
//! does.

use std::path::Path;

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::stage::Stage;
use xtask::stages::python::pytest::Pytest;

use crate::fake::{Answer, Fake, PYTEST_REPORT, exits, heads, metadata, run, tool_lines};
use crate::python::disk::Disk;
use crate::python::{WHEEL, asked, member, note, planted, replayed};

/// What the tests' stage adds to its note when it built no wheel.
const NOT_BUILT: &str = "It ran no test: the wheel of the Python package was not built.";

/// The stage compiles the crate, builds the wheel, installs it, and runs the tests on it.
///
/// Scenario: the machine holds the member, and `PYO3_CONFIG_FILE` is set,
/// as cargo sets it for this tool from the tree's configuration; in git,
/// the member's one test file changed.
///
/// Expected behavior:
/// - cargo compiles the extension module's crate at the root, then builds
///   the program `ordy` there, in a target directory of its own, maturin builds at its pin in the member's
///   folder, in a target directory of its own, with the wheel written under the target directory, uv
///   installs that wheel alone into a folder under the target directory
///   for the member's environment, and pytest runs last, each command
///   exactly the one below;
/// - before any of them the stage asks for its lock, with a wait of 600 seconds;
/// - cargo keeps `PYO3_CONFIG_FILE`, and maturin is started without it, so
///   that maturin writes the configuration of the wheel's build itself;
/// - the folder that the wheel is installed into is among what the stage
///   asked the machine to remove;
/// - pytest reads the package from the folder the wheel was installed into, and is given the program that cargo built in `ORDY_TEST_PROGRAM`;
/// - the stage's note says which wheel it built, how long that took, and
///   which tests it ran.
#[test]
fn the_stage_compiles_the_crate_builds_the_wheel_installs_it_and_runs_the_tests_on_it() {
    let fake = member()
        .with_var(
            "PYO3_CONFIG_FILE",
            "/r/crates/hosts/pymodule/pyo3-config.txt",
        )
        .in_git("M\0python/tests/test_one.py\0", "");

    let run = run("verify", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    let steps = [
        "cargo check --package ordy-pymodule --message-format json",
        "cargo build --package ordy --bin ordy --target-dir /r/target/xtask/program --message-format json",
        "uvx --from maturin==1.16.0 maturin build --target-dir /r/target/xtask/maturin --out /r/target/xtask/wheels/python",
        "uv run --locked python --version",
        "uv pip install --no-deps --no-index --reinstall --target /r/target/xtask/site/python /r/target/xtask/wheels/python/ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl",
        "uv run --locked pytest -q -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python.xml -c pyproject.toml --rootdir . tests/test_one.py",
    ];
    let started = fake.lines("");
    let places: Vec<Option<usize>> = ["lock /r/target/xtask/locks/python.lock 600s"]
        .iter()
        .chain(&steps)
        .map(|step| started.iter().position(|line| line == step))
        .collect();
    assert!(places.iter().all(Option::is_some), "{started:?}");
    assert!(places.is_sorted(), "{places:?}");
    assert_eq!(fake.folders("cargo check"), [Path::new("/r")]);
    assert_eq!(fake.folders("cargo build"), [Path::new("/r")]);
    assert_eq!(fake.folders("maturin build"), [Path::new("/r/python")]);
    assert_eq!(fake.folders("uv pip install"), [Path::new("/r/python")]);
    assert_eq!(
        fake.found("uv pip install", "VIRTUAL_ENV"),
        [Some("/r/target/xtask/venv/python".to_owned())]
    );
    assert_eq!(
        fake.found("cargo check", "PYO3_CONFIG_FILE"),
        [Some("/r/crates/hosts/pymodule/pyo3-config.txt".to_owned())]
    );
    assert_eq!(fake.found("maturin build", "PYO3_CONFIG_FILE"), [None]);
    assert!(fake.removed("/r/target/xtask/site/python"));
    assert_eq!(
        fake.found("uv run --locked pytest", "PYTHONPATH"),
        [Some("/r/target/xtask/site/python".to_owned())]
    );
    assert_eq!(
        fake.found("uv run --locked pytest", "ORDY_TEST_PROGRAM"),
        [Some(format!(
            "/r/target/xtask/program/debug/ordy{}",
            std::env::consts::EXE_SUFFIX
        ))]
    );
    assert_eq!(
        note(&run.err, "pytest"),
        "note: `pytest` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It built `ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl` in 0.00 s, and ran the tests on it as installed. It ran `tests/test_one.py`: each is a test file that the change touches, or the mirror of a source file that it touches."
    );
}

/// What an earlier run left is gone before this run builds and before it installs.
///
/// Scenario: a machine that holds files as a disk does holds the member,
/// the wheel of an earlier build, of version `0.0.9`, and, in the folder of
/// an earlier install, the metadata of a distribution of another name with
/// a notice in a folder inside it. maturin leaves this build's wheel when
/// it runs, and pytest its report, and neither is there before. In git,
/// the member's one test file changed, and the tests' stage runs.
///
/// Expected behavior:
/// - the stage finds nothing and no tool fails;
/// - the earlier wheel is removed before maturin is started;
/// - the folder of the earlier install is removed after maturin and before
///   uv installs, and the wheel that uv installs is this build's;
/// - after the run the machine holds neither file of the earlier install.
#[test]
fn what_an_earlier_run_left_is_gone_before_this_run_builds_and_before_it_installs() {
    const EARLIER: &str =
        "/r/target/xtask/wheels/python/ordy_api-0.0.9-cp311-abi3-manylinux_2_34_x86_64.whl";
    const METADATA: &str = "/r/target/xtask/site/python/ordy_renamed-0.1.0.dist-info/METADATA";
    const NOTICE: &str = "/r/target/xtask/site/python/ordy_renamed-0.1.0.dist-info/licenses/NOTICE";
    let fake = member()
        .with_file(EARLIER, "")
        .with_file(METADATA, "Name: ordy-renamed\n")
        .with_file(NOTICE, "")
        .in_git("M\0python/tests/test_one.py\0", "");
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let disk = Disk::new(fake)
        .leaving("maturin build", WHEEL)
        .leaving("uv run --locked pytest", PYTEST_REPORT.0);

    let outcome = Pytest::default().run(&context, &disk);

    assert_eq!((outcome.findings.len(), outcome.failures.len()), (0, 0));
    let events = disk.events();
    let place = |event: &str| events.iter().position(|one| one.starts_with(event));
    let wheel_gone = place(&format!("removed {EARLIER}"));
    let built = place("ran uvx --from maturin==1.16.0 maturin build");
    let folder_gone = place("removed /r/target/xtask/site/python");
    let installed = place(&format!(
        "ran uv pip install --no-deps --no-index --reinstall --target /r/target/xtask/site/python {WHEEL}"
    ));
    assert!(
        [wheel_gone, built, folder_gone, installed]
            .iter()
            .all(Option::is_some),
        "{events:?}"
    );
    assert!(wheel_gone < built, "{events:?}");
    assert!(built < folder_gone && folder_gone < installed, "{events:?}");
    assert!(!disk.holds(METADATA) && !disk.holds(NOTICE));
}

/// A change to what the extension module is built from wakes the tests alone, and runs them all.
///
/// Scenario: in git, one file changed, in turn: a source file of the
/// extension module's crate, its manifest, the configuration that `PyO3`
/// reads, the workspace's lock file, and the tree's cargo configuration.
///
/// Expected behavior:
/// - none of the member's four lints runs, and each says that the change
///   touches nothing under `python/`;
/// - the tests' stage runs, builds the wheel, and gives pytest no test
///   file, so that every test runs;
/// - its note names the file, and says that it is a file of the extension
///   module's crate or of the workspace's build.
#[test]
fn a_change_to_what_the_extension_module_is_built_from_wakes_the_tests_alone_and_runs_them_all() {
    for path in [
        "crates/hosts/pymodule/src/lib.rs",
        "crates/hosts/pymodule/Cargo.toml",
        "crates/hosts/pymodule/pyo3-config.txt",
        "Cargo.lock",
        ".cargo/config.toml",
    ] {
        let fake = member().in_git(&format!("M\0{path}\0"), "");

        let run = run("verify", &fake);

        assert_eq!(run.exit, Exit::Clean, "{path}");
        for stage in ["ruff-format", "ruff", "pyright", "import-linter"] {
            assert_eq!(
                note(&run.err, stage),
                format!("note: `{stage}` did not run. The change touches nothing under `python/`."),
                "{path}"
            );
        }
        assert!(fake.ran("maturin build"), "{path}");
        assert_eq!(
            fake.lines("uv run --locked pytest"),
            [
                "uv run --locked pytest -q -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python.xml -c pyproject.toml --rootdir ."
            ],
            "{path}"
        );
        assert!(
            note(&run.err, "pytest").ends_with(&format!(
                "It ran every test of `python/`: the change touches `{path}`, a file of the extension module's crate or of the workspace's build."
            )),
            "{path}: {:?}",
            run.err
        );
    }
}

/// A change to the manifest that pins the wheel's builder wakes the tests, and runs them all.
///
/// Scenario: in git, the tool's manifest alone changed, which holds the pin
/// of maturin, and the tests alone are run.
///
/// Expected behavior:
/// - the tests' stage runs, builds the wheel, and gives pytest no test
///   file, so that every test runs;
/// - its note names the manifest, and says that it holds the pin of
///   maturin, the wheel's builder.
#[test]
fn a_change_to_the_manifest_that_pins_the_wheel_s_builder_wakes_the_tests_and_runs_them_all() {
    let fake = member().in_git("M\0tools/xtask/Cargo.toml\0", "");

    let run = run("verify --tests", &fake);

    assert!(fake.ran("maturin build"));
    assert_eq!(
        fake.lines("uv run --locked pytest"),
        [
            "uv run --locked pytest -q -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python.xml -c pyproject.toml --rootdir ."
        ]
    );
    assert!(
        note(&run.err, "pytest").ends_with(
            "It ran every test of `python/`: the change touches `tools/xtask/Cargo.toml`, which holds the pin of maturin, the wheel's builder."
        ),
        "{:?}",
        run.err
    );
}

/// A file beside the extension module's crate, and a crate that is not the extension module's, wake no stage of the member.
///
/// Scenario: in git, three files changed that only open like the crate's
/// folder or lie in another crate: a document named for the crate, a file
/// of a crate whose folder's name opens with the crate's, and a source file
/// of the program.
///
/// Expected behavior:
/// - the tests' stage does not run, and says what would have woken it;
/// - maturin is not started.
#[test]
fn a_file_beside_the_extension_module_s_crate_wakes_no_stage_of_the_member() {
    let fake = member().in_git(
        "M\0crates/hosts/ordy/src/main.rs\0M\0crates/hosts/pymodule.md\0M\0crates/hosts/pymodules/src/lib.rs\0",
        "",
    );

    let run = run("verify", &fake);

    assert_eq!(
        note(&run.err, "pytest"),
        "note: `pytest` did not run. The change touches nothing under `python/`, no file of the extension module's crate or of the workspace's build, and not the manifest that pins the wheel's builder."
    );
    assert!(!fake.ran("maturin build") && !fake.ran("uv run"));
}

/// The stage's one failed tool on `fake`, and whether pytest was started.
fn stopped(fake: &Fake) -> (Exit, Vec<String>, bool, String) {
    let run = run("verify --tests", fake);
    (
        run.exit,
        tool_lines(&run.err)
            .iter()
            .map(|line| (*line).to_owned())
            .collect(),
        fake.ran("uv run --locked pytest"),
        note(&run.err, "pytest").to_owned(),
    )
}

/// A step that cannot do its work is a failed tool, and no test is started.
///
/// Scenario: a source file of the member changed, and in turn: cargo ends
/// with code 101 and names no place in the crate; maturin ends with code 1;
/// `uvx` is not on `PATH`; maturin leaves a file that is no wheel and no
/// wheel; and uv ends with code 2 where it installs the wheel.
///
/// Expected behavior:
/// - each run exits 2 with one failed tool, exactly the line below: `cargo`,
///   `maturin`, `uvx`, `maturin` and `uv`, each with what the tool printed
///   and the command to run alone;
/// - pytest is started in none, and the stage's note says that it ran no
///   test because the wheel was not built.
#[test]
fn a_step_that_cannot_do_its_work_is_a_failed_tool_and_no_test_is_started() {
    let changed = || member().in_git("M\0python/src/ordy/version.py\0", "");
    // A file that is no wheel lies where the wheel would be.
    let mut unbuilt = changed().with_file("/r/target/xtask/wheels/python/notes.txt", "");
    unbuilt.files.retain(|(path, _)| path != Path::new(WHEEL));
    let cases = [
        (
            changed().answering(
                "cargo check",
                Answer::Exits(
                    101,
                    String::new(),
                    "error: failed to run custom build command for `pyo3-ffi v0.30.1`\n".to_owned(),
                ),
            ),
            "tool `cargo` failed: `cargo check` ended with code 101 and reported no finding. It printed: error: failed to run custom build command for `pyo3-ffi v0.30.1`. — fix: Run `cargo check --package ordy-pymodule --message-format json` alone to read the whole of its output, and correct what stops it.",
        ),
        (
            changed().answering(
                "maturin build",
                Answer::Exits(
                    1,
                    String::new(),
                    "💥 maturin failed\n  Caused by: the manifest is not there\n".to_owned(),
                ),
            ),
            "tool `maturin` failed: `uvx` ended with code 1 and reported no finding. It printed: Caused by: the manifest is not there. — fix: Run `uvx --from maturin==1.16.0 maturin build --target-dir /r/target/xtask/maturin --out /r/target/xtask/wheels/python` alone to read the whole of its output, and correct what stops it.",
        ),
        (
            changed().answering("maturin build", Answer::Missing),
            "tool `uvx` failed: The program `uvx` was not found on `PATH`. — fix: Install `uv` 0.13.6, and put it on `PATH`.",
        ),
        (
            unbuilt,
            "tool `maturin` failed: `maturin build` left no wheel in `/r/target/xtask/wheels/python`. — fix: Run `uvx --from maturin==1.16.0 maturin build --target-dir /r/target/xtask/maturin --out /r/target/xtask/wheels/python` alone in `python` to read the whole of its output.",
        ),
        (
            changed().answering(
                "uv pip install",
                Answer::Exits(
                    2,
                    String::new(),
                    "error: the wheel is for another Python\n".to_owned(),
                ),
            ),
            "tool `uv` failed: `uv pip install` ended with code 2 and reported no finding. It printed: error: the wheel is for another Python. — fix: Run `uv pip install --no-deps --no-index --reinstall --target /r/target/xtask/site/python /r/target/xtask/wheels/python/ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl` alone to read the whole of its output, and correct what stops it.",
        ),
    ];

    for (fake, line) in &cases {
        let (exit, failed, tested, said) = stopped(fake);

        assert_eq!(failed, [(*line).to_owned()]);
        assert_eq!(exit, Exit::ToolFailed, "{line}");
        assert!(!tested, "{line}");
        assert!(said.ends_with(NOT_BUILT), "{said}");
    }
}

/// With no pin for maturin, the stage builds nothing and says which pin to add.
///
/// Scenario: a source file of the member changed, and the tool's manifest
/// pins every tool but maturin.
///
/// Expected behavior:
/// - the run exits 2 with the one failure of `maturin`, which names the
///   table and the manifest that the pin goes in;
/// - neither maturin nor pytest is started.
#[test]
fn with_no_pin_for_maturin_the_stage_builds_nothing_and_says_which_pin_to_add() {
    let unpinned = metadata("0.13.6").replace(r#","maturin":"1.16.0""#, "");
    let fake = member()
        .answering("cargo metadata", exits(0, &unpinned))
        .in_git("M\0python/src/ordy/version.py\0", "");

    let (exit, failed, tested, _) = stopped(&fake);

    assert_eq!(exit, Exit::ToolFailed);
    assert_eq!(
        failed,
        [
            "tool `maturin` failed: The tool `maturin` has no pin, so its version is unknown. — fix: Add `maturin = \"<version>\"` under `[package.metadata.pins]` in `tools/xtask/Cargo.toml`."
        ]
    );
    assert!(!tested && !fake.ran("maturin build"));
}

/// An error in the extension module's crate is a finding at its line, and no failed tool.
///
/// Scenario: a constant that names a value that is not there is added at
/// line 23 of the crate's `src/lib.rs`, and the tests alone are run.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started once, as the real run started it;
/// - the run prints one finding, under the compiler's code `E0425`, at
///   line 23 of the file, and exits 1;
/// - no tool failed, and neither maturin nor pytest was started.
#[test]
fn an_error_in_the_extension_module_s_crate_is_a_finding_at_its_line_and_no_failed_tool() {
    let case = planted(include_str!("../cases/python/extension-error.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[E0425] crates/hosts/pymodule/src/lib.rs:23"]
    );
    assert_eq!(case.exit, 1);
    assert_eq!(case.failed, Vec::<String>::new());
    assert!(!case.fake.ran("maturin build") && !case.fake.ran("uv run --locked pytest"));
    assert!(
        note(&run.err, "pytest").ends_with(NOT_BUILT),
        "{:?}",
        run.err
    );
}

/// A change to the extension module's crate that the Python package refuses fails the tests that load it.
///
/// Scenario: the crate's one function is made to return `9.9.9` where it
/// returned the workspace's version, a change to line 14 of its
/// `src/lib.rs` alone, and the tests alone are run.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started once, as the real run started it;
/// - the stage wakes for the crate's file, builds the wheel and runs every
///   test;
/// - the two test files that import the package cannot be collected,
///   since the package refuses an extension module of another version: one
///   finding in each, at the line of its import;
/// - pytest then runs no test at all, so the third test file, which the
///   run was asked for, is a finding too, at its first line;
/// - the run exits 1.
#[test]
fn a_change_to_the_extension_module_s_crate_that_the_package_refuses_fails_the_tests() {
    let case = planted(include_str!("../cases/python/extension-version.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        [
            "[pytest] python/tests/test_distribution.py:1",
            "[pytest] python/tests/test_native.py:11",
            "[pytest] python/tests/test_version.py:9",
        ]
    );
    assert_eq!(case.exit, 1);
    assert!(
        note(&run.err, "pytest").ends_with(
            "It ran every test of `python/`: the change touches `crates/hosts/pymodule/src/lib.rs`, a file of the extension module's crate or of the workspace's build."
        ),
        "{:?}", run.err
    );
}

/// A project that maturin cannot build is a failed tool, never a pass.
///
/// Scenario: the member's `pyproject.toml` names a manifest that is not
/// there for the extension module's crate, and the tests alone are run.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: as a failed tool;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started once, as the real run started it;
/// - the run prints no finding and exits 2, with the one failure of
///   `maturin`, as the real run printed it;
/// - pytest is not started.
#[test]
fn a_project_that_maturin_cannot_build_is_a_failed_tool_never_a_pass() {
    let case = planted(include_str!("../cases/python/maturin-unusable.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(heads(&run.out), Vec::<String>::new());
    assert_eq!(case.exit, 2);
    assert_eq!(case.failed.len(), 1);
    assert!(
        case.failed[0].starts_with(
            "tool `maturin` failed: `uvx` ended with code 1 and reported no finding. It printed: "
        ),
        "{:?}",
        case.failed
    );
    assert!(!case.fake.ran("uv run --locked pytest"));
}
