// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each configuration that the program refuses: every row of section 5 of `docs/spec/documents.md`, with the reason, the file, the line and the words that the refusal names.

use std::process::Output;

use formats::{Code, Outcome};

use super::super::asked;
use super::Room;

/// What a refusal of a configuration says: its reason, the line that it names, the key that it names, and the known key nearest to it, or why.
type Said = (String, String, Option<String>, String);

/// The rest of a forbid past the keys that a row states.
const SETS: &str = "from = \"shop/a.py\"\nto = \"shop/b.py\"\n";

/// Returns a forbid that holds an id on line 2, `SETS` on lines 3 and 4, and `more` from line 5.
fn forbid(more: &str) -> String {
    format!("[[forbid]]\nid = \"one\"\n{SETS}{more}\n")
}

/// Returns what the program's refusal in `printed` says, or what it printed where it is no refusal of `ordy.toml` as an input.
fn said(printed: &Output) -> Result<Said, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        return Err(line);
    };
    let detail = |name: &str| {
        let value = refusal.details().get(name)?;
        Some(
            value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned),
        )
    };
    if (refusal.code(), detail("file").as_deref()) != (Code::InvalidInput, Some("ordy.toml")) {
        return Err(line);
    }
    Ok((
        refusal.reason().to_owned(),
        detail("line").unwrap_or_default(),
        detail("key"),
        detail("nearest")
            .or_else(|| detail("why"))
            .unwrap_or_default(),
    ))
}

/// A configuration that holds a key that its table does not is refused `unknown_key`, with the key by its path, its line, and the known key nearest to it; the first in the file's order, of the rules or of `impact`, before any other fault.
///
/// Scenario: an `ordy.toml` holds, one at a time: `decine` at the top; `modes` in a forbid, at its line 5; `members` in a forbid; `layer` in a `[[units]]`, at its line 4; each of `exception`, `acept`, `bound` and `doors` at the top, as an array of tables or as a table of them; `celing` in `[impact]`, on line 2, before a forbid's `modes`; the same forbid before that `[impact]`; and a forbid's `modes`, on line 6, after `format_version = 2` on line 1.
///
/// Expected behavior:
/// - each exits `6`, refused `unknown_key` for `ordy.toml` at the key's line;
/// - a key of the top is named alone, and a forbid's after `forbid[1].`, the nearest by the same path: `decline`, `forbid[1].mode` and `forbid[1].tests`, the first of the forbid's keys at its distance;
/// - a `[[units]]`'s key is named after `units[1].`, nearest `units[1].layers`; `exception` and `acept` are each the key itself, nearest `exceptions` and `accept`, and the two tables of a later version, nearest `forbid` and `roots`;
/// - the key of `impact` is `impact.celing`, nearest `impact.ceiling`, where it comes first, and the forbid's where that comes first;
/// - the unknown key of line 6 refuses the file before the version of line 1.
#[test]
fn a_key_that_its_table_does_not_hold_is_refused_at_its_line_with_the_nearest() {
    let room = Room::changed("declared-unknown", &[("shop/a.py", "")]).unwrap();
    let policy = "[impact]\nceling = 0.1\n";
    let asked = [
        "decine = []\n".to_owned(),
        forbid("modes = \"hold\""),
        forbid("members = \"shop\""),
        "\n[[units]]\nmatch = \"shop/*\"\nlayer = [\"a\"]\n".to_owned(),
        "[[exception]]\nrule = \"one\"\n".to_owned(),
        "[[acept]]\nrule = \"one\"\n".to_owned(),
        "[[bound]]\nid = \"one\"\n".to_owned(),
        "[[doors]]\nat = \"shop/a.py\"\n".to_owned(),
        format!("{policy}\n{}", forbid("modes = \"hold\"")),
        format!("{}\n{policy}", forbid("modes = \"hold\"")),
        format!("format_version = 2\n{}", forbid("modes = \"hold\"")),
    ];

    let printed = asked.map(|text| room.under(&text).unwrap());

    let exits = printed.each_ref().map(|printed| printed.status.code());
    assert_eq!(exits, [Some(6); 11]);
    let refused = printed.map(|printed| said(&printed).unwrap());
    let unknown = |line: &str, key: &str, nearest: &str| {
        (
            "unknown_key".to_owned(),
            line.to_owned(),
            Some(key.to_owned()),
            nearest.to_owned(),
        )
    };
    assert_eq!(
        refused,
        [
            unknown("1", "decine", "decline"),
            unknown("5", "forbid[1].modes", "forbid[1].mode"),
            unknown("5", "forbid[1].members", "forbid[1].tests"),
            unknown("4", "units[1].layer", "units[1].layers"),
            unknown("1", "exception", "exceptions"),
            unknown("1", "acept", "accept"),
            unknown("1", "bound", "forbid"),
            unknown("1", "doors", "roots"),
            unknown("2", "impact.celing", "impact.ceiling"),
            unknown("5", "forbid[1].modes", "forbid[1].mode"),
            unknown("6", "forbid[1].modes", "forbid[1].mode"),
        ]
    );
}

/// A text of `ordy.toml`, or keys of a forbid, with one fault, the line of the fault, and words of its refusal.
type Fault = (&'static str, &'static str, &'static str);

/// Whole texts of `ordy.toml`.
const WHOLE: [Fault; 13] = [
    ("[[forbid]\n", "1", ""),
    (
        "decline = \"ordy/no-cycle-at-import\"\n",
        "1",
        "`decline` is a string",
    ),
    ("[forbid]\nid = \"one\"\n", "1", "`forbid` is a table"),
    (
        "[[forbid]]\nid = \"one\"\nfrom = \"shop\"\n",
        "1",
        "states no `to`",
    ),
    ("[[acyclic]]\nid = \"one\"\n", "1", "states no `members`"),
    (
        "[[exceptions]]\nrule = \"one\"\nfrom = \"shop/a.py\"\nto = \"shop/b.py\"\nmark = \"debt\"\nwhy = \"w\"\n",
        "5",
        "Write in its place an `[[accept]]` with `rule`, `from`, `to`, `why` and `owner`",
    ),
    (
        "[[forbid]]\nid = \"shop/one\"\nfrom = \"shop/a.py\"\nto = \"shop/b.py\"\n\n",
        "2",
        "`shop/one` is no rule's id",
    ),
    (
        "[[forbid]]\nid = \"levels\"\nfrom = \"shop/a.py\"\nto = \"shop/b.py\"\n\n",
        "2",
        "`levels` is kept for a later version",
    ),
    (
        "[[forbid]]\nid = \"one\"\nfrom = \"shop/a.py\"\nto = \"shop/b.py\"\n\n[[forbid]]\nid = \"one\"\nfrom = \"shop/a.py\"\nto = \"shop/b.py\"\n\n",
        "7",
        "`one` is the one of the rule at line 2",
    ),
    (
        "decline = [\"ordy/no-cycle\"]\n",
        "1",
        "`decline` holds `ordy/no-cycle`",
    ),
    (
        "format_version = 2\n",
        "1",
        "reads `1`, and `0` as it reads `1`",
    ),
    ("impact = 1\n", "1", "`impact` is an integer"),
    (
        "format_version = 2\nimpact = 1\n",
        "1",
        "`format_version = 2`",
    ),
];

/// Keys of a forbid whose own are sound, written after them from line 5.
const KEYS: [Fault; 15] = [
    ("direct = \"true\"", "5", "`forbid[1].direct` is a string"),
    (
        "avoiding = \"shop/a.py &\"",
        "5",
        "`forbid[1].avoiding` holds `shop/a.py &`",
    ),
    ("avoiding = []", "5", "`forbid[1].avoiding` holds nothing"),
    (
        "mechanisms = []",
        "5",
        "`forbid[1].mechanisms` holds nothing",
    ),
    ("avoiding = \"\"", "5", "`forbid[1].avoiding` holds nothing"),
    ("why = \"\"", "5", "`forbid[1].why` holds nothing"),
    ("fix = \"\"", "5", "`forbid[1].fix` holds nothing"),
    ("universe = \"reach(shop)\"", "5", "follows edges"),
    ("universe = \"ext:httpx\"", "5", "holds no file"),
    (
        "universe = \"shop\"\ntests = true",
        "6",
        "both `tests` and `universe`",
    ),
    ("when = \"later\"", "5", "`forbid[1].when` holds `later`"),
    (
        "mechanisms = [\"import\"]",
        "5",
        "`forbid[1].mechanisms` holds `import`",
    ),
    ("mode = \"warn\"", "5", "`forbid[1].mode` holds `warn`"),
    (
        "possible = \"accept\"",
        "5",
        "`forbid[1].possible` holds `accept`",
    ),
    (
        "mode = \"report\"\npossible = \"hold\"",
        "6",
        "let a certain one through",
    ),
];

/// Each other fault of a configuration is refused `invalid_configuration` at its line, with what the file holds.
///
/// Scenario: an `ordy.toml` holds one fault of [`WHOLE`] at a time, and then a forbid with the keys of one of [`KEYS`]: each kind of fault that section 5 of the page lists, but the unknown keys of its first row; among them an `impact` that is no table, alone and after a `format_version` that this version does not read, on the line before.
///
/// Expected behavior:
/// - each exits `6`, refused `invalid_configuration` for `ordy.toml`, at the line that stands beside it, with words that hold the text beside it: the fault of the first line, whether of the rules' reading or of `impact`'s shape;
/// - no refusal names a key of its own.
#[test]
fn each_other_fault_of_a_configuration_is_refused_at_its_line_with_what_it_holds() {
    let room = Room::changed("declared-invalid", &[("shop/a.py", "")]).unwrap();
    let whole = WHOLE.map(|(text, line, words)| (text.to_owned(), line, words));
    let keys = KEYS.map(|(keys, line, words)| (forbid(keys), line, words));

    for (text, line, words) in whole.into_iter().chain(keys) {
        let printed = room.under(&text).unwrap();

        assert_eq!(printed.status.code(), Some(6), "{text}");
        let (reason, at, key, why) = said(&printed).unwrap();
        assert_eq!(
            (reason.as_str(), at.as_str(), key),
            ("invalid_configuration", line, None),
            "{text}{why}"
        );
        assert!(why.contains(words), "{text}{why}");
    }
}

/// A refusal's words are carried whole, whatever the length of the text of the file that they quote: what to write is never cut.
///
/// Scenario: an `ordy.toml` holds, one at a time, a forbid whose `mechanisms` hold `imports`; one with `mode = "report"` and `possible = "hold"`; one whose id, 81 characters, opens with a capital; and one whose `from` is `shop/domain union (shop/web`, which no selector reads.
///
/// Expected behavior:
/// - each exits `6`, refused `invalid_configuration`, and the `why` that the program prints ends with what to write, whole: the last of the eight mechanisms, `child program`; `Keep one of the two.`; that an id opens with a letter or a digit; and that each `(` opened is closed;
/// - the id is quoted by its first 48 characters and `…`.
#[test]
fn what_to_write_is_printed_whole_however_long_the_text_quoted() {
    let room = Room::changed("declared-whole", &[("shop/a.py", "")]).unwrap();
    let long = format!("A{}", "b".repeat(80));
    let rows = [
        (forbid("mechanisms = [\"imports\"]"), "`child program`."),
        (
            forbid("mode = \"report\"\npossible = \"hold\""),
            "Keep one of the two.",
        ),
        (
            format!("[[forbid]]\nid = \"{long}\"\n{SETS}"),
            "that opens with a letter or a digit.",
        ),
        (
            "[[forbid]]\nid = \"one\"\nfrom = \"shop/domain union (shop/web\"\nto = \"shop/b.py\"\n"
                .to_owned(),
            "Close each `(` that is opened.",
        ),
    ];

    let mut whys = Vec::new();
    for (text, end) in &rows {
        let printed = room.under(text).unwrap();
        let (reason, _, _, why) = said(&printed).unwrap();
        whys.push(why.clone());

        assert_eq!(printed.status.code(), Some(6), "{text}");
        assert_eq!(reason, "invalid_configuration", "{text}");
        assert!(why.ends_with(end), "{text}{why}");
        assert!(!why.ends_with('…'), "{text}{why}");
    }
    let cut = format!("`{}…`", long.chars().take(48).collect::<String>());
    assert!(whys[2].contains(&cut), "{}", whys[2]);
}

/// What a refusal of `[impact]` quotes of a selector that it cannot read is cut by its first 48 characters, and the program's own words are carried whole, so that the line stays within its bound (5.1 of `docs/spec/documents.md`, 8.3 and 8.4 of `docs/spec/output.md`).
///
/// Scenario: an `ordy.toml` holds `[impact]` whose `suite` is a call, of 5,000 `z`s, that no selector knows, given `shop`.
///
/// Expected behavior:
/// - the check exits `6`, refused `invalid_configuration`;
/// - its `why` quotes the word by its first 48 characters and `…`, and ends whole, with the calls known;
/// - the line that the program prints holds at most 4,096 bytes.
#[test]
fn an_impact_selector_s_word_is_cut_and_the_words_around_it_are_whole() {
    let room = Room::changed("declared-impact-word", &[("shop/a.py", "")]).unwrap();
    let word = "z".repeat(5000);

    let printed = room
        .under(&format!("[impact]\nsuite = \"{word}(shop)\"\n"))
        .unwrap();
    let (reason, _, _, why) = said(&printed).unwrap();

    let cut = format!("`{}…`", "z".repeat(48));
    assert_eq!(printed.status.code(), Some(6));
    assert_eq!(reason, "invalid_configuration");
    assert!(why.contains(&cut), "{why}");
    assert!(why.ends_with("`siblings`."), "{why}");
    assert!(printed.stdout.len() <= 4096, "{}", printed.stdout.len());
}

/// Operators side by side in a selector of a root file are refused with each of their two readings quoted by its first 48 characters and the program's words whole, so that the line stays within its bound (8.3 and 8.4 of `docs/spec/output.md`).
///
/// Scenario: an `ordy.toml` holds, one at a time, a forbid whose `from` is a path of 3,000 `p`s and then `union shop intersect shop/a.py`, and `[impact]` whose `suite` is the same text.
///
/// Expected behavior:
/// - each exits `6`, refused `invalid_configuration`, and its `why` says that two operators stand side by side and ends whole, with what to write;
/// - each reading is cut, so that the line that the program prints holds at most 4,096 bytes.
#[test]
fn operators_side_by_side_are_refused_with_each_reading_cut() {
    let room = Room::changed("declared-mixed", &[("shop/a.py", "")]).unwrap();
    let text = format!("{} union shop intersect shop/a.py", "p".repeat(3000));
    let rows = [
        format!("[[forbid]]\nid = \"one\"\nfrom = \"{text}\"\nto = \"shop/a.py\"\n"),
        format!("[impact]\nsuite = \"{text}\"\n"),
    ];

    for row in &rows {
        let printed = room.under(row).unwrap();
        let (reason, _, _, why) = said(&printed).unwrap();

        assert_eq!(printed.status.code(), Some(6), "{why}");
        assert_eq!(reason, "invalid_configuration", "{why}");
        assert!(why.contains("side by side"), "{why}");
        assert!(why.ends_with("`."), "{why}");
        assert!(printed.stdout.len() <= 4096, "{}", printed.stdout.len());
    }
}

/// A group that `[impact]`'s `decline` names and that is none is quoted by its first 48 characters, and the line keeps its bound (5.1 of `docs/spec/documents.md`, 8.3 and 8.4 of `docs/spec/output.md`).
///
/// Scenario: an `ordy.toml` holds `[impact]` whose `decline` names one group, 4,000 characters U+0085, each of which the line writes as an escape of six bytes; the check is asked, and then `ordy impact`.
///
/// Expected behavior:
/// - each exits `6`, refused `invalid_configuration`;
/// - its `why` quotes the group by its first 48 characters and `…`, and ends whole, with what the group is not;
/// - the line that the program prints holds at most 4,096 bytes.
#[test]
fn a_group_that_decline_names_is_quoted_and_the_line_keeps_its_bound() {
    let room = Room::changed("declared-decline", &[("shop/a.py", "")]).unwrap();
    let group = "\u{85}".repeat(4000);

    let printed = [
        room.under(&format!("[impact]\ndecline = [\"{group}\"]\n"))
            .unwrap(),
        asked(&room.folder, &room.home, &["impact", "--base", "HEAD"]).unwrap(),
    ];

    let cut = format!("`{}…`", "\u{85}".repeat(48));
    for printed in &printed {
        let (reason, _, _, why) = said(printed).unwrap();
        assert_eq!(printed.status.code(), Some(6), "{why}");
        assert_eq!(reason, "invalid_configuration");
        assert!(why.contains(&cut), "{why}");
        assert!(
            why.ends_with("which is no group of the default inputs"),
            "{why}"
        );
        assert!(printed.stdout.len() <= 4096, "{}", printed.stdout.len());
    }
}
