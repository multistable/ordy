// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a configuration or a selector is refused, written with each text that its words quote cut to as few characters as the writer asks.

use ordy_declarations::{Reason, Why};

/// A fault's words quote the file's text by as many of its first characters as the writer asks, 48 where it asks for no fewer, and stay whole around it.
///
/// Scenario: the words `Line 3: ` and then the fault of an id of 60 letters, which is no rule's id, are written asking for 5 characters, then for 48, then with no length asked.
///
/// Expected behavior:
/// - asked for 5, the id is quoted as its first 5 letters and `…`, and the words before and after it are whole;
/// - asked for 48, and with no length asked, it is quoted as its first 48 letters and `…`.
#[test]
fn a_fault_s_quote_gives_way_to_as_few_characters_as_the_writer_asks_and_its_words_stay_whole() {
    let id = Reason::Id { id: "x".repeat(60) };
    let why = Why::words("Line 3: ").and(Why::from(id));
    let written = |quoted: &str| {
        format!(
            "Line 3: `{quoted}…` is no rule's id. Write one part of lower-case letters, digits and `-`, that opens with a letter or a digit."
        )
    };

    assert_eq!(why.written(5), written(&"x".repeat(5)));
    assert_eq!(why.written(48), written(&"x".repeat(48)));
    assert_eq!(why.to_string(), written(&"x".repeat(48)));
}

/// A selector's words quote its two readings by as many of their first characters as the writer asks, and stay whole around them.
///
/// Scenario: the words `writes no selector: ` and then why a selector is refused, two operators side by side whose readings are 60 letters `a` and 60 letters `b`, are written asking for 5 characters, then for 48.
///
/// Expected behavior:
/// - asked for 5, each reading is quoted as its first 5 letters and `…`, and the words around them are whole;
/// - asked for 48, each is quoted as its first 48 letters and `…`.
#[test]
fn a_selector_s_quotes_give_way_to_as_few_characters_as_the_writer_asks_and_its_words_stay_whole() {
    let mixed = graph::Reason::Mixed {
        left: "a".repeat(60),
        right: "b".repeat(60),
    };
    let why = Why::words("writes no selector: ").and(Why::selector(mixed));
    let written = |most: usize| {
        format!(
            "writes no selector: two different operators stand side by side. Write `{}…` or `{}…`.",
            "a".repeat(most),
            "b".repeat(most)
        )
    };

    assert_eq!(why.written(5), written(5));
    assert_eq!(why.written(48), written(48));
}
