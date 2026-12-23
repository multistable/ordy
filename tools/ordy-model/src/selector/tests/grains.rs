// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the two sorts of set, and of units and files (1.1, 1.3, 2.5, 2.6 and section 7 of `docs/spec/selector.md`).

use std::collections::BTreeSet;

use crate::graph::{Certainty, Edge, External, Graph, Loads, Means, Unit};
use crate::laws::{Implementation, Model};
use crate::selector::{Node, Selector, Set};

/// Returns a graph of two units, a unit of no file and a file in no unit:
/// `a/1.py` imports `b/1.py` and `httpx`.
fn graph() -> Graph {
    Graph::new(
        ["a/1.py", "a/2.py", "b/1.py", "free.py"]
            .map(str::to_owned)
            .to_vec(),
        vec![Edge::new("a/1.py", "b/1.py", Certainty::Certain)],
        vec![
            Unit::new("a", &["a/1.py", "a/2.py"]),
            Unit::new("b", &["b/1.py"]),
            Unit::new("bare", &[]),
        ],
    )
    .unwrap()
    .with_externals(vec![External {
        file: "a/1.py".to_owned(),
        package: "httpx".to_owned(),
        loads: Loads::AtImport,
        means: Means::Statement,
    }])
    .unwrap()
}

/// Returns the set that `selector` names.
fn set(selector: &Selector) -> Set {
    Model.set(&graph(), selector).unwrap()
}

/// Returns the set of units `names`.
fn units(names: &[&str]) -> Set {
    Set::Units(names.iter().map(|&name| name.to_owned()).collect())
}

/// Returns the set of files `paths`.
fn files(paths: &[&str]) -> Set {
    Set::of(&paths.iter().map(|&path| path.to_owned()).collect())
}

/// Returns the selector of `paths`.
fn paths(paths: &[&str]) -> Selector {
    Selector::paths(paths)
}

/// A unit is a set of that unit, and of two sets of units the three operators make sets of units.
///
/// Scenario: the unit `a`, one that the graph lacks, and the union, the intersection and the difference of sets of units are asked.
///
/// Expected behavior:
/// - `a` is the set of the unit `a`, and the unit that the graph lacks the set of no unit;
/// - the union of `a` and `b` holds both units, their intersection none, and the difference of every unit and `a` the other two, the unit with no file among them.
#[test]
fn a_unit_is_a_set_of_units_and_so_is_what_joins_two() {
    let a = || Selector::unit("a");
    let b = || Selector::unit("b");

    assert_eq!(set(&a()), units(&["a"]));
    assert_eq!(set(&Selector::unit("no")), units(&[]));
    assert_eq!(set(&Selector::union(a(), b())), units(&["a", "b"]));
    assert_eq!(set(&Selector::intersection(a(), b())), units(&[]));
    assert_eq!(
        set(&Selector::difference(Selector::unit("*"), a())),
        units(&["b", "bare"])
    );
}

/// Beside a set of files, a set of units stands for its files, whichever of the two comes first.
///
/// Scenario: each operator is given the unit `a` and a set of files, in both orders.
///
/// Expected behavior:
/// - each gives the set of files that the operator gives of `a`'s two files and the other set.
#[test]
fn beside_a_set_of_files_a_set_of_units_stands_for_its_files() {
    let a = || Selector::unit("a");
    let other = || paths(&["a/1.py", "free.py"]);

    assert_eq!(
        set(&Selector::union(a(), other())),
        files(&["a/1.py", "a/2.py", "free.py"])
    );
    assert_eq!(
        set(&Selector::union(other(), a())),
        files(&["a/1.py", "a/2.py", "free.py"])
    );
    assert_eq!(
        set(&Selector::intersection(a(), other())),
        files(&["a/1.py"])
    );
    assert_eq!(
        set(&Selector::intersection(other(), a())),
        files(&["a/1.py"])
    );
    assert_eq!(set(&Selector::difference(a(), other())), files(&["a/2.py"]));
    assert_eq!(
        set(&Selector::difference(other(), a())),
        files(&["free.py"])
    );
}

/// Given to an operator that asks for files, a set of units stands for its files.
///
/// Scenario: the reach, the dependents, the imports and the importers of a unit are asked.
///
/// Expected behavior:
/// - the reach of `a` holds its files, `b/1.py` and `httpx`, and its imports the last two;
/// - the dependents of `b` hold `b/1.py` and `a/1.py`, and its importers `a/1.py`.
#[test]
fn given_to_an_operator_that_asks_for_files_units_stand_for_their_files() {
    let with_httpx = |paths: &[&str]| {
        let mut nodes: BTreeSet<Node> = paths
            .iter()
            .map(|&path| Node::File(path.to_owned()))
            .collect();
        nodes.insert(Node::External("httpx".to_owned()));
        Set::Files(nodes)
    };

    assert_eq!(
        set(&Selector::reach(Selector::unit("a"))),
        with_httpx(&["a/1.py", "a/2.py", "b/1.py"])
    );
    assert_eq!(
        set(&Selector::imports(Selector::unit("a"))),
        with_httpx(&["b/1.py"])
    );
    assert_eq!(
        set(&Selector::dependents(Selector::unit("b"))),
        files(&["a/1.py", "b/1.py"])
    );
    assert_eq!(
        set(&Selector::importers(Selector::unit("b"))),
        files(&["a/1.py"])
    );
}

/// Units names the units that hold a file of a set, and files the files of a set.
///
/// Scenario: the units of sets of files, of a package and of a set of units, and the files of a set of units and of a set of files with a package, are asked.
///
/// Expected behavior:
/// - the units of `a/2.py` and `free.py` are `a`, and those of `free.py` and of `httpx` are none;
/// - the units of every unit are every unit, the one with no file among them;
/// - the files of `a` and `bare` are `a`'s two, and those of the imports of `a`, `b/1.py` and no package;
/// - the units of the files of every unit are `a` and `b`, and the files of the units of `a/1.py` hold `a/2.py` too.
#[test]
fn units_names_the_units_that_hold_a_file_and_files_the_files() {
    let units_of = |part| set(&Selector::units_of(part));
    let files_of = |part| set(&Selector::files_of(part));
    let every = || Selector::unit("*");

    assert_eq!(units_of(paths(&["a/2.py", "free.py"])), units(&["a"]));
    assert_eq!(units_of(paths(&["free.py"])), units(&[]));
    assert_eq!(units_of(Selector::external("httpx")), units(&[]));
    assert_eq!(units_of(every()), units(&["a", "b", "bare"]));
    assert_eq!(
        files_of(Selector::union(Selector::unit("a"), Selector::unit("bare"))),
        files(&["a/1.py", "a/2.py"])
    );
    assert_eq!(
        files_of(Selector::imports(Selector::unit("a"))),
        files(&["b/1.py"])
    );
    assert_eq!(units_of(Selector::files_of(every())), units(&["a", "b"]));
    assert_eq!(
        files_of(Selector::units_of(paths(&["a/1.py"]))),
        files(&["a/1.py", "a/2.py"])
    );
}

/// The units of a set, met with a set of units, are some of them.
///
/// Scenario: the units of the reach of `a/1.py` are intersected with the unit `b`.
///
/// Expected behavior:
/// - the set is the set of the unit `b`, not its files.
#[test]
fn the_units_of_a_set_met_with_units_are_units() {
    let reached = Selector::units_of(Selector::reach(paths(&["a/1.py"])));

    assert_eq!(
        set(&Selector::intersection(reached, Selector::unit("b"))),
        units(&["b"])
    );
}
