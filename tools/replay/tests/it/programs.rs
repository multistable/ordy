// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tool's two programs: the comparer, which `cargo run -p replay` runs as the tool's hub writes it, and the stand-in `words`.

use std::process::{Command, Stdio};

/// The tool's manifest, which names the program that `cargo run` runs.
const MANIFEST: &str = include_str!("../../Cargo.toml");

/// The comparer is the program that `cargo run -p replay` runs, and it answers a command line it does not take with its usage.
///
/// Scenario: the tool's manifest is read for its `default-run`, and the built comparer is run with the word `verdicts` alone, as the hub's command runs it without its files.
///
/// Expected behavior:
/// - the manifest names `replay` as the program that `cargo run` runs;
/// - the comparer exits `2`, writes nothing on standard output, and writes its usage on standard error.
#[test]
fn the_comparer_is_the_program_that_cargo_runs() {
    let run = Command::new(env!("CARGO_BIN_EXE_replay"))
        .arg("verdicts")
        .env_clear()
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(
        MANIFEST
            .lines()
            .any(|line| line == "default-run = \"replay\"")
    );
    assert_eq!(run.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&run.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&run.stderr),
        "error: the command line is not one that the comparer takes; usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>] [--root <folder>]... | replay verdicts --oracle compatible <compat's answers> <records> --translation <migrations> [--explained <explanations>] [--root <folder>]... | replay decisions <the oracle's decisions> <records> [--explained <explanations>]\n"
    );
}
