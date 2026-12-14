// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of a caller's text an output carries, and how a refusal's line keeps its bound: what gives way, in order, and what stays whole.

use serde_json::{Map, Value, json};

use crate::output::text::shield;
use crate::{ECHO, LINE, NextAction, Outcome, Output, Reason, Refusal, echo};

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

/// The list of `unread_change`'s details gives way from its tail once the arguments are cut to nothing, each name that it leaves out counted, and only as far as the line needs.
///
/// Scenario: `unread_change` of ten files, each named by 128 characters U+0085 and `…`, 771 bytes as the line writes it, of a check whose seven arguments are each that text.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - each argument is `…` alone;
/// - `files` names the first of the ten, one at least, in their order, joined by `, `; `left_out` counts the rest, and `count` is `10`;
/// - the line that names one more, its arguments cut alike, would pass the bound.
#[test]
fn the_list_of_the_details_gives_way_from_its_tail_with_each_name_left_out_counted() {
    let text = escaped(ECHO);
    let names: Vec<String> = std::iter::repeat_n(text.clone(), 10).collect();
    let refusal = Refusal::unread_change(".", &names, 10);
    let output = refused("ordy check", arguments(&text), refusal, described());

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    let Outcome::Refusal { args, refusal } = read.outcome() else {
        panic!("the line is read as a result");
    };
    assert_eq!(args.as_ref(), Some(&arguments("…")));
    let details = refusal.details();
    let left_out: usize = details["left_out"].as_str().unwrap().parse().unwrap();
    let kept = 10 - left_out;
    assert!(kept >= 1, "{kept}");
    assert_eq!(details["files"], names[..kept].join(", "));
    assert_eq!(details["count"], "10");
    let fuller = Refusal::unread_change(".", &names[..=kept], 10);
    let fuller = refused("ordy check", arguments("…"), fuller, described());
    assert!(shield(&fuller.value().to_string()).len() >= LINE);
}

/// The next actions give way last, from the last.
///
/// Scenario: `names_nothing` of `why`, with five next actions: three that each run a command of 2,000 bytes, then the description of the leaf and the list of every leaf.
///
/// Expected behavior:
/// - the line holds at most 4,095 bytes before its line feed;
/// - it keeps the first next action alone, since two of 2,000 bytes and the rest of the line pass the bound;
/// - the details are the refusal's own, whole.
#[test]
fn the_next_actions_give_way_last_from_the_last() {
    let long = |letter: &str| {
        let command = format!("ordy why {}", letter.repeat(1_991));
        NextAction::new(command, "Ask again.")
    };
    let mut next = vec![long("a"), long("b"), long("c")];
    next.extend(described());
    let refusal = Refusal::names_nothing("--to", "//nope.py", "//nope.py");
    let output = refused("ordy why", arguments("a"), refusal.clone(), next);

    let line = output.line();
    let read = Output::read(&line).unwrap();

    assert!(line.len() < LINE, "{}", line.len());
    assert_eq!(read.next_actions(), [long("a")]);
    let Outcome::Refusal { refusal: kept, .. } = read.outcome() else {
        panic!("the line is read as a result");
    };
    assert_eq!(kept.details(), refusal.details());
}

/// Returns the refusal of `reason` with each text that it carries at its longest: a text of the caller's, the tree's or the system's as an echo is cut, and a quote of a file's text as a quote is, each of characters that the line writes as escapes; and each word of the program at its longest.
fn longest(reason: Reason) -> Refusal {
    let t = &escaped(ECHO);
    let quote = escaped(48);
    let digits = &u32::MAX.to_string();
    let hash = &"f".repeat(64);
    match reason {
        Reason::UnknownCommand => Refusal::unknown_command(t),
        Reason::UnknownOption => Refusal::unknown_option(t),
        Reason::UnknownName => Refusal::unknown_name(t),
        Reason::InvalidSetting => Refusal::invalid_setting("ORDY_OUTPUT", t, "`json` or `human`"),
        Reason::InvalidWord => Refusal::invalid_word(digits),
        Reason::UnknownFolder => Refusal::unknown_folder(t),
        Reason::NoRepository => Refusal::no_repository(t),
        Reason::InsideRepository => Refusal::inside_repository(t, t),
        Reason::BareRepository => Refusal::bare_repository(t),
        Reason::UnreadableFolder => Refusal::unreadable_folder(t, t),
        Reason::NotATree => Refusal::not_a_tree(t, t, "beneath"),
        Reason::UnbuiltGraph => Refusal::unbuilt_graph(t, t),
        Reason::InvalidOptionUse => Refusal::invalid_option_use("--avoiding", "no_value"),
        Reason::MissingOption => Refusal::missing_option("--to"),
        Reason::InvalidPoint => Refusal::invalid_point("--when", t),
        Reason::InvalidSelector => {
            let why = format!(
                "two different operators stand side by side. Write `({quote}` or `{quote}`."
            );
            Refusal::invalid_selector("--avoiding", digits, &why)
        }
        Reason::NamesNothing => Refusal::names_nothing("--avoiding", t, t),
        Reason::NoSuchRevision => Refusal::no_such_revision(t, t, "--base"),
        Reason::ShallowHistory => Refusal::shallow_history(t, t, "--base"),
        Reason::MissingObjects => Refusal::missing_objects(t, hash, t, "--base"),
        Reason::InvalidPath => Refusal::invalid_path(t, hash, t, t, "--base"),
        Reason::NoDefaultBase => Refusal::no_default_base(t, t),
        Reason::NoMergeBase => Refusal::no_merge_base(t, t, "--base"),
        Reason::NoContractFile => Refusal::no_contract_file(t, t),
        Reason::InvalidContractFile => Refusal::invalid_contract_file(t, t),
        Reason::TwoConfigurations => Refusal::two_configurations(t),
        Reason::InvalidConfiguration => {
            let why = format!(
                "`impact.decline` holds `{quote}`, which is no group of the default inputs"
            );
            Refusal::invalid_configuration(t, &why, Some(u32::MAX))
        }
        Reason::UnknownKey => Refusal::unknown_key(t, t, "impact.stands_for", u32::MAX),
        Reason::UnreadChange => {
            let files: Vec<String> = std::iter::repeat_n(t.clone(), 10).collect();
            Refusal::unread_change(t, &files, 10)
        }
        Reason::UnwritableOutput => Refusal::unwritable_output(t, t),
        Reason::OutsideSuite => Refusal::outside_suite("--test", t, t),
    }
}

/// Every reason's refusal keeps its bound with each text that it carries at its longest, and the program's own words whole.
///
/// Scenario: for each reason of the registry, its refusal with each text at its longest, as `longest` makes it, under `ordy ` and that text for `unknown_command` and under `ordy dependents` for the rest, with seven arguments each that text and a switch, and five next actions, three of 1,000 bytes and two short: some 10,000 bytes, as the line would write it whole.
///
/// Expected behavior:
/// - each line holds at most 4,095 bytes before its line feed;
/// - its `command`, its code, its reason, its message and its fix are the refusal's own, whole;
/// - each detail is the refusal's own, whole, but `unread_change`'s `files` and `left_out`, which name the first file at least and count those left out.
#[test]
fn every_reason_s_refusal_keeps_its_bound_with_its_texts_at_their_longest() {
    let text = escaped(ECHO);
    let mut next: Vec<NextAction> = ["a", "b", "c"]
        .iter()
        .map(|letter| NextAction::new(format!("ordy why {}", letter.repeat(991)), "Ask again."))
        .collect();
    next.extend(described());

    for reason in Reason::ALL {
        let refusal = longest(reason);
        let command = if reason == Reason::UnknownCommand {
            format!("ordy {text}")
        } else {
            "ordy dependents".to_owned()
        };
        let output = refused(&command, arguments(&text), refusal.clone(), next.clone());

        let line = output.line();
        let read = Output::read(&line).unwrap();

        assert!(line.len() < LINE, "{reason:?}: {}", line.len());
        assert_eq!(read.command(), command, "{reason:?}");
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
        let listed = reason == Reason::UnreadChange;
        for (key, value) in refusal.details() {
            if !(listed && ["files", "left_out"].contains(&key.as_str())) {
                assert_eq!(kept.details().get(key), Some(value), "{reason:?} {key}");
            }
        }
        if listed {
            let files = kept.details()["files"].as_str().unwrap();
            assert!(files.starts_with(text.as_str()), "{files}");
            assert_ne!(kept.details()["left_out"], "10");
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
