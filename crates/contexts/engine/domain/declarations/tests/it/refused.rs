// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of each refusal of a configuration: what the file holds, and what to write.

use ordy_declarations::{Entry, Table, Value, read};

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the entries of `keys`, the first on line `line` and each other on the line after the last.
fn entries(line: u32, keys: &[(&str, Value)]) -> Vec<Entry> {
    keys.iter()
        .zip(line..)
        .map(|((key, value), line)| Entry {
            key: (*key).to_owned(),
            line,
            value: value.clone(),
        })
        .collect()
}

/// Returns why the configuration whose top holds `keys` is refused; nothing where it is read.
fn top(keys: &[(&str, Value)]) -> String {
    let document = Table {
        line: 1,
        entries: entries(1, keys),
    };
    read(&document, "ordy.toml").map_or_else(|fault| fault.to_string(), |_| String::new())
}

/// Returns why a forbid of line 1 that holds an id, its two sets and then `keys`, from line 5, is refused.
fn forbid(keys: &[(&str, Value)]) -> String {
    let held = [
        ("id", text("one")),
        ("from", text("a.py")),
        ("to", text("b.py")),
    ];
    let table = Table {
        line: 1,
        entries: entries(2, &[held.as_slice(), keys].concat()),
    };
    top(&[("forbid", Value::List(vec![(1, Value::Table(table))]))])
}

/// A key that a table does not hold is refused by its path, with the key of that table spelled nearest, by its path too; a table that a later version reads is such a key.
///
/// Scenario: the top holds `decine`, `forbidden`, `rules`, then `units`, `accept` and `exceptions`, one at a time; a forbid holds `form`, `modes`, then `at`; a top states `format_version = 2` on line 1 and a forbid on line 3 whose `form`, on line 5, stands for its `from`.
///
/// Expected behavior:
/// - `decine` is nearest to `decline`, `forbidden` to `forbid`, and `rules` to `decline`, the first of the top's keys at its distance;
/// - `units` is nearest to `decline`, `accept` to `acyclic`, and `exceptions` to `decline`, none read yet;
/// - a forbid's key is named `forbid[1].form`, nearest `forbid[1].from`; `modes` nearest `forbid[1].mode`; `at` nearest `forbid[1].id`;
/// - the unknown key `forbid[1].form`, on line 5, refuses it before the version of line 1 and the lacking `from` of line 3, since every key is closed before any value is read.
#[test]
fn an_unknown_key_is_refused_by_its_path_with_the_nearest_key_of_its_table() {
    let at_top = [
        "decine",
        "forbidden",
        "rules",
        "units",
        "accept",
        "exceptions",
    ]
    .map(|key| top(&[(key, Value::Whole(1))]));
    let in_forbid = ["form", "modes", "at"].map(|key| forbid(&[(key, text("a.py"))]));
    let rule = Table {
        line: 3,
        entries: entries(
            4,
            &[
                ("id", text("one")),
                ("form", text("a.py")),
                ("to", text("b.py")),
            ],
        ),
    };
    let first = top(&[
        ("format_version", Value::Whole(2)),
        ("forbid", Value::List(vec![(3, Value::Table(rule))])),
    ]);

    let of_top = |line, key, nearest| {
        format!(
            "Line {line}: No key of the configuration's top is `{key}`. The nearest is `{nearest}`."
        )
    };
    assert_eq!(
        at_top,
        [
            ("decine", "decline"),
            ("forbidden", "forbid"),
            ("rules", "decline"),
            ("units", "decline"),
            ("accept", "acyclic"),
            ("exceptions", "decline"),
        ]
        .map(|(key, nearest)| of_top(1, key, nearest))
    );
    assert_eq!(
        in_forbid,
        [
            ("form", "from"),
            ("modes", "mode"),
            ("at", "id"),
        ]
        .map(|(key, nearest)| format!(
            "Line 5: No key of `[[forbid]]` is `forbid[1].{key}`. The nearest is `forbid[1].{nearest}`."
        ))
    );
    assert_eq!(
        first,
        "Line 5: No key of `[[forbid]]` is `forbid[1].form`. The nearest is `forbid[1].from`."
    );
}

/// A long text of the file is cut where a refusal quotes it, and what to write stands whole after it.
///
/// Scenario: an unknown key of 49 characters, and one of 48; an id, a word of `when`, and a selector that calls an unknown name, each of 300 characters.
///
/// Expected behavior:
/// - the key of 48 characters is quoted whole, and each other text by its first 48 characters and `…`;
/// - each refusal still ends with what to write.
#[test]
fn a_long_text_is_cut_where_it_is_quoted_and_what_to_write_stands_whole() {
    let (whole, cut) = ("x".repeat(48), format!("{}…", "x".repeat(48)));
    let long = "x".repeat(300);

    let keys = [
        top(&[(&whole, Value::Whole(1))]),
        top(&[(&format!("{whole}x"), Value::Whole(1))]),
    ];
    let id = top(&[(
        "acyclic",
        Value::List(vec![(
            1,
            Value::Table(Table {
                line: 1,
                entries: entries(
                    2,
                    &[
                        ("id", text(&format!("{long}.py"))),
                        ("members", text("a.py")),
                    ],
                ),
            }),
        )]),
    )]);
    let point = forbid(&[("when", text(&long))]);
    let selector = forbid(&[("avoiding", text(&format!("{long}(a.py)")))]);

    assert_eq!(
        keys,
        [whole.clone(), cut.clone()].map(|key| format!(
            "Line 1: No key of the configuration's top is `{key}`. The nearest is `format_version`."
        ))
    );
    assert_eq!(
        id,
        format!(
            "Line 2: `{cut}` is no rule's id. Write one part of lower-case letters, digits and `-`, that opens with a letter or a digit."
        )
    );
    assert_eq!(
        point,
        format!(
            "Line 5: `forbid[1].when` holds `{cut}`. It takes `at-import`, `loaded`, `mentioned`."
        )
    );
    let opens = format!(
        "Line 5: `forbid[1].avoiding` holds `{cut}`, which is refused at its byte 0: `{cut}` is no call of a selector. Write one of "
    );
    assert!(selector.starts_with(&opens), "{selector}");
    assert!(selector.ends_with("`."), "{selector}");
}

/// Each other fault is refused with what the file holds and what to write.
///
/// Scenario: a top and a forbid are each given one fault of each row of section 5 of the page.
///
/// Expected behavior:
/// - each refusal names its line, the key, what it holds, and what it takes.
#[test]
fn each_fault_is_refused_with_what_the_file_holds_and_what_to_write() {
    let list = |items: &[&str]| Value::List(items.iter().map(|item| (6, text(item))).collect());
    let lacking = Table {
        line: 3,
        entries: entries(4, &[("id", text("one")), ("members", text("a.py"))]),
    };
    let no_from = Table {
        line: 3,
        entries: entries(4, &[("id", text("one")), ("to", text("a.py"))]),
    };
    let twice = Value::List(vec![
        (3, Value::Table(lacking)),
        (
            7,
            Value::Table(Table {
                line: 7,
                entries: entries(8, &[("id", text("one")), ("members", text("a.py"))]),
            }),
        ),
    ]);
    let named = |id: &str| {
        let table = Table {
            line: 1,
            entries: entries(2, &[("id", text(id)), ("members", text("a.py"))]),
        };
        top(&[("acyclic", Value::List(vec![(1, Value::Table(table))]))])
    };

    let refused = [
        top(&[("format_version", Value::Whole(1))]),
        top(&[("forbid", Value::Table(Table::default()))]),
        top(&[("forbid", Value::List(vec![(3, Value::Table(no_from))]))]),
        top(&[("acyclic", twice)]),
        top(&[("decline", list(&["one"]))]),
        named("shop/one"),
        named("layers"),
        forbid(&[("direct", text("yes"))]),
        forbid(&[("avoiding", text("c.py &"))]),
        forbid(&[("mechanisms", list(&[]))]),
        forbid(&[("universe", text("reach(a.py)"))]),
        forbid(&[("tests", Value::Boolean(true)), ("universe", text("a.py"))]),
        forbid(&[("when", text("later"))]),
        forbid(&[("mode", text("report")), ("possible", text("hold"))]),
    ];

    assert_eq!(
        refused,
        [
            "Line 1: The file states `format_version = 1`, and this version reads `0`.",
            "Line 1: `forbid` is a table. It holds an array of tables, each written with its name in two pairs of brackets.",
            "Line 3: `[[forbid]]` states no `from`, which it must hold.",
            "Line 8: The id `one` is the one of the rule at line 4 too. Give each rule an id of its own.",
            "Line 6: `decline` holds `one`. It takes `ordy/no-cycle-at-import`, `ordy/no-missing-import`.",
            "Line 2: `shop/one` is no rule's id. Write one part of lower-case letters, digits and `-`, that opens with a letter or a digit.",
            "Line 2: The id `layers` is kept for a later version. Give the rule another.",
            "Line 5: `forbid[1].direct` is a string. It holds a boolean.",
            "Line 5: `forbid[1].avoiding` holds `c.py &`, which is refused at its byte 5: `&` is no operator of a selector. Write one of `union`, `intersect`, `except`.",
            "Line 5: `forbid[1].mechanisms` holds nothing. Write one at least, or leave the key out where it may be.",
            "Line 5: `universe` names a set that follows edges, or that holds no file. Name it by paths, units and kinds alone.",
            "Line 6: The rule states both `tests` and `universe`. Keep one of the two.",
            "Line 5: `forbid[1].when` holds `later`. It takes `at-import`, `loaded`, `mentioned`.",
            "Line 6: The rule states `possible = \"hold\"` under `mode = \"report\"`, which would refuse a possible breach and let a certain one through. Keep one of the two.",
        ]
    );
}

/// `mechanisms` takes the label of each mechanism by which the graph reads an edge, and refuses any other with the labels that it takes.
///
/// Scenario: a forbid names, one at a time, each of the labels of 2.7 of `docs/spec/graph.md`, `import statement`, `parent package`, `conftest`, `string`, `declared`, `basedir`, `discovery` and `child program`, and then `magic`.
///
/// Expected behavior:
/// - each of the eight is read;
/// - `magic` is refused, its refusal naming each of the eight.
#[test]
fn mechanisms_take_each_label_that_the_graph_reads_and_no_other() {
    let labels = [
        "import statement",
        "parent package",
        "conftest",
        "string",
        "declared",
        "basedir",
        "discovery",
        "child program",
    ];
    let named = |label: &str| forbid(&[("mechanisms", Value::List(vec![(5, text(label))]))]);

    let read = labels.map(named);
    let magic = named("magic");

    assert_eq!(read, [""; 8]);
    let unnamed: Vec<&str> = labels
        .into_iter()
        .filter(|label| !magic.contains(&format!("`{label}`")))
        .collect();
    assert_eq!(unnamed, Vec::<&str>::new(), "{magic}");
}

/// Two rules of one id are refused at the later one's id, naming the earlier's line, whatever the order of their tables' names.
///
/// Scenario: the top holds, at line 1, an acyclic rule whose id `a` is on line 2, and at line 5 a forbid whose id `a` is on line 6.
///
/// Expected behavior:
/// - the configuration is refused at line 6, the forbid's id, as the id of the rule at line 2 too.
#[test]
fn two_rules_of_one_id_are_refused_at_the_later_whatever_their_tables() {
    let acyclic = Table {
        line: 1,
        entries: entries(2, &[("id", text("a")), ("members", text("a.py"))]),
    };
    let forbid = Table {
        line: 5,
        entries: entries(
            6,
            &[
                ("id", text("a")),
                ("from", text("a.py")),
                ("to", text("b.py")),
            ],
        ),
    };

    let refused = top(&[
        ("acyclic", Value::List(vec![(1, Value::Table(acyclic))])),
        ("forbid", Value::List(vec![(5, Value::Table(forbid))])),
    ]);

    assert_eq!(
        refused,
        "Line 6: The id `a` is the one of the rule at line 2 too. Give each rule an id of its own."
    );
}
