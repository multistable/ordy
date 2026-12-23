// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid's breach that the base owes, made new where the head has a straight hop of it that the base does not hold (7.17 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Declared, External, Files, Graph, Loads, Means, Missing};
use crate::rules::{Compared, Forbids, Form, Moves, Rule, State, Step, Universe, compared};
use crate::selector::{Node, Selector};
use Certainty::{Certain, Possible};

use super::super::given::{graph, of_files, of_units};
use super::paid::{forbid, step, told};

/// Returns the cause of each breach of `compared`'s head, in its order.
fn causes(compared: &Compared) -> Vec<Vec<Step>> {
    compared
        .head
        .iter()
        .map(|stated| stated.cause.clone())
        .collect()
}

/// Returns a forbid of the units that hold `from` to `to`, on what its
/// members reach or, by `forbids`, name.
fn of_the_units(from: &[&str], to: Selector, forbids: Forbids) -> Rule {
    Rule {
        form: Form::Forbid {
            subject: of_units(from),
            to,
            forbids,
            avoiding: None,
            granted: Vec::new(),
        },
        ..forbid(&[], Selector::paths(&[]))
    }
}

/// An import that a head adds from a forbid's member straight into a file that the member already reached through other files makes its owed breach new, with that import as its cause.
///
/// Scenario: a forbid of `a` to `c`. The base has certain edges `a` to `b` and `b` to `c`, so it owes `a` with `c`. The head adds a certain edge `a` to `c`; it is compared with the base, and with itself.
///
/// Expected behavior:
/// - against the base, `a` with `c` is certain and new, its cause the one hop `a` to `c`, and nothing is paid;
/// - against itself, it is owed, with no cause.
#[test]
fn a_straight_import_into_what_an_owed_breach_reaches_makes_it_new() {
    let files = ["a", "b", "c"];
    let base = graph(&files, &[("a", "b", Certain), ("b", "c", Certain)], &[]);
    let head = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("a", "c", Certain),
        ],
        &[],
    );
    let rule = forbid(&["a"], Selector::paths(&["c"]));

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();
    let itself = compared(&rule, &head, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&against),
        (vec![("c".to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(causes(&against), [vec![step("a", "c")]]);
    assert_eq!(
        told(&itself),
        (vec![("c".to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(causes(&itself), [Vec::<Step>::new()]);
}

/// A second file of a unit that imports what another file of the unit already imports makes the unit's owed breach new, its cause the new import, whichever file's path comes first; a head that adds nothing leaves it owed.
///
/// Scenario: a forbid of the units that hold `u/b` and `u/c` to `t`, the unit `u` holding both. The base has a certain edge `u/c` to `t`. A first head adds `u/b` to `t`, whose path comes before `u/c`'s; a second keeps the base's edges.
///
/// Expected behavior:
/// - against the first head, `u` with `t` is new, its cause `u/b` to `t`;
/// - against the second, it is owed.
#[test]
fn a_second_file_of_a_unit_importing_what_the_unit_already_imports_makes_its_breach_new() {
    let files = ["u/b", "u/c", "t"];
    let units: &[(&str, &[&str])] = &[("u", &["u/b", "u/c"])];
    let base = graph(&files, &[("u/c", "t", Certain)], units);
    let head = graph(
        &files,
        &[("u/c", "t", Certain), ("u/b", "t", Certain)],
        units,
    );
    let rule = of_the_units(&["u/b", "u/c"], Selector::paths(&["t"]), Forbids::Reaching);

    let added = compared(&rule, &base, &head, &Moves::default()).unwrap();
    let kept = compared(&rule, &base, &base, &Moves::default()).unwrap();

    assert_eq!(
        told(&added),
        (vec![("t".to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(causes(&added), [vec![step("u/b", "t")]]);
    assert_eq!(
        told(&kept),
        (vec![("t".to_owned(), Certain, State::Owed)], vec![])
    );
}

/// A change that swaps one straight import into the second set for another, into a file that the member reached through the first, makes the second's breach new and pays the first's.
///
/// Scenario: a forbid of `a` to `x` and `y`. The base has certain edges `a` to `x` and `x` to `y`, so it owes `a` with `x` and with `y`. The head drops `a` to `x` and adds `a` to `y`.
///
/// Expected behavior:
/// - the head's one breach, `a` with `y`, is certain and new, its cause `a` to `y`;
/// - the base's `a` with `x` is paid as certain.
#[test]
fn a_swap_of_one_straight_import_for_another_already_reached_is_new() {
    let files = ["a", "x", "y"];
    let base = graph(&files, &[("a", "x", Certain), ("x", "y", Certain)], &[]);
    let head = graph(&files, &[("a", "y", Certain), ("x", "y", Certain)], &[]);
    let rule = forbid(&["a"], Selector::paths(&["x", "y"]));

    let swapped = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&swapped),
        (
            vec![("y".to_owned(), Certain, State::New)],
            vec![("x".to_owned(), Certain)]
        )
    );
    assert_eq!(causes(&swapped), [vec![step("a", "y")]]);
}

/// A member that holds the file that its breach reaches has no straight hop: an import that the change adds between two of its files leaves the breach owed.
///
/// Scenario: a forbid of the units that hold `u/a` and `u/x` to `u/x`, the unit `u` holding both. The base has no edge; the head adds a certain edge `u/a` to `u/x`.
///
/// Expected behavior:
/// - `u` with `u/x` is certain and owed, with no cause.
#[test]
fn a_member_that_holds_what_it_reaches_has_no_straight_hop() {
    let files = ["u/a", "u/x"];
    let units: &[(&str, &[&str])] = &[("u", &["u/a", "u/x"])];
    let base = graph(&files, &[], units);
    let head = graph(&files, &[("u/a", "u/x", Certain)], units);
    let rule = of_the_units(
        &["u/a", "u/x"],
        Selector::paths(&["u/x"]),
        Forbids::Reaching,
    );

    let within = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&within),
        (vec![("u/x".to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(causes(&within), [Vec::<Step>::new()]);
}

/// An acyclic rule's breach is compared by its identity alone: an import that the change adds straight between its two members leaves it owed.
///
/// Scenario: an acyclic rule of `a` and `b`. The base has certain edges `a` to `c`, `c` to `b` and `b` to `a`, so it owes `a` with `b`. The head adds a certain edge `a` to `b`.
///
/// Expected behavior:
/// - `a` with `b` is certain and owed, with no cause.
#[test]
fn an_acyclic_rule_s_breach_stays_owed_where_an_import_joins_its_members_straight() {
    let files = ["a", "b", "c"];
    let edges = [
        ("a", "c", Certain),
        ("c", "b", Certain),
        ("b", "a", Certain),
    ];
    let base = graph(&files, &edges, &[]);
    let mut more = edges.to_vec();
    more.push(("a", "b", Certain));
    let head = graph(&files, &more, &[]);
    let rule = Rule {
        form: Form::Acyclic {
            subject: of_files(&["a", "b"]),
            avoiding: None,
        },
        ..forbid(&[], Selector::paths(&[]))
    };

    let joined = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        joined
            .head
            .iter()
            .map(|stated| (stated.breach.certainty, stated.state, stated.cause.len()))
            .collect::<Vec<_>>(),
        [(Certain, State::Owed, 0)]
    );
}

/// Returns `graph` with each of `externals`, a file and a package, named at import.
fn naming(graph: Graph, externals: &[(&str, &str)]) -> Graph {
    graph
        .with_externals(
            externals
                .iter()
                .map(|&(file, package)| External {
                    file: file.to_owned(),
                    package: package.to_owned(),
                    loads: Loads::AtImport,
                    means: Means::Statement,
                })
                .collect(),
        )
        .unwrap()
}

/// Returns `graph` with each of `missing`, a file and a name, written at import and certain, every file with a module name.
fn writing(graph: Graph, missing: &[(&str, &str)]) -> Graph {
    let named: Files = graph.files().iter().cloned().collect();
    graph
        .with_missing(
            missing
                .iter()
                .map(|&(file, name)| Missing {
                    file: file.to_owned(),
                    name: name.to_owned(),
                    loads: Loads::AtImport,
                    caught: false,
                    in_a_module: false,
                    installed: false,
                    declared: Declared::Nothing,
                    certainty: Certain,
                })
                .collect(),
            named,
        )
        .unwrap()
}

/// A straight hop into an external package, or into a missing name, makes an owed breach new as a straight hop into a file does.
///
/// Scenario: first, a forbid of `a` to the package `requests`: the base has a certain edge `a` to `b` and `b` names `requests`; the head names `requests` from `a` too. Second, a forbid with `direct = true` of the units that hold `u/b` and `u/c` to every missing name, the unit `u` holding both: the base's `u/c` writes the missing name `gone`, and the head's `u/b` writes it too.
///
/// Expected behavior:
/// - against the first head, `a` with `requests` is new, its cause the hop from `a` into the package;
/// - against the second, `u` with `gone` is new, its cause the hop from `u/b` into the name.
#[test]
fn a_straight_hop_into_a_package_or_a_missing_name_makes_an_owed_breach_new() {
    let files = ["a", "b"];
    let edges = [("a", "b", Certain)];
    let base = naming(graph(&files, &edges, &[]), &[("b", "requests")]);
    let head = naming(
        graph(&files, &edges, &[]),
        &[("b", "requests"), ("a", "requests")],
    );
    let packaged = forbid(&["a"], Selector::external("requests"));
    let units: &[(&str, &[&str])] = &[("u", &["u/b", "u/c"])];
    let named = ["u/b", "u/c"];
    let old = writing(graph(&named, &[], units), &[("u/c", "gone")]);
    let new = writing(
        graph(&named, &[], units),
        &[("u/c", "gone"), ("u/b", "gone")],
    );
    let missing = of_the_units(&named, Selector::missing(None), Forbids::Naming);

    let into_package = compared(&packaged, &base, &head, &Moves::default()).unwrap();
    let into_name = compared(&missing, &old, &new, &Moves::default()).unwrap();

    assert_eq!(
        told(&into_package),
        (vec![("requests".to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(
        causes(&into_package),
        [vec![Step {
            from: "a".to_owned(),
            to: Node::External("requests".to_owned()),
        }]]
    );
    assert_eq!(
        told(&into_name),
        (vec![("gone".to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(
        causes(&into_name),
        [vec![Step {
            from: "u/b".to_owned(),
            to: Node::Missing("gone".to_owned()),
        }]]
    );
}

/// A straight hop that the base holds through the pairing of files leaves the breach owed, and one certain on the head that the base holds as possible alone makes a certain breach new.
///
/// Scenario: first, a forbid of the units that hold `u/b` and `u/c` to `t`, the unit `u` holding `u/b` and `u/c` on the base and `u/b` and `u/d` on the head: the base has a certain edge `u/c` to `t`, the head `u/d` to `t`, and `u/c` is moved to `u/d`. Second, a forbid of `a` to `c`: the base has certain edges `a` to `b` and `b` to `c` and a possible edge `a` to `c`, and the head makes `a` to `c` certain.
///
/// Expected behavior:
/// - against the first head, `u` with `t` is owed, the edge held across the move;
/// - against the second, `a` with `c` is certain and new, its cause `a` to `c`, which the base's certain graph does not hold.
#[test]
fn a_hop_held_across_a_move_stays_owed_and_one_held_as_possible_alone_is_new() {
    let rule = of_the_units(
        &["u/b", "u/c", "u/d"],
        Selector::paths(&["t"]),
        Forbids::Reaching,
    );
    let base = graph(
        &["u/b", "u/c", "t"],
        &[("u/c", "t", Certain)],
        &[("u", &["u/b", "u/c"])],
    );
    let head = graph(
        &["u/b", "u/d", "t"],
        &[("u/d", "t", Certain)],
        &[("u", &["u/b", "u/d"])],
    );
    let files = ["a", "b", "c"];
    let old = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("a", "c", Possible),
        ],
        &[],
    );
    let new = graph(
        &files,
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("a", "c", Certain),
        ],
        &[],
    );

    let moved = compared(&rule, &base, &head, &Moves::of(&[("u/c", "u/d")])).unwrap();
    let surer = compared(
        &forbid(&["a"], Selector::paths(&["c"])),
        &old,
        &new,
        &Moves::default(),
    )
    .unwrap();

    assert_eq!(
        told(&moved),
        (vec![("t".to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(
        told(&surer),
        (vec![("c".to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(causes(&surer), [vec![step("a", "c")]]);
}

/// A forbid with `direct = true` at the grain of files has no owed breach that a straight hop makes new: the base owes it by that hop.
///
/// Scenario: a forbid with `direct = true` of `a` to `c`. The base has a certain edge `a` to `c`; the head keeps it and adds a certain edge `a` to `b`.
///
/// Expected behavior:
/// - `a` with `c` is certain and owed, with no cause.
#[test]
fn a_direct_forbid_of_files_owes_what_its_base_owes() {
    let files = ["a", "b", "c"];
    let base = graph(&files, &[("a", "c", Certain)], &[]);
    let head = graph(&files, &[("a", "c", Certain), ("a", "b", Certain)], &[]);
    let rule = Rule {
        form: Form::Forbid {
            subject: of_files(&["a"]),
            to: Selector::paths(&["c"]),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        universe: Universe::Sources,
        ..forbid(&[], Selector::paths(&[]))
    };

    let kept = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&kept),
        (vec![("c".to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(causes(&kept), [Vec::<Step>::new()]);
}
