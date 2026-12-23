// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes of one small graph, written out by hand from the layout: the header, each entry of the table and each section. The seal is what another implementation of SHA-256, Python's `hashlib`, gives for the bytes written out here.

use super::sample::{LOOKED_UP, frozen, parts};
use crate::line::numbered as line;
use crate::{
    Certainty, Edge, Fails, FileId, Given, Graph, Head, Kind, Loads, Means, Section, Snapshot,
};

/// The seal of the small graph's snapshot.
const SEAL: [u8; 8] = [0x2f, 0xf0, 0xa7, 0x21, 0xb5, 0xa4, 0x21, 0x17];

/// Where each section of the small graph starts and how many bytes it
/// holds, in the table's order: the first starts where the 28 bytes of the
/// header and the 32 entries of 16 bytes end, at 540, and each next one
/// where the one before it ends.
const TABLE: [(u64, u64); 32] = [
    (540, 16),
    (556, 16),
    (572, 16),
    (588, 16),
    (604, 16),
    (620, 8),
    (628, 8),
    (636, 12),
    (648, 12),
    (660, 12),
    (672, 8),
    (680, 12),
    (692, 16),
    (708, 12),
    (720, 12),
    (732, 12),
    (744, 16),
    (760, 12),
    (772, 12),
    (784, 16),
    (800, 12),
    (812, 8),
    (820, 3),
    (823, 3),
    (826, 2),
    (828, 2),
    (830, 12),
    (842, 30),
    (872, 6),
    (878, 9),
    (887, 11),
    (898, 16),
];

/// Returns the whole snapshot of the small graph, written out: the
/// signature, the major 1, the minor 0, the seal, the table, and the
/// sections.
fn golden() -> Vec<u8> {
    let mut bytes = b"frozen graph".to_vec();
    bytes.extend([0x01, 0x00, 0x00, 0x00]);
    bytes.extend([0x00, 0x00, 0x00, 0x00]);
    bytes.extend(SEAL);
    for (start, length) in TABLE {
        bytes.extend(start.to_le_bytes());
        bytes.extend(length.to_le_bytes());
    }
    bytes.extend(parts().0.concat());
    bytes
}

/// A freeze writes the small graph as the bytes written out by hand.
///
/// Scenario: the small graph of three files, five edges, two of them one edge row into a target set, two units, three dotted names that give something, two of them module names, three edges into two external packages and two missing imports, each with the line that it is given on or with none, and with how it fails, is given to a builder out of its order, with one edge given as possible on one line and as certain on another, and frozen; the 914 bytes expected are the header, the table and the 32 sections written out in this file and in `sample.rs`.
///
/// Expected behavior:
/// - the snapshot is 914 bytes;
/// - its bytes are exactly the bytes written out;
/// - the first entry of the table, at byte 28, is the numbers 540 and 16 in eight bytes each, the lowest byte first;
/// - the first section, at byte 540, is the numbers 0, 4, 8 and 12 in four bytes each, the lowest byte first;
/// - the sections put together by the tests' own writer are the same bytes, seal included.
#[test]
fn a_freeze_writes_the_small_graph_as_the_bytes_written_out_by_hand() {
    let expected = golden();

    let snapshot = frozen();

    assert_eq!(snapshot.as_bytes().len(), 914);
    assert_eq!(snapshot.as_bytes(), expected);
    assert_eq!(
        snapshot.as_bytes()[28..44],
        [0x1c, 0x02, 0, 0, 0, 0, 0, 0, 0x10, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        snapshot.as_bytes()[540..556],
        [0, 0, 0, 0, 4, 0, 0, 0, 8, 0, 0, 0, 12, 0, 0, 0]
    );
    assert_eq!(parts().assembled(), expected);
}

/// Returns each edge of `graph` from `file` into an external package: the package's import root, the edge's hop word and its means.
fn entering<'graph>(
    graph: &'graph Graph<'_, Head>,
    file: FileId<Head>,
) -> Vec<(&'graph str, Loads, Means)> {
    let edges = graph.externals_from(file);
    let read = edges.map(|edge| {
        let root = graph.import_root(edge.package).unwrap();
        (root, edge.loads, edge.means)
    });
    read.collect()
}

/// The bytes written out by hand open as the small graph.
///
/// Scenario: the 914 bytes written out are opened as a snapshot and read as a graph of the head, and each of its lists is read.
///
/// Expected behavior:
/// - the files are `a.py`, `b.py` and `t.py`, of the kinds source, source and test;
/// - the labels are `import statement` and `parent package`;
/// - the edges from `a.py`, in the order of its rows, are a certain one at import by `import statement` and a possible one later by `parent package`, both to `b.py`; none goes from `b.py`; those from `t.py` are a possible one at import to `b.py`, then a certain one for types only to `a.py` and one to `b.py`, the files of one target set;
/// - the edges to `b.py` are the two from `a.py` and the first from `t.py`, by the rows into it alone, then the one from `t.py` by the row into the target set; the one edge to `a.py` is from `t.py`;
/// - the units are `lib`, of `a.py` and `b.py`, and `old`, of no file; `t.py` is in no unit;
/// - the module names are `a` for `a.py` and `pkg.b` for `b.py`, and `t.py` has none;
/// - the dotted names that give something are `a`, which gives `a.py`, `pkg`, which gives a package with no file, and `pkg.b`, which gives `b.py`;
/// - the external packages are `httpx` and `pytest`: an edge goes into `httpx` from `a.py` at import, by a statement, and from `t.py` into `httpx` later, by a call, and into `pytest` at import, by a declaration;
/// - the missing imports are two, both of `a.py` and of `pkg.gone`: at import, then later.
#[test]
fn the_bytes_written_out_by_hand_open_as_the_small_graph() {
    let bytes = golden();

    let snapshot = Snapshot::open(bytes).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let files: Vec<_> = graph.files().collect();
    let [a, b, t] = files[..] else {
        panic!("the graph holds {} files", files.len())
    };
    let paths: Vec<_> = files.iter().map(|file| graph.path(*file)).collect();
    let kinds: Vec<_> = files.iter().map(|file| graph.kind(*file)).collect();
    assert_eq!(paths, [Some("a.py"), Some("b.py"), Some("t.py")]);
    assert_eq!(
        kinds,
        [Some(Kind::Source), Some(Kind::Source), Some(Kind::Test)]
    );
    let labels: Vec<_> = graph.mechanisms().map(|id| graph.label(id)).collect();
    assert_eq!(labels, [Some("import statement"), Some("parent package")]);
    let statement = graph.mechanism("import statement").unwrap();
    let package = graph.mechanism("parent package").unwrap();
    let edge = |from, to, certainty, loads, mechanism| Edge {
        from,
        to,
        mechanism,
        loads,
        certainty,
    };
    let first = edge(a, b, Certainty::Certain, Loads::AtImport, statement);
    let second = edge(a, b, Certainty::Possible, Loads::Later, package);
    let third = edge(t, a, Certainty::Certain, Loads::ForTypes, statement);
    let fourth = edge(t, b, Certainty::Possible, Loads::AtImport, statement);
    let fifth = edge(t, b, Certainty::Certain, Loads::ForTypes, statement);
    let from = |file| graph.edges_from(file).collect::<Vec<_>>();
    let to = |file| graph.edges_to(file).collect::<Vec<_>>();
    assert_eq!(
        [from(a), from(b), from(t)],
        [vec![first, second], vec![], vec![fourth, third, fifth]]
    );
    assert_eq!(
        [to(a), to(b)],
        [vec![third], vec![first, second, fourth, fifth]]
    );
    let units: Vec<_> = graph.units().collect();
    let names: Vec<_> = units.iter().map(|unit| graph.unit_name(*unit)).collect();
    assert_eq!(names, [Some("lib"), Some("old")]);
    assert_eq!(graph.unit_files(units[0]).collect::<Vec<_>>(), [a, b]);
    assert_eq!(graph.unit_files(units[1]).collect::<Vec<_>>(), []);
    assert_eq!(graph.unit_of(t), None);
    let modules: Vec<_> = files.iter().map(|file| graph.module(*file)).collect();
    assert_eq!(modules, [Some("a"), Some("pkg.b"), None]);
    let given: Vec<_> = graph.given().collect();
    assert_eq!(
        given,
        [
            ("a", Given::File(a)),
            ("pkg", Given::Package),
            ("pkg.b", Given::File(b))
        ]
    );
    let roots: Vec<_> = graph.externals().map(|id| graph.import_root(id)).collect();
    assert_eq!(roots, [Some("httpx"), Some("pytest")]);
    let stated = ("httpx", Loads::AtImport, Means::Statement);
    let called = ("httpx", Loads::Later, Means::Call);
    let declared = ("pytest", Loads::AtImport, Means::Declaration);
    assert_eq!(entering(&graph, a), [stated]);
    assert_eq!(entering(&graph, b), []);
    assert_eq!(entering(&graph, t), [called, declared]);
    let missing = |file| {
        graph
            .missing_from(file)
            .map(|missing| (missing.name, missing.loads))
    };
    let gone = [("pkg.gone", Loads::AtImport), ("pkg.gone", Loads::Later)];
    assert_eq!(missing(a).collect::<Vec<_>>(), gone);
    assert_eq!((graph.missing_count(), missing(t).count()), (2, 0));
}

/// Each missing import of the bytes written out by hand fails as it was given.
///
/// Scenario: the bytes written out by hand are opened, and each missing import of `a.py` is asked how it fails.
///
/// Expected behavior:
/// - the missing import at import is caught by nothing and looked up in no module, its byte 1;
/// - the one later is caught, looked up in a module and raises a plain `ImportError`, its byte 6, though one of the two statements that gave it was looked up in none and raised `ModuleNotFoundError`.
#[test]
fn each_missing_import_of_the_bytes_written_out_by_hand_fails_as_it_was_given() {
    let snapshot = Snapshot::open(golden()).unwrap();

    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let a = graph.file("a.py").unwrap();
    let fails: Vec<_> = graph
        .missing_from(a)
        .map(|missing| graph.missing_fails(missing))
        .collect();
    assert_eq!(fails, [Some(Fails::default()), Some(LOOKED_UP)]);
}

/// The bytes written out by hand open with the line that each edge, each edge into an external package and each missing import keeps.
///
/// Scenario: the 914 bytes written out are opened as a snapshot and read as a graph of the head, and each edge that goes from a file, each edge into an external package and each missing import is asked its line, file by file.
///
/// Expected behavior:
/// - the five edges, in the order of the rows, keep the lines 9, 4, 7, none and none: the first is the line on which the edge was given as certain, and not 2, on which it was given as possible, and the last two are of one row;
/// - the three edges into external packages keep the lines 3, 6, the lesser of the two given, and none;
/// - the two missing imports keep line 5 and none.
#[test]
fn the_bytes_written_out_by_hand_open_with_the_line_that_each_edge_keeps() {
    let bytes = golden();

    let snapshot = Snapshot::open(bytes).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let files = || graph.files();
    let edges: Vec<_> = files()
        .flat_map(|file| graph.edges_from(file))
        .map(|edge| graph.line(edge))
        .collect();
    let entering: Vec<_> = files()
        .flat_map(|file| graph.externals_from(file))
        .map(|edge| graph.external_line(edge))
        .collect();
    let missing: Vec<_> = files()
        .flat_map(|file| graph.missing_from(file))
        .map(|import| graph.missing_line(import))
        .collect();
    assert_eq!(edges, [line(9), line(4), line(7), None, None]);
    assert_eq!(entering, [line(3), line(6), None]);
    assert_eq!(missing, [line(5), None]);
}

/// The table names the sections in one order, the sections of numbers first.
///
/// Scenario: the list of every section is read beside the order that the layout states, written out here.
///
/// Expected behavior:
/// - the list holds the 32 sections in the order written out, the 22 sections of numbers and then the 10 of bytes.
#[test]
fn the_table_names_the_sections_in_one_order_the_sections_of_numbers_first() {
    let listed = Section::ALL;

    assert_eq!(
        listed,
        [
            Section::PathOffsets,
            Section::RowOffsets,
            Section::RowTargets,
            Section::RowManners,
            Section::RowLines,
            Section::TargetOffsets,
            Section::TargetFiles,
            Section::LabelOffsets,
            Section::UnitNameOffsets,
            Section::UnitFileOffsets,
            Section::UnitFiles,
            Section::FileUnits,
            Section::ModuleNameOffsets,
            Section::ModuleFiles,
            Section::FileModules,
            Section::ExternalNameOffsets,
            Section::ExternalOffsets,
            Section::ExternalTargets,
            Section::ExternalLines,
            Section::MissingOffsets,
            Section::MissingNameOffsets,
            Section::MissingLines,
            Section::Kinds,
            Section::ExternalLoads,
            Section::MissingLoads,
            Section::MissingFails,
            Section::PathText,
            Section::LabelText,
            Section::UnitNameText,
            Section::ModuleNameText,
            Section::ExternalNameText,
            Section::MissingNameText,
        ]
    );
}
