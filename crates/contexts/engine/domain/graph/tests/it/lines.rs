// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held equal to the reference model's reading in the line that each edge, each edge into an external package and each missing import keeps, on codebases drawn from seeds; and drawn graphs whose content is given with no statement, which keep no line.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use fastrand::Rng;
use model::graph::{self, Edge};
use model::written::{AsRead, External, Missing, read};
use ordy_graph::{Graph, Head};

use crate::drawn::content;
use crate::link::{as_modelled, hop_word, linked, meant};
use crate::written::{Written, written};

/// The line that each thing of one sort keeps, or none.
type Lines<K> = BTreeMap<K, Option<NonZeroU32>>;

/// Returns the line that `graph` answers for each of its edges between
/// files, each of its edges into external packages and each of its
/// missing imports, each as the model holds it.
fn asked(graph: &Graph<'_, Head>) -> (Lines<Edge>, Lines<External>, Lines<Missing>) {
    let (mut edges, mut external, mut missing) = (Lines::new(), Lines::new(), Lines::new());
    for from in graph.files() {
        let file = graph.path(from).unwrap_or_default().to_owned();
        for edge in graph.edges_from(from) {
            edges.insert(as_modelled(graph, edge), graph.line(edge));
        }
        for edge in graph.externals_from(from) {
            let package = graph.external_name(edge.package).unwrap_or_default();
            let entering = External {
                file: file.clone(),
                package: package.to_owned(),
                loads: hop_word(edge.loads),
                means: meant(edge.means),
            };
            external.insert(entering, graph.external_line(edge));
        }
        for import in graph.missing_from(from) {
            let written = Missing {
                file: file.clone(),
                name: import.name.to_owned(),
                loads: hop_word(import.loads),
            };
            missing.insert(written, graph.missing_line(import));
        }
    }
    (edges, external, missing)
}

/// Returns `lines`, the lines that the model keeps, each as a line that is
/// kept.
fn kept<K: Ord + Clone>(lines: &BTreeMap<K, NonZeroU32>) -> Lines<K> {
    let kept = |(key, line): (&K, &NonZeroU32)| (key.clone(), Some(*line));
    lines.iter().map(kept).collect()
}

/// What tells one edge between files from another: its two files, its hop
/// word and its label.
type Identity = (String, String, graph::Loads, String);

/// The lines of the statements that give each thing of one sort.
type Given<K> = BTreeMap<K, BTreeSet<NonZeroU32>>;

/// Returns, for each edge between files, each edge into an external
/// package and each missing import of `drawn`, the lines of the statements
/// that give it, as certain or as possible. Each import is read by the
/// model alone, in the codebase `bare` of the same files and no import:
/// which edges a statement gives depends on no other statement, and only
/// how sure one of them is does.
fn given(
    drawn: &Written,
    bare: &model::Codebase,
) -> (Given<Identity>, Given<External>, Given<Missing>) {
    let (mut edges, mut external, mut missing) = (Given::new(), Given::new(), Given::new());
    for (file, (path, imports)) in drawn.paths.iter().zip(&drawn.imports).enumerate() {
        for import in imports {
            let alone = read(&model::Codebase {
                imports: vec![(path.clone(), import.as_modelled(file))],
                ..bare.clone()
            });
            for edge in alone.edges {
                let identity = (edge.from, edge.to, edge.loads, edge.mechanism);
                edges.entry(identity).or_default().insert(import.line);
            }
            for edge in alone.external {
                external.entry(edge).or_default().insert(import.line);
            }
            for written in alone.missing {
                missing.entry(written).or_default().insert(import.line);
            }
        }
    }
    (edges, external, missing)
}

/// Adds to `census` what one drawn codebase, read as `as_read`, holds of
/// each case: the edges between files that statements on two lines or
/// more give; the certain edges that keep a later line than their
/// earliest statement's, which gives them as possible; the edges at
/// import, later and for types only; the edges into external packages,
/// and those of them that statements on two lines or more give; and the
/// missing imports, and those that statements on two lines or more write.
fn counted(census: &mut [usize; 9], drawn: &Written, bare: &model::Codebase, as_read: &AsRead) {
    let (edges, external, missing) = given(drawn, bare);
    let several = |lines: Option<&BTreeSet<NonZeroU32>>| lines.is_some_and(|lines| lines.len() > 1);
    for edge in &as_read.edges {
        let identity = (
            edge.from.clone(),
            edge.to.clone(),
            edge.loads,
            edge.mechanism.clone(),
        );
        let lines = edges.get(&identity);
        let earliest = lines.and_then(|lines| lines.first());
        let later = as_read.lines.get(edge) > earliest;
        census[0] += usize::from(several(lines));
        census[1] += usize::from(edge.certainty == graph::Certainty::Certain && later);
        census[2] += usize::from(edge.loads == graph::Loads::AtImport);
        census[3] += usize::from(edge.loads == graph::Loads::Later);
        census[4] += usize::from(edge.loads == graph::Loads::ForTypes);
    }
    census[5] += as_read.external.len();
    census[6] += as_read
        .external
        .iter()
        .filter(|edge| several(external.get(edge)))
        .count();
    census[7] += as_read.missing.len();
    census[8] += as_read
        .missing
        .iter()
        .filter(|import| several(missing.get(import)))
        .count();
}

/// Linking keeps for each edge, each edge into an external package and each missing import the line that the reference model keeps.
///
/// Scenario: the 600 codebases of the seeds 0 to 599 are drawn by `written`, each statement on a line drawn from 2 to 9, so that statements of one file stand in the list in another order than their lines', and some share a line; one file in two holds one of its imports once more on a drawn line, and one in three its first `from a import b` as `import a.b` on the line below. Each is read by the model, and linked with its files in a shuffled order, frozen and opened; every edge between files, every edge into an external package and every missing import of the graph is asked its line. Which statements give each is read from the model, each import alone.
///
/// Expected behavior:
/// - each edge between files keeps the line that the model keeps for it, and none is without a line;
/// - each edge into an external package, and each missing import, keeps the line that the model keeps for it;
/// - the draws hold at least 800 edges that statements on two lines or more give, and 20 certain edges that keep a later line than that of their earliest statement, which gives them as possible; 1,000 edges at import, 1,000 later and 800 for types only; 2,000 edges into external packages, 500 of them given on two lines or more; and 1,700 missing imports, 230 of them written on two lines or more.
#[test]
fn linking_keeps_for_each_edge_external_edge_and_missing_import_the_line_that_the_model_keeps() {
    let mut census = [0_usize; 9];
    for seed in 0..600 {
        let mut rng = Rng::with_seed(seed);
        let drawn = written(&mut rng);
        let mut codebase = drawn.modelled();
        let as_read = read(&codebase);

        let snapshot = linked(&drawn, &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let (edges, external, missing) = asked(&graph);
        assert_eq!(edges, kept(&as_read.lines), "seed {seed}: {drawn:?}");
        assert_eq!(
            external,
            kept(&as_read.external_lines),
            "seed {seed}: {drawn:?}"
        );
        assert_eq!(
            missing,
            kept(&as_read.missing_lines),
            "seed {seed}: {drawn:?}"
        );
        codebase.imports.clear();
        counted(&mut census, &drawn, &codebase, &as_read);
    }
    let floors = [800, 20, 1_000, 1_000, 800, 2_000, 500, 1_700, 230];
    for (count, floor) in census.iter().zip(floors) {
        assert!(*count >= floor, "{census:?}");
    }
}

/// A graph whose content is given with no statement keeps no line.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each given to a builder in a shuffled order, with no line for any edge, any edge into an external package or any missing import, then frozen and opened; each of the three is asked its line.
///
/// Expected behavior:
/// - no edge between files, no edge into an external package and no missing import keeps a line;
/// - the draws hold at least 2,000 edges between files, 700 edges into external packages and 600 missing imports.
#[test]
fn a_drawn_graph_whose_content_is_given_with_no_statement_keeps_no_line() {
    let mut census = [0_usize; 3];
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let order = content.order(&mut rng);
        let snapshot = content.frozen(&order, &mut rng).unwrap();

        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let (edges, external, missing) = asked(&graph);

        let kept = edges
            .values()
            .chain(external.values())
            .chain(missing.values())
            .flatten()
            .count();
        assert_eq!(kept, 0, "seed {seed}");
        census[0] += edges.len();
        census[1] += external.len();
        census[2] += missing.len();
    }
    for (count, floor) in census.iter().zip([2_000, 700, 600]) {
        assert!(*count >= floor, "{census:?}");
    }
}
