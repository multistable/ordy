// SPDX-License-Identifier: MIT OR Apache-2.0
//! How every reason's refusal keeps its bound whatever its texts hold, the reasons of each code in a test of their own.

use serde_json::Value;

use super::arguments;
use super::longest::{longest, own};
use crate::{Code, LINE, NextAction, Outcome, Output, Reason};

/// The parts that the reasons' refusals are tried in, each the reasons of some codes, so that each part runs in a quarter of the 4 s that a test may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// The reasons of [`Code::Usage`], `unknown_command`'s among them.
    Usage,
    /// Those of [`Code::NotFound`], `nothing_to_freeze`'s among them.
    NotFound,
    /// Those of [`Code::InvalidInput`], `unread_change`'s and the two whose `why` quotes among them.
    InvalidInput,
    /// Those of the other codes.
    Other,
}

impl Part {
    /// Returns the part that the reasons of `code` are tried in: each code is in one.
    const fn of(code: Code) -> Self {
        match code {
            Code::Usage => Self::Usage,
            Code::NotFound => Self::NotFound,
            Code::InvalidInput => Self::InvalidInput,
            Code::Generic | Code::Refused | Code::Transient => Self::Other,
        }
    }
}

/// Asserts that the refusal of each reason of `part` keeps its bound whatever its texts hold, as the tests below say, and returns those reasons, in the registry's order.
fn every_reason_of(part: Part) -> Vec<Reason> {
    let text = "\u{85}".repeat(1_000);
    let next: Vec<NextAction> = (0..10)
        .map(|place| NextAction::new(format!("ordy why {place}{}", "a".repeat(990)), "Ask again."))
        .collect();

    let reasons: Vec<Reason> = Reason::ALL
        .into_iter()
        .filter(|reason| Part::of(reason.code()) == part)
        .collect();
    for &reason in &reasons {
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
    reasons
}

/// Every reason's refusal keeps its bound whatever its texts hold, as no text that the caller, the tree or the system gave, nor a list, nor a next action, can keep a line past it: once each has given way, the program's own words alone are left, and they fit. Here, every reason of [`Code::Usage`].
///
/// Scenario: for each reason of the registry whose code is `Code::Usage`, its refusal with each text 1,000 characters U+0085, uncut, each of which the line writes as six bytes, as `longest` makes it, under `ordy dependents` with seven arguments each that text and a switch, and, for `unknown_command`, under `ordy ` and that text with no arguments, as where no leaf answered; each with ten next actions of 1,000 bytes: some 60,000 bytes, as the line would write it whole.
///
/// Expected behavior:
/// - the reasons tried are the six of `Code::Usage`, `unknown_command` first;
/// - each line holds at most 4,095 bytes before its line feed;
/// - its `command` is the refusal's own, whole, but for `unknown_command`, whose words after `ordy ` are the text, cut; its code, its reason, its message and its fix are whole;
/// - each detail that `own` states as the program's own words or a number is the refusal's, whole; each other text is the refusal's own, cut.
#[test]
fn every_usage_reason_s_refusal_keeps_its_bound_whatever_its_texts_hold() {
    let tried = every_reason_of(Part::Usage);

    let usage = [
        Reason::UnknownCommand,
        Reason::UnknownOption,
        Reason::InvalidSetting,
        Reason::InvalidWord,
        Reason::InvalidOptionUse,
        Reason::MissingOption,
    ];
    assert_eq!(tried, usage);
}

/// Every reason's refusal keeps its bound whatever its texts hold, as the test of [`Code::Usage`]'s reasons says, here for those of [`Code::NotFound`], whose `nothing_to_freeze` names ten rules left out of a hundred, each of three such texts.
///
/// Scenario: for each reason of the registry whose code is `Code::NotFound`, its refusal at its longest, as `longest` makes it, under `ordy dependents` with seven arguments each a text of 1,000 characters U+0085 and a switch, with ten next actions of 1,000 bytes.
///
/// Expected behavior:
/// - the reasons tried are the ten of `Code::NotFound`, `nothing_to_freeze` last;
/// - each line holds at most 4,095 bytes before its line feed;
/// - its `command`, its code, its reason, its message and its fix are whole;
/// - each detail that `own` states as the program's own words or a number is the refusal's, whole; each other text is the refusal's own, cut.
#[test]
fn every_not_found_reason_s_refusal_keeps_its_bound_whatever_its_texts_hold() {
    let tried = every_reason_of(Part::NotFound);

    let not_found = [
        Reason::UnknownName,
        Reason::UnknownFolder,
        Reason::NoRepository,
        Reason::NoSuchRevision,
        Reason::ShallowHistory,
        Reason::NoDefaultBase,
        Reason::NoMergeBase,
        Reason::NoContractFile,
        Reason::NoConfiguration,
        Reason::NothingToFreeze,
    ];
    assert_eq!(tried, not_found);
}

/// Every reason's refusal keeps its bound whatever its texts hold, as the test of [`Code::Usage`]'s reasons says, here for those of [`Code::InvalidInput`], whose `unread_change` names ten files of a hundred, and two of which quote texts in their `why`.
///
/// Scenario: for each reason of the registry whose code is `Code::InvalidInput`, its refusal at its longest, as `longest` makes it, under `ordy dependents` with seven arguments each a text of 1,000 characters U+0085 and a switch, with ten next actions of 1,000 bytes.
///
/// Expected behavior:
/// - the reasons tried are the fifteen of `Code::InvalidInput`, `invalid_selector`, `invalid_configuration` and `unread_change` among them;
/// - each line holds at most 4,095 bytes before its line feed;
/// - its `command`, its code, its reason, its message and its fix are whole;
/// - each detail that `own` states as the program's own words or a number is the refusal's, whole; each other text is the refusal's own, cut; and a `why` that quotes is the program's words whole with each quote cut.
#[test]
fn every_invalid_input_reason_s_refusal_keeps_its_bound_whatever_its_texts_hold() {
    let tried = every_reason_of(Part::InvalidInput);

    let invalid_input = [
        Reason::InsideRepository,
        Reason::BareRepository,
        Reason::InvalidPoint,
        Reason::InvalidSelector,
        Reason::NamesNothing,
        Reason::HoldsUnits,
        Reason::HoldsMissing,
        Reason::InvalidPath,
        Reason::InvalidContractFile,
        Reason::TwoConfigurations,
        Reason::InvalidConfiguration,
        Reason::UnknownKey,
        Reason::UnreadChange,
        Reason::UnreadFile,
        Reason::OutsideSuite,
    ];
    assert_eq!(tried, invalid_input);
}

/// Every reason's refusal keeps its bound whatever its texts hold, as the test of [`Code::Usage`]'s reasons says, here for those of every other code.
///
/// Scenario: for each reason of the registry whose code is `Code::Generic`, `Code::Refused` or `Code::Transient`, its refusal at its longest, as `longest` makes it, under `ordy dependents` with seven arguments each a text of 1,000 characters U+0085 and a switch, with ten next actions of 1,000 bytes.
///
/// Expected behavior:
/// - the reasons tried are the five of `Code::Generic` and the two of `Code::Refused`, `Code::Transient` having none;
/// - each line holds at most 4,095 bytes before its line feed;
/// - its `command`, its code, its reason, its message and its fix are whole;
/// - each detail that `own` states as the program's own words or a number is the refusal's, whole; each other text is the refusal's own, cut.
#[test]
fn every_other_reason_s_refusal_keeps_its_bound_whatever_its_texts_hold() {
    let tried = every_reason_of(Part::Other);

    let other = [
        Reason::UnreadableFolder,
        Reason::NotATree,
        Reason::UnbuiltGraph,
        Reason::MissingObjects,
        Reason::UnwritableOutput,
        Reason::AlreadyDeclared,
        Reason::OutputExists,
    ];
    assert_eq!(tried, other);
}
