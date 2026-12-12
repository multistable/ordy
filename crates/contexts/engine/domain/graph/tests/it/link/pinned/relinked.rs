// SPDX-License-Identifier: MIT OR Apache-2.0
//! Relinking held equal to linking on the pin's inputs, whose census
//! reaches every mechanism that linking reads: each file of each input,
//! relinked with a few others alone, has what the input linked whole
//! gives it. The inputs are held in six parts, each its own test, every
//! sixth input in each, so that each test takes a sixth of the time.

use std::collections::{BTreeMap, BTreeSet};

use facts::Facts;
use ordy_graph::{
    BASEDIR, CONFTEST, Codebase, DECLARED, DISCOVERY, Graph, Head, Kind, STRING, Snapshot,
    UnresolvedCall, Written as File, kind, link,
};

use super::super::relink::{relinked, rows};
use super::{Input, inputs};

/// How many files of an input are relinked at a time.
const FOUR: usize = 4;

/// How many parts the inputs are held in.
const PARTS: usize = 6;

/// How many files each part relinks at least.
const MOST: usize = 3_000;

/// Returns the files of `input`, each its path, its kind and its facts.
fn files_of(input: &Input) -> Vec<(&str, Kind, &Facts)> {
    input
        .paths
        .iter()
        .zip(&input.facts)
        .map(|(path, facts)| (path.as_str(), kind(path), facts))
        .collect()
}

/// Returns `input` linked whole and frozen, with the roots found and the
/// calls whose names their files do not work out; none
/// where its roots are not found, or it does not link or freeze.
fn whole(input: &Input) -> Option<(ordy_graph::Found, Snapshot, Vec<UnresolvedCall>)> {
    let found = input.found().ok()?;
    let files = files_of(input);
    let written = files.iter().map(|(path, kind, facts)| File {
        path,
        kind: *kind,
        facts,
    });
    let codebase = Codebase {
        files: written.collect(),
        found: &found,
        lazy: input.lazy,
    };
    let built = link(&codebase).ok()?;
    let calls = built.unresolved_calls();
    let snapshot = built.freeze().ok()?;
    Some((found, snapshot, calls))
}

/// Returns, of the part `part` of the pin's inputs, each sixth input from
/// the one at `part`, each file relinked four at a time in the order of
/// their paths: how many were relinked, and a line for each group that
/// came to no end and for each file whose rows are not those that the
/// input linked whole gives it.
fn part(part: usize) -> (usize, Vec<String>) {
    let (mut relinked_files, mut differing) = (0, Vec::new());
    for (at, input) in inputs().iter().enumerate().skip(part).step_by(PARTS) {
        let Some((found, snapshot, calls)) = whole(input) else {
            continue;
        };
        let whole: Graph<'_, Head> = Graph::of(&snapshot);
        let files = files_of(input);
        let paths: BTreeSet<&str> = files.iter().map(|(path, _, _)| *path).collect();
        let paths: Vec<&str> = paths.into_iter().collect();
        for group in paths.chunks(FOUR) {
            let linked: BTreeSet<&str> = group.iter().copied().collect();
            let gave = match relinked(&files, &found, input.lazy, &linked) {
                Ok(gave) => gave,
                Err(why) => {
                    differing.push(format!("input {at}, {group:?}: {why}"));
                    continue;
                }
            };
            for path in group {
                let expected = rows(&whole, &calls, path);
                if gave.rows.get(*path) != Some(&expected) {
                    let got = gave.rows.get(*path);
                    differing.push(format!(
                        "input {at}, `{path}`: {got:?} against {expected:?}"
                    ));
                }
                relinked_files += 1;
            }
        }
    }
    (relinked_files, differing)
}

/// The files of the first part of the pin's inputs, relinked four at a time, have what linking each whole input gives them.
///
/// Scenario: every sixth input of the pin, from the first, whose roots are found, as the pin finds them, and that links and freezes is linked whole; then its files are relinked four at a time, in the order of their paths, first with their own facts and then with the facts of each file that a round wanted, every other file given facts that say nothing.
///
/// Expected behavior:
/// - each relinking comes to a round that wants no file, each round before it wanting a file not yet read;
/// - each file has the module name, the edges, the edges into external packages and the missing imports, each with all that the graph keeps of it, and the unresolved calls, that the input linked whole gives it;
/// - the part relinks at least 3,000 files.
#[test]
fn the_first_sixth_of_the_pins_inputs_relinked_has_what_linking_each_whole_gives_it() {
    let (relinked, differing) = part(0);

    assert_eq!(differing, Vec::<String>::new());
    assert!(relinked >= MOST, "files relinked: {relinked}");
}

/// The files of the second part of the pin's inputs, relinked four at a time, have what linking each whole input gives them.
///
/// Scenario: as the first part's test, on every sixth input of the pin from the second.
///
/// Expected behavior:
/// - as the first part's test says.
#[test]
fn the_second_sixth_of_the_pins_inputs_relinked_has_what_linking_each_whole_gives_it() {
    let (relinked, differing) = part(1);

    assert_eq!(differing, Vec::<String>::new());
    assert!(relinked >= MOST, "files relinked: {relinked}");
}

/// The files of the third part of the pin's inputs, relinked four at a time, have what linking each whole input gives them.
///
/// Scenario: as the first part's test, on every sixth input of the pin from the third.
///
/// Expected behavior:
/// - as the first part's test says.
#[test]
fn the_third_sixth_of_the_pins_inputs_relinked_has_what_linking_each_whole_gives_it() {
    let (relinked, differing) = part(2);

    assert_eq!(differing, Vec::<String>::new());
    assert!(relinked >= MOST, "files relinked: {relinked}");
}

/// The files of the fourth part of the pin's inputs, relinked four at a time, have what linking each whole input gives them.
///
/// Scenario: as the first part's test, on every sixth input of the pin from the fourth.
///
/// Expected behavior:
/// - as the first part's test says.
#[test]
fn the_fourth_sixth_of_the_pins_inputs_relinked_has_what_linking_each_whole_gives_it() {
    let (relinked, differing) = part(3);

    assert_eq!(differing, Vec::<String>::new());
    assert!(relinked >= MOST, "files relinked: {relinked}");
}

/// The files of the fifth part of the pin's inputs, relinked four at a time, have what linking each whole input gives them.
///
/// Scenario: as the first part's test, on every sixth input of the pin from the fifth.
///
/// Expected behavior:
/// - as the first part's test says.
#[test]
fn the_fifth_sixth_of_the_pins_inputs_relinked_has_what_linking_each_whole_gives_it() {
    let (relinked, differing) = part(4);

    assert_eq!(differing, Vec::<String>::new());
    assert!(relinked >= MOST, "files relinked: {relinked}");
}

/// The files of the sixth part of the pin's inputs, relinked four at a time, have what linking each whole input gives them.
///
/// Scenario: as the first part's test, on every sixth input of the pin from the sixth.
///
/// Expected behavior:
/// - as the first part's test says.
#[test]
fn the_sixth_sixth_of_the_pins_inputs_relinked_has_what_linking_each_whole_gives_it() {
    let (relinked, differing) = part(5);

    assert_eq!(differing, Vec::<String>::new());
    assert!(relinked >= MOST, "files relinked: {relinked}");
}

/// The pin's inputs that the parts relink reach every mechanism that relinking reads beside import statements.
///
/// Scenario: each input of the pin whose roots are found and that links and freezes is linked whole, and the labels of each file's edges are counted.
///
/// Expected behavior:
/// - the files hold edges of a string, of a call that lists modules, of a declaration, of a conftest and through a basedir, each in at least one file.
#[test]
fn the_pins_inputs_that_the_parts_relink_reach_every_mechanism_that_relinking_reads() {
    let mut labels: BTreeMap<String, usize> = BTreeMap::new();
    for input in &inputs() {
        let Some((_, snapshot, _)) = whole(input) else {
            continue;
        };
        let whole: Graph<'_, Head> = Graph::of(&snapshot);
        for file in whole.files() {
            let labelled: BTreeSet<&str> = whole
                .edges_from(file)
                .filter_map(|edge| whole.label(edge.mechanism))
                .collect();
            for label in labelled {
                *labels.entry(label.to_owned()).or_default() += 1;
            }
        }
    }
    for label in [STRING, DISCOVERY, DECLARED, CONFTEST, BASEDIR] {
        let count = labels.get(label).copied().unwrap_or_default();
        assert!(
            count >= 1,
            "files with a `{label}` edge: {count} of {labels:?}"
        );
    }
}
