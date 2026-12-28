// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one reading of a committed YAML file's text into its document: the
//! text is checked before it is parsed, and a text that holds a character
//! that two readers of YAML may read apart, or an anchor or an alias, which
//! two readers may resolve apart, is refused, with its place.

use serde_json::Value;
use serde_saphyr::granit_parser::{Event, Parser};

/// Reads a workflow as one YAML document, its booleans strict, so that `on`
/// stays a key, and its indentation strict, so that a text in quotes that
/// goes on less deep than its key, or after a tab, is no document. A text
/// that is no YAML document reads as nothing, which
/// keeps nothing of the structure.
pub(super) fn parse(text: &str) -> Value {
    serde_saphyr::from_str_with_options::<Value>(
        text,
        serde_saphyr::options! { strict_booleans: true, strict_indentation: true },
    )
    .unwrap_or_default()
}

/// Returns why `character` is refused in a text that a reader of YAML
/// reads, or nothing where it is not: U+0085, U+2028 and U+2029 end a line
/// for YAML 1.1 and stand inside one for YAML 1.2, which this reading
/// follows, so that a comment here can hold a key there; a byte-order mark
/// is refused anywhere; and every control character, the carriage return
/// among them, but the tab and the line feed.
fn refusal(character: char) -> Option<&'static str> {
    match character {
        '\t' | '\n' => None,
        '\u{85}' | '\u{2028}' | '\u{2029}' => {
            Some("which YAML 1.1 reads as a line break and YAML 1.2 as a character of its line")
        }
        '\u{feff}' => Some("a byte-order mark"),
        _ if character.is_control() => Some("a control character other than a tab or a line feed"),
        _ => None,
    }
}

/// Returns what the parser's event `event` names that is refused, with the
/// reason, or nothing where it names neither an anchor nor an alias.
fn named(event: &Event<'_>) -> Option<String> {
    if let Event::Anchor { name, .. } = event {
        Some(format!(
            "the anchor `&{name}`, whose aliases two readers of YAML may read as different nodes"
        ))
    } else if let Event::UnresolvedAlias { name, .. } = event {
        Some(format!(
            "the alias `*{name}`, which two readers of YAML may read as different nodes"
        ))
    } else if let Event::Alias { .. } = event {
        Some("an alias, which two readers of YAML may read as different nodes".to_owned())
    } else {
        None
    }
}

/// Returns the sentence for the first anchor or alias of `text`, the file at
/// `file` from the root, as the parser's events give them, never a `&` or a
/// `*` of the text, which a string or a comment may hold: the line and the
/// column of its `&` or `*` as line feeds count them, from one, and which
/// it is; the first by its place, since the parser gives an anchor's event
/// after its node's. An alias of an anchor stands after it, so that the
/// anchor is named. YAML 1.2 reads an alias as the node that its anchor
/// names where the alias stands; a reader that replays an anchored node's
/// events, and looks up an alias among them by its name when it replays
/// them, reads the node of a later anchor of that name, so that one text
/// gives two readers two documents. Nothing for a text that holds neither,
/// or whose events stop at an error before one, which the parse then reads
/// as nothing.
fn anchored(file: &str, text: &str) -> Option<String> {
    let options = serde_saphyr::granit_parser::options! {
        emit_anchor_events: true,
        emit_unresolved_aliases: true,
    };
    Parser::new_from_str_with_options(text, options)
        .map_while(Result::ok)
        .filter_map(|(event, span)| {
            named(&event).map(|node| ((span.start.line(), span.start.col() + 1), node))
        })
        .min_by_key(|(place, _)| *place)
        .map(|((line, column), node)| format!("`{file}`, line {line}, column {column}: {node}"))
}

/// Returns the sentence for the first character of `text`, the file at
/// `file` from the root, that is refused, or for the first byte where it is
/// no longer UTF-8: the file, the line and the column as line feeds count
/// them, from one, and the code point with the reason; or, where it holds
/// none, for its first anchor or alias. Nothing for a text that holds none
/// of these.
pub(super) fn refused(file: &str, text: &[u8]) -> Option<String> {
    let (valid, broken) = match std::str::from_utf8(text) {
        Ok(valid) => (valid, false),
        Err(error) => (
            text.get(..error.valid_up_to())
                .and_then(|valid| std::str::from_utf8(valid).ok())
                .unwrap_or_default(),
            true,
        ),
    };
    let (mut line, mut column) = (1, 1);
    for character in valid.chars() {
        if let Some(why) = refusal(character) {
            let point = u32::from(character);
            return Some(format!(
                "`{file}`, line {line}, column {column}: U+{point:04X}, {why}"
            ));
        }
        if character == '\n' {
            (line, column) = (line + 1, 1);
        } else {
            column += 1;
        }
    }
    if broken {
        return Some(format!(
            "`{file}`, line {line}, column {column}: a byte that is not UTF-8"
        ));
    }
    anchored(file, valid)
}

/// Reads `text`, the file at `file` from the root, as its YAML document,
/// once [`refused`] finds nothing in it; otherwise returns the sentence that
/// it gives, and parses nothing. Every holder of a workflow reads it here.
pub(crate) fn read(file: &str, text: impl AsRef<[u8]>) -> Result<Value, String> {
    let text = text.as_ref();
    match refused(file, text) {
        Some(sentence) => Err(sentence),
        None => Ok(parse(std::str::from_utf8(text).unwrap_or_default())),
    }
}

/// Each character that two readers of YAML may read apart is refused at its
/// place, and every other character is read.
///
/// Scenario: short texts of a file `a.yml`, each holding one character or
/// byte in a known place: a tab and a line feed, a letter of two bytes and
/// a space that does not break, which pass; and U+0085, U+2028, U+2029, a
/// carriage return, a null, an escape, a delete, the first and last of the
/// second set of controls, a byte-order mark at the start and inside, and a
/// byte that is no UTF-8.
///
/// Expected behavior:
/// - the passing texts give nothing, and read as their documents;
/// - each other text gives the sentence for its character, at its line and
///   column as line feeds count them, a letter of two bytes one column, and
///   reads as that sentence, with nothing parsed.
#[test]
fn each_character_that_two_readers_of_yaml_may_read_apart_is_refused_at_its_place() {
    let line_break = "which YAML 1.1 reads as a line break and YAML 1.2 as a character of its line";
    let control = "a control character other than a tab or a line feed";
    let refused_texts: [(&[u8], String); 14] = [
        (
            "a: 1\n# x\u{85}b: 2\n".as_bytes(),
            format!("line 2, column 4: U+0085, {line_break}"),
        ),
        (
            "a: 1\u{2028}\n".as_bytes(),
            format!("line 1, column 5: U+2028, {line_break}"),
        ),
        (
            "a: é\u{2029}\n".as_bytes(),
            format!("line 1, column 5: U+2029, {line_break}"),
        ),
        (
            b"a: 1\r\nb: 2\n",
            format!("line 1, column 5: U+000D, {control}"),
        ),
        (
            b"a: 1\nb: \x00\n",
            format!("line 2, column 4: U+0000, {control}"),
        ),
        (
            b"\x1b[0m: 1\n",
            format!("line 1, column 1: U+001B, {control}"),
        ),
        (
            b"a: 1\n\n\x7f\n",
            format!("line 3, column 1: U+007F, {control}"),
        ),
        (
            "a: \u{80}\n".as_bytes(),
            format!("line 1, column 4: U+0080, {control}"),
        ),
        (
            "a: \u{9f}\n".as_bytes(),
            format!("line 1, column 4: U+009F, {control}"),
        ),
        (
            "\u{feff}a: 1\n".as_bytes(),
            "line 1, column 1: U+FEFF, a byte-order mark".to_owned(),
        ),
        (
            "a: 1\nb: \u{feff}2\n".as_bytes(),
            "line 2, column 4: U+FEFF, a byte-order mark".to_owned(),
        ),
        (
            b"a: 1\nb: \xff\n",
            "line 2, column 4: a byte that is not UTF-8".to_owned(),
        ),
        (
            b"a: \xc3",
            "line 1, column 4: a byte that is not UTF-8".to_owned(),
        ),
        (
            "a: é\nb: \u{85}\n".as_bytes(),
            format!("line 2, column 4: U+0085, {line_break}"),
        ),
    ];

    for passing in ["a: \"\t1\"\nb: é\n", "a: 1\u{a0}\n"] {
        assert_eq!(refused("a.yml", passing.as_bytes()), None, "{passing:?}");
        assert_eq!(read("a.yml", passing), Ok(parse(passing)), "{passing:?}");
        assert_ne!(parse(passing), Value::Null, "{passing:?}");
    }
    for (text, sentence) in refused_texts {
        let sentence = format!("`a.yml`, {sentence}");

        assert_eq!(refused("a.yml", text), Some(sentence.clone()), "{text:?}");
        assert_eq!(read("a.yml", text), Err(sentence), "{text:?}");
    }
}

/// Each anchor and each alias is refused at its place, as the parser gives
/// it, and a `&` or a `*` that is no anchor or alias is read.
///
/// Scenario: short texts of a file `a.yml`: an anchor on a scalar and its
/// alias; an anchor in a flow sequence after a letter of two bytes; an
/// alias whose anchor is nowhere; an anchor on a mapping in a sequence; an
/// anchor on a key; and texts whose strings and comment hold `&` and `*`.
///
/// Expected behavior:
/// - the texts with `&` and `*` in strings and a comment give nothing, and
///   read as their documents;
/// - each other text gives the sentence for its first anchor or alias, at
///   the line and column of its `&` or `*` as line feeds count them, a
///   letter of two bytes one column, and reads as that sentence.
#[test]
fn each_anchor_and_each_alias_is_refused_at_its_place() {
    let anchor = "whose aliases two readers of YAML may read as different nodes";
    let alias = "which two readers of YAML may read as different nodes";
    let refused_texts: [(&str, String); 6] = [
        (
            "a: &x 1\nb: *x\n",
            format!("line 1, column 4: the anchor `&x`, {anchor}"),
        ),
        (
            "a: 1\nb: [é, &x 2]\n",
            format!("line 2, column 8: the anchor `&x`, {anchor}"),
        ),
        (
            "a: 1\nb: *x\n",
            format!("line 2, column 4: the alias `*x`, {alias}"),
        ),
        (
            "- &m\n  b: 1\n- *m\n",
            format!("line 1, column 3: the anchor `&m`, {anchor}"),
        ),
        (
            "&k a: 1\n",
            format!("line 1, column 1: the anchor `&k`, {anchor}"),
        ),
        (
            "a: [&x 1, *x]\n",
            format!("line 1, column 5: the anchor `&x`, {anchor}"),
        ),
    ];

    for passing in [
        "a: \"&x *y\"\nb: 'a & *b'\nc: x&y*z\n",
        "# &x *y\na: |\n  &z *z\n",
    ] {
        assert_eq!(refused("a.yml", passing.as_bytes()), None, "{passing:?}");
        assert_eq!(read("a.yml", passing), Ok(parse(passing)), "{passing:?}");
        assert_ne!(parse(passing), Value::Null, "{passing:?}");
    }
    for (text, sentence) in refused_texts {
        let sentence = format!("`a.yml`, {sentence}");

        assert_eq!(
            refused("a.yml", text.as_bytes()),
            Some(sentence.clone()),
            "{text:?}"
        );
        assert_eq!(read("a.yml", text), Err(sentence), "{text:?}");
    }
}

/// A workflow in which an anchor's name is defined again after it, and an
/// alias of it stands inside another anchored node that an alias replays:
/// YAML 1.2 reads the job `c` as running on `ubuntu-26.04`, and a reader
/// that looks up the inner alias by its name when it replays `*job` reads
/// `ubuntu-latest`, so that the list of runners would hold one text that
/// another reader runs otherwise.
const REPLAYED: &str = "env: {L: &os ubuntu-26.04}
jobs:
  a: &job {runs-on: *os, steps: [{run: echo a}]}
  b: {runs-on: ubuntu-26.04, steps: [{name: &os ubuntu-latest, run: echo b}]}
  c: *job
";

/// The recorded workflow whose alias, replayed, names an anchor defined
/// again is refused at its first anchor, though this reading resolves it
/// to the label of the list.
///
/// Scenario: `REPLAYED` is parsed unchecked, and read through the check.
///
/// Expected behavior:
/// - unchecked, the job `c` runs on `ubuntu-26.04`, as `a` does, and the
///   step of `b` is named `ubuntu-latest`;
/// - read, it gives the sentence for the anchor `&os` at line 1, column
///   10, and nothing parsed.
#[test]
fn an_alias_replayed_under_an_anchor_defined_again_is_refused_at_the_first_anchor() {
    let document = parse(REPLAYED);

    assert_eq!(document["jobs"]["c"]["runs-on"], "ubuntu-26.04");
    assert_eq!(document["jobs"]["a"]["runs-on"], "ubuntu-26.04");
    assert_eq!(document["jobs"]["b"]["steps"][0]["name"], "ubuntu-latest");
    assert_eq!(
        read("a.yml", REPLAYED),
        Err(
            "`a.yml`, line 1, column 10: the anchor `&os`, whose aliases two readers of YAML may read as different nodes"
                .to_owned()
        )
    );
}
