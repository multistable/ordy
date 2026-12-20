// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sizes through the list, as recorded cases on the tree's own layout:
//! a file past its lines that the list holds is not reported, and its entry
//! is stale once the file shrinks.

use xtask::finding::Exit;
use xtask::known::list::{PRODUCERS, read};

use super::{NONE, recorded, replayed};
use crate::fake::heads;

/// A file past its lines is `STRUCT-001`, with no row for it.
///
/// Scenario: a branch plants in a crate a file of 522 lines, and adds no
/// row to the list.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `STRUCT-001` finding at the file's line 501, which states that the
///   file holds 522 lines.
#[test]
fn a_file_past_its_lines_is_struct_001_with_no_row_for_it() {
    let case = include_str!("../cases/known/sizes-unlisted.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[STRUCT-001] crates/formats/src/long.rs:501"]
    );
    assert!(
        recorded(case)
            .run()
            .out
            .iter()
            .all(|line| line.contains("The file holds 522 lines, and a file holds at most 500."))
    );
}

/// A file past its lines that the list holds is not reported.
///
/// Scenario: the same branch, which also adds the row of the file under
/// `STRUCT-001`, with the size that the file holds, and whose commit
/// carries the `Known-Finding` trailer that names the row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding: the list holds the one of the sizes, and the trailer
///   admits the row.
#[test]
fn a_file_past_its_lines_that_the_list_holds_is_not_reported() {
    let (run, printed, exited) = replayed(include_str!("../cases/known/sizes-listed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// An entry of the sizes is stale once its file shrinks.
///
/// Scenario: the base holds the file of 522 lines and its row; a branch
/// shrinks the file to 102 lines and keeps the row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `[known]` finding at the row, which says that the entry matches no
///   finding of `sizes`.
#[test]
fn an_entry_of_the_sizes_is_stale_once_its_file_shrinks() {
    let case = include_str!("../cases/known/sizes-stale.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[known] known.toml:10"]);
    assert!(run.out.iter().all(|line| line.contains(
        "The entry `STRUCT-001 \"crates/formats/src/long.rs\"` matches no finding of `sizes`, so the finding it records is gone."
    )));
}

/// The list may hold the two sizes, and no other lint of the rules.
///
/// Scenario: a list read with the roster of `verify`, with a table for
/// each of `STRUCT-001`, `STRUCT-006`, `NAME-004`, `STRUCT-009`,
/// `LINTS-001`, `TEST-027`, `TEST-017`, `TEST-005`, `TREE-001`,
/// `TREE-002`, `UNSAFE-001` and `LINTS-002`, one row in each.
///
/// Expected behavior:
/// - the rows of the two sizes are read, each with its size;
/// - each of the ten other tables is one fault, at its own line, and none
///   of their rows is read.
#[test]
fn the_list_may_hold_the_two_sizes_and_no_other_lint_of_the_rules() {
    let sized = "\"a.rs\" = { size = 501, reason = \"kept\" }\n";
    let keyed = "\"a.rs: x\" = \"kept\"\n";
    let refused = [
        "NAME-004",
        "STRUCT-009",
        "LINTS-001",
        "TEST-027",
        "TEST-017",
        "TEST-005",
        "TREE-001",
        "TREE-002",
        "UNSAFE-001",
        "LINTS-002",
    ];
    let tables: Vec<String> = refused
        .iter()
        .map(|lint| format!("[{lint}]\n{keyed}"))
        .collect();
    let text = format!(
        "[STRUCT-001]\n{sized}[STRUCT-006]\n{sized}{}",
        tables.concat()
    );

    let list = read(&text, &PRODUCERS);

    let entries: Vec<(&str, Option<u64>)> = list
        .entries
        .iter()
        .map(|entry| (entry.lint.as_str(), entry.size))
        .collect();
    assert_eq!(
        entries,
        [("STRUCT-001", Some(501)), ("STRUCT-006", Some(501))]
    );
    let faults: Vec<u32> = list.faults.iter().map(|fault| fault.line).collect();
    assert_eq!(faults, [5, 7, 9, 11, 13, 15, 17, 19, 21, 23]);
}

/// A table that the list may not hold says which of two things is true.
///
/// Scenario: a list read with the roster of `verify`, with a table for
/// `NAME-004`, which the stage `sizes` produces, for `TEST-027`, which the
/// stages `nextest` and `pytest` produce, for `TEST-005`, which the stage
/// `source` produces, for `TREE-001` and `TREE-002`, which the stage
/// `tracked` produces, for `UNSAFE-001` and `LINTS-002`, which the stage
/// `source` produces, and for `MAP-001`, which no stage that judges the
/// list produces.
///
/// Expected behavior:
/// - the first seven say which stage or stages produce the lint, that what it finds
///   is mended and never tolerated, and the two lints that the list holds;
///   their fix is to mend what the lint reports;
/// - the last says that no stage that judges the list produces it, and the
///   two lints that the list holds.
#[test]
fn a_table_that_the_list_may_not_hold_says_which_of_two_things_is_true() {
    let text = "[NAME-004]\n\"a.rs: x\" = \"kept\"\n[TEST-027]\n\"a.rs: x\" = \"kept\"\n[TEST-005]\n\"a.rs: x\" = \"kept\"\n[TREE-001]\n\"a.rs\" = \"kept\"\n[TREE-002]\n\"-a.rs\" = \"kept\"\n[UNSAFE-001]\n\"a.rs: x\" = \"kept\"\n[LINTS-002]\n\"a.rs: x\" = \"kept\"\n[MAP-001]\n\"a.rs: x\" = \"kept\"\n";

    let list = read(text, &PRODUCERS);

    let said: Vec<(&str, &str)> = list
        .faults
        .iter()
        .map(|fault| (fault.message.as_str(), fault.fix.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            (
                "The stage `sizes` produces `NAME-004`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `NAME-004` reports."
            ),
            (
                "The stages `nextest` and `pytest` produce `TEST-027`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `TEST-027` reports."
            ),
            (
                "The stage `source` produces `TEST-005`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `TEST-005` reports."
            ),
            (
                "The stage `tracked` produces `TREE-001`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `TREE-001` reports."
            ),
            (
                "The stage `tracked` produces `TREE-002`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `TREE-002` reports."
            ),
            (
                "The stage `source` produces `UNSAFE-001`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `UNSAFE-001` reports."
            ),
            (
                "The stage `source` produces `LINTS-002`, and what it finds is mended and never tolerated, so the list may not hold it. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table, and mend what `LINTS-002` reports."
            ),
            (
                "No stage that judges this list produces `MAP-001`, so an entry of it could never be found stale, and the list would not shrink. The list holds `STRUCT-001` and `STRUCT-006` alone.",
                "Remove the table. Suppress a lint of the compiler, Clippy or rustdoc where it fires, with `#[expect(<lint>, reason = \"…\")]`, and fix any other finding."
            ),
        ]
    );
}
