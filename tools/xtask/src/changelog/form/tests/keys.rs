// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of a change's file: one that is not of the four, one that the
//! file lacks, and one that is mistyped.

use super::given::{assert_planted, faults};

/// A key that is not one of the four is a finding that names the nearest.
///
/// Scenario: a whole file that also states `behaviour = true`, at line 6;
/// and a whole file that also states `surface`, at line 6.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the first is one finding at line 6, which names the key and gives
///   `breaks` as the nearest of the four: seven changes away, where each of
///   the others is eight or more;
/// - the second is one finding at line 6, which gives `surfaces`, one
///   change away.
#[test]
fn a_key_that_is_not_one_of_the_four_is_a_finding_that_names_the_nearest() {
    let whole = assert_planted("added", "added");

    assert_eq!(
        faults(&format!("{whole}behaviour = true\n")),
        [
            "[CHANGE-001] changes/describe-command.toml:6: A change's file has no key `behaviour`. — fix: Spell it `breaks`, the nearest of the four keys, or remove it; a change's file holds `kind`, `breaks`, `surfaces` and `text`, and nothing else."
        ]
    );
    assert_eq!(
        faults(&format!("{whole}surface = \"output.v1\"\n")),
        [
            "[CHANGE-001] changes/describe-command.toml:6: A change's file has no key `surface`. — fix: Spell it `surfaces`, the nearest of the four keys, or remove it; a change's file holds `kind`, `breaks`, `surfaces` and `text`, and nothing else."
        ]
    );
}

/// A key that the file lacks is one finding at the file's first line.
///
/// Scenario: four files are read, each whole but for one key that it does
/// not state: `kind`, `breaks`, `surfaces`, `text`.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the first is one finding at line 1, which names `kind` and its six
///   values;
/// - the second is one finding at line 1, which names `breaks` and says
///   when it is `true`;
/// - the third is one finding at line 1, which names `surfaces` and the
///   page whose table gives their names;
/// - the fourth is one finding at line 1, which names `text` and says what
///   it holds.
#[test]
fn a_key_that_the_file_lacks_is_one_finding_at_the_file_s_first_line() {
    let lacking = |line: &str| faults(&assert_planted(line, ""));

    assert_eq!(
        lacking("kind = \"added\"\n"),
        [
            "[CHANGE-001] changes/describe-command.toml:1: The file states no `kind`. — fix: Give `kind` one of `added`, `changed`, `deprecated`, `removed`, `fixed` and `security`, as a text."
        ]
    );
    assert_eq!(
        lacking("breaks = false\n"),
        [
            "[CHANGE-001] changes/describe-command.toml:1: The file states no `breaks`. — fix: Give `breaks` `true` when the change breaks a stable surface or retires a format, whatever its tier, and `false` when it does not, with no quotes."
        ]
    );
    assert_eq!(
        lacking("surfaces = [\"ordy describe\"]\n"),
        [
            "[CHANGE-001] changes/describe-command.toml:1: The file states no `surfaces`. — fix: Give `surfaces` a list of the surfaces that the change touches, one at least, each by its name in the table of `docs/versioning.md`."
        ]
    );
    assert_eq!(
        lacking("text = \"`ordy describe` prints the command tree.\"\n"),
        [
            "[CHANGE-001] changes/describe-command.toml:1: The file states no `text`. — fix: Give `text` one sentence for a person, as a text on one line that ends with a full stop."
        ]
    );
}

/// A key that is mistyped is one finding, and not a second for the key that
/// it meant.
///
/// Scenario: a file whose `text` is spelt `txt`, at line 5; and a file whose
/// `text` is spelt `txt`, at line 4, and which also lacks `kind`.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the first is one finding at line 5, which gives `text` as the nearest
///   key, and none that says the file states no `text`;
/// - the second has that finding at line 4, after one at line 1 for `kind`,
///   which no mistyped key meant.
#[test]
fn a_mistyped_key_is_one_finding_and_not_a_second_for_the_key_that_it_meant() {
    let mistyped = |line: u32| {
        format!(
            "[CHANGE-001] changes/describe-command.toml:{line}: A change's file has no key `txt`. — fix: Spell it `text`, the nearest of the four keys, or remove it; a change's file holds `kind`, `breaks`, `surfaces` and `text`, and nothing else."
        )
    };

    assert_eq!(faults(&assert_planted("text = ", "txt = ")), [mistyped(5)]);
    assert_eq!(
        faults(&assert_planted("text = ", "txt = ").replace("kind = \"added\"\n", "")),
        [
            "[CHANGE-001] changes/describe-command.toml:1: The file states no `kind`. — fix: Give `kind` one of `added`, `changed`, `deprecated`, `removed`, `fixed` and `security`, as a text.".to_owned(),
            mistyped(4),
        ]
    );
}
