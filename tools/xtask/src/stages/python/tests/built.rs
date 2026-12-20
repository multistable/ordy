// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the wheel is built from, what a change to it asks of the tests,
//! what the stage says of a wheel it built, and the command that a fix
//! names for the folder it is installed into.

use std::path::PathBuf;

use super::given::{built, changing, context, owned};
use crate::stage::{Decision, Stage};
use crate::stages::python::pytest::Pytest;
use crate::stages::python::selection::{Chosen, WAKING, built_from, chosen};
use crate::stages::python::wheel::{Built, package, site};

/// The wheel may differ for a file of the extension module's crate and for a file of the workspace's build, and for none of three paths that only look like one.
///
/// Scenario: nine paths are asked: three of the extension module's crate,
/// three that every crate's build reads, and three that only look alike: a
/// document named for the crate, a file of a crate whose folder's name
/// opens with the crate's, and a file of the program's crate.
///
/// Expected behavior:
/// - the first six are what the wheel is built from;
/// - the last three are not.
#[test]
fn the_wheel_may_differ_for_a_file_of_the_extension_s_crate_or_of_the_workspace_s_build() {
    for path in [
        "crates/hosts/pymodule/src/lib.rs",
        "crates/hosts/pymodule/Cargo.toml",
        "crates/hosts/pymodule/pyo3-config.txt",
        "Cargo.lock",
        "Cargo.toml",
        ".cargo/config.toml",
    ] {
        assert!(built_from(path), "{path}");
    }
    for path in [
        "crates/hosts/pymodule.md",
        "crates/hosts/pymodules/src/lib.rs",
        "crates/hosts/ordy/src/main.rs",
    ] {
        assert!(!built_from(path), "{path}");
    }
}

/// The tests' stage wakes for each of the twenty files outside the member and the extension module's crate that it has always woken for.
///
/// Scenario: the members are the stage's own list, written out here: the eleven files that every crate's build reads, the map, the two licence texts and the notice, the three copies of them that the wheel carries, and the two projects that build the wheels. Each is the one changed path of a change that the stage is asked about.
///
/// Expected behavior:
/// - the list holds exactly these twenty, in this order;
/// - each is what the wheel is built from;
/// - the stage decides to run for a change to each alone;
/// - a change to each alone asks for every test, and the reason names the file: one under `python/` as a file that no test file mirrors, each other as a file of the extension module's crate or of the workspace's build.
#[test]
fn the_tests_stage_wakes_for_each_file_outside_the_member_that_it_has_always_woken_for() {
    let files = [
        "Cargo.toml",
        "Cargo.lock",
        ".cargo/config.toml",
        ".cargo/config",
        "rust-toolchain.toml",
        "rust-toolchain",
        "clippy.toml",
        ".clippy.toml",
        "rustfmt.toml",
        ".rustfmt.toml",
        ".config/nextest.toml",
        "crates/map.toml",
        "LICENSE-APACHE",
        "LICENSE-MIT",
        "NOTICE",
        "python/LICENSE-APACHE",
        "python/LICENSE-MIT",
        "python/NOTICE",
        "pyproject.toml",
        "python/pyproject.toml",
    ];
    assert_eq!(WAKING, files);

    for file in files {
        let context = changing(&[(file, false)]);

        assert!(built_from(file), "{file}");
        assert_eq!(Pytest::default().decide(&context), Decision::Run, "{file}");
        let why = if file.starts_with("python/") {
            "which is no test file under `tests/` and which no test file mirrors"
        } else {
            "a file of the extension module's crate or of the workspace's build"
        };
        assert_eq!(
            chosen(&context, &owned(&["tests/test_version.py"])),
            Chosen::Every(format!("the change touches `{file}`, {why}.")),
            "{file}"
        );
    }
}

/// A change to what the wheel is built from asks for every test, whatever else it touches.
///
/// Scenario: the member holds the mirror of `version.py`. A change touches
/// `version.py` and a source file of the extension module's crate; a second
/// change touches the crate's file alone.
///
/// Expected behavior:
/// - each asks for every test, and the reason names the crate's file.
#[test]
fn a_change_to_what_the_wheel_is_built_from_asks_for_every_test() {
    let held = owned(&["tests/test_version.py"]);
    let every = Chosen::Every(
        "the change touches `crates/hosts/pymodule/src/lib.rs`, a file of the extension module's crate or of the workspace's build."
            .to_owned(),
    );

    assert_eq!(
        chosen(
            &changing(&[
                ("crates/hosts/pymodule/src/lib.rs", false),
                ("python/src/ordy/version.py", false),
            ]),
            &held
        ),
        every
    );
    assert_eq!(
        chosen(
            &changing(&[("crates/hosts/pymodule/src/lib.rs", false)]),
            &held
        ),
        every
    );
}

/// A change to a crate that the extension module or the program is built from wakes the stage, and runs the tests of the engine alone.
///
/// Scenario: the member holds a port, the tests of a graph's questions, and
/// the mirror of `version.py`. The program is built from its own crate, from
/// `cli`, which it needs, and from `graph`, which the build script of `cli`
/// needs; the extension module from its own and from `handles`; and `suite`
/// is needed by the module's tests alone. Each file is the one changed path
/// of a change: a source file of `ordy`, `cli`, `graph` and `handles`, and
/// the manifest of one; then a test of `graph`, its page, a source file of
/// `suite` and one of the tool, which needs `graph` and is needed by none.
/// Last, a change touches `graph`'s source and `version.py`.
///
/// Expected behavior:
/// - the stage runs for each of the first five, and is asked for the first
///   two files;
/// - it runs for none of the last four;
/// - the last change asks for the mirror beside them, and its sentence names
///   the three files.
#[test]
fn a_change_to_a_crate_of_the_engine_wakes_the_stage_and_runs_the_tests_of_the_engine_alone() {
    let held = owned(&[
        "tests/grimp/test_a.py",
        "tests/test_graph.py",
        "tests/test_version.py",
    ]);
    let engine = owned(&["tests/grimp/test_a.py", "tests/test_graph.py"]);

    for path in [
        "crates/hosts/ordy/src/main.rs",
        "crates/faces/cli/src/lib.rs",
        "crates/graph/src/lib.rs",
        "crates/graph/Cargo.toml",
        "crates/handles/src/lib.rs",
    ] {
        let context = changing(&[(path, false)]);

        assert_eq!(Pytest::default().decide(&context), Decision::Run, "{path}");
        assert_eq!(
            chosen(&context, &held),
            Chosen::Files(engine.clone()),
            "{path}"
        );
    }
    for path in [
        "crates/graph/tests/walks.rs",
        "crates/graph/AGENTS.md",
        "crates/suite/src/lib.rs",
        "tools/xtask/src/lib.rs",
    ] {
        let decided = Pytest::default().decide(&changing(&[(path, false)]));

        assert!(matches!(decided, Decision::Skip(_)), "{path}");
    }
    let both = changing(&[
        ("crates/graph/src/lib.rs", false),
        ("python/src/ordy/version.py", false),
    ]);
    assert_eq!(
        chosen(&both, &held).said(),
        "It ran `tests/grimp/test_a.py`, `tests/test_graph.py` and `tests/test_version.py`: each is a test file that the change touches, the mirror of a source file that it touches, or a test of the engine, which is built from a crate that it touches."
    );
}

/// maturin is asked of `uvx` at its pin, and the stage says which wheel it built and how long that took.
///
/// Scenario: the requirement is asked for the pin `1.16.0`; and a wheel
/// that took 1,234 milliseconds to build and install is described.
///
/// Expected behavior:
/// - the requirement is `maturin==1.16.0`;
/// - the sentence names the wheel's file and gives the time to a hundredth
///   of a second.
#[test]
fn maturin_is_asked_at_its_pin_and_the_stage_says_which_wheel_it_built() {
    assert_eq!(package("1.16.0"), "maturin==1.16.0");
    assert_eq!(
        built().said(),
        "It built `ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl` in 1.23 s, and ran the tests on it as installed."
    );
}

/// The wheel may differ when the pin of its builder moves, so a change to the tool's manifest asks for every test.
///
/// Scenario: four paths are asked: the tool's manifest, which holds the
/// pin of maturin, the tool's own source, the lock file of the Python
/// member's tools, and the manifest of another tool. Then a change that
/// touches the tool's manifest alone is asked for its tests.
///
/// Expected behavior:
/// - the tool's manifest is what the wheel is built from, and the three
///   others are not;
/// - the change asks for every test, and the reason names the manifest and
///   says that it holds the pin of maturin, the wheel's builder.
#[test]
fn the_wheel_may_differ_when_the_pin_of_its_builder_moves() {
    assert!(built_from("tools/xtask/Cargo.toml"));
    for path in [
        "tools/xtask/src/lib.rs",
        "python/uv.lock",
        "tools/ordy-model/Cargo.toml",
    ] {
        assert!(!built_from(path), "{path}");
    }
    assert_eq!(
        chosen(
            &changing(&[("tools/xtask/Cargo.toml", false)]),
            &owned(&["tests/test_version.py"])
        ),
        Chosen::Every(
            "the change touches `tools/xtask/Cargo.toml`, which holds the pin of maturin, the wheel's builder."
                .to_owned()
        )
    );
}

/// A fix's command gives the tests the wheel and the program that the stage built, whatever the folders' names hold.
///
/// Scenario: the folder that the wheel is installed into is asked for a
/// target directory `/r/target`, and the command for what was built there
/// with a test's address; then the command for a wheel and a program in
/// folders whose name holds a space and a quote, with `-q`.
///
/// Expected behavior:
/// - the folder is `/r/target/xtask/site/python`;
/// - the first command keeps Python from writing bytecode, and sets
///   `PYTHONPATH` to that folder and `ORDY_TEST_PROGRAM` to the program, each
///   in quotes, before `uv run pytest` and the address;
/// - in the second each path is still one word of a shell: its quote is
///   closed, escaped and opened again.
#[test]
fn a_fix_s_command_gives_the_tests_the_wheel_and_the_program_that_the_stage_built() {
    let spaced = Built {
        site: PathBuf::from("/it's here/site"),
        program: PathBuf::from("/it's here/ordy"),
        ..built()
    };

    assert_eq!(
        site(&context()),
        PathBuf::from("/r/target/xtask/site/python")
    );
    assert_eq!(
        built().by_hand("", "'tests/test_a.py::test_b'"),
        "PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest 'tests/test_a.py::test_b'"
    );
    assert_eq!(
        spaced.by_hand("", "-q"),
        "PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/it'\\''s here/site' ORDY_TEST_PROGRAM='/it'\\''s here/ordy' uv run pytest -q"
    );
}
