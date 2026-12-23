// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held equal to the reference model's reading of a codebase as written, on codebases drawn from seeds; `link/pinned.rs` holds the pin beside `LINKER`, `link/relink.rs` some files relinked equal to the whole codebase linked, `link/changed.rs` a change's candidates, `link/head.rs` the head written from its base, `link/opened.rs` that head under an open start, `link/projects.rs` over several projects, `link/asks.rs` the names asked kept as bytes, `link/alike.rs` that linking reads no part of a file's header, and `link/spread.rs` linking in pieces equal to linking in turn.

use std::collections::{BTreeMap, BTreeSet};

use fastrand::Rng;
use model::graph::{self, Edge};
use model::written::{
    Fails, Given as Looked, PARENT_PACKAGE, Raised, look_up, module_name, read_ignoring, writable,
};
use ordy_graph::{
    Builder, Certainty, Codebase, Graph, Head, Loads, Means, Snapshot, link_ignoring,
};

use crate::written::{Written, written};

mod alike;
mod asks;
mod changed;
mod head;
mod opened;
mod pinned;
mod projects;
mod relink;
mod spread;

/// Returns the builder that `link` gives for `drawn`, its files given in
/// an order drawn from `rng`.
pub(crate) fn built(drawn: &Written, rng: &mut Rng) -> Option<Builder> {
    built_ignoring(drawn, rng, &|_| false)
}

/// Returns the builder that `link_ignoring` gives for `drawn`, its files
/// given in an order drawn from `rng`, where `ignored` says which paths the
/// repository's own ignore rules ignore.
pub(crate) fn built_ignoring(
    drawn: &Written,
    rng: &mut Rng,
    ignored: &dyn Fn(&str) -> bool,
) -> Option<Builder> {
    let facts = drawn.facts();
    let mut files: Vec<ordy_graph::Written<'_>> = drawn
        .paths
        .iter()
        .zip(&facts)
        .map(|(path, facts)| ordy_graph::Written {
            path,
            kind: Written::kind(path),
            facts,
        })
        .collect();
    rng.shuffle(&mut files);
    let found = drawn.found_to_link();
    let codebase = Codebase {
        files,
        found: &found,
        lazy: drawn.lazy,
    };
    link_ignoring(&codebase, ignored).ok()
}

/// Returns the snapshot that `drawn`, linked, freezes to,
/// its files given in an order drawn from `rng`.
pub(crate) fn linked(drawn: &Written, rng: &mut Rng) -> Option<Snapshot> {
    built(drawn, rng)?.freeze().ok()
}

/// Returns the model's hop word for `loads`.
pub(crate) const fn hop_word(loads: Loads) -> graph::Loads {
    match loads {
        Loads::AtImport => graph::Loads::AtImport,
        Loads::Later => graph::Loads::Later,
        Loads::ForTypes => graph::Loads::ForTypes,
    }
}

/// Returns the model's word for `means`.
pub(crate) const fn meant(means: Means) -> graph::Means {
    match means {
        Means::Statement => graph::Means::Statement,
        Means::Declaration => graph::Means::Declaration,
        Means::Call => graph::Means::Call,
    }
}

/// Returns `edge`, an edge of `graph`, as the model holds an edge.
pub(crate) fn as_modelled(graph: &Graph<'_, Head>, edge: ordy_graph::Edge<Head>) -> Edge {
    let certainty = match edge.certainty {
        Certainty::Certain => graph::Certainty::Certain,
        Certainty::Possible => graph::Certainty::Possible,
    };
    Edge::known(
        graph.path(edge.from).unwrap_or_default(),
        graph.path(edge.to).unwrap_or_default(),
        certainty,
        hop_word(edge.loads),
        graph.label(edge.mechanism).unwrap_or_default(),
    )
}

/// Returns the edges between the files of `graph`, as the model holds
/// edges, in the model's order.
pub(crate) fn edges(graph: &Graph<'_, Head>) -> Vec<Edge> {
    let mut edges: Vec<Edge> = graph
        .files()
        .flat_map(|file| graph.edges_from(file))
        .map(|edge| as_modelled(graph, edge))
        .collect();
    edges.sort();
    edges
}

/// What a graph keeps of the outside: each edge into an external package
/// and each missing import, by its file, its name and its hop word.
pub(crate) type Outside = BTreeSet<(String, String, graph::Loads)>;

/// Returns the edges into external packages and the missing imports of
/// `graph`.
pub(crate) fn outside(graph: &Graph<'_, Head>) -> (Outside, Outside) {
    let mut external = Outside::new();
    let mut missing = Outside::new();
    for file in graph.files() {
        let path = graph.path(file).unwrap_or_default().to_owned();
        for edge in graph.externals_from(file) {
            let root = graph
                .external_name(edge.package)
                .unwrap_or_default()
                .to_owned();
            external.insert((path.clone(), root, hop_word(edge.loads)));
        }
        for import in graph.missing_from(file) {
            missing.insert((path.clone(), import.name.to_owned(), hop_word(import.loads)));
        }
    }
    (external, missing)
}

/// How each missing import of a graph fails, by its file, its name and its
/// hop word, as the model holds it: whether it is caught, whether it is
/// looked up in a module, the class that its failure raises, whether a
/// file on its way reaches one that installs names, and whether the file of
/// its missing part would stand at an ignored path.
pub(crate) type Failing = BTreeMap<(String, String, graph::Loads), Fails>;

/// Returns how each missing import of `graph` fails.
pub(crate) fn failing(graph: &Graph<'_, Head>) -> Failing {
    let mut failing = Failing::new();
    for file in graph.files() {
        let path = graph.path(file).unwrap_or_default().to_owned();
        for import in graph.missing_from(file) {
            let fails = graph.missing_fails(import).unwrap_or_default();
            let key = (path.clone(), import.name.to_owned(), hop_word(import.loads));
            let raised = match fails.raised {
                ordy_graph::Raised::ModuleNotFoundError => Raised::ModuleNotFoundError,
                ordy_graph::Raised::ImportError => Raised::ImportError,
            };
            let fails = Fails {
                caught: fails.caught,
                in_a_module: fails.in_a_module,
                raised,
                installed: fails.installed,
                certainty: match fails.certainty {
                    Certainty::Certain => graph::Certainty::Certain,
                    Certainty::Possible => graph::Certainty::Possible,
                },
            };
            failing.insert(key, fails);
        }
    }
    failing
}

/// Returns how each missing import of `as_read` fails, as [`failing`]
/// gives it of a graph.
pub(crate) fn failing_read(as_read: &model::written::AsRead) -> Failing {
    as_read
        .missing_fails
        .iter()
        .map(|(import, fails)| {
            let key = (import.file.clone(), import.name.clone(), import.loads);
            (key, *fails)
        })
        .collect()
}

/// Returns whether the ignore rules drawn for the seed `seed` ignore `path`:
/// one path in two, as a hash of the seed and the path says.
fn ignores(seed: u64, path: &str) -> bool {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325 ^ seed;
    for byte in path.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash.is_multiple_of(2)
}

/// Linking reads the edges, the edges into external packages and the missing imports that the reference model reads.
///
/// Scenario: 700 codebases are drawn from the seeds 0 to 699 by `written`: up to 14 files in 1 to 4 folders, under one of eight lists of roots, nested roots and a root that is a package among them, with packages with and without an `__init__.py`, modules beside packages, and files that no statement can name; each file with up to 5 imports, by `import`, by `from` and by a star, named from the top and by 1 to 3 dots, three in four of the names from the top among those that the paths spell, some written `lazy`, standing in twelve places, a main guard among them, each on one of the lines 2 to 9, one file in two with one of its imports written once more on a drawn line and one in three with its first `from a import b` written as `import a.b` on the line below, and up to 3 definitions, `__getattr__` among their names and among the names that an import is given to bind; one file in three lists up to 3 modules as lazy, and one codebase in five runs under the lazy mode `all`. Each is given to the model with the hop word of each statement and the names that each file binds, and to `link_ignoring` as files with their facts, twice, each time in a shuffled order, and what it gives is frozen and opened; to both, one path in two is ignored, as a hash of the seed and the path says.
///
/// Expected behavior:
/// - the codebase linked again, its files in another order, freezes to the same bytes;
/// - the edges between files are the model's, each with its certainty, its hop word and its label;
/// - the edges into external packages are the model's, each by its file, its package's name and its hop word;
/// - the missing imports are the model's, each by its file, its name and its hop word, and each fails as the model's does: caught or not, looked up in a module or not, by the class that its failure raises, installed or not, and at an ignored path or not, the `try` clause of each file catching as `Written::catches` says and each file installing names as `Written::installs` says;
/// - each missing import at an ignored path keeps the least such path, the model's;
/// - the draws hold at least 3,000 edges, 100 of them possible and 700 by a parent package, 1,000 later and 800 for types only, 1,500 edges into external packages and 1,500 missing imports, 60 of them caught, 250 looked up in a module, 1,200 raising a plain `ImportError`, 80 installed, 1,200 neither caught, looked up in a module nor installed, 60 at an ignored path, and 2,000 not.
#[test]
fn linking_reads_the_edges_the_external_packages_and_the_missing_imports_that_the_model_reads() {
    let mut census = [0_usize; 14];
    for seed in 0..700 {
        let mut rng = Rng::with_seed(seed);
        let drawn = written(&mut rng);
        let ignored = |path: &str| ignores(seed, path);
        let as_read = read_ignoring(&drawn.modelled(), &ignored);

        let builder = built_ignoring(&drawn, &mut rng, &ignored).unwrap();
        let ignored_at: BTreeMap<(String, String, graph::Loads), String> = builder
            .ignored()
            .into_iter()
            .map(|each| ((each.file, each.name, hop_word(each.loads)), each.at))
            .collect();
        let snapshot = builder.freeze().unwrap();
        let again = built_ignoring(&drawn, &mut rng, &ignored).unwrap();
        let again = again.freeze().unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        assert_eq!(snapshot.as_bytes(), again.as_bytes(), "seed {seed}");
        assert_eq!(edges(&graph), as_read.edges, "seed {seed}: {drawn:?}");
        let (external, missing) = outside(&graph);
        let expected: Outside = as_read
            .external
            .iter()
            .map(|edge| (edge.file.clone(), edge.package.clone(), edge.loads))
            .collect();
        assert_eq!(external, expected, "seed {seed}: {drawn:?}");
        let expected: Outside = as_read
            .missing
            .iter()
            .map(|import| (import.file.clone(), import.name.clone(), import.loads))
            .collect();
        assert_eq!(missing, expected, "seed {seed}: {drawn:?}");
        let fails = failing(&graph);
        assert_eq!(fails, failing_read(&as_read), "seed {seed}: {drawn:?}");
        let expected: BTreeMap<(String, String, graph::Loads), String> = as_read
            .ignored_at
            .iter()
            .map(|(import, at)| {
                (
                    (import.file.clone(), import.name.clone(), import.loads),
                    at.clone(),
                )
            })
            .collect();
        assert_eq!(ignored_at, expected, "seed {seed}: {drawn:?}");
        let count_fails =
            |holds: &dyn Fn(&Fails) -> bool| fails.values().filter(|f| holds(f)).count();
        census[7] += count_fails(&|fails| fails.caught);
        census[8] += count_fails(&|fails| fails.in_a_module);
        census[9] += count_fails(&|fails| fails.raised == Raised::ImportError);
        census[10] += count_fails(&|fails| fails.installed);
        census[11] += count_fails(&|fails| !fails.caught && !fails.in_a_module && !fails.installed);
        census[12] += count_fails(&|fails| fails.certainty == graph::Certainty::Possible);
        census[13] += count_fails(&|fails| fails.certainty == graph::Certainty::Certain);
        let count =
            |holds: &dyn Fn(&Edge) -> bool| as_read.edges.iter().filter(|e| holds(e)).count();
        census[0] += as_read.edges.len();
        census[1] += count(&|edge| edge.certainty == graph::Certainty::Possible);
        census[2] += count(&|edge| edge.mechanism == PARENT_PACKAGE);
        census[3] += count(&|edge| edge.loads == graph::Loads::Later);
        census[4] += count(&|edge| edge.loads == graph::Loads::ForTypes);
        census[5] += external.len();
        census[6] += missing.len();
    }
    let floors = [
        3_000, 100, 700, 1_000, 800, 1_500, 1_500, 60, 250, 1_200, 80, 1_200, 60, 2_000,
    ];
    for (count, floor) in census.iter().zip(floors) {
        assert!(*count >= floor, "{census:?}");
    }
}

/// Returns the path of `file` from `root`, where the root holds it.
fn under<'file>(root: &str, file: &'file str) -> Option<&'file str> {
    if root == "." {
        Some(file)
    } else {
        file.strip_prefix(root)?.strip_prefix('/')
    }
}

/// Returns every dotted name that a statement can write and that a path
/// of `drawn` spells under one of its roots: the path's folders, one after
/// the other, and then the file's name less its ending `.py`.
fn spelled(drawn: &Written) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for root in &drawn.roots {
        for path in drawn.paths.iter().filter_map(|path| under(root, path)) {
            let mut parts: Vec<&str> = path.split('/').collect();
            let file = parts.pop().unwrap_or_default();
            for count in 1..=parts.len() {
                names.insert(parts.iter().take(count).copied().collect::<Vec<_>>());
            }
            if let Some(module) = file.strip_suffix(".py") {
                parts.push(module);
                names.insert(parts);
            }
        }
    }
    names
        .into_iter()
        .filter(|parts| parts.iter().all(|part| writable(part)))
        .map(|parts| parts.join("."))
        .collect()
}

/// Returns every dotted name among those that the paths of `drawn` spell
/// that gives some file of `codebase` something by the model, with every
/// file that it gives one of them, in the order of their paths: none for
/// a name that gives a package with no file.
pub(crate) fn given_to_some_file(
    drawn: &Written,
    codebase: &model::Codebase,
) -> BTreeMap<String, Vec<String>> {
    let mut expected: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for name in spelled(drawn) {
        for asker in &drawn.paths {
            for looked in look_up(&name, asker, codebase) {
                let files = match looked.gives {
                    Looked::File(file) => vec![file],
                    Looked::Package => Vec::new(),
                    Looked::Nothing => continue,
                };
                expected.entry(name.clone()).or_default().extend(files);
            }
        }
    }
    let listed = |(name, files): (String, BTreeSet<String>)| (name, files.into_iter().collect());
    expected.into_iter().map(listed).collect()
}

/// Linking gives each file the module name, and each dotted name what it gives, that the reference model gives.
///
/// Scenario: the 600 codebases of the seeds 0 to 599 are drawn by `written`, under roots that are given, linked in a shuffled order, frozen and opened. Every dotted name that a statement can write and that a path spells under a root, by its folders and its file's name, is looked up by the model for each file of the codebase.
///
/// Expected behavior:
/// - each file has the kind that it was given, and the module name that the model gives it, or none;
/// - the dotted names that give something are those among the names spelled that the model gives some file something for, each with every file that the model gives one of them, or with none for a package with no file;
/// - the draws hold at least 1,500 files with no module name, 500 packages with no file, and 200 names that give a file other than as its module name.
#[test]
fn linking_gives_each_file_the_module_name_and_each_dotted_name_what_the_model_gives() {
    let mut census = [0_usize; 3];
    for seed in 0..600 {
        let mut rng = Rng::with_seed(seed);
        let drawn = written(&mut rng);
        let codebase = drawn.modelled();

        let snapshot = linked(&drawn, &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        for path in &drawn.paths {
            let file = graph.file(path).unwrap();
            let expected = module_name(path, &codebase);
            assert_eq!(graph.kind(file), Some(Written::kind(path)), "seed {seed}");
            assert_eq!(
                graph.module(file),
                expected.as_deref(),
                "seed {seed}: {path}"
            );
            census[0] += usize::from(expected.is_none());
        }
        let expected = given_to_some_file(&drawn, &codebase);
        let given: BTreeMap<String, Vec<String>> = graph
            .given()
            .map(|(name, given)| {
                let files = graph.files_of(given).into_iter();
                let paths = files.filter_map(|file| graph.path(file)).map(str::to_owned);
                (name.to_owned(), paths.collect())
            })
            .collect();
        assert_eq!(given, expected, "seed {seed}: {drawn:?}");
        census[1] += expected.values().filter(|files| files.is_empty()).count();
        census[2] += expected
            .iter()
            .flat_map(|(name, files)| files.iter().map(move |file| (name, file)))
            .filter(|(name, file)| module_name(file, &codebase).as_ref() != Some(*name))
            .count();
    }
    for (count, floor) in census.iter().zip([1_500, 500, 200]) {
        assert!(*count >= floor, "{census:?}");
    }
}
