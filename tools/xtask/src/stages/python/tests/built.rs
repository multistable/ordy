// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the wheel is built from, what a change to it asks of the tests,
//! what the stage says of a wheel it built, and the command that a fix
//! names for the folder it is installed into.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::given::{change, context, owned};
use crate::stage::{Decision, Stage};
use crate::stages::python::pytest::Pytest;
use crate::stages::python::selection::{Chosen, WAKING, built_from, chosen};
use crate::stages::python::wheel::{Built, by_hand, package, site};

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
        let mut context = context();
        context.change = change(&[(file, false)]);

        assert!(built_from(file), "{file}");
        assert_eq!(Pytest::default().decide(&context), Decision::Run, "{file}");
        let why = if file.starts_with("python/") {
            "which is no test file under `tests/` and which no test file mirrors"
        } else {
            "a file of the extension module's crate or of the workspace's build"
        };
        assert_eq!(
            chosen(&context.change, &owned(&["tests/test_version.py"])),
            Chosen::Every(format!("the change touches `{file}`, {why}.")),
            "{file}"
        );
    }
}

/// A change to what the wheel is built from asks for every test, whatever else it touches.
///
/// Scenario: the member holds the mirror of `version.py`. A change touches
/// `version.py` and a source file of the extension module's crate; a second
/// change touches the crate's file alone; a third, a file of the program's
/// crate alone.
///
/// Expected behavior:
/// - the first two ask for every test, and the reason names the crate's
///   file;
/// - the third touches nothing that the tests read, and asks for every test
///   for that reason: the stage is not woken for it.
#[test]
fn a_change_to_what_the_wheel_is_built_from_asks_for_every_test() {
    let held = owned(&["tests/test_version.py"]);
    let every = Chosen::Every(
        "the change touches `crates/hosts/pymodule/src/lib.rs`, a file of the extension module's crate or of the workspace's build."
            .to_owned(),
    );

    assert_eq!(
        chosen(
            &change(&[
                ("crates/hosts/pymodule/src/lib.rs", false),
                ("python/src/ordy/version.py", false),
            ]),
            &held
        ),
        every
    );
    assert_eq!(
        chosen(
            &change(&[("crates/hosts/pymodule/src/lib.rs", false)]),
            &held
        ),
        every
    );
    assert_eq!(
        chosen(&change(&[("crates/hosts/ordy/src/main.rs", false)]), &held),
        Chosen::Every("the change touches no file of the member.".to_owned())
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
    let built = Built {
        site: PathBuf::from("/r/target/xtask/site/python"),
        wheel: "ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl".to_owned(),
        program: PathBuf::from("/r/target/xtask/program/debug/ordy"),
        took: Duration::from_millis(1234),
    };

    assert_eq!(package("1.16.0"), "maturin==1.16.0");
    assert_eq!(
        built.said(),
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
            &change(&[("tools/xtask/Cargo.toml", false)]),
            &owned(&["tests/test_version.py"])
        ),
        Chosen::Every(
            "the change touches `tools/xtask/Cargo.toml`, which holds the pin of maturin, the wheel's builder."
                .to_owned()
        )
    );
}

/// A fix's command reads the package from the folder that the wheel is installed into, whatever the folder's name holds.
///
/// Scenario: the folder is asked for a target directory `/r/target`, and
/// the command for that folder with a test's address; then the command for
/// a folder whose name holds a space and a quote, with `-q`.
///
/// Expected behavior:
/// - the folder is `/r/target/xtask/site/python`;
/// - the first command sets `PYTHONPATH` to that folder, in quotes, before
///   `uv run pytest` and the address;
/// - in the second the folder is still one word of a shell: its quote is
///   closed, escaped and opened again.
#[test]
fn a_fix_s_command_reads_the_package_from_the_folder_that_the_wheel_is_installed_into() {
    let folder = site(&context());

    assert_eq!(folder, PathBuf::from("/r/target/xtask/site/python"));
    assert_eq!(
        by_hand(&folder, "'tests/test_a.py::test_b'"),
        "PYTHONPATH='/r/target/xtask/site/python' uv run pytest 'tests/test_a.py::test_b'"
    );
    assert_eq!(
        by_hand(Path::new("/it's here/site"), "-q"),
        "PYTHONPATH='/it'\\''s here/site' uv run pytest -q"
    );
}
