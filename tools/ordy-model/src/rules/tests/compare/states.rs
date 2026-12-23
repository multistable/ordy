// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's breaches against a base's: new or owed (section 7 of `docs/spec/rules.md`).

use crate::graph::Certainty::{Certain, Possible};
use crate::graph::Followed;
use crate::rules::{Breach, Forbids, Form, Rule, Side, State, Universe, compare};
use crate::selector::Selector;

use super::super::given::graph;
use super::super::given::of_files;

/// Returns each breach's certainty and state, in the order of the head's judgment.
fn states(compared: &[(Breach, State)]) -> Vec<(crate::graph::Certainty, State)> {
    compared
        .iter()
        .map(|(breach, state)| (breach.certainty, *state))
        .collect()
}

/// A head's breach is owed where the base has a breach of its identity in the same reading, whatever its chain short of a straight hop, and new otherwise.
///
/// Scenario: a forbid of `a` to `c` and `d`. The base has certain edges `a` to `b`, `b` to `e` and `e` to `c`, and a possible edge `b` to `d`: it owes `a` with `c` for certain and `a` with `d` possibly. A first head adds a certain edge `b` to `c`, which no file of the member leaves; a second makes `b` to `d` certain. Each head is compared with the base, and the first with itself.
///
/// Expected behavior:
/// - on the first head, `a` with `c` is certain and owed though its chain is now `a`, `b`, `c`, and `a` with `d` is possible and owed;
/// - on the second head, `a` with `c` is certain and owed, and `a` with `d` is certain and new, since the base has it as possible alone;
/// - the first head compared with itself owes both.
#[test]
fn a_head_s_breach_is_owed_by_its_identity_in_the_same_reading_and_new_otherwise() {
    let files = ["a", "b", "c", "d", "e"];
    let base = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "e", Certain),
            ("e", "c", Certain),
            ("b", "d", Possible),
        ],
        &[],
    );
    let shorter = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "e", Certain),
            ("e", "c", Certain),
            ("b", "c", Certain),
            ("b", "d", Possible),
        ],
        &[],
    );
    let surer = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "e", Certain),
            ("e", "c", Certain),
            ("b", "d", Certain),
        ],
        &[],
    );
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(&["c", "d"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let on_shorter = compare(&rule, &base, &shorter).unwrap();
    let on_surer = compare(&rule, &base, &surer).unwrap();
    let with_itself = compare(&rule, &shorter, &shorter).unwrap();

    assert_eq!(
        states(&on_shorter),
        [(Certain, State::Owed), (Possible, State::Owed)]
    );
    assert_eq!(
        on_shorter.first().map(|(breach, _)| &breach.proof),
        Some(&crate::rules::Proof::Chain(vec![
            "a".to_owned(),
            "b".to_owned(),
            "c".to_owned()
        ]))
    );
    assert_eq!(
        states(&on_surer),
        [(Certain, State::Owed), (Certain, State::New)]
    );
    assert_eq!(
        states(&with_itself),
        [(Certain, State::Owed), (Possible, State::Owed)]
    );
}

/// An upper side's breach is new where its count rises above the base's count, and owed where it does not, whichever files it counts.
///
/// Scenario: an upper side of 1, with no subject, on the reach of `a`. The base has a certain edge `a` to `b`, so its count holds 2 files. Three heads are compared with it: one with `a` to `b` and `b` to `c`, one with `a` to `c` alone, and one with no edge.
///
/// Expected behavior:
/// - the first head's breach, of 3 files, is new;
/// - the second's, of 2 files though not the same two, is owed;
/// - the third has no breach.
#[test]
fn an_upper_side_s_breach_is_new_where_its_count_rises_above_the_base_s() {
    let files = ["a", "b", "c"];
    let base = graph(&files, &[("a", "b", Certain)], &[]);
    let heads = [
        graph(&files, &[("a", "b", Certain), ("b", "c", Certain)], &[]),
        graph(&files, &[("a", "c", Certain)], &[]),
        graph(&files, &[], &[]),
    ];
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Bound {
            subject: None,
            count: Selector::reach(Selector::paths(&["a"])),
            side: Side::Upper,
            limit: 1,
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let compared = heads.map(|head| states(&compare(&rule, &base, &head).unwrap()));

    assert_eq!(
        compared,
        [
            vec![(Certain, State::New)],
            vec![(Certain, State::Owed)],
            Vec::new()
        ]
    );
}

/// An upper side's count is compared with the base's on the same reading: a possible breach whose strict count has not risen is owed, though the base's certain count was lower.
///
/// Scenario: an upper side of 1, with no subject, on the reach of `a`. The base has a certain edge `a` to `b` and a possible edge `a` to `c`: its lenient reading counts 2 files, and its strict reading 3. The head makes `a` to `b` possible: it has a possible breach alone, of 3 files on the strict reading.
///
/// Expected behavior:
/// - the head's one breach is possible, counts 3 files, and is owed, since the base's strict reading counts 3 too.
#[test]
fn an_upper_side_s_count_is_compared_with_the_base_s_on_the_same_reading() {
    let files = ["a", "b", "c"];
    let base = graph(&files, &[("a", "b", Certain), ("a", "c", Possible)], &[]);
    let head = graph(&files, &[("a", "b", Possible), ("a", "c", Possible)], &[]);
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Bound {
            subject: None,
            count: Selector::reach(Selector::paths(&["a"])),
            side: Side::Upper,
            limit: 1,
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };

    let compared = compare(&rule, &base, &head).unwrap();

    let counted =
        |(breach, state): &(Breach, State)| (breach.certainty, breach.proof.clone(), *state);
    let three = crate::rules::Proof::Over {
        count: 3,
        counted: vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
    };
    assert_eq!(
        compared.iter().map(counted).collect::<Vec<_>>(),
        [(Possible, three, State::Owed)]
    );
}
