// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of a TOML file as a document, as a configuration is read: in the order in which the file writes it, each key and each value with its line.

use declarations::{Entry, Table, Value};
use ports::{NoDocument, Projects};

use crate::ProjectFiles;

/// Returns the table that the file of `text` holds at `at`.
fn table(text: &str, at: &[&str]) -> Result<Option<Table>, NoDocument> {
    ProjectFiles.document(text.as_bytes(), at)
}

/// Returns the table at `line` of `entries`, each a key with its line and its value.
fn held(line: u32, entries: Vec<(&str, u32, Value)>) -> Table {
    let entries = entries.into_iter().map(|(key, line, value)| Entry {
        key: key.to_owned(),
        line,
        value,
    });
    Table {
        line,
        entries: entries.collect(),
    }
}

/// Returns the fault at `line` that says `why`.
fn fault(line: u32, why: &str) -> NoDocument {
    NoDocument {
        line,
        why: why.to_owned(),
    }
}

/// The entries of a table are given in the order in which the file writes them, whatever the order of their names, each with the line of its key, and a table that stands nowhere is none.
///
/// Scenario: a file writes `zeta = 1` on line 1, then `alpha = 2`, then a table `[middle]` on line 4 holding `b` and `a`; its top is asked, then `middle`, then `absent`, then `zeta.inner`, under a key whose value is no table; an empty file's top is asked; and a `pyproject.toml` that writes `[tool.ordy]` on line 3 holding `"quoted key"` then `plain`, after `[tool.other]`, is asked at `tool` and `ordy`, and one with only `[tool.other]`.
///
/// Expected behavior:
/// - the top holds `zeta`, `alpha` and `middle`, as written, not as sorted, at lines 1, 2 and 4;
/// - `middle` starts at line 4 and holds `b` and `a`, at lines 5 and 6;
/// - `absent` and `zeta.inner` stand nowhere, and the empty file's top holds nothing;
/// - `[tool.ordy]` starts at line 3 and holds `quoted key`, its name as TOML gives it, and `plain`; the file with no such table gives none.
#[test]
fn the_entries_of_a_table_are_given_in_the_file_s_order_with_their_lines() {
    let file = "zeta = 1\nalpha = 2\n\n[middle]\nb = 1\na = 2\n";
    let project = "[tool.other]\nx = 1\n[tool.ordy]\n\"quoted key\" = 1\nplain = 2\n";

    let middle = held(
        4,
        vec![("b", 5, Value::Whole(1)), ("a", 6, Value::Whole(2))],
    );
    assert_eq!(table(file, &["middle"]), Ok(Some(middle.clone())));
    assert_eq!(
        table(file, &[]),
        Ok(Some(held(
            1,
            vec![
                ("zeta", 1, Value::Whole(1)),
                ("alpha", 2, Value::Whole(2)),
                ("middle", 4, Value::Table(middle)),
            ]
        )))
    );
    assert_eq!(table(file, &["absent"]), Ok(None));
    assert_eq!(table(file, &["zeta", "inner"]), Ok(None));
    assert_eq!(table("", &[]), Ok(Some(held(1, Vec::new()))));
    assert_eq!(
        table(project, &["tool", "ordy"]),
        Ok(Some(held(
            3,
            vec![
                ("quoted key", 4, Value::Whole(1)),
                ("plain", 5, Value::Whole(2)),
            ]
        )))
    );
    assert_eq!(table("[tool.other]\nx = 1\n", &["tool", "ordy"]), Ok(None));
}

/// Each value is given by its shape with its line: each table of an array of tables at its own header, each item of an array at its own line, and a value of a shape that no configuration holds by its shape's name.
///
/// Scenario: a file writes `[[forbid]]` on line 2, after a comment, with an array of two strings on lines 4 and 5, then a boolean; a second `[[forbid]]` on line 9 with a float, a date and an integer of more than 64 bits; and, in another file, the two as tables within one line's array.
///
/// Expected behavior:
/// - the tables start at lines 2 and 9, and the strings stand at lines 4 and 5;
/// - the float, the date and the long integer are each named by their shape;
/// - the tables within the array start on its line.
#[test]
fn each_value_is_given_by_its_shape_with_its_line() {
    let file = "# The rules.\n[[forbid]]\nfrom = [\n  \"a\",\n  \"b\",\n]\ndirect = true\n\n[[forbid]]\nid = 1.5\nto = 2026-01-01\nwhen = 99999999999999999999\n";
    let text = |text: &str| Value::Text(text.to_owned());

    let first = held(
        2,
        vec![
            ("from", 3, Value::List(vec![(4, text("a")), (5, text("b"))])),
            ("direct", 7, Value::Boolean(true)),
        ],
    );
    let second = held(
        9,
        vec![
            ("id", 10, Value::Other("a float")),
            ("to", 11, Value::Other("a date or a time")),
            ("when", 12, Value::Other("an integer of more than 64 bits")),
        ],
    );
    let forbids = Value::List(vec![(2, Value::Table(first)), (9, Value::Table(second))]);
    assert_eq!(
        table(file, &[]),
        Ok(Some(held(1, vec![("forbid", 2, forbids)])))
    );

    let inline = "\nforbid = [{ id = \"a\" }, { id = \"b\" }]\n";
    let one = |id: &str| (2, Value::Table(held(2, vec![("id", 2, text(id))])));
    assert_eq!(
        table(inline, &[]),
        Ok(Some(held(
            1,
            vec![("forbid", 2, Value::List(vec![one("a"), one("b")]))]
        )))
    );
}

/// A file that is not UTF-8 or no TOML is refused with why, as a project's file is, at the line of the fault.
///
/// Scenario: the top is asked of bytes whose second line holds `0xff`, the sixth byte, and of a file that writes `[open` on its third line.
///
/// Expected behavior:
/// - the first is not UTF-8 from its byte at offset 5, at line 2;
/// - the second is no TOML, in the words of the reader of TOML, at line 3.
#[test]
fn a_file_that_is_not_utf_8_or_no_toml_is_refused_with_why_at_its_line() {
    let bytes = ProjectFiles.document(b"\na = \xff", &[]);
    let open = table("a = 1\n\n[open", &[]);

    assert_eq!(
        bytes,
        Err(fault(2, "the file is not UTF-8 from its byte at offset 5"))
    );
    assert!(
        open.as_ref()
            .is_err_and(|fault| fault.line == 3 && fault.why.starts_with("the file is no TOML: ")),
        "{open:?}"
    );
}

/// A value at the asked keys that is no table is refused, named by its shape at its line, so that a configuration written in another shape is never read as none.
///
/// Scenario: `pyproject.toml`s that write `tool.ordy = 1`, `[[tool.ordy]]` holding `x = 1`, `tool.ordy = "on"` and `tool.ordy = []` are asked at `tool` and `ordy`; and a file that writes `zeta = 1` is asked at `zeta`.
///
/// Expected behavior:
/// - each is refused naming the keys and the shape: an integer, an array of tables, a string, an array; `zeta` an integer;
/// - the first at line 2, and each other at line 1.
#[test]
fn a_value_at_the_asked_keys_that_is_no_table_is_refused_with_its_shape() {
    let at = ["tool", "ordy"];
    let refused = |line: u32, keys: &str, shape: &str| {
        Err(fault(line, &format!("`{keys}` is {shape}, not a table")))
    };

    assert_eq!(
        table("[tool]\nordy = 1\n", &at),
        refused(2, "tool.ordy", "an integer")
    );
    assert_eq!(
        table("[[tool.ordy]]\nx = 1\n", &at),
        refused(1, "tool.ordy", "an array of tables")
    );
    assert_eq!(
        table("tool.ordy = \"on\"\n", &at),
        refused(1, "tool.ordy", "a string")
    );
    assert_eq!(
        table("tool.ordy = []\n", &at),
        refused(1, "tool.ordy", "an array")
    );
    assert_eq!(
        table("zeta = 1\n", &["zeta"]),
        refused(1, "zeta", "an integer")
    );
}
