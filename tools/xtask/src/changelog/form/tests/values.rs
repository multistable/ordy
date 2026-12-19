// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each key of a change's file holds: a kind, a boolean, a list of
//! surfaces and a text of one line.

use super::given::{PATH, assert_planted, faults};
use crate::changelog::form::read;

/// A kind that is none of the six is a finding at the key.
///
/// Scenario: four files are read, whose `kind`, at line 2, is `fix`, `Added`,
/// an empty text, and a number.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - each of the three texts is one finding at line 2, which names what was
///   given, and the file still says that kind;
/// - the number is one finding at line 2, which says that `kind` is not a
///   text, and the file says no kind.
#[test]
fn a_kind_that_is_none_of_the_six_is_a_finding_at_the_key() {
    let fix = "Give `kind` one of `added`, `changed`, `deprecated`, `removed`, `fixed` and `security`, as a text.";

    for kind in ["fix", "Added", ""] {
        let text = assert_planted("\"added\"", &format!("\"{kind}\""));
        assert_eq!(
            faults(&text),
            [format!(
                "[CHANGE-001] changes/describe-command.toml:2: `kind` is `{kind}`, which is no kind of change. — fix: {fix}"
            )]
        );
        assert_eq!(read(PATH, &text).said.kind.as_deref(), Some(kind));
    }
    let number = assert_planted("\"added\"", "1");
    assert_eq!(
        faults(&number),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:2: `kind` is not a text. — fix: {fix}"
        )]
    );
    assert_eq!(read(PATH, &number).said.kind, None);
}

/// A `breaks` that is not a boolean is a finding at the key.
///
/// Scenario: three files are read, whose `breaks`, at line 3, is the text
/// `false`, the number 0, and a list.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - each is one finding at line 3, which says that `breaks` is neither
///   `true` nor `false`, and the file says nothing of whether it breaks.
#[test]
fn a_breaks_that_is_not_a_boolean_is_a_finding_at_the_key() {
    for breaks in ["\"false\"", "0", "[false]"] {
        let text = assert_planted("breaks = false", &format!("breaks = {breaks}"));
        assert_eq!(
            faults(&text),
            [
                "[CHANGE-001] changes/describe-command.toml:3: `breaks` is neither `true` nor `false`. — fix: Give `breaks` `true` when the change breaks a stable surface or retires a format, whatever its tier, and `false` when it does not, with no quotes."
            ],
            "{breaks}"
        );
        assert_eq!(read(PATH, &text).said.breaks, None, "{breaks}");
    }
}

/// `surfaces` that is not a list of one text at least is a finding.
///
/// Scenario: three files are read: one whose `surfaces`, at line 4, is a
/// text; one whose list is empty; and one whose list holds a name at line 5
/// and a number at line 6.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the text is one finding at line 4, which says that it is not a list,
///   and the file names no surface;
/// - the empty list is one finding at line 4, which says that it names no
///   surface;
/// - the number is one finding at line 6, which says that the list holds a
///   value that is not a text, and the file still names the surface beside
///   it, at line 5.
#[test]
fn surfaces_that_is_not_a_list_of_one_text_at_least_is_a_finding() {
    let fix = "Give `surfaces` a list of the surfaces that the change touches, one at least, each by its name in the table of `docs/versioning.md`.";
    let listed = "[\"ordy describe\"]";

    let text = assert_planted(listed, "\"ordy describe\"");
    assert_eq!(
        faults(&text),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:4: `surfaces` is not a list. — fix: {fix}"
        )]
    );
    assert_eq!(read(PATH, &text).said.surfaces, Vec::<String>::new());
    assert_eq!(
        faults(&assert_planted(listed, "[]")),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:4: `surfaces` names no surface. — fix: {fix}"
        )]
    );
    let mixed = assert_planted(listed, "[\n  \"ordy describe\",\n  7,\n]");
    assert_eq!(
        faults(&mixed),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:6: `surfaces` holds a value that is not a text. — fix: {fix}"
        )]
    );
    assert_eq!(read(PATH, &mixed).said.surfaces, ["ordy describe"]);
    assert_eq!(read(PATH, &mixed).lines, [5]);
}

/// A `text` that is not one line ended with a full stop is a finding at the
/// key.
///
/// Scenario: nine files are read, whose `text`, at line 5: runs over two
/// lines in a text of several lines; holds an escaped line feed; holds an
/// escaped carriage return; ends with no full stop; ends with a question
/// mark; ends with a space after its full stop; is empty; is a number; and
/// holds a line feed with no full stop at its end.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - each of the three texts of two lines is one finding at line 5, which
///   says that it runs over more than one line;
/// - each of the four texts with no full stop at its end is one finding at
///   line 5, which says so;
/// - the number is one finding at line 5, which says that `text` is not a
///   text, and the file says no text;
/// - the last has both findings, the full stop's first.
#[test]
fn a_text_that_is_not_one_line_ended_with_a_full_stop_is_a_finding_at_the_key() {
    let fix =
        "Give `text` one sentence for a person, as a text on one line that ends with a full stop.";
    let given = |text: &str| assert_planted("\"`ordy describe` prints the command tree.\"", text);
    let lines = format!(
        "[CHANGE-001] changes/describe-command.toml:5: `text` runs over more than one line. — fix: {fix}"
    );
    let stop = format!(
        "[CHANGE-001] changes/describe-command.toml:5: `text` does not end with a full stop. — fix: {fix}"
    );

    for text in [
        "\"\"\"One.\nTwo.\"\"\"",
        "\"One.\\nTwo.\"",
        "\"One.\\rTwo.\"",
    ] {
        assert_eq!(faults(&given(text)), [lines.as_str()], "{text}");
    }
    for text in ["\"One\"", "\"One?\"", "\"One. \"", "\"\""] {
        assert_eq!(faults(&given(text)), [stop.as_str()], "{text}");
    }
    assert_eq!(
        faults(&given("7")),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:5: `text` is not a text. — fix: {fix}"
        )]
    );
    assert_eq!(read(PATH, &given("7")).said.text, None);
    assert_eq!(faults(&given("\"One.\\nTwo\"")), [stop, lines]);
}

/// A surface named twice in one file is a finding at the second name, and
/// the file names it once.
///
/// Scenario: a file whose list of surfaces holds `ordy describe` at line
/// 5, `output.v1` at line 6, and `ordy describe` again at line 7.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - one finding at line 7, which names the surface and says to name each
///   once;
/// - the file names the two surfaces, each once, at lines 5 and 6.
#[test]
fn a_surface_named_twice_in_one_file_is_a_finding_at_the_second_name() {
    let text = assert_planted(
        "[\"ordy describe\"]",
        "[\n  \"ordy describe\",\n  \"output.v1\",\n  \"ordy describe\",\n]",
    );

    assert_eq!(
        faults(&text),
        [
            "[CHANGE-001] changes/describe-command.toml:7: `surfaces` names `ordy describe` twice. — fix: Name each surface once."
        ]
    );
    let read = read(PATH, &text);
    assert_eq!(read.said.surfaces, ["ordy describe", "output.v1"]);
    assert_eq!(read.lines, [5, 6]);
}

/// A text that holds a bare address outside a code span is a finding that names the address.
///
/// Scenario: seven files are read, whose `text`, at line 5, holds: an address with the scheme `https`; one with another scheme; one that opens `www.`; an e-mail address; the same four inside code spans; a full stop between two words and an at-sign alone; and `www.` at the end of a word.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - each of the four first is one finding at line 5, which names the address without the full stop that closes the sentence, and whose fix is a code span;
/// - the three others have no fault: an address in a code span is shown as text, and neither a full stop nor an at-sign alone makes an address.
#[test]
fn a_text_that_holds_a_bare_address_outside_a_code_span_is_a_finding() {
    let fix = "Write the address in a code span, between backticks: the page then shows it as text, and no renderer makes it a link.";
    let said = |text: &str| assert_planted("`ordy describe` prints the command tree.", text);

    for (text, address) in [
        (
            "The form is at https://example.org/a.",
            "https://example.org/a",
        ),
        ("See (ftp://example.org).", "ftp://example.org"),
        ("The form is at www.example.org.", "www.example.org"),
        ("Write to someone@example.org.", "someone@example.org"),
    ] {
        assert_eq!(
            faults(&said(text)),
            [format!(
                "[CHANGE-001] changes/describe-command.toml:5: `text` holds the bare address `{address}`, which a renderer of the changelog makes a link. — fix: {fix}"
            )],
            "{text}"
        );
    }
    for text in [
        "See `https://example.org/a`, `ftp://example.org`, `www.example.org` and `someone@example.org`.",
        "A name.with a stop, and an @ alone.",
        "The folder awww.old is gone.",
    ] {
        assert_eq!(faults(&said(text)), [""; 0], "{text}");
    }
}
