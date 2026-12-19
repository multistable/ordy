// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table that CI installs the pinned tools from, as this crate's manifest
//! holds it, and the workflow that installs from it.

use xtask::ci::archives::{judge, pinned};
use xtask::finding::Exit;

use super::WORKFLOW;
use super::table::STEPS;
use crate::fake::{Answer, Fake, MANIFEST as FAKE_MANIFEST, manifest, run};

/// This crate's manifest, as committed, and its path from the root.
const MANIFEST: (&str, &str) = (
    "tools/xtask/Cargo.toml",
    include_str!("../../../Cargo.toml"),
);

/// Every pinned tool that CI installs has its row at its pin, and no other
/// tool has one.
///
/// Scenario: the table of archives in this crate's manifest, as committed,
/// is judged against the pins beside it, for every tool that `doctor` holds.
///
/// Expected behavior:
/// - nothing is found: each tool that CI installs from an archive has a row
///   whose version is its pin, and each row is one the workflow can install.
#[test]
fn every_pinned_tool_that_ci_installs_has_its_row_at_its_pin() {
    let found: Vec<String> = judge(MANIFEST.0, MANIFEST.1, &pinned())
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(found, Vec::<String>::new());
}

/// Only the steps of `scan`, the step that keeps the folder of the wheel's
/// build and the one that installs the Pythons of the member's tests name a
/// pinned tool, and the loop that installs the tools names none.
///
/// Scenario: the workflow's text, as committed, comments among it, is cut
/// into words at every character that is not a letter, a digit, `-` or `_`;
/// and so is the script of each step, as the table of the workflow's steps
/// holds it.
///
/// Expected behavior:
/// - of the tools that `doctor` holds to a pin, the workflow's text names
///   three: `uv`, `maturin` and `gitleaks`;
/// - six steps name one, and no other step names any: the step of `verify`
///   that installs the Pythons that the member's tests run as children names
///   `uv`, which installs them; the step of `verify` that clears what the
///   stages wrote names `maturin`, the folder that it keeps; and the four
///   steps of `scan` name `gitleaks`: the one
///   that takes the scanner alone, from the row of the base's table, the
///   two that start it, and the last, which takes and starts a scanner that
///   the change brings;
/// - so the loop that installs the tools names none, in either of the two
///   jobs that run it, `verify` and `listed`: there a tool that CI installs
///   is a row of the table, and no edit of the workflow.
#[test]
fn only_the_scan_s_steps_and_the_step_that_keeps_the_wheel_s_build_name_a_pinned_tool() {
    let named = |text: &str| -> Vec<&str> {
        let words: Vec<&str> = text
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .collect();
        pinned()
            .into_iter()
            .map(|(tool, _)| tool)
            .filter(|tool| words.contains(tool))
            .collect()
    };
    let steps: Vec<(&str, &str, Vec<&str>)> = STEPS
        .iter()
        .filter_map(|step| {
            let tools = named(step.run?);
            (!tools.is_empty()).then_some((step.job, step.name, tools))
        })
        .collect();
    let loops: Vec<&str> = STEPS
        .iter()
        .filter(|step| step.name == "Install each pinned tool from its release's archive")
        .map(|step| step.job)
        .collect();

    assert_eq!(named(WORKFLOW.1), ["uv", "maturin", "gitleaks"]);
    assert_eq!(
        steps,
        [
            (
                "verify",
                "Install the Pythons that the member's tests run as children",
                vec!["uv"]
            ),
            ("verify", "Clear what the stages wrote", vec!["maturin"]),
            (
                "scan",
                "Take the scanner from the base's table",
                vec!["gitleaks"]
            ),
            ("scan", "Hold the scanner to its canary", vec!["gitleaks"]),
            (
                "scan",
                "Scan the commits that the run judges",
                vec!["gitleaks"]
            ),
            (
                "scan",
                "Hold a scanner that the change brings to the same canary",
                vec!["gitleaks"]
            ),
        ]
    );
    assert_eq!(loops, ["verify", "listed"]);
}

/// `doctor` names a tool that CI installs and that has no row, beside the
/// failure of its program.
///
/// Scenario: `doctor` runs on a machine as CI's is when a pinned tool has
/// no row: the manifest pins `uv` on line 6 and holds no row for it, so
/// that the workflow installed no `uv`, and `uv --version` cannot start.
///
/// Expected behavior:
/// - the row of `uv` stands once in the clean machine's manifest, before
///   the row of `cargo-deny`;
/// - `doctor` exits with findings;
/// - its one finding is exactly the line below: `PIN-001` at the pin's
///   line, which says that CI installs `uv` from an archive and that the
///   table holds no row for it;
/// - standard error is exactly the failure of `uv`, whose program was not
///   found.
#[test]
fn doctor_names_a_tool_that_ci_installs_and_that_has_no_row_beside_its_program_s_failure() {
    let whole = manifest("0.13.6");
    let (before, row) = whole
        .split_once("\n[package.metadata.archives.uv]\n")
        .expect("the clean machine's manifest holds the row of `uv`");
    let (_, after) = row
        .split_once("\n[package.metadata.archives.cargo-deny]\n")
        .expect("the row of `cargo-deny` follows it");
    let without = format!("{before}\n[package.metadata.archives.cargo-deny]\n{after}");
    let fake = Fake::clean()
        .with_file(FAKE_MANIFEST, &without)
        .answering("uv --version", Answer::Missing);

    let run = run("doctor", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:6: CI installs `uv` from its release's archive, and `[package.metadata.archives]` holds no row for it. — fix: Add `[package.metadata.archives.uv]` with `version`, `address`, `sha256`, `kind` and `programs`, from the release that the pin names."
        ]
    );
    assert_eq!(
        run.err,
        [
            "tool `uv` failed: The program `uv` was not found on `PATH`. — fix: Install `uv` 0.13.6, and put it on `PATH`."
        ]
    );
}

/// `doctor` judges no row of a manifest that it reads as empty.
///
/// Scenario: `doctor` runs on the clean machine, whose pins cargo read,
/// and whose manifest reads as an empty text.
///
/// Expected behavior:
/// - it exits clean and prints no finding: no tool is named as one without
///   its row.
#[test]
fn doctor_judges_no_row_of_a_manifest_that_it_reads_as_empty() {
    let fake = Fake::clean().with_file(FAKE_MANIFEST, "");

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
}
