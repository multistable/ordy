// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded case of what a guide names as holding a rule, replayed on
//! the fake machine: the run must print what the real one printed. And the
//! census of the repository's own lines that name a holder, each read
//! again as the tool read it in the tree.

use pulldown_cmark::Options;
use xtask::finding::Exit;
use xtask::stages::guides::claims::held::{Given, named};

use super::case::replayed;
use crate::fake::heads;

/// GUIDE-001: a name given as holding a rule that no code holds is a finding, and so is an opening that no name has; a holder that is there, and a key with its file, are none.
///
/// Scenario: a stand-in workspace of the program, its face and the published language, where the crate `cli` holds one test, `a_line_is_read_whole`. Line 5 of its hub gives, after `held by`, that test, the workspace's lint `unwrap_used`, two keys joined by `and` before `of` and a TOML file, and, after a lint id and a colon, the test `a_line_is_read_in_part`, which no file holds; line 6 gives the opening `a_line_is_` and, in the next sentence, the opening `a_page_is_`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 5 and one at line 6, and none for the test that the crate holds, the lint, the two keys or the opening that the test's name has;
/// - the first names the test that no code holds, where a name is sought and where a lint is, and the second the opening that no identifier has.
#[test]
fn guide_001_a_name_given_as_holding_a_rule_that_no_code_holds_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/held-by.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:6",
        ]
    );
    let said: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": "))
        .filter_map(|(_, rest)| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        said,
        [
            "`a_line_is_read_in_part` stands where the guide says what holds a rule, and nothing of that name is there: no line of code in a Rust or Python file of the repository, outside `upstream/`, holds `a_line_is_read_in_part`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint.",
            "`a_page_is_` stands where the guide says what holds a rule, as the opening of names, and no identifier in a line of code in a Rust or Python file of the repository, outside `upstream/`, opens with it.",
        ]
    );
}

/// The repository's own lines that name what holds a rule are each read as the tool read them in the tree.
///
/// Scenario: the recorded census holds each line of a hub, a skill or a reference on which the tool, run over the whole repository, read a holder: the line as its guide writes it, a table's row with its heading and its rule, beside the names read there, an opening with `*` after it. Each line is read again, alone.
///
/// Expected behavior:
/// - each line gives exactly the names that the census records for it;
/// - the census holds 113 lines and 190 names.
#[test]
fn the_repository_s_own_lines_that_name_a_holder_are_each_read_as_recorded() {
    let census = include_str!("../cases/guides/holders.txt");

    let (mut lines, mut names) = (0, 0);
    for entry in census.split("=== ").skip(1) {
        let (head, excerpt) = entry.split_once('\n').unwrap_or((entry, ""));
        let (place, recorded) = head.rsplit_once(": ").unwrap_or((head, ""));
        let mut recorded: Vec<&str> = recorded.split(' ').collect();
        recorded.sort_unstable();
        let mut read: Vec<String> = named(excerpt, Options::empty())
            .iter()
            .map(|holder| match holder.given {
                Given::Whole => holder.name.clone(),
                Given::Opening => format!("{}*", holder.name),
            })
            .collect();
        read.sort();
        assert_eq!(read, recorded, "{place}");
        lines += 1;
        names += read.len();
    }

    assert_eq!((lines, names), (113, 190));
}
