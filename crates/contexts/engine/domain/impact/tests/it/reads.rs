// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an answer reads of each file of its two graphs: its edges, its edges into external packages, its module name and what each name gives; and none of its missing imports.

use std::num::NonZeroU32;

use graph::{Alignment, Base, Builder, Certainty, Fails, Graph, Head, Kind, Loads, Snapshot};
use model::laws::{Case, Outcome, Random, change, check};
use ordy_impact::{Change, Chains, Reason, Start, select};

use crate::drawn::given;

/// The names that a missing import drawn names, each under a package with
/// no file that both graphs hold, as a missing import's first part gives
/// something.
const NAMES: [&str; 3] = ["lost", "lost.deep", "spare.part"];

/// The packages with no file that the missing imports drawn stand under.
const PACKAGES: [&str; 2] = ["lost", "spare"];

/// The hop words that a missing import drawn keeps.
const LOADS: [Loads; 3] = [Loads::AtImport, Loads::Later, Loads::ForTypes];

/// Returns a builder given `graph`, a model's, as `drawn.rs` gives it, and
/// the packages with no file that the missing imports drawn stand under.
fn packaged(graph: &model::Graph) -> Builder {
    let mut builder = given(graph);
    for package in PACKAGES {
        builder.package(package);
    }
    builder
}

/// Returns what `builder` was given, frozen, then opened.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(builder: Builder) -> Snapshot {
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns what the change from `base` to `head` owes, written out: its
/// selection and the chain of each test that it owes; and whether it owes
/// one. The change touches the files at `touched`, and those at `any` may
/// load any file.
fn answer(base: &Snapshot, head: &Snapshot, touched: &[String], any: &[String]) -> (String, bool) {
    let (old, new): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let aligned = Alignment::of(old, new);
    let touched = touched.iter().map(String::as_str);
    let asked = Change::new(&aligned, touched, any.iter().map(String::as_str));
    let selection = select(&new, std::slice::from_ref(&asked), Chains::Kept);
    let chains: Vec<_> = selection
        .tests
        .iter()
        .map(|owed| asked.chain(&owed.path))
        .collect();
    (
        format!("{selection:?} {chains:?}"),
        !selection.tests.is_empty(),
    )
}

/// Gives `builder` a missing import drawn by `random` for each file of
/// `graph` that it draws, and returns how many it gave.
fn missing(random: &mut Random, graph: &model::Graph, builder: &mut Builder) -> usize {
    let mut drawn = 0;
    for file in graph.files() {
        if random.one_in(2) {
            continue;
        }
        let name = random.pick(&NAMES).copied().unwrap_or_default();
        let loads = random.pick(&LOADS).copied().unwrap_or(Loads::AtImport);
        let line = NonZeroU32::new(u32::try_from(random.below(9)).unwrap_or_default());
        let byte = u8::try_from(random.below(32)).unwrap_or_default();
        let fails = Fails::of(byte).unwrap_or_default();
        builder.missing(file, name, loads, line, fails);
        drawn += 1;
    }
    drawn
}

/// An answer is the same whatever missing imports either graph holds.
///
/// Scenario: over the seeds 0 to 999, a change drawn by `laws::change`, its two graphs frozen as `drawn.rs` freezes them, with two packages with no file; and again with, for each file of either graph that a seed draws, a missing import, its name, its hop word, its line and how it fails each drawn. Each answer keeps each test's chain, the widest that it reads.
///
/// Expected behavior:
/// - the selection and the chain of each test owed are the same, written out, for the two pairs of graphs;
/// - the outcome holds: of the changes given a missing import, one in ten or more owes a test.
#[test]
fn an_answer_reads_no_missing_import_of_either_graph() {
    let outcome = check(0..1000, |random| {
        let drawn = change(random);
        let paths = |files: &model::Files| -> Vec<String> { files.iter().cloned().collect() };
        let (touched, any) = (paths(&drawn.touched), paths(&drawn.loads_any));
        let (old, new) = (frozen(packaged(&drawn.base)), frozen(packaged(&drawn.head)));
        let (plain, owes) = answer(&old, &new, &touched, &any);
        let (mut base, mut head) = (packaged(&drawn.base), packaged(&drawn.head));
        let gave =
            missing(random, &drawn.base, &mut base) + missing(random, &drawn.head, &mut head);

        let (with_missing, _) = answer(&frozen(base), &frozen(head), &touched, &any);

        if plain != with_missing {
            return Err(format!("{plain} against {with_missing} of {drawn:?}"));
        }
        Ok(Case {
            met: gave > 0,
            could_fail: gave > 0 && owes,
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// Returns a graph of a package, `pkg/__init__.py` and `pkg/mod.py`, and of
/// `test_x.py`, with `edges`, each from the test, at import by an import
/// statement, with its target, its certainty and its line; each file
/// bearing its module name where `named` holds a name for it.
fn package(edges: &[(&str, Certainty, u32)], named: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    for path in ["pkg/__init__.py", "pkg/mod.py", "test_x.py"] {
        builder.file(path, Kind::Source);
    }
    for (to, certainty, line) in edges {
        let line = NonZeroU32::new(*line);
        let label = "import statement";
        builder.edge("test_x.py", to, *certainty, Loads::AtImport, label, line);
    }
    for (path, name) in named {
        builder.module(path, name);
    }
    frozen(builder)
}

/// An answer reads the module name of a file that an edge that differs goes to, and what the name of its package gives.
///
/// Scenario: `test_x.py`, left alone, imports `pkg/mod.py` at line 3, possibly on the base and certainly on the head, and `pkg/__init__.py` at line 1 on both; the change edits `pkg/__init__.py`. The two graphs are frozen with each file's module name, `pkg` for the package's file, and again with none.
///
/// Expected behavior:
/// - with the module names, the test is owed by one certain hop to `pkg/__init__.py`, the file that the name of `pkg/mod.py`'s package gives, over its edge at another line;
/// - with none, it is owed for another reason: the `__init__.py` of the folder is read only over an edge at line 3, which the test does not keep.
#[test]
fn an_answer_reads_the_module_name_of_a_file_that_an_edge_that_differs_goes_to() {
    let names = [
        ("pkg/__init__.py", "pkg"),
        ("pkg/mod.py", "pkg.mod"),
        ("test_x.py", "test_x"),
    ];
    let base_edges = [
        ("pkg/mod.py", Certainty::Possible, 3),
        ("pkg/__init__.py", Certainty::Certain, 1),
    ];
    let head_edges = [
        ("pkg/mod.py", Certainty::Certain, 3),
        ("pkg/__init__.py", Certainty::Certain, 1),
    ];
    let touched = ["pkg/__init__.py".to_owned()];
    let reason = |named: &[(&str, &str)]| {
        let (base, head) = (package(&base_edges, named), package(&head_edges, named));
        let (old, new): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&base), Graph::of(&head));
        let aligned = Alignment::of(old, new);
        let asked = Change::new(&aligned, touched.iter().map(String::as_str), []);
        let selection = select(&new, std::slice::from_ref(&asked), Chains::Kept);
        let owed = selection.tests.iter().find(|owed| owed.path == "test_x.py");
        owed.map(|owed| owed.reason.clone())
    };

    let (with_names, unnamed) = (reason(&names), reason(&[]));

    let through_package = Reason::Reached {
        certainty: Certainty::Certain,
        hops: 1,
        start: Start::Touched("pkg/__init__.py".to_owned()),
    };
    assert_eq!(with_names, Some(through_package.clone()));
    assert_ne!(unnamed, Some(through_package), "{unnamed:?}");
}
