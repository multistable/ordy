// SPDX-License-Identifier: MIT OR Apache-2.0
//! The migration's own readings: a label above an ignored import, and within its key alone, the ids that it spells, and the names of its units.

use std::collections::BTreeMap;

use super::drafts::{Match, Unit};
use super::homes::named;
use super::read::{Aside, Labelled, label, read};
use super::sets::{Ids, spelled};
use crate::given::Given;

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
/// - the design is an exception, and so are the sentence, with no owner and its words the reason, and no comment.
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
        (
            Aside::Exception,
            None,
            Some("These modules must import it:")
        )
    );
    assert_eq!(Labelled::default().aside(), Aside::Exception);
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

    let named = named(&units, &[]).units;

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

/// A unit's name is unique among every unit's, whatever the lengths of the runs that make them.
///
/// Scenario: units at `a`, `x/a`, `a-b/c`, `a/b/c` and `z/b/c`, whose runs `a`, `c`, `b-c` and `a-b-c` two or three of them give.
///
/// Expected behavior:
/// - `x-a` and `z-b-c`, each a run that no other unit gives;
/// - `a` and `a-b-c`, the whole runs, and `a-b-c-2` for the second unit whose whole run is taken.
#[test]
fn a_unit_s_name_is_unique_whatever_the_lengths_of_the_runs() {
    let paths = ["a", "x/a", "a-b/c", "a/b/c", "z/b/c"];
    let units: BTreeMap<String, Unit> = paths
        .into_iter()
        .map(|path| (path.to_owned(), Unit::default()))
        .collect();

    let named = named(&units, &[]).units;

    let named: Vec<(&str, &str)> = named
        .iter()
        .map(|(path, name)| (path.as_str(), name.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("a", "a"),
            ("a-b/c", "a-b-c"),
            ("a/b/c", "a-b-c-2"),
            ("x/a", "x-a"),
            ("z/b/c", "z-b-c"),
        ]
    );
}

/// A number that sets a unit's name apart never makes a name that another unit's path gives.
///
/// Scenario: units at `a-b/c`, `a/b/c` and `x/b/c`, whose runs `c`, `b-c` and `a-b-c` two or three of them give, and at `z/a-b-c-2`, which gives `a-b-c-2`.
///
/// Expected behavior:
/// - `a-b-c` for the first unit whose whole run is taken, and `a-b-c-3` for the second, since `a-b-c-2` is the run of `z/a-b-c-2`, which is named by it.
#[test]
fn a_numbered_name_is_never_a_run_that_a_path_gives() {
    let paths = ["a-b/c", "a/b/c", "x/b/c", "z/a-b-c-2"];
    let units: BTreeMap<String, Unit> = paths
        .into_iter()
        .map(|path| (path.to_owned(), Unit::default()))
        .collect();

    let named = named(&units, &[]).units;

    let named: Vec<&str> = named.values().map(String::as_str).collect();
    assert_eq!(named, ["a-b-c", "a-b-c-3", "x-b-c", "a-b-c-2"]);
}

/// A match's units are named by the shortest run of its path's named parts that no other match takes, and then by what each `*` stands for, and never as another unit's layers, which are units too.
///
/// Scenario: a match of `contexts/*`, its members `orders` and `billing`, beside units at `app/orders` and at `contexts`; and the same where the unit at `contexts` has a layer, `orders`.
///
/// Expected behavior:
/// - the match's units are `contexts/orders` and `contexts/billing`, and the units of tables of their own are `orders` and `contexts`;
/// - where `contexts` has the layer, which is a unit named `contexts/orders`, the names of the match's units open with `contexts-2`.
#[test]
fn a_match_is_named_by_its_folder_beside_the_folder_s_own_unit() {
    let tables = ["app/orders", "contexts"].map(|path| (path.to_owned(), Unit::default()));
    let units = BTreeMap::from(tables);
    let held = Match {
        top: "contexts".to_owned(),
        parts: vec!["*".to_owned()],
        members: ["contexts/billing", "contexts/orders"]
            .map(str::to_owned)
            .to_vec(),
        unit: Unit::default(),
    };
    let layers = Unit {
        layers: vec![(vec!["orders".to_owned()], false)],
        ..Unit::default()
    };
    let layered = BTreeMap::from([("contexts".to_owned(), layers)]);

    let names = named(&units, std::slice::from_ref(&held));
    let beside = named(&layered, std::slice::from_ref(&held));

    let of = |at: Option<usize>, path: &str| names.of((at, path), std::slice::from_ref(&held));
    assert_eq!(of(Some(0), "contexts/orders"), "contexts/orders");
    assert_eq!(of(Some(0), "contexts/billing"), "contexts/billing");
    assert_eq!(of(None, "app/orders"), "orders");
    assert_eq!(of(None, "contexts"), "contexts");
    assert_eq!(beside.prefixes, ["contexts-2"]);
}

/// A label holds for the ignored imports below it in its own key's value, never for another key's.
///
/// Scenario: a contract whose `source_modules` hold a comment labelled `debt:` above their module, and whose `ignore_imports` hold an import under no comment.
///
/// Expected behavior:
/// - the ignored import has no label, and so is an exception.
#[test]
fn a_label_holds_within_its_own_key_alone() {
    let file = "[importlinter]\nroot_package = app\n\n[importlinter:contract:c]\nname = C\ntype = forbidden\nsource_modules =\n    # debt: the gateway\n    app.a\nforbidden_modules =\n    app.b\nignore_imports =\n    app.a -> app.b\n";

    let read = read(&Given::Ini(file.to_owned()));

    let labels: Vec<(Option<String>, Aside)> = read
        .iter()
        .flat_map(|read| &read.contracts)
        .flat_map(|(_, notes)| &notes.ignores)
        .map(|(_, _, labelled)| (labelled.label.clone(), labelled.aside()))
        .collect();
    assert_eq!(labels, [(None, Aside::Exception)]);
}
