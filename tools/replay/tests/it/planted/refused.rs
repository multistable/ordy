// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each character that a terminal reads otherwise than the shells' `-c`, each half of a run's failure, and what a second layer waits for, planted.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use model::Model;

use super::given::{PLANTED, pages, planted};
use crate::case::checked;
use crate::pages::{Pages, numbers, uncited};
use crate::second::{Cited, Line, SHELLS, handed};

/// Each line that a terminal reads otherwise, as a TOML string, and the
/// character that the failure names, as the failure escapes it.
const READ_OTHERWISE: [(&str, &str); 17] = [
    ("'ordy why a.py; c.py'", ";"),
    ("'ordy why a.py | c.py'", "|"),
    ("'ordy why a.py & c.py'", "&"),
    ("'ordy why `a.py`'", "`"),
    ("'ordy why $HOME'", "$"),
    ("'ordy why < a.py'", "<"),
    ("'ordy why > a.py'", ">"),
    ("\"ordy why\\na.py\"", "\\n"),
    ("'ordy check # a note'", "#"),
    ("'ordy why a!b'", "!"),
    ("'ordy why \"a!b\"'", "!"),
    ("'ordy why \"a\\!b\"'", "!"),
    ("'ordy why a{1,2}'", "{"),
    ("'ordy why a}'", "}"),
    ("'ordy why a.py \\'", "\\\\"),
    ("\"ordy why 'a' #b\"", "#"),
    ("\"ordy why \\\"a\\\" #b\"", "#"),
];

/// Each character that a terminal reads otherwise than the shells' `-c`, or that starts a second call, is refused at its line.
///
/// Scenario: the members are the lines of `READ_OTHERWISE`, in this file, each put in place of the planted case's line: `;`, `|`, `&`, a backtick, `$`, `<`, `>` and a line feed anywhere; `#`, `{` and `}` outside quotes; `!` outside quotes and inside double quotes, there escaped as well; a `\` that ends the line; and `#` after a quote in single quotes and after one in double quotes, each closed. Beside them, three lines are put in its place: `#`, `{`, `}` and `!` inside single quotes with `#` inside double quotes; `#` after an escaped quote inside double quotes; and `#` escaped outside quotes.
///
/// Expected behavior:
/// - each member gives one failure at the line's line, 33, which names its character;
/// - none of the three lines that hold those characters quoted or escaped gives a failure.
#[test]
fn each_character_that_a_terminal_reads_otherwise_is_refused() {
    for (typed, character) in READ_OTHERWISE {
        let text = planted(
            "line = 'ordy why a.py --to c.py'",
            &format!("line = {typed}"),
        );

        let found = checked("planted.md", &text, &Model, &pages())
            .err()
            .unwrap_or_default();

        assert_eq!(
            found,
            [format!(
                "planted.md:33: A line is one call of `ordy` that a terminal reads as the shells' `-c` does, and `{character}` is read otherwise here."
            )],
            "{typed}"
        );
    }
    for typed in [
        "'''ordy query 'a#b{c}!d' \"e#f\"'''",
        "'''ordy why \"a\\\"#b\"'''",
        "'ordy why a\\#b'",
    ] {
        let text = planted(
            "line = 'ordy why a.py --to c.py'",
            &format!("line = {typed}"),
        );
        assert!(
            checked("planted.md", &text, &Model, &pages()).is_ok(),
            "{typed}"
        );
    }
}

/// A line handed to the shells directly is refused as a case's reading refuses it, and run under no shell.
///
/// Scenario: the lines `ordy check # a note` and `ordy query "a!b"`, each stating the words that `-c` would hand, are handed to the two shells of `SHELLS` directly, with a stand-in that does not exist.
///
/// Expected behavior:
/// - each gives one failure, at its line, which names `#` and `!`, and none for the missing stand-in, since no shell runs it.
#[test]
fn a_line_handed_directly_is_refused_as_reading_refuses_it() {
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty");
    let lines = [
        ("ordy check # a note", vec!["check"]),
        ("ordy query \"a!b\"", vec!["query", "a!b"]),
    ];

    let found: Vec<Vec<String>> = lines
        .iter()
        .map(|(typed, words)| {
            let line = Line {
                typed: (*typed).to_owned(),
                words: words.iter().map(|&word| word.to_owned()).collect(),
                at: 3,
            };
            handed(
                "planted.md",
                &line,
                &SHELLS,
                Path::new("/no/such/stand-in"),
                &empty,
            )
        })
        .collect();

    assert_eq!(
        found,
        [
            vec!["planted.md:3: A line is one call of `ordy` that a terminal reads as the shells' `-c` does, and `#` is read otherwise here.".to_owned()],
            vec!["planted.md:3: A line is one call of `ordy` that a terminal reads as the shells' `-c` does, and `!` is read otherwise here.".to_owned()],
        ]
    );
}

/// Returns a program at `name`, in the tests' own folder, whose text is `body` after a line that names `sh`.
fn program(name: &str, body: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cases/{name}"));
    let _ = std::fs::create_dir_all(Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty"));
    let _ = std::fs::write(&path, format!("#!/bin/sh\n{body}\n"));
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    path
}

/// A run that exits otherwise than `0` is a failure though it writes nothing, and one that writes to standard error is a failure though it exits `0`.
///
/// Scenario: the line `ordy check` is run under bash, once with a stand-in that exits `1` and writes nothing, and once with one that writes `a note` to standard error and then hands its words to `words`.
///
/// Expected behavior:
/// - the first gives one failure, with the exit status `1` and nothing written;
/// - the second gives one failure, with the exit status `0` and `a note`.
#[test]
fn an_exit_and_a_note_on_standard_error_are_each_a_failure() {
    let silent = program("silent.sh", "exit 1");
    let noting = program(
        "noting.sh",
        &format!(
            "echo a note >&2\nexec \"{}\" \"$@\"",
            env!("CARGO_BIN_EXE_words")
        ),
    );
    let line = Line {
        typed: "ordy check".to_owned(),
        words: vec!["check".to_owned()],
        at: 3,
    };
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty");

    let exited = handed("planted.md", &line, &SHELLS[..1], &silent, &empty);
    let noted = handed("planted.md", &line, &SHELLS[..1], &noting, &empty);

    assert_eq!(
        exited,
        ["planted.md:3: under `bash` the line fails, exit status: 1: "]
    );
    assert_eq!(
        noted,
        ["planted.md:3: under `bash` the line fails, exit status: 0: a note"]
    );
}

/// A second layer waits only for a section or a statement that a page gives, and a page's numbers are read from its second-level sections alone.
///
/// Scenario: the planted page gives section 2 and its statements 2.1 and 2.6, read from its ordered lists, the second of which starts at 6, with a list of two items nested in 2.1 and a heading `### 3.` before 2.6. A page whose first-level heading follows section 2's one statement, before a list of two, and a page whose section 2 gives 2.1 twice, under a heading of the third level, before a section 4 of one statement, are read too. The planted case's `waits_for` and its prose's sketches are made `graph.md 2.7`, `rules.md 9` and `graph.md`, and then `graph.md 2`; and a citation of 2.1 is held to the page that gives it twice.
///
/// Expected behavior:
/// - the planted page's numbers are exactly 2, 2.1 and 2.6;
/// - the page with the first-level heading gives exactly 2 and 2.1;
/// - the page that gives 2.1 twice gives exactly 4 and 4.1, and its 2.1 is cited by nothing;
/// - each of the three fails at its line, 29, as naming no section or statement;
/// - `graph.md 2` holds.
#[test]
fn a_second_layer_waits_only_for_what_a_page_gives() {
    let first_level = "## 2. Edges\n\n1. One.\n\n# Another part\n\n1. Under it.\n2. Second.\n";
    let twice = "## 2. Edges\n\n1. One.\n\n### 3. A heading of the third level\n\n1. Again.\n\n## 4. Other\n\n1. Kept.\n";
    let sketch = "- **Sketch, [`graph.md`](graph.md) 2.6:** what the planted answer waits for.";
    let wrong = planted(
        r#"waits_for = ["graph.md 2.6"]"#,
        r#"waits_for = ["graph.md 2.7", "rules.md 9", "graph.md"]"#,
    )
    .replacen(
        sketch,
        "- **Sketch, graph.md 2.7:** a.\n- **Sketch, rules.md 9:** b.\n- **Sketch, graph.md:** c.",
        1,
    );
    let section = planted(
        r#"waits_for = ["graph.md 2.6"]"#,
        r#"waits_for = ["graph.md 2"]"#,
    )
    .replacen(sketch, "- **Sketch, graph.md 2:** a.", 1);
    let failure = |named: &str| {
        format!(
            "planted.md:29: `{named}` names no section or statement of a page of `docs/spec/`: a page's file, a space, and a number that the page gives, as `graph.md 2.6`."
        )
    };
    let into_twice = [Cited {
        named: "graph.md 2.1".to_owned(),
        at: 29,
    }];

    assert_eq!(
        numbers(super::given::PAGE).into_iter().collect::<Vec<_>>(),
        ["2", "2.1", "2.6"]
    );
    assert_eq!(
        numbers(first_level).into_iter().collect::<Vec<_>>(),
        ["2", "2.1"]
    );
    assert_eq!(numbers(twice).into_iter().collect::<Vec<_>>(), ["4", "4.1"]);
    assert_eq!(
        uncited(
            "planted.md",
            &into_twice,
            &Pages::from([("graph.md".to_owned(), numbers(twice))])
        ),
        [failure("graph.md 2.1")]
    );
    assert_eq!(
        checked("planted.md", &wrong, &Model, &pages())
            .err()
            .unwrap_or_default(),
        [
            failure("graph.md 2.7"),
            failure("rules.md 9"),
            failure("graph.md")
        ]
    );
    assert!(checked("planted.md", &section, &Model, &pages()).is_ok());
}

/// The sketches of a case's prose and what its second layer waits for are one set, each held to the other.
///
/// Scenario: the planted case's `waits_for` gains `graph.md 2`, which no sketch cites; then its one sketch is made to cite `graph.md 2.1` while `waits_for` still names `graph.md 2.6`.
///
/// Expected behavior:
/// - the first fails once, at the `waits_for` line, 29, for `graph.md 2`;
/// - the second fails twice: at the sketch's line, 39, for `graph.md 2.1`, and at line 29 for `graph.md 2.6`.
#[test]
fn a_case_s_sketches_and_what_it_waits_for_are_one_set() {
    let unsketched = planted(
        r#"waits_for = ["graph.md 2.6"]"#,
        r#"waits_for = ["graph.md 2.6", "graph.md 2"]"#,
    );
    let unwaited = planted(
        "[`graph.md`](graph.md) 2.6:**",
        "[`graph.md`](graph.md) 2.1:**",
    );

    let failed = |text: &str| {
        checked("planted.md", text, &Model, &pages())
            .err()
            .unwrap_or_default()
    };

    assert_eq!(
        failed(&unsketched),
        [
            "planted.md:29: `waits_for` names `graph.md 2`, and no sketch of the case's prose cites it."
        ]
    );
    assert_eq!(
        failed(&unwaited),
        [
            "planted.md:39: A sketch cites `graph.md 2.1`, and the second layer's `waits_for` does not name it.",
            "planted.md:29: `waits_for` names `graph.md 2.6`, and no sketch of the case's prose cites it.",
        ]
    );
}

/// Each text of a case that opens with the word `Sketch` in another form than the bold one is a failure at its line, and a wrapped sketch in the bold form holds.
///
/// Scenario: the members are six forms, each put after the planted case's own sketch, after a blank line, on line 41: one emphasis, plain, the bold word alone, bold with parentheses, bold in small letters, and underscores. Beside them, the planted sketch is wrapped onto a second line between its page and its number, and then after its comma.
///
/// Expected behavior:
/// - each member gives one failure, at line 41, which says that a sketch is written in bold in its one form;
/// - neither wrapped sketch gives a failure.
#[test]
fn a_text_that_opens_with_sketch_in_another_form_is_a_failure() {
    let forms = [
        "- *Sketch, [`graph.md`](graph.md) 2.6:* a part.",
        "Sketch, [`graph.md`](graph.md) 2.6: a part.",
        "- **Sketch**, [`graph.md`](graph.md) 2.6: a part.",
        "- **Sketch (graph.md 2.6):** a part.",
        "- **sketch, [`graph.md`](graph.md) 2.6:** a part.",
        "- _Sketch, graph.md 2.6:_ a part.",
    ];
    let wrapped = planted(
        "[`graph.md`](graph.md) 2.6:**",
        "[`graph.md`](graph.md)\n  2.6:**",
    );
    let after_comma = planted("**Sketch, [`graph.md`]", "**Sketch,\n  [`graph.md`]");

    for form in forms {
        let text = format!("{PLANTED}\n{form}\n");

        let found = checked("planted.md", &text, &Model, &pages())
            .err()
            .unwrap_or_default();

        assert_eq!(
            found,
            [
                "planted.md:41: A sketch is written in bold as `**Sketch, <page> <number>:**`, and this text opens with the word `Sketch` otherwise."
            ],
            "{form}"
        );
    }
    assert!(checked("planted.md", &wrapped, &Model, &pages()).is_ok());
    assert!(checked("planted.md", &after_comma, &Model, &pages()).is_ok());
}

/// A case that holds raw HTML, as a block, inline or nested, is a failure at its line, once for each line.
///
/// Scenario: the members are three lines, each put after the planted case's own sketch, after a blank line, on line 41: an HTML block that holds a sketch in tags; a list item of inline HTML, two tags of one line; and inline HTML nested in a list inside a block quote.
///
/// Expected behavior:
/// - each member gives one failure, at line 41, which says that a case holds no raw HTML.
#[test]
fn a_case_that_holds_raw_html_is_a_failure() {
    let lines = [
        "<p><strong>Sketch, graph.md 9.9:</strong> another part.</p>",
        "- a part, <strong>Sketch, graph.md 9.9:</strong> after it.",
        "> - a <em>part</em>.",
    ];

    for html in lines {
        let text = format!("{PLANTED}\n{html}\n");

        let found = checked("planted.md", &text, &Model, &pages())
            .err()
            .unwrap_or_default();

        assert_eq!(
            found,
            [
                "planted.md:41: A case holds no raw HTML, which a reader of its Markdown takes otherwise: write the line in Markdown."
            ],
            "{html}"
        );
    }
}
