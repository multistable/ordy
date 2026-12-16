// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that a module expression matches, read on the tree of their parts, held to the plainest reading of 3.6 of `docs/spec/compat.md`: each name split and matched part by part.

use std::collections::BTreeSet;

use super::names::Names;

/// Returns whether `name`'s parts match `pattern`'s, as 3.6 of
/// `docs/spec/compat.md` reads a module expression: `*` one part, `**` one
/// part or more, and any other part itself.
fn plainly(pattern: &[&str], name: &[&str]) -> bool {
    match (pattern.split_first(), name.split_first()) {
        (None, None) => true,
        (Some((&"**", rest)), Some(_)) => {
            (1..=name.len()).any(|taken| plainly(rest, name.get(taken..).unwrap_or_default()))
        }
        (Some((&"*", rest)), Some((_, left))) => plainly(rest, left),
        (Some((part, rest)), Some((held, left))) => part == held && plainly(rest, left),
        (Some(_), None) | (None, Some(_)) => false,
    }
}

/// Returns every sequence of `length` parts taken from `parts`, in order.
fn sequences<'p>(parts: &[&'p str], length: usize) -> Vec<Vec<&'p str>> {
    let mut all: Vec<Vec<&str>> = vec![Vec::new()];
    for _ in 0..length {
        all = all
            .iter()
            .flat_map(|before| {
                parts.iter().map(move |part| {
                    let mut longer = before.clone();
                    longer.push(part);
                    longer
                })
            })
            .collect();
    }
    all
}

/// An expression names, on the tree, the names that the plain reading matches part by part.
///
/// Scenario: every name of one to three parts taken from `a`, `b` and `ab`, and the same names but every third; on each, every pattern of one to four parts taken from `a`, `b`, `*` and `**`, two wildcards in a row among them.
///
/// Expected behavior:
/// - each pattern gives the places of exactly the names that the plain reading matches, in the order of the names.
#[test]
fn an_expression_names_on_the_tree_what_the_plain_reading_matches() {
    let names: Vec<String> = (1..=3)
        .flat_map(|length| sequences(&["a", "b", "ab"], length))
        .map(|parts| parts.join("."))
        .collect();
    let fewer: Vec<String> = names.iter().step_by(3).cloned().collect();
    let patterns: Vec<Vec<&str>> = (1..=4)
        .flat_map(|length| sequences(&["a", "b", "*", "**"], length))
        .collect();
    for held in [names, fewer] {
        let tree = Names::of(held.clone());
        let mut listed = held.clone();
        listed.sort();
        for pattern in &patterns {
            let expected: BTreeSet<usize> = listed
                .iter()
                .enumerate()
                .filter(|(_, name)| plainly(pattern, &name.split('.').collect::<Vec<_>>()))
                .map(|(place, _)| place)
                .collect();
            assert_eq!(
                tree.matching(pattern),
                expected,
                "{pattern:?} on {listed:?}"
            );
        }
    }
}

/// Names are held in the order of their bytes, each once, which a part that sorts before the dot changes from the order of their parts.
///
/// Scenario: the names `ab`, `a.c`, `a-b`, `a`, and `a.c` again, read into names.
///
/// Expected behavior:
/// - their places are `a` 0, `a-b` 1, `a.c` 2 and `ab` 3, and `a.d` has none;
/// - the names from `a.` on are `a.c` and `ab`;
/// - `a.*` names place 2 alone, `*` places 0, 1 and 3, and `**` every place.
#[test]
fn names_are_held_in_the_order_of_their_bytes_each_once() {
    let names = Names::of(["ab", "a.c", "a-b", "a", "a.c"].map(str::to_owned));
    let places: Vec<Option<usize>> = ["a", "a-b", "a.c", "ab", "a.d"]
        .iter()
        .map(|name| names.place(name))
        .collect();
    assert_eq!(places, [Some(0), Some(1), Some(2), Some(3), None]);
    assert_eq!(names.get(2), Some("a.c"));
    assert_eq!(names.from("a."), ["a.c", "ab"]);
    assert_eq!(names.matching(&["a", "*"]), BTreeSet::from([2]));
    assert_eq!(names.matching(&["*"]), BTreeSet::from([0, 1, 3]));
    assert_eq!(names.matching(&["**"]), BTreeSet::from([0, 1, 2, 3]));
}
