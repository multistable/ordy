// SPDX-License-Identifier: MIT OR Apache-2.0
//! The components of a view held equal, on drawn graphs, to the sets that the reference model's reach gives: two files are in one where each reaches the other; numbered sinks first, within each universe, with every edge going to the same number or a smaller one; and the closure of a view, each file's columns those that the model's reach finds it reaching.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{Certainty, Followed, Graph, Head, Node, Point, Set, Snapshot, View};

use crate::drawn::content;

/// A reading of a graph: which of the two graphs, up to which point, and
/// the labels named.
type Reading = (Certainty, Point, &'static [&'static str]);

/// The sets of labels that the readings name: none, each of the four
/// alone, the first two together, and one that no drawn edge is known by.
const NAMED: [&[&str]; 7] = [
    &[],
    &["import statement"],
    &["parent package"],
    &["folded string"],
    &["discovery"],
    &["import statement", "parent package"],
    &["no such label"],
];

/// Returns every reading that the tests compare: the certain graph and the
/// possible one, up to each of the three points, naming each set of labels.
fn readings() -> Vec<Reading> {
    let mut readings = Vec::new();
    for certainty in [Certainty::Certain, Certainty::Possible] {
        for point in [Point::AtImport, Point::Loaded, Point::Mentioned] {
            readings.extend(NAMED.iter().map(|named| (certainty, point, *named)));
        }
    }
    readings
}

/// Returns the components of `model` under `reading`, by the page's own
/// words and the model's reach: each file with every file that it reaches
/// and that reaches it, the sets in the order of their first paths, and
/// each set in the order of its paths.
fn expected(model: &model::Graph, (certainty, point, named): Reading) -> Vec<Vec<String>> {
    let certainty = match certainty {
        Certainty::Certain => model::Certainty::Certain,
        Certainty::Possible => model::Certainty::Possible,
    };
    let point = match point {
        Point::AtImport => model::Point::AtImport,
        Point::Loaded => model::Point::Loaded,
        Point::Mentioned => model::Point::Mentioned,
    };
    let edges = model.followed(certainty, &model::Followed::naming(point, named));
    let reach = |file: &String| model::graph::reach(&BTreeSet::from([file.clone()]), &edges);
    let mut placed = BTreeSet::new();
    let mut components = Vec::new();
    for file in model.file_set() {
        if placed.contains(&file) {
            continue;
        }
        let both: Vec<String> = reach(&file)
            .into_iter()
            .filter(|other| reach(other).contains(&file))
            .collect();
        placed.extend(both.iter().cloned());
        components.push(both);
    }
    components
}

/// Returns the view of `graph` under `reading`.
fn view<'bytes>(
    graph: &Graph<'bytes, Head>,
    (certainty, point, named): Reading,
) -> View<'bytes, Head> {
    graph.view(certainty, &Followed::naming(point, named))
}

/// Returns the components of `view`, each file by its path, as the view
/// lists them.
fn found(view: &View<'_, Head>) -> Vec<Vec<String>> {
    let path = |file: &_| view.graph().path(*file).unwrap_or_default().to_owned();
    view.components()
        .iter()
        .map(|files| files.iter().map(path).collect())
        .collect()
}

/// A view's components are the sets that the model's reach gives, on drawn graphs.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each given to the reference model as drawn and to a builder in a shuffled order, and its bytes opened. Under each of 42 readings, the certain graph and the possible one, up to each point, naming no label, each of four labels, two together, and a label of no edge, the view's components are read; and the model's graph is asked, for each file, which files it reaches that reach it, by the model's reach.
///
/// Expected behavior:
/// - under each reading, the view's components are the model's sets, in the same order and with the same files in the same order;
/// - of the 12,600 lists compared, at least 500 hold a component of two files or more, at least 50 one of four files or more, and at least 5,000 hold single files alone, so that each kind of answer is compared.
#[test]
fn a_view_s_components_are_the_sets_that_the_model_s_reach_gives_on_drawn_graphs() {
    let (mut joined, mut large, mut single) = (0, 0, 0);

    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let model = content.modelled().unwrap();
        let order = content.order(&mut rng);
        let kept = content.frozen(&order, &mut rng).unwrap().into_bytes();
        let snapshot = Snapshot::open(kept).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        for reading in readings() {
            let components = found(&view(&graph, reading));

            assert_eq!(
                components,
                expected(&model, reading),
                "seed {seed}: {reading:?}"
            );
            let largest = components.iter().map(Vec::len).max().unwrap_or(0);
            joined += u32::from(largest >= 2);
            large += u32::from(largest >= 4);
            single += u32::from(largest == 1);
        }
    }

    assert!(
        joined >= 500 && large >= 50 && single >= 5_000,
        "{joined}, {large}, {single}"
    );
}

/// The components of a view of the source files are the sets that the model's reach gives on its source files, and each test file alone.
///
/// Scenario: the same 300 drawn graphs, each with files of both kinds. Under each of the 42 readings, the components of the view of the source files alone are read; and the model's graph of its source files alone is asked, for each source file, which files it reaches that reach it.
///
/// Expected behavior:
/// - under each reading, the view's components that hold a source file are the model's sets, in the same order;
/// - every other component is one test file alone, and each test file of the graph is one of them.
#[test]
fn the_components_of_a_view_of_the_source_files_are_the_model_s_on_its_source_files() {
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let model = content.modelled().unwrap();
        let order = content.order(&mut rng);
        let kept = content.frozen(&order, &mut rng).unwrap().into_bytes();
        let snapshot = Snapshot::open(kept).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let tests: BTreeSet<String> = model.tests().iter().cloned().collect();

        for reading in readings() {
            let components = found(&view(&graph, reading).sources());

            let (alone, of_sources): (Vec<_>, Vec<_>) = components
                .into_iter()
                .partition(|files| files.iter().any(|file| tests.contains(file)));
            assert_eq!(
                of_sources,
                expected(&model.sources(), reading),
                "seed {seed}: {reading:?}"
            );
            let alone: Vec<String> = alone.into_iter().flatten().collect();
            let listed: Vec<String> = tests.iter().cloned().collect();
            assert_eq!(alone, listed, "seed {seed}: {reading:?}");
        }
    }
}

/// The files that a law reads a view within: every file, the source files
/// alone, or a set of them drawn.
#[derive(Clone, Debug)]
enum Universe {
    /// Every file of the graph.
    Files,
    /// The source files alone.
    Sources,
    /// The files of a set drawn, of either kind.
    Named(BTreeSet<String>),
}

/// Returns the universes that the laws read: every file, the source files,
/// and the files of `model` that `rng` keeps, each once in two.
fn universes(rng: &mut Rng, model: &model::Graph) -> [Universe; 3] {
    let named = model
        .file_set()
        .into_iter()
        .filter(|_| rng.bool())
        .collect();
    [Universe::Files, Universe::Sources, Universe::Named(named)]
}

impl Universe {
    /// Returns the files of `model` that the universe holds.
    fn files(&self, model: &model::Graph) -> BTreeSet<String> {
        match self {
            Self::Files => model.file_set(),
            Self::Sources => model.sources().file_set(),
            Self::Named(files) => files.clone(),
        }
    }

    /// Returns `view` within the universe.
    fn of<'bytes>(&self, view: View<'bytes, Head>) -> View<'bytes, Head> {
        match self {
            Self::Files => view,
            Self::Sources => view.sources(),
            Self::Named(files) => {
                let graph = view.graph();
                let set = Set::of_files(files.iter().filter_map(|path| graph.file(path)), []);
                view.within(&set)
            }
        }
    }
}

/// Returns the edges of `model` under `reading` between two files of
/// `files`, each a pair of paths.
fn followed(
    model: &model::Graph,
    files: &BTreeSet<String>,
    (certainty, point, named): Reading,
) -> BTreeSet<(String, String)> {
    let certainty = match certainty {
        Certainty::Certain => model::Certainty::Certain,
        Certainty::Possible => model::Certainty::Possible,
    };
    let point = match point {
        Point::AtImport => model::Point::AtImport,
        Point::Loaded => model::Point::Loaded,
        Point::Mentioned => model::Point::Mentioned,
    };
    model
        .within(files)
        .followed(certainty, &model::Followed::naming(point, named))
}

/// A drawn graph, frozen from a shuffled order, with the model's reading of it.
struct Drawn {
    /// The graph, as the model holds it.
    model: model::Graph,
    /// The graph frozen.
    snapshot: Snapshot,
}

/// Returns the graph of `seed`, drawn by `content`, given to a builder in
/// a shuffled order and frozen, and the draws left; what refused it, where
/// the model, the freeze or the opening did.
fn drawn(seed: u64) -> Result<(Drawn, Rng), String> {
    let mut rng = Rng::with_seed(seed);
    let content = content(&mut rng);
    let model = content.modelled().map_err(|fault| format!("{fault:?}"))?;
    let order = content.order(&mut rng);
    let kept = content
        .frozen(&order, &mut rng)
        .map_err(|fault| format!("{fault:?}"))?;
    let snapshot = Snapshot::open(kept.into_bytes()).map_err(|fault| format!("{fault:?}"))?;
    Ok((Drawn { model, snapshot }, rng))
}

/// Compares the components numbered sinks first of the views of the graphs
/// of `seeds` with the model's, as the laws below say, and returns how many
/// views hold a component of two files or more, and how many edges compared
/// go between two components; the fault of a graph drawn that is refused.
fn condensed_over(seeds: std::ops::Range<u64>) -> Result<(usize, usize), String> {
    let (mut joined, mut across) = (0, 0);

    for seed in seeds {
        let (case, mut rng) = drawn(seed)?;
        let graph: Graph<'_, Head> = Graph::of(&case.snapshot);

        for universe in universes(&mut rng, &case.model) {
            let files = universe.files(&case.model);
            for reading in readings() {
                let condensed = universe.of(view(&graph, reading)).condensed();
                let path = |id: &_| graph.path(*id).unwrap_or_default().to_owned();
                let mut found: Vec<Vec<String>> = condensed
                    .iter()
                    .map(|component| component.iter().map(path).collect())
                    .collect();
                let mut wanted = expected(&case.model.within(&files), reading);
                wanted.extend(
                    case.model
                        .file_set()
                        .difference(&files)
                        .map(|outside| vec![outside.clone()]),
                );
                found.sort();
                wanted.sort();
                let edges = followed(&case.model, &files, reading);

                assert_eq!(found, wanted, "seed {seed}: {reading:?} {universe:?}");
                assert!(found.iter().all(|files| files.is_sorted()));
                for (from, to) in &edges {
                    let number = |path: &String| graph.file(path).and_then(|id| condensed.of(id));
                    let (before, after) = (number(from), number(to));
                    let together = wanted
                        .iter()
                        .any(|one| one.contains(from) && one.contains(to));
                    assert!(
                        before.is_some()
                            && if together {
                                after == before
                            } else {
                                after < before
                            },
                        "seed {seed}: {reading:?} {universe:?} {from} {to}"
                    );
                    across += usize::from(!together);
                }
                joined += usize::from(found.iter().any(|files| files.len() >= 2));
            }
        }
    }

    Ok((joined, across))
}

/// Compares the closure of the views of the graphs of `seeds` with the
/// model's reach, as the laws below say, and returns how many answers are a
/// file reaching a column by an edge or more, the file itself outside it;
/// the fault of a graph drawn that is refused.
fn closure_over(seeds: std::ops::Range<u64>) -> Result<usize, String> {
    let mut beyond = 0;

    for seed in seeds {
        let (case, mut rng) = drawn(seed)?;
        let graph: Graph<'_, Head> = Graph::of(&case.snapshot);
        let all = case.model.file_set();
        let drawn: Vec<BTreeSet<String>> = (0..6)
            .map(|_| {
                all.iter()
                    .filter(|_| rng.usize(0..4) == 0)
                    .cloned()
                    .collect()
            })
            .collect();
        let columns: Vec<Set<Head>> = drawn
            .iter()
            .map(|files| Set::of_files(files.iter().filter_map(|path| graph.file(path)), []))
            .collect();
        let nodes: Vec<Node<Head>> = all
            .iter()
            .filter_map(|path| graph.file(path))
            .map(Node::File)
            .collect();

        for universe in universes(&mut rng, &case.model) {
            let files = universe.files(&case.model);
            for reading in readings() {
                let closure = universe.of(view(&graph, reading)).closure(&columns);
                let each = universe.of(view(&graph, reading)).closure_on(&nodes);
                let edges = followed(&case.model, &files, reading);

                for path in &all {
                    let alone = BTreeSet::from([path.clone()]);
                    let reach = model::graph::reach(&alone, &edges);
                    let id = graph.file(path).ok_or("a drawn file is frozen")?;
                    for (column, held) in drawn.iter().enumerate() {
                        let wanted = !reach.is_disjoint(held);

                        assert_eq!(
                            closure.reaches(id, column),
                            wanted,
                            "seed {seed}: {reading:?} {universe:?} {path} {column}"
                        );
                        beyond += usize::from(wanted && !held.contains(path));
                    }
                    assert!(!closure.reaches(id, 6));
                    for (column, target) in all.iter().enumerate() {
                        assert_eq!(
                            each.reaches(id, column),
                            reach.contains(target),
                            "seed {seed}: {reading:?} {universe:?} {path} {target}"
                        );
                    }
                }
            }
        }
    }

    Ok(beyond)
}

/// A view's components numbered sinks first are the model's, and every edge of the model goes to the same number or a smaller one, on the first half of the drawn graphs within each universe.
///
/// Scenario: the first 150 of the drawn graphs, from the seeds 0 to 149, whose edges into two or more files of one manner from one file stand as target sets. Under each of the 42 readings, within every file, within the source files and within a set of the files drawn, the view's components numbered sinks first are read; and the model's graph within the same files is asked for its components by its reach, each file outside the universe one alone.
///
/// Expected behavior:
/// - under each reading and universe, the components as sets are the model's, each file outside the universe alone;
/// - each component's files stand in the order of their paths;
/// - every edge that the model follows within the universe goes from a file to one whose number is the same where the two share a component, and smaller where not;
/// - of the 18,900 views, at least 500 hold a component of two files or more, and at least 5,000 edges compared go between two components.
#[test]
fn a_view_s_components_numbered_sinks_first_are_the_model_s_within_each_universe() {
    let (joined, across) = condensed_over(0..150).unwrap();

    assert!(joined >= 500 && across >= 5_000, "{joined}, {across}");
}

/// A view's components numbered sinks first are the model's on the second half of the drawn graphs.
///
/// Scenario: as the first half's test, over the seeds 150 to 299.
///
/// Expected behavior:
/// - each view's components and numbers are as in the first half;
/// - the views hold as many of each sort as in the first half.
#[test]
fn a_view_s_components_numbered_sinks_first_of_the_second_half_are_the_model_s() {
    let (joined, across) = condensed_over(150..300).unwrap();

    assert!(joined >= 500 && across >= 5_000, "{joined}, {across}");
}

/// A view's closure gives each file the columns that the model's reach finds it reaching, on the first half of the drawn graphs within each universe.
///
/// Scenario: the first 150 of the drawn graphs, from the seeds 0 to 149, read under each of the 42 readings within each of the three universes. Six columns are drawn for each graph, each a set of its files, each file in one once in four; the view's closure is taken on them, and on each of the graph's files alone, a column for each; and the model's graph within the universe is asked, for each file, which files its reach holds, a file outside the universe reaching itself alone.
///
/// Expected behavior:
/// - for each file and each column, the closure says that the file reaches the column exactly where the model's reach of the file holds a file of the column;
/// - for each file and each file of the graph, the closure on each file alone says that the one reaches the other exactly where the model's reach of the one holds the other;
/// - no file reaches a seventh column, past the last;
/// - of the 1,134,000 answers or fewer, at least 10,000 are a file reaching a column by an edge or more, the file itself outside the column.
#[test]
fn a_view_s_closure_gives_each_file_the_columns_that_the_model_s_reach_finds() {
    let beyond = closure_over(0..150).unwrap();

    assert!(beyond >= 10_000, "{beyond}");
}

/// A view's closure gives each file the columns that the model's reach finds, on the second half of the drawn graphs.
///
/// Scenario: as the first half's test, over the seeds 150 to 299.
///
/// Expected behavior:
/// - each file's columns are the model's, as in the first half;
/// - the answers hold as many of each sort as in the first half.
#[test]
fn a_view_s_closure_of_the_second_half_gives_the_columns_that_the_model_s_reach_finds() {
    let beyond = closure_over(150..300).unwrap();

    assert!(beyond >= 10_000, "{beyond}");
}
