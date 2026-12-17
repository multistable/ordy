// SPDX-License-Identifier: MIT OR Apache-2.0
//! The migration's own readings: a label above an ignored import, the ids that it spells, and the names of its units.

use std::collections::BTreeMap;

use super::drafts::Unit;
use super::homes::names;
use super::read::{Aside, Labelled, label};
use super::sets::{Ids, spelled};

/// A label is one word before `:`, or before a note in parentheses and `:`, and anything else is a reason with no label.
///
/// Scenario: the comments `allowed: the gateway`, `debt (next release): later`, `debt (owner: billing):`, `These modules must import it:` and `by design: the port`.
///
/// Expected behavior:
/// - the first three give their label, note and reason;
/// - a sentence that ends with `:`, and two words before `:`, give none.
#[test]
fn a_label_is_one_word_before_its_note_and_its_colon() {
    let comments = [
        "allowed: the gateway",
        "debt (next release): later",
        "debt (owner: billing):",
        "These modules must import it:",
        "by design: the port",
    ];

    let read: Vec<Option<(String, Option<String>, String)>> =
        comments.into_iter().map(label).collect();

    let some = |label: &str, note: Option<&str>, reason: &str| {
        Some((label.to_owned(), note.map(str::to_owned), reason.to_owned()))
    };
    assert_eq!(
        read,
        [
            some("allowed", None, "the gateway"),
            some("debt", Some("next release"), "later"),
            some("debt", Some("owner: billing"), ""),
            None,
            None,
        ]
    );
}

/// The comments above an ignored import give it a label, a reason that an indented comment carries on, and so an exception or an accept and its owner.
///
/// Scenario: a debt label with an owner's note and a comment that carries its reason on; a design label; a sentence with no label; and no comment.
///
/// Expected behavior:
/// - the debt is an accept owed by `billing`, its reason both comments' words;
/// - the design is an exception, and the sentence and no comment each an accept with no owner, the sentence's words its reason.
#[test]
fn the_comments_above_an_ignored_import_say_what_it_is_written_as() {
    let debt = Labelled::default()
        .then("debt (owner: billing): moves behind a port")
        .then("   next quarter");
    let design = Labelled::default().then("allowed: the gateway");
    let sentence = Labelled::default().then("These modules must import it:");

    assert_eq!(
        (debt.aside(), debt.owner(), debt.reason.as_deref()),
        (
            Aside::Accept,
            Some("billing".to_owned()),
            Some("moves behind a port next quarter")
        )
    );
    assert_eq!(design.aside(), Aside::Exception);
    assert_eq!(
        (
            sentence.aside(),
            sentence.owner(),
            sentence.reason.as_deref()
        ),
        (Aside::Accept, None, Some("These modules must import it:"))
    );
    assert_eq!(Labelled::default().aside(), Aside::Accept);
}

/// An id is spelled in the native grammar, each once, never one that a later version keeps.
///
/// Scenario: `web_portal-Layers`, `admin_wizard-layers` twice and `layers`, each given; and `__` spelled.
///
/// Expected behavior:
/// - `web-portal-layers`, `admin-wizard-layers` and then `admin-wizard-layers-2`, and `layers-2`;
/// - `contract` for a text with no letter or digit.
#[test]
fn an_id_is_spelled_in_the_native_grammar_and_given_once() {
    let mut ids = Ids::default();
    let texts = [
        "web_portal-Layers",
        "admin_wizard-layers",
        "admin_wizard-layers",
        "layers",
    ];

    let given: Vec<String> = texts.into_iter().map(|text| ids.give(text)).collect();

    assert_eq!(
        given,
        [
            "web-portal-layers",
            "admin-wizard-layers",
            "admin-wizard-layers-2",
            "layers-2"
        ]
    );
    assert_eq!(spelled("__"), "contract");
}

/// A unit is named by the shortest run of its path's last parts that no other unit's run of as many parts is.
///
/// Scenario: units at `app/orders`, `lib/orders`, `app/billing` and `src/shop/web`.
///
/// Expected behavior:
/// - `app-orders` and `lib-orders`, which share their last part, and `billing` and `web`.
#[test]
fn a_unit_is_named_by_the_shortest_run_of_its_last_parts_that_tells_it_apart() {
    let paths = ["app/orders", "lib/orders", "app/billing", "src/shop/web"];
    let units: BTreeMap<String, Unit> = paths
        .into_iter()
        .map(|path| (path.to_owned(), Unit::default()))
        .collect();

    let named = names(&units);

    let named: Vec<(&str, &str)> = named
        .iter()
        .map(|(path, name)| (path.as_str(), name.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("app/billing", "billing"),
            ("app/orders", "app-orders"),
            ("lib/orders", "lib-orders"),
            ("src/shop/web", "web"),
        ]
    );
}
