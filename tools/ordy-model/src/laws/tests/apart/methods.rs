// SPDX-License-Identifier: MIT OR Apache-2.0
//! The brute-force reading calls no method of the model's graph but its plain accessors, so that it reads each graph as given and decides nothing with the model.

use super::reach::statements;
use super::{BRUTE, READING};

/// The text of the model's graph as it is given, whose methods are listed
/// from it.
const GIVEN: &str = include_str!("../../../graph/given.rs");

/// The methods of a graph that the brute-force reading may call: its plain
/// accessors, each returning a list that the graph was given.
const ACCESSORS: [&str; 7] = [
    "edges",
    "externals",
    "files",
    "missing",
    "named_files",
    "tests",
    "units",
];

/// Returns the name of each function of `impl Graph` in `text`, the model's
/// graph.
fn methods(text: &str) -> Vec<&str> {
    let start = text.find("impl Graph {").unwrap();
    text.get(start..)
        .unwrap()
        .lines()
        .filter_map(|line| line.trim_start().split_once("fn ").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split(['(', '<']).next())
        .collect()
}

/// Returns each call in `text`, outside its `use` statements, of a method of
/// the graph that is not one of `ACCESSORS`: by `.name(` or by `Graph::name(`.
fn calls(text: &str) -> Vec<String> {
    let (_, rest) = statements(text);
    methods(GIVEN)
        .into_iter()
        .filter(|method| !ACCESSORS.contains(method))
        .filter(|method| {
            rest.contains(&format!(".{method}(")) || rest.contains(&format!("Graph::{method}("))
        })
        .map(str::to_owned)
        .collect()
}

/// The brute-force reading calls no method of the model's graph but its plain accessors, in any of its five files, and each call of another planted in it is seen.
///
/// Scenario: the methods of `impl Graph` are listed from `graph/given.rs`, as the crate is built from it; the texts of `brute.rs`, `hops.rs`, `sets.rs`, `spelled.rs` and `compared.rs` are read outside their `use` statements for a call of any of them but the seven accessors that return what the graph was given. Then the reading of `brute.rs` is given three lines planted one at a time: a file's kind asked of the graph, the files of its sources graph, and a graph made by `Graph::new`.
///
/// Expected behavior:
/// - the graph lists the seven accessors among more methods, `kind`, `sources` and `named` among them;
/// - none of the five files calls a method of the graph but the seven accessors;
/// - each planted line is a call of the method that it names: `kind`, then `sources` and `file_set`, then `new`.
#[test]
fn the_brute_force_reading_calls_no_method_of_the_graph_but_its_plain_accessors() {
    let listed = methods(GIVEN);
    let planted = [
        "fn kind() { let _ = graph.kind(file); }\n",
        "fn sources() { let _ = graph.sources().file_set(); }\n",
        "fn made() { let _ = Graph::new(files, edges, units); }\n",
    ];

    let found: Vec<Vec<String>> = READING.iter().map(|(text, _)| calls(text)).collect();
    let planted_calls = planted.map(|line| {
        let mut called = calls(&format!("{BRUTE}{line}"));
        called.sort();
        called
    });

    assert!(
        ACCESSORS
            .iter()
            .chain(&["kind", "sources", "named"])
            .all(|method| listed.contains(method)),
        "{listed:?}"
    );
    assert_eq!(
        found,
        [
            Vec::<String>::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new()
        ]
    );
    assert_eq!(
        planted_calls,
        [
            vec!["kind".to_owned()],
            vec!["file_set".to_owned(), "sources".to_owned()],
            vec!["new".to_owned()],
        ]
    );
}
