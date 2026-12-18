// SPDX-License-Identifier: MIT OR Apache-2.0
//! The INI reader held to Python 3.15's `configparser.ConfigParser()`, on cases whose readings were recorded from it: each section as `dict(parser[section])` gives it, or the file or the section refused.

use super::{Ini, Kept, Section, Text, written};

/// What Python gave of one case: the file refused, or each section with
/// its keys, `None` for a section whose `%` it refused.
type Given = Result<Vec<(&'static str, Option<Keys>)>, ()>;

/// A section's keys and their values, in order.
type Keys = Vec<(&'static str, &'static str)>;

/// What the reader gives of a file: refused, or each section with its
/// keys, `None` for a section whose `%` it refused.
type Read = Result<Vec<(String, Option<Vec<(String, String)>>)>, ()>;

/// Returns the cases of plain files, each its name, its text and what
/// Python 3.15.2 gave of it.
fn plain() -> Vec<(&'static str, &'static str, Given)> {
    vec![
        (
            "plain",
            "[importlinter]\nroot_package = shop\n\n[importlinter:contract:one]\nname = One\ntype: forbidden\n",
            Ok(vec![
                ("importlinter", Some(vec![("root_package", "shop")])),
                (
                    "importlinter:contract:one",
                    Some(vec![("name", "One"), ("type", "forbidden")]),
                ),
            ]),
        ),
        (
            "lists",
            "[importlinter:contract:one]\nsource_modules =\n    shop.a\n    # a comment\n    ; another\n\n    shop.b\nName = x\n",
            Ok(vec![(
                "importlinter:contract:one",
                Some(vec![
                    ("source_modules", "\nshop.a\n\nshop.b"),
                    ("name", "x"),
                ]),
            )]),
        ),
        (
            "percent",
            "[s]\na = 50%%\nb = %(a)s off\nc = %(B)s!\n",
            Ok(vec![(
                "s",
                Some(vec![("a", "50%"), ("b", "50% off"), ("c", "50% off!")]),
            )]),
        ),
        ("missing", "[s]\na = %(nope)s\n", Ok(vec![("s", None)])),
        ("loop", "[s]\na = %(b)s\nb = %(a)s\n", Ok(vec![("s", None)])),
        ("bad_percent", "[s]\na = 5% off\n", Ok(vec![("s", None)])),
        ("unclosed", "[s]\na = %(b\nb = 1\n", Ok(vec![("s", None)])),
        (
            "defaults",
            "[DEFAULT]\nroot = shop\nx = %(y)s\n[s]\ny = 1\nname = %(root)s.a\n[DEFAULT]\nz = 2\n",
            Ok(vec![(
                "s",
                Some(vec![
                    ("y", "1"),
                    ("name", "shop.a"),
                    ("root", "shop"),
                    ("x", "1"),
                    ("z", "2"),
                ]),
            )]),
        ),
    ]
}

/// Returns the cases of interpolations, defaults and refusals, each its
/// name, its text and what Python 3.15.2 gave of it.
fn interpolated() -> Vec<(&'static str, &'static str, Given)> {
    vec![
        ("duplicate_section", "[s]\na = 1\n[s]\nb = 2\n", Err(())),
        ("duplicate_key", "[s]\na = 1\nA = 2\n", Err(())),
        ("before_section", "a = 1\n[s]\n", Err(())),
        ("stray", "[s]\nnot a key\nb = 1\n", Err(())),
        (
            "header_tail",
            "[a]x\nk = v\n[b]]\nk = w\n",
            Ok(vec![
                ("a", Some(vec![("k", "v")])),
                ("b]", Some(vec![("k", "w")])),
            ]),
        ),
        (
            "crlf",
            "[s]\r\nk = v\r\n  w\r\n",
            Ok(vec![("s", Some(vec![("k", "v\nw")]))]),
        ),
        (
            "indented_header",
            "[s]\nk = v\n  [t]\nm = 1\n",
            Ok(vec![("s", Some(vec![("k", "v\n[t]"), ("m", "1")]))]),
        ),
        ("empty_key", "[s]\n= v\n", Err(())),
        (
            "deep",
            "[s]\na0 = %(a1)s\na1 = %(a2)s\na2 = %(a3)s\na3 = %(a4)s\na4 = %(a5)s\na5 = %(a6)s\na6 = %(a7)s\na7 = %(a8)s\na8 = %(a9)s\na9 = %(a10)s\na10 = %%\n",
            Ok(vec![("s", None)]),
        ),
        (
            "too_deep",
            "[s]\na0 = %(a1)s\na1 = %(a2)s\na2 = %(a3)s\na3 = %(a4)s\na4 = %(a5)s\na5 = %(a6)s\na6 = %(a7)s\na7 = %(a8)s\na8 = %(a9)s\na9 = %(a10)s\na10 = %(a11)s\na11 = %%\n",
            Ok(vec![("s", None)]),
        ),
        (
            "trailing_blank",
            "[s]\nk = a\n\n\n  b\n\n\n[t]\n",
            Ok(vec![
                ("s", Some(vec![("k", "a\n\n\nb")])),
                ("t", Some(vec![])),
            ]),
        ),
    ]
}

/// Returns the cases, each its name, its text and what Python 3.15.2 gave
/// of it.
fn cases() -> Vec<(&'static str, &'static str, Given)> {
    [plain(), interpolated()].concat()
}

/// Returns what the reader gives of `text`, in the form of [`Given`].
fn read(text: &str) -> Read {
    let ini = Ini::read(text).map_err(|_| ())?;
    Ok(ini
        .sections()
        .map(|name| (name.to_owned(), ini.section(name).ok().flatten()))
        .collect())
}

/// The reader reads each case as Python 3.15's `configparser` does: its sections, its keys made lower case, values carried on over indented lines with their comment lines dropped and blank lines kept, `DEFAULT`'s keys in every section, `%%`, `%(key)s` and the refusals.
///
/// Scenario: nineteen cases, among them a value carried on with comments and a blank line, `%%` and `%(key)s` with a key in capitals, a key that the section lacks, two values that name each other, a lone `%`, an unclosed `%(`, `DEFAULT` given twice, a section and a key given twice, a key before any section, a stray line, a section's name up to its last `]`, line breaks `\r\n`, an indented section carried on as a value, a key with no name, values that name each other ten and eleven deep, and blank lines at a value's end; each read, and each section asked.
///
/// Expected behavior:
/// - each case gives what Python gave: the same sections in the same order, the same keys and values in the same order, and a refusal where it refused the file or the section.
#[test]
fn each_case_reads_as_cpython_reads_it() {
    for (name, text, given) in cases() {
        let given: Read = given.map(|sections| {
            sections
                .into_iter()
                .map(|(section, keys)| {
                    let keys = keys.map(|keys| {
                        keys.into_iter()
                            .map(|(key, value)| (key.to_owned(), value.to_owned()))
                            .collect()
                    });
                    (section.to_owned(), keys)
                })
                .collect()
        });

        let read = read(text);

        assert_eq!(read, given, "{name}");
    }
}

/// The reading keeps each line that opens a section or a key, carries a value on or is a comment, by its number, beside what it reads, so that a comment can be found above a section or an item of a value.
///
/// Scenario: a file whose contract section has a comment above it, a key whose value is carried on over lines with a comment of one space and one of three before its words, and a comment after the last line.
///
/// Expected behavior:
/// - each of those lines is kept in the order of the file, with its number: the comment's text after its `#` or `;`, with the white space before its words where it holds more than one space;
/// - what the reading reads of the section is the same as with no comment.
#[test]
fn the_reading_keeps_each_comment_header_and_value_line_by_its_number() {
    let text = "[importlinter]\nroot_package = shop\n\n# Why it holds.\n[importlinter:contract:one]\nignore_imports =\n    # debt: owed\n    #   to sales\n    shop.a -> shop.b\n; last\n";

    let ini = Ini::read(text).expect("the file reads");

    let comment = |text: &str| Kept::Comment(text.to_owned());
    let value = |key: &str, text: &str| Kept::Value {
        key: key.to_owned(),
        text: text.to_owned(),
    };
    assert_eq!(
        ini.kept(),
        [
            (1, Kept::Header("importlinter".to_owned())),
            (2, value("root_package", "shop")),
            (4, comment("Why it holds.")),
            (5, Kept::Header("importlinter:contract:one".to_owned())),
            (6, value("ignore_imports", "")),
            (7, comment("debt: owed")),
            (8, comment("   to sales")),
            (9, value("ignore_imports", "shop.a -> shop.b")),
            (10, comment("last")),
        ]
    );
    assert_eq!(
        ini.section("importlinter:contract:one"),
        Ok(Some(vec![(
            "ignore_imports".to_owned(),
            "\nshop.a -> shop.b".to_owned()
        )]))
    );
}

/// A file written is read back as written: each section with its keys, a list's items one a line, each `%` as one `%`, and each comment beside the line below it.
///
/// Scenario: the session and a contract written, the contract under a comment of two lines, a list whose item has a comment of two lines above it, and a text with a `%` that holds a line break.
///
/// Expected behavior:
/// - the reading gives each section's keys with their values as written, the list's items carried on over their lines and the text's `%` one `%`;
/// - it keeps the comments, each line after the first with the white space that carries it on.
#[test]
fn a_file_written_reads_back_as_it_was_written() {
    let comment = |lines: &[&str]| {
        lines
            .iter()
            .map(|line| (*line).to_owned())
            .collect::<Vec<_>>()
    };
    let sections = [
        Section {
            name: "importlinter".to_owned(),
            above: Vec::new(),
            keys: vec![(
                "root_packages".to_owned(),
                Text::Lines(vec![(Vec::new(), "shop".to_owned())]),
            )],
        },
        Section {
            name: "importlinter:contract:one".to_owned(),
            above: comment(&["Why it holds,\nover two lines."]),
            keys: vec![
                ("name".to_owned(), Text::One("one".to_owned())),
                (
                    "ignore_imports".to_owned(),
                    Text::Lines(vec![(
                        comment(&["design: one\ntwo"]),
                        "shop.a -> shop.b".to_owned(),
                    )]),
                ),
                (
                    "broken_contract_guidance".to_owned(),
                    Text::One("Cut 100%\nof it.".to_owned()),
                ),
            ],
        },
    ];

    let text = written(&sections);
    let ini = Ini::read(&text).expect("the file reads");

    let pairs = |pairs: &[(&str, &str)]| {
        Ok(Some(
            pairs
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
        ))
    };
    assert_eq!(
        ini.section("importlinter"),
        pairs(&[("root_packages", "\nshop")])
    );
    assert_eq!(
        ini.section("importlinter:contract:one"),
        pairs(&[
            ("name", "one"),
            ("ignore_imports", "\nshop.a -> shop.b"),
            ("broken_contract_guidance", "Cut 100%\nof it."),
        ])
    );
    let comments: Vec<&Kept> = ini
        .kept()
        .iter()
        .map(|(_, kept)| kept)
        .filter(|kept| matches!(kept, Kept::Comment(_)))
        .collect();
    assert_eq!(
        comments,
        [
            &Kept::Comment("Why it holds,".to_owned()),
            &Kept::Comment("   over two lines.".to_owned()),
            &Kept::Comment("design: one".to_owned()),
            &Kept::Comment("   two".to_owned()),
        ]
    );
}
