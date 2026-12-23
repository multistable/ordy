// SPDX-License-Identifier: MIT OR Apache-2.0
//! The key `roots`, read alone: its folders with their lines, in the order given, and each fault at its line, in words that say what to write.

use ordy_declarations::{Entry, Table, Value, roots};

/// Returns a top whose one key, `roots`, stands at line `line` and holds `value`, and whose other keys are `beside`.
fn top(line: u32, value: Value, beside: &[Entry]) -> Table {
    let roots = Entry {
        key: "roots".to_owned(),
        line,
        value,
    };
    Table {
        line: 1,
        entries: [beside, &[roots]].concat(),
    }
}

/// Returns a list that holds each of `items`, each at its line.
fn list(items: &[(u32, Value)]) -> Value {
    Value::List(items.to_vec())
}

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// The folders that a top gives, each with its line, where it gives any; or the line and the words of the fault that they are refused for.
type Read = Result<Option<Vec<(u32, String)>>, (u32, String)>;

/// Returns the line and the words of the fault that `document`'s roots are refused for, or what was read.
fn read(document: &Table) -> Read {
    roots(document)
        .map(|given| given.map(|given| given.folders))
        .map_err(|fault| (fault.line, fault.why.to_string()))
}

/// The folders of `roots` are read with their lines, in the order given, a folder given twice standing twice, and every other key is passed over, a rule's fault among them; a top with no `roots` gives none.
///
/// Scenario: a top holds, at line 2, a forbid with no key, which no rule can be read from, and at line 3 `roots`, whose four folders stand on the four lines after it: `.`, `src`, `lib/core` and `src`. Then a top that holds that forbid alone.
///
/// Expected behavior:
/// - the first gives `.`, `src`, `lib/core` and `src`, at lines 4, 5, 6 and 7;
/// - the second gives none.
#[test]
fn the_folders_of_roots_are_read_with_their_lines_and_every_other_key_is_passed_over() {
    let forbid = Entry {
        key: "forbid".to_owned(),
        line: 2,
        value: Value::List(vec![(2, Value::Table(Table::default()))]),
    };
    let folders = [".", "src", "lib/core", "src"]
        .into_iter()
        .zip(4..)
        .map(|(folder, line)| (line, text(folder)));
    let given = top(
        3,
        list(&folders.collect::<Vec<_>>()),
        std::slice::from_ref(&forbid),
    );
    let none = Table {
        line: 1,
        entries: vec![forbid],
    };

    let expected = [(4, "."), (5, "src"), (6, "lib/core"), (7, "src")]
        .map(|(line, folder)| (line, folder.to_owned()));
    assert_eq!(read(&given), Ok(Some(expected.to_vec())));
    assert_eq!(read(&none), Ok(None));
}

/// Each fault of `roots` is refused at its line, with what to write: a value that is no array, or an empty one, at the key's line; an item that is no text, an empty text, a path from the system's top, one that climbs above the top and one that the profile writes otherwise, at the item's line; and the first line that holds a fault is the one refused.
///
/// Scenario: `roots`, at line 1, holds one at a time: the text `src`; an empty array; and an array, from line 2, of `src` and then, on line 3: `3`; an empty text; `/opt/src`; `../up`; `./src`; `src/`; and `lib/../src`. Then an array of `/opt` on line 4 before `3` on line 2.
///
/// Expected behavior:
/// - the first two are refused at line 1, the others at line 3, the last at line 2;
/// - each names `roots`; the empty text is said to name no folder, and not that the key holds nothing; the folders written otherwise name the folder as the profile writes it, `src`, and each other fault what to write.
#[test]
fn each_fault_of_roots_is_refused_at_its_line_with_what_to_write() {
    let at_three = |item: Value| top(1, list(&[(2, text("src")), (3, item)]), &[]);
    let documents = [
        top(1, text("src"), &[]),
        top(1, list(&[]), &[]),
        at_three(Value::Whole(3)),
        at_three(text("")),
        at_three(text("/opt/src")),
        at_three(text("../up")),
        at_three(text("./src")),
        at_three(text("src/")),
        at_three(text("lib/../src")),
        top(1, list(&[(4, text("/opt")), (2, Value::Whole(3))]), &[]),
    ];

    let refused: Vec<(u32, String)> = documents
        .iter()
        .filter_map(|document| read(document).err())
        .collect();

    let lines: Vec<u32> = refused.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [1, 1, 3, 3, 3, 3, 3, 3, 3, 2]);
    assert!(
        refused.iter().all(|(_, why)| why.contains("`roots`")),
        "{refused:?}"
    );
    let words: Vec<&str> = refused.iter().map(|(_, why)| why.as_str()).collect();
    assert!(
        words[3].contains("an empty text, which names no folder") && !words[3].contains("nothing"),
        "{words:?}"
    );
    assert!(
        words[4].contains("a path from the system's top"),
        "{words:?}"
    );
    assert!(
        words[5].contains("climbs above the codebase's top"),
        "{words:?}"
    );
    for written in &words[6..9] {
        assert!(
            written.contains("the profile writes `src`. Write it so."),
            "{written}"
        );
    }
}
