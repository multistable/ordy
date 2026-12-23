// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs compared across the moves of a change: which moves pair files, and each breach compared by its identity named in the other graph's paths (7.11 and 7.12 of `docs/spec/rules.md`).

use crate::graph::Certainty::Certain;
use crate::graph::{Declared, File, Followed, Graph, Kind, Loads, Missing, Point, Unit};
use crate::rules::{
    Compared, Forbids, Form, Grain, Identity, Member, Moves, Rule, State, Subject, Universe,
    compared, moved,
};
use crate::selector::{Node, Selector};

use super::super::given::{files, graph, of_files};

/// Returns each breach of the head of `compared` by its identity, with its
/// state, and each paid breach by its identity.
fn told(compared: &Compared) -> (Vec<(Identity, State)>, Vec<Identity>) {
    (
        compared
            .head
            .iter()
            .map(|stated| (stated.breach.identity.clone(), stated.state))
            .collect(),
        compared
            .paid
            .iter()
            .map(|breach| breach.identity.clone())
            .collect(),
    )
}

/// Returns the acyclic rule of the files `paths`.
fn acyclic(paths: &[&str]) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: Selector::paths(paths),
                grain: Grain::Files,
            },
            avoiding: None,
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    }
}

/// Returns the acyclic breach of the files `first` and `second`.
fn pair(first: &str, second: &str) -> Identity {
    Identity::Acyclic {
        rule: "rule".to_owned(),
        first: Member::File(first.to_owned()),
        second: Member::File(second.to_owned()),
    }
}

/// A move pairs a file of the base with a file of the head where each graph holds one of its paths alone and no other move names either.
///
/// Scenario: a base of `keep.py`, `one.py`, `two.py` and `vendor/web.py`, and a head of `_vendor/web.py`, `keep.py`, `left.py` and `new.py`, paired across five moves: `vendor/web.py` to `_vendor/web.py`; `keep.py`, which both hold, to `new.py`; `one.py` and `two.py` both to `left.py`; and `gone.py`, which the base does not hold, to `nowhere.py`. The pairing is asked of each path, and asked again with the moves in the other order.
///
/// Expected behavior:
/// - `vendor/web.py` is paired with `_vendor/web.py`, both ways, and `keep.py` with itself;
/// - `one.py`, `two.py`, `left.py` and `new.py` are paired with none;
/// - the moves in the other order pair the same.
#[test]
fn a_move_pairs_a_file_that_each_graph_holds_at_one_of_its_paths_alone() {
    let base = graph(&["keep.py", "one.py", "two.py", "vendor/web.py"], &[], &[]);
    let head = graph(
        &["_vendor/web.py", "keep.py", "left.py", "new.py"],
        &[],
        &[],
    );
    let given = [
        ("vendor/web.py", "_vendor/web.py"),
        ("keep.py", "new.py"),
        ("one.py", "left.py"),
        ("two.py", "left.py"),
        ("gone.py", "nowhere.py"),
    ];
    let mut reversed = given;
    reversed.reverse();

    let paired = moved(&base, &head, &Moves::of(&given));
    let otherwise = moved(&base, &head, &Moves::of(&reversed));

    assert_eq!(
        (paired.head("vendor/web.py"), paired.base("_vendor/web.py")),
        (Some("_vendor/web.py"), Some("vendor/web.py"))
    );
    assert_eq!(
        (paired.head("keep.py"), paired.base("keep.py")),
        (Some("keep.py"), Some("keep.py"))
    );
    assert_eq!(
        [
            paired.head("one.py"),
            paired.head("two.py"),
            paired.base("left.py"),
            paired.base("new.py")
        ],
        [None, None, None, None]
    );
    assert_eq!(otherwise, paired);
}

/// A forbid's breach whose file reached moved is owed across the move, and new with none.
///
/// Scenario: a forbid of `app/views.py` to `lib/db.py` and `lib/store.py`; a base where `app/views.py` loads `lib/db.py`, and a head where the file is `lib/store.py`. The head is compared with the base across the move from `lib/db.py` to `lib/store.py`, and with no move.
///
/// Expected behavior:
/// - across the move, the head's breach of `app/views.py` with `lib/store.py` is owed, and nothing is paid;
/// - with no move, it is new, and the base's breach with `lib/db.py` is paid.
#[test]
fn a_forbid_s_breach_whose_file_reached_moved_is_owed_across_the_move() {
    let base = graph(
        &["app/views.py", "lib/db.py"],
        &[("app/views.py", "lib/db.py", Certain)],
        &[],
    );
    let head = graph(
        &["app/views.py", "lib/store.py"],
        &[("app/views.py", "lib/store.py", Certain)],
        &[],
    );
    let rule = Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["app/views.py"]),
            to: Selector::paths(&["lib/db.py", "lib/store.py"]),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    };
    let reaching = |file: &str| Identity::Forbid {
        rule: "rule".to_owned(),
        member: Member::File("app/views.py".to_owned()),
        reached: Node::File(file.to_owned()),
    };

    let across = compared(
        &rule,
        &base,
        &head,
        &Moves::of(&[("lib/db.py", "lib/store.py")]),
    )
    .unwrap();
    let apart = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&across),
        (vec![(reaching("lib/store.py"), State::Owed)], vec![])
    );
    assert_eq!(
        told(&apart),
        (
            vec![(reaching("lib/store.py"), State::New)],
            vec![reaching("lib/db.py")]
        )
    );
}

/// An acyclic pair is compared across a move by its members' names in the other graph, in their new order.
///
/// Scenario: an acyclic rule of `a.py`, `b.py` and `c.py`; a base where `b.py` and `c.py` load each other, and a head where `c.py` is `a.py`, so that the pair, `b.py` first in the base, is `a.py` first in the head. The head is compared with the base across the move from `c.py` to `a.py`, and with no move.
///
/// Expected behavior:
/// - across the move, the head's pair of `a.py` and `b.py` is owed, and nothing is paid;
/// - with no move, it is new, and the base's pair of `b.py` and `c.py` is paid.
#[test]
fn an_acyclic_pair_is_compared_across_a_move_by_its_members_in_their_new_order() {
    let base = graph(
        &["b.py", "c.py"],
        &[("b.py", "c.py", Certain), ("c.py", "b.py", Certain)],
        &[],
    );
    let head = graph(
        &["a.py", "b.py"],
        &[("a.py", "b.py", Certain), ("b.py", "a.py", Certain)],
        &[],
    );
    let rule = acyclic(&["a.py", "b.py", "c.py"]);

    let across = compared(&rule, &base, &head, &Moves::of(&[("c.py", "a.py")])).unwrap();
    let apart = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&across),
        (vec![(pair("a.py", "b.py"), State::Owed)], vec![])
    );
    assert_eq!(
        told(&apart),
        (
            vec![(pair("a.py", "b.py"), State::New)],
            vec![pair("b.py", "c.py")]
        )
    );
}

/// A new breach's cause across a move is the hops whose edges the base holds between no files paired with theirs.
///
/// Scenario: an acyclic rule of every file named; a base where `pkg/a.py` loads `pkg/b.py`, and a head where `pkg/b.py` is `pkg/c.py`, `pkg/a.py` loads it and it loads `pkg/a.py` back. The head is compared with the base across the move from `pkg/b.py` to `pkg/c.py`.
///
/// Expected behavior:
/// - the head's pair of `pkg/a.py` and `pkg/c.py` is new;
/// - its cause is the one hop from `pkg/c.py` to `pkg/a.py`: the base holds the edge from `pkg/a.py` to `pkg/b.py`, which the move pairs with the other hop.
#[test]
fn a_new_breach_s_cause_across_a_move_is_the_hops_that_the_base_does_not_hold() {
    let base = graph(
        &["pkg/a.py", "pkg/b.py"],
        &[("pkg/a.py", "pkg/b.py", Certain)],
        &[],
    );
    let head = graph(
        &["pkg/a.py", "pkg/c.py"],
        &[
            ("pkg/a.py", "pkg/c.py", Certain),
            ("pkg/c.py", "pkg/a.py", Certain),
        ],
        &[],
    );
    let rule = acyclic(&["pkg/a.py", "pkg/b.py", "pkg/c.py"]);

    let across = compared(&rule, &base, &head, &Moves::of(&[("pkg/b.py", "pkg/c.py")])).unwrap();

    let stated = across.head.first().unwrap();
    assert_eq!(
        (stated.breach.identity.clone(), stated.state),
        (pair("pkg/a.py", "pkg/c.py"), State::New)
    );
    assert_eq!(
        stated
            .cause
            .iter()
            .map(|step| (step.from.clone(), step.to.clone()))
            .collect::<Vec<_>>(),
        [("pkg/c.py".to_owned(), Node::File("pkg/a.py".to_owned()))]
    );
}

/// A hop from a file moved is held by the base's edge from the file paired with it.
///
/// Scenario: an acyclic rule of every file named; a base where `pkg/b.py` loads `pkg/a.py`, and a head where `pkg/b.py` is `pkg/c.py`, which loads `pkg/a.py`, and `pkg/a.py` loads it back. The head is compared with the base across the move from `pkg/b.py` to `pkg/c.py`.
///
/// Expected behavior:
/// - the head's pair of `pkg/a.py` and `pkg/c.py` is new;
/// - its cause is the one hop from `pkg/a.py` to `pkg/c.py`: the base holds the edge from `pkg/b.py` to `pkg/a.py`, which the move pairs with the hop from `pkg/c.py`.
#[test]
fn a_hop_from_a_file_moved_is_held_by_the_base_s_edge_from_the_file_paired_with_it() {
    let base = graph(
        &["pkg/a.py", "pkg/b.py"],
        &[("pkg/b.py", "pkg/a.py", Certain)],
        &[],
    );
    let head = graph(
        &["pkg/a.py", "pkg/c.py"],
        &[
            ("pkg/a.py", "pkg/c.py", Certain),
            ("pkg/c.py", "pkg/a.py", Certain),
        ],
        &[],
    );
    let rule = acyclic(&["pkg/a.py", "pkg/b.py", "pkg/c.py"]);

    let across = compared(&rule, &base, &head, &Moves::of(&[("pkg/b.py", "pkg/c.py")])).unwrap();

    let stated = across.head.first().unwrap();
    assert_eq!(
        (stated.breach.identity.clone(), stated.state),
        (pair("pkg/a.py", "pkg/c.py"), State::New)
    );
    assert_eq!(
        stated
            .cause
            .iter()
            .map(|step| (step.from.clone(), step.to.clone()))
            .collect::<Vec<_>>(),
        [("pkg/a.py".to_owned(), Node::File("pkg/c.py".to_owned()))]
    );
}

/// Returns a graph of the source file `file` alone, in the unit `unit`,
/// which writes the missing name `six.moves.urllib` at import.
fn writing(file: &str, unit: &str) -> Graph {
    Graph::new(files(&[file]), Vec::new(), vec![Unit::new(unit, &[file])])
        .and_then(|graph| {
            graph.with_missing(
                vec![Missing {
                    file: file.to_owned(),
                    name: "six.moves.urllib".to_owned(),
                    loads: Loads::AtImport,
                    caught: false,
                    in_a_module: false,
                    installed: false,
                    declared: Declared::Nothing,
                    certainty: Certain,
                }],
                files(&[file]).into_iter().collect(),
            )
        })
        .unwrap()
}

/// Returns the forbid of the source files, at `grain`, that says
/// `direct = true` into `missing:`, up to `mentioned`.
fn written(grain: Grain) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::kind(Kind::Source),
                grain,
            },
            to: Selector::missing(None),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::Mentioned),
        universe: Universe::Sources,
    }
}

/// Returns the breach identity of the forbid of [`written`] by `member` of
/// the missing name `six.moves.urllib`.
fn writes(member: Member) -> Identity {
    Identity::Forbid {
        rule: "rule".to_owned(),
        member,
        reached: Node::Missing("six.moves.urllib".to_owned()),
    }
}

/// A forbid's breach of a missing name whose file moved is owed across the move, the name as it is written.
///
/// Scenario: the source files are forbidden, with `direct = true`, to write `missing:`; a base where `pip/download.py` writes the missing name `six.moves.urllib` at import, and a head where the file is `src/pip/_internal/download.py`, which writes it too. The head is compared with the base across the move from the one path to the other, and with no move.
///
/// Expected behavior:
/// - across the move, the head's breach of `src/pip/_internal/download.py` with `six.moves.urllib` is owed, and nothing is paid;
/// - with no move, it is new, and the base's breach of `pip/download.py` is paid.
#[test]
fn a_missing_name_s_breach_whose_file_moved_is_owed_across_the_move() {
    let (old, new) = ("pip/download.py", "src/pip/_internal/download.py");
    let (base, head) = (writing(old, "pip"), writing(new, "pip"));
    let rule = written(Grain::Files);
    let of = |file: &str| writes(Member::File(file.to_owned()));

    let across = compared(&rule, &base, &head, &Moves::of(&[(old, new)])).unwrap();
    let apart = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(told(&across), (vec![(of(new), State::Owed)], vec![]));
    assert_eq!(told(&apart), (vec![(of(new), State::New)], vec![of(old)]));
}

/// A hop into a missing name from a file that moved is held by the base's file paired with it, which writes the same name.
///
/// Scenario: the source files, at the grain of units, are forbidden with `direct = true` to write `missing:`; a base where `old/net.py`, in the unit `old`, writes `six.moves.urllib` at import, and a head where the file is `new/net.py`, in the unit `new`, which writes it too. The head is compared with the base across the move from the one path to the other, and with no move.
///
/// Expected behavior:
/// - the breach of `new` with `six.moves.urllib` is new either way, by its member, and the breach of `old` is paid;
/// - across the move it has no cause, since the base's `old/net.py` writes the same name; with no move, its cause is the hop from `new/net.py` into the name.
#[test]
fn a_hop_into_a_missing_name_from_a_file_moved_is_held_by_the_file_paired_with_it() {
    let (old, new) = ("old/net.py", "new/net.py");
    let (base, head) = (writing(old, "old"), writing(new, "new"));
    let rule = written(Grain::Units);
    let of = |unit: &str| writes(Member::Unit(unit.to_owned()));
    let caused = |compared: &Compared| -> Vec<(File, Node)> {
        compared
            .head
            .iter()
            .flat_map(|stated| &stated.cause)
            .map(|step| (step.from.clone(), step.to.clone()))
            .collect()
    };

    let across = compared(&rule, &base, &head, &Moves::of(&[(old, new)])).unwrap();
    let apart = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&across),
        (vec![(of("new"), State::New)], vec![of("old")])
    );
    assert_eq!(told(&apart), told(&across));
    assert_eq!(caused(&across), []);
    assert_eq!(
        caused(&apart),
        [(new.to_owned(), Node::Missing("six.moves.urllib".to_owned()))]
    );
}
