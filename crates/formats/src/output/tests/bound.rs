// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of a caller's text an output carries, and how a refusal's line keeps its bound whatever its texts hold: what gives way, in order, and what stays whole.

use serde_json::{Map, Value, json};

use crate::output::bound::cut;
use crate::output::text::shield;
use crate::{ECHO, LINE, NextAction, Outcome, Output, Quoting, Reason, Refusal, echo};

use longest::{longest, own};

mod listed;
mod longest;

/// A text of 128 characters is carried whole, and a longer one as its first 128 characters and `…`.
///
/// Scenario: texts of 128, of 129 and of 300 characters, of a letter with an accent so that a character is more than one byte, are carried.
///
/// Expected behavior:
/// - the bound is 128 characters;
/// - the text of 128 characters is carried as it is;
/// - the texts of 129 and of 300 are each carried as their first 128 characters and `…`, 129 characters in all.
#[test]
fn a_text_is_carried_whole_up_to_128_characters_and_cut_past_them() {
    let whole = "é".repeat(128);
    let cut = format!("{whole}…");

    assert_eq!(ECHO, 128);
    assert_eq!(echo(&whole), whole);
    assert_eq!(echo(&"é".repeat(129)), cut);
    assert_eq!(echo(&"é".repeat(300)), cut);
    assert_eq!(cut.chars().count(), 129);
}

/// Returns `characters` characters U+0085, each of which the line writes as an escape of six bytes, followed by `…`: an echo or a quote at its longest, as the line writes it.
fn escaped(characters: usize) -> String {
    format!("{}…", "\u{85}".repeat(characters))
}

/// Returns the arguments that `why` reads, `from`, `to`, `when`, `avoiding`, `only`, `exclude` and `at`, each `text`, and the switch `exit_zero`.
fn arguments(text: &str) -> Map<String, Value> {
    let mut args: Map<String, Value> = ["from", "to", "when", "avoiding", "only", "exclude", "at"]
        .iter()
        .map(|key| ((*key).to_owned(), json!(text)))
        .collect();
    args.insert("exit_zero".to_owned(), json!(true));
    args
}

/// Returns the refusal `refusal` of `command`, with `args` and `next_actions`.
fn refused(
    command: &str,
    args: Map<String, Value>,
    refusal: Refusal,
    next_actions: Vec<NextAction>,
) -> Output {
    let outcome = Outcome::Refusal {
        args: Some(args),
        refusal,
    };
    Output::new(command, outcome, next_actions)
}

/// Returns the next actions of a leaf's refusal: the description of `why`, then the list of every leaf.
fn described() -> Vec<NextAction> {
    vec![
        NextAction::new("ordy describe why", "Describe `why`."),
        NextAction::new("ordy describe", "List every leaf."),
    ]
}

/// A refusal's line holds at most 4,096 bytes with its line feed, each counted as the line writes it: one of 4,096 is written whole, and one byte more gives way.
///
/// Scenario: the refusal `unknown_name` of `describe`, whose argument `name` is `a` repeated as often as makes the line 4,096 bytes with its line feed; then once more; then U+0085 repeated half as often, which is no more bytes in UTF-8 and three times as many as the line writes it; then a face, U+1F600, repeated half as often, which the line writes as it is, four bytes for one character.
///
/// Expected behavior:
/// - the bound is 4,096 bytes;
/// - the first line is written whole, 4,095 bytes before its line feed;
/// - the second carries its `name` cut to 64 characters and `…`, and so do the third, which the bound counts as the line writes it, and the fourth, which it counts by bytes and not by characters.
#[test]
fn a_refusal_s_line_holds_4096_bytes_as_written_and_one_byte_more_gives_way() {
    let named = |name: &str| {
        let mut args = Map::new();
        args.insert("name".to_owned(), json!(name));
        refused(
            "ordy describe",
            args,
            Refusal::unknown_name("a"),
            described(),
        )
    };
    let room = LINE - 1 - named("").line().len();

    let whole = named(&"a".repeat(room)).line();
    let over = named(&"a".repeat(room + 1)).line();
    let escapes = named(&"\u{85}".repeat(room / 2)).line();
    let faces = named(&"\u{1f600}".repeat(room / 2)).line();

    assert_eq!(LINE, 4_096);
    assert_eq!(whole.len(), 4_095);
    assert!(whole.contains(&"a".repeat(room)));
    let cut = |text: &str| json!(format!("{}…", text.repeat(64))).to_string();
    assert!(over.contains(&format!("\"name\":{}", cut("a"))), "{over}");
    let written = shield(&cut("\u{85}"));
    assert!(
        escapes.contains(&format!("\"name\":{written}")),
        "{escapes}"
    );
    assert!(
        faces.contains(&format!("\"name\":{}", cut("\u{1f600}"))),
        "{faces}"
    );
}

/// The texts of `args` give way first, each cut to the same number of characters, and the details, the message and the fix stay whole.
///
/// Scenario: `invalid_point` of `why`, whose `value` is 128 characters U+0085 and `…`, 771 bytes as the line writes it, with seven arguments each that same text and a switch: some 6,400 bytes in all. At 64 characters each argument is 387 bytes, and the line some 3,950.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - each of the seven arguments is its first 64 characters and `…`, and the switch is `true`;
/// - the details, the message and the fix are the refusal's own, whole.
#[test]
fn the_texts_of_args_give_way_first_and_the_details_stay_whole() {
    let text = escaped(ECHO);
    let refusal = Refusal::invalid_point("--when", &text);
    let output = refused("ordy why", arguments(&text), refusal.clone(), described());

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    let Outcome::Refusal {
        args,
        refusal: kept,
    } = read.outcome()
    else {
        panic!("the line is read as a result");
    };
    assert_eq!(args.as_ref(), Some(&arguments(&escaped(64))));
    assert_eq!(kept.details(), refusal.details());
    assert_eq!(
        (kept.message(), kept.fix()),
        (refusal.message(), refusal.fix())
    );
}

/// Returns two next actions of `bytes` bytes each, as the line writes them, then the description of `why` and the list of every leaf.
fn long_next(bytes: usize) -> Vec<NextAction> {
    let empty = json!({ "command": "ordy why ", "description": "Ask again." }).to_string();
    let long = |letter: &str| {
        let command = format!("ordy why {}", letter.repeat(bytes - empty.len()));
        NextAction::new(command, "Ask again.")
    };
    let mut next = vec![long("a"), long("b")];
    next.extend(described());
    next
}

/// Once the arguments are cut to nothing, each text of the details that the caller, the tree or the system gave gives way, all to the same number of characters, and the program's own words stay whole.
///
/// Scenario: `invalid_path` of `check`, whose folder, revision, path and `why` are each 128 characters U+0085 and `…`, 771 bytes as the line writes it, with seven arguments each that text and a switch, and four next actions, two of 800 bytes: some 4,500 bytes once the arguments are `…`.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - each argument is `…` alone, and the switch is `true`;
/// - the folder, the revision, the path and `why` are each their first 64 characters and `…`, and `option` is `--base`, whole;
/// - the message, the fix and the four next actions are whole.
#[test]
fn the_texts_of_the_details_give_way_once_the_arguments_are_cut_and_the_program_s_words_stay_whole()
{
    let text = escaped(ECHO);
    let refusal = Refusal::invalid_path(&text, &text, &text, &text, "--base");
    let next = long_next(800);
    let output = refused(
        "ordy check",
        arguments(&text),
        refusal.clone(),
        next.clone(),
    );

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    let Outcome::Refusal {
        args,
        refusal: kept,
    } = read.outcome()
    else {
        panic!("the line is read as a result");
    };
    assert_eq!(args.as_ref(), Some(&arguments("…")));
    let cut = escaped(64);
    for key in ["folder", "revision", "path", "why"] {
        assert_eq!(kept.details()[key], cut.as_str(), "{key}");
    }
    assert_eq!(kept.details()["option"], "--base");
    assert_eq!(
        (kept.message(), kept.fix()),
        (refusal.message(), refusal.fix())
    );
    assert_eq!(read.next_actions(), next);
}

/// Returns words of the program's that quote `text` thirty times, each quote cut to `most` characters, as `invalid_configuration`'s `why` may.
fn quoting(text: &str, most: usize) -> String {
    let quoted = format!("`{}`", cut(text, most));
    format!(
        "`impact.decline` holds {}, which are no groups of the default inputs",
        vec![quoted; 30].join(", ")
    )
}

/// A text that the program's words quote gives way from 48 characters at the same step as the texts of the details do from 128, and the words around it stay whole.
///
/// Scenario: `invalid_configuration` whose `file` is 128 characters U+0085 and `…`, and whose `why` quotes thirty times a text of 300 such characters, with seven arguments each as `file`, and two next actions: some 5,700 bytes once the arguments are `…` and the first step cuts `file` to 64 and each quote to 24; some 3,300 once the second cuts them to 32 and 12.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - `file` is its first 32 characters and `…`, and `why` quotes the text by its first 12 characters and `…` each time, its words whole: the second step, each halved alike; `line` is whole;
/// - the two next actions are whole.
#[test]
fn a_text_that_the_program_s_words_quote_gives_way_from_48_characters_and_its_words_stay_whole() {
    let text = "\u{85}".repeat(300);
    let why = Quoting::new(|most| quoting(&text, most));
    let refusal = Refusal::invalid_configuration(&escaped(ECHO), why, Some(7));
    let next = described();
    let output = refused(
        "ordy check",
        arguments(&escaped(ECHO)),
        refusal,
        next.clone(),
    );

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    let Outcome::Refusal { refusal: kept, .. } = read.outcome() else {
        panic!("the line is read as a result");
    };
    assert_eq!(kept.details()["why"], quoting(&text, 12).as_str());
    assert_eq!(
        (&kept.details()["file"], &kept.details()["line"]),
        (&json!(escaped(32)), &json!("7"))
    );
    assert_eq!(read.next_actions(), next);
}

/// The list of `unread_change`'s details gives way from its tail once every text is cut to nothing, `truncated` saying that it names fewer files than `count` counts, and only as far as the line needs.
///
/// Scenario: `unread_change` of 1,000 files, each named by 128 characters U+0085 and `…`, of a check whose seven arguments and folder are each that text: once each is `…`, the names still hold 5,000 bytes.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - each argument and the folder are `…` alone;
/// - `files` names the first files, each `…` alone, joined by `, `; `truncated` is `true`, and `count` is `1000`;
/// - the two next actions are whole, since the list gives way before them;
/// - the line that names one more, its texts cut alike, would pass the bound.
#[test]
fn the_list_of_the_details_gives_way_from_its_tail_once_every_text_is_cut() {
    let text = escaped(ECHO);
    let names: Vec<String> = std::iter::repeat_n(text.clone(), 1_000).collect();
    let refusal = Refusal::unread_change(&text, &names, 1_000);
    let output = refused("ordy check", arguments(&text), refusal, described());

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    let Outcome::Refusal { args, refusal } = read.outcome() else {
        panic!("the line is read as a result");
    };
    assert_eq!(args.as_ref(), Some(&arguments("…")));
    let details = refusal.details();
    assert_eq!(details["folder"], "…");
    let files = details["files"].as_str().unwrap();
    let kept = files.split(", ").count();
    assert_eq!(files, vec!["…"; kept].join(", "));
    assert_eq!(
        (&details["truncated"], &details["count"]),
        (&json!(true), &json!("1000"))
    );
    assert_eq!(read.next_actions(), described());
    let fuller = Refusal::unread_change("…", &vec!["…".to_owned(); kept + 1], 1_000);
    let fuller = refused("ordy check", arguments("…"), fuller, described());
    assert!(shield(&fuller.value().to_string()).len() >= LINE);
}

/// Returns three next actions that each run a command of 2,000 bytes, the first of `a`, the second of `b` and the third of `c`.
fn three_long() -> Vec<NextAction> {
    let long = |letter: &str| {
        let command = format!("ordy why {}", letter.repeat(1_991));
        NextAction::new(command, "Ask again.")
    };
    vec![long("a"), long("b"), long("c")]
}

/// The next actions give way last, from the last, each whole or left out: a command cut would run another.
///
/// Scenario: `names_nothing` of `why`, with five next actions: three that each run a command of 2,000 bytes, then the description of the leaf and the list of every leaf.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - it keeps the first next action alone, whole, since two of 2,000 bytes and the rest of the line pass the bound;
/// - the texts of the details gave way before it, each `…` alone, and `option` is whole.
#[test]
fn the_next_actions_give_way_last_from_the_last_each_whole() {
    let mut next = three_long();
    next.extend(described());
    let refusal = Refusal::names_nothing("--to", "//nope.py", "//nope.py");
    let output = refused("ordy why", arguments("a"), refusal.clone(), next.clone());

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    assert_eq!(read.next_actions(), &next[..1]);
    let Outcome::Refusal { refusal: kept, .. } = read.outcome() else {
        panic!("the line is read as a result");
    };
    let mut given = refusal.details().clone();
    given.insert("selector".to_owned(), json!("…"));
    given.insert("name".to_owned(), json!("…"));
    assert_eq!(kept.details(), &given);
}

/// The list keeps its first name, `…` at worst, so that `files` is never empty, and then the next actions give way.
///
/// Scenario: `unread_change` of 1,000 files, each named by 128 characters U+0085 and `…`, of a check whose seven arguments and folder are each that text, with three next actions of 2,000 bytes each.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - `files` is `…`, the first name alone; `truncated` is `true`, and `count` is `1000`;
/// - the first next action alone is kept, whole.
#[test]
fn the_list_keeps_its_first_name_and_then_the_next_actions_give_way() {
    let text = escaped(ECHO);
    let names: Vec<String> = std::iter::repeat_n(text.clone(), 1_000).collect();
    let refusal = Refusal::unread_change(&text, &names, 1_000);
    let next = three_long();
    let output = refused("ordy check", arguments(&text), refusal, next.clone());

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    let Outcome::Refusal { refusal, .. } = read.outcome() else {
        panic!("the line is read as a result");
    };
    let details = refusal.details();
    assert_eq!(
        (&details["files"], &details["truncated"], &details["count"]),
        (&json!("…"), &json!(true), &json!("1000"))
    );
    assert_eq!(read.next_actions(), &next[..1]);
}

/// `command` gives way only where it names no leaf, as `unknown_command`'s does: where it names a leaf with no arguments read, as `unknown_option`'s and `invalid_word`'s may, it is the program's own words, whole.
///
/// Scenario: under `ordy` and a leaf's path of 100 letters, with no arguments, `unknown_option` whose option is 1,000 characters U+0085, and `invalid_word`; then `unknown_command` whose words are that path and that text; each with three next actions of 2,000 bytes.
///
/// Expected behavior:
/// - each line holds at most 4,095 bytes before its line feed;
/// - under `unknown_option` and `invalid_word`, `command` is the leaf's, whole;
/// - under `unknown_command`, `command` is `ordy …`, its words cut to nothing.
#[test]
fn command_gives_way_only_where_it_names_no_leaf() {
    let leaf = format!("ordy {}", "l".repeat(100));
    let text = "\u{85}".repeat(1_000);
    let line = |command: &str, refusal: Refusal| {
        let outcome = Outcome::Refusal {
            args: None,
            refusal,
        };
        Output::new(command, outcome, three_long()).line()
    };

    let lines = [
        line(&leaf, Refusal::unknown_option(&text)),
        line(&leaf, Refusal::invalid_word("2")),
        line(&format!("{leaf}{text}"), Refusal::unknown_command(&text)),
    ];

    for written in &lines {
        assert!(written.len() < LINE, "{}", written.len());
    }
    let commands: Vec<String> = lines
        .iter()
        .map(|written| Output::read(written).unwrap().command().to_owned())
        .collect();
    assert_eq!(commands, [leaf.as_str(), leaf.as_str(), "ordy …"]);
}

/// Every reason's refusal keeps its bound whatever its texts hold, as no text that the caller, the tree or the system gave, nor a list, nor a next action, can keep a line past it: once each has given way, the program's own words alone are left, and they fit.
///
/// Scenario: for each reason of the registry, its refusal with each text 1,000 characters U+0085, uncut, each of which the line writes as six bytes, as `longest` makes it, under `ordy dependents` with seven arguments each that text and a switch, and, for `unknown_command`, under `ordy ` and that text with no arguments, as where no leaf answered; each with ten next actions of 1,000 bytes: some 60,000 bytes, as the line would write it whole.
///
/// Expected behavior:
/// - each line holds at most 4,095 bytes before its line feed;
/// - its `command` is the refusal's own, whole, but for `unknown_command`, whose words after `ordy ` are the text, cut; its code, its reason, its message and its fix are whole;
/// - each detail that `own` states as the program's own words or a number is the refusal's, whole; each other text is the refusal's own, cut; and a `why` that quotes is the program's words whole with each quote cut.
#[test]
fn every_reason_s_refusal_keeps_its_bound_whatever_its_texts_hold() {
    let text = "\u{85}".repeat(1_000);
    let next: Vec<NextAction> = (0..10)
        .map(|place| NextAction::new(format!("ordy why {place}{}", "a".repeat(990)), "Ask again."))
        .collect();

    for reason in Reason::ALL {
        let refusal = longest(reason, &text);
        let unread = reason == Reason::UnknownCommand;
        let (command, args) = if unread {
            (format!("ordy {text}"), None)
        } else {
            ("ordy dependents".to_owned(), Some(arguments(&text)))
        };
        let outcome = Outcome::Refusal {
            args,
            refusal: refusal.clone(),
        };
        let output = Output::new(&command, outcome, next.clone());

        let line = output.line();
        let read = Output::read(&line).unwrap();

        assert!(line.len() < LINE, "{reason:?}: {}", line.len());
        if unread {
            let words = read.command().strip_prefix("ordy ").unwrap();
            assert!(text.starts_with(words.trim_end_matches('…')), "{words}");
        } else {
            assert_eq!(read.command(), command, "{reason:?}");
        }
        let Outcome::Refusal { refusal: kept, .. } = read.outcome() else {
            panic!("the line is read as a result");
        };
        assert_eq!(
            (kept.code(), kept.reason(), kept.message(), kept.fix()),
            (
                refusal.code(),
                refusal.reason(),
                refusal.message(),
                refusal.fix()
            ),
            "{reason:?}"
        );
        for key in own(reason) {
            let stated = Some(&refusal.details()[*key]);
            assert_eq!(kept.details().get(*key), stated, "{reason:?} {key}");
        }
        let texts = refusal
            .details()
            .iter()
            .filter(|(key, value)| !own(reason).contains(&key.as_str()) && value.is_string());
        for (key, value) in texts {
            let given = kept.details().get(key).unwrap();
            if key == "why"
                && [Reason::InvalidSelector, Reason::InvalidConfiguration].contains(&reason)
            {
                let words = |why: &Value| why.as_str().unwrap().replace(['\u{85}', '…'], "");
                assert_eq!(words(given), words(value), "{reason:?}");
            } else {
                let first = given.as_str().unwrap().split(", ").next().unwrap();
                let first = first.trim_end_matches('…');
                assert!(
                    value.as_str().unwrap().starts_with(first),
                    "{reason:?} {key}"
                );
            }
        }
    }
}

/// A result's line is written as it is, however long: the bound is a refusal's.
///
/// Scenario: a result of `why` whose seven arguments are each 128 characters U+0085 and `…`, some 5,500 bytes as the line writes it.
///
/// Expected behavior:
/// - its line passes 4,096 bytes, and is the whole output, each argument as it was given.
#[test]
fn a_result_s_line_is_written_as_it_is_however_long() {
    let text = escaped(ECHO);
    let outcome = Outcome::Result {
        args: arguments(&text),
        result: json!({}),
    };
    let output = Output::new("ordy why", outcome, described());

    let line = output.line();

    assert!(line.len() > LINE, "{}", line.len());
    assert_eq!(line, shield(&output.value().to_string()));
}
