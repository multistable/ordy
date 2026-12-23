// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of overlays and of two graphs aligned draw: an overlay over a graph frozen with the lines of its statements, and the graph that the overlay assumes given to the reference model; `rebuilt.rs` gives it again to a builder.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use fastrand::Rng;
use ordy_graph::{
    Certainty, Edge, Entering, Fails, Gives, Graph, Head, Kind, Loads, Missed, Overlay, Role, Row,
};

use super::rebuilt::kind_of;
use crate::drawn::{Content, entry, hop_word};

/// The label of an import statement, which an import added is known by.
pub(crate) const STATEMENT: &str = "import statement";

/// The paths that an overlay adds where the graph holds no file: one before
/// every path that a graph is drawn from, some between them, and some after
/// them, by the order of their bytes.
const NEW: [&str; 6] = [
    "0.py",
    "a/new.py",
    "pkg/new.py",
    "tests/test_new.py",
    "zzz.py",
    "𝔸.py",
];

/// The labels that an edge given whole is drawn with, beside the graph's:
/// one before the label of an import statement and one after every label.
const LABELS: [&str; 3] = ["a call", STATEMENT, "zz drawn"];

/// The external packages that an edge given whole into one is drawn into,
/// beside the graph's: one before them all and one after.
const PACKAGES: [&str; 2] = ["aaa_drawn", "zzz_drawn"];

/// The names that a name's giving or a module name is drawn with, beside
/// the graph's: one of one part that sorts before them all, one that sorts
/// after them all, one under a name that no graph gives, and the name of an
/// external package that a graph's edge goes into.
const NAMES: [&str; 4] = ["aaa", "zzz", "nowhere.x", "requests"];

/// The names that a missing import given whole is drawn with, beside the
/// graph's: dots alone, dots before a name, and a name from the top under
/// a first part that no graph gives.
const MISSED: [&str; 3] = [".", "..rel", "nowhere.gone"];

/// An overlay as it is drawn: the pairs cut, the imports added, the files
/// added, each by its paths, the files whose edges or edges into external
/// packages are given whole, the files removed, the module names given and
/// what each name given gives.
#[derive(Clone, Debug, Default)]
pub(crate) struct Assumed {
    /// The pairs cut.
    pub(crate) cuts: BTreeSet<(String, String)>,
    /// The imports added.
    pub(crate) adds: BTreeSet<(String, String)>,
    /// The files added.
    pub(crate) files: BTreeSet<String>,
    /// The files whose edges are given whole, each with its edges.
    pub(crate) edges: BTreeMap<String, BTreeSet<Row>>,
    /// The files whose edges into external packages are given whole, each
    /// with them.
    pub(crate) entering: BTreeMap<String, BTreeSet<Entering>>,
    /// The files removed.
    pub(crate) removed: BTreeSet<String>,
    /// The files whose module name is given, each with it or none.
    pub(crate) modules: BTreeMap<String, Option<String>>,
    /// The names whose giving is given, each with what it gives.
    pub(crate) names: BTreeMap<String, Gives>,
    /// The files whose missing imports are given whole, each with them.
    pub(crate) missing: BTreeMap<String, BTreeSet<Missed>>,
}

impl Assumed {
    /// Returns the overlay of what is drawn, each said once, the files
    /// first and the cuts last, in the reverse of their order; none where
    /// it refuses a path.
    pub(crate) fn overlay(&self) -> Option<Overlay> {
        let mut overlay = Overlay::default();
        for path in self.files.iter().rev() {
            overlay.file(path).ok()?;
        }
        for (from, to) in self.adds.iter().rev() {
            overlay.add(from, to).ok()?;
        }
        for (from, to) in self.cuts.iter().rev() {
            overlay.cut(from, to).ok()?;
        }
        for (from, edges) in &self.edges {
            overlay.edges(from, edges.clone()).ok()?;
        }
        for (from, edges) in &self.entering {
            overlay.externals(from, edges.clone()).ok()?;
        }
        for path in self.removed.iter().rev() {
            overlay.remove(path).ok()?;
        }
        for (path, module) in &self.modules {
            overlay.module(path, module.as_deref()).ok()?;
        }
        for (name, gives) in &self.names {
            overlay.gives(name, gives.clone()).ok()?;
        }
        for (path, missing) in &self.missing {
            overlay.missing(path, missing.clone()).ok()?;
        }
        Some(overlay)
    }

    /// Returns the paths that the overlay adds to `graph`: each file added,
    /// each end of an import added, each file whose edges are given whole
    /// and each of their targets, each file whose edges into external
    /// packages or module name are given, and each file that a name given
    /// gives, where the graph holds no file.
    pub(crate) fn added(&self, graph: &Graph<'_, Head>) -> BTreeSet<String> {
        let ends = self.adds.iter().flat_map(|(from, to)| [from, to]);
        let given = self
            .edges
            .iter()
            .flat_map(|(from, edges)| std::iter::once(from).chain(edges.iter().map(|(to, ..)| to)));
        let named = self.names.values().flat_map(|gives| match gives {
            Gives::Files(paths) => paths.iter().collect(),
            Gives::Package | Gives::Nothing => Vec::new(),
        });
        let paths = self.files.iter().chain(ends).chain(given).chain(named);
        let paths = paths.chain(self.entering.keys()).chain(self.modules.keys());
        let paths = paths.chain(self.missing.keys());
        paths
            .filter(|path| graph.file(path).is_none())
            .cloned()
            .collect()
    }
}

/// Returns an overlay drawn from `rng` over `graph`: up to 3 cuts, most of
/// two files that an edge joins and some of two that none does; up to 3
/// imports added, between the graph's files and from and to paths that it
/// does not hold; and up to 2 files added, some of them the graph's.
pub(crate) fn assumed(graph: &Graph<'_, Head>, rng: &mut Rng) -> Assumed {
    let paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let joined: Vec<(&str, &str)> = graph
        .files()
        .flat_map(|file| graph.edges_from(file))
        .filter_map(|edge| Some((graph.path(edge.from)?, graph.path(edge.to)?)))
        .collect();
    let any = |rng: &mut Rng, new: bool| -> String {
        let from_new = new && rng.usize(0..3) == 0;
        let path = if from_new {
            rng.choice(NEW)
        } else {
            rng.choice(&paths).copied()
        };
        path.unwrap_or("0.py").to_owned()
    };
    let mut assumed = Assumed::default();
    for _ in 0..rng.usize(0..=3) {
        let pair = rng.choice(&joined).filter(|_| rng.usize(0..4) != 0);
        let (from, to) = pair.map_or_else(
            || (any(rng, false), any(rng, false)),
            |(from, to)| ((*from).to_owned(), (*to).to_owned()),
        );
        assumed.cuts.insert((from, to));
    }
    for _ in 0..rng.usize(0..=3) {
        let pair = (any(rng, true), any(rng, true));
        assumed.adds.insert(pair);
    }
    for _ in 0..rng.usize(0..=2) {
        let path = any(rng, true);
        assumed.files.insert(path);
    }
    assumed
}

/// Returns an overlay drawn from `rng` over `graph` as [`assumed`] draws
/// one, with one or two files, the graph's or added, each given up to four
/// edges whole: to the graph's files or to paths added, each with a
/// certainty, a hop word, a label, one of the graph's or of [`LABELS`], and
/// a line drawn; and at most one file given up to three edges into
/// external packages whole, each into one of the graph's or of
/// [`PACKAGES`], with a hop word and a line drawn.
pub(crate) fn given_whole(graph: &Graph<'_, Head>, rng: &mut Rng) -> Assumed {
    let mut assumed = assumed(graph, rng);
    let paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let held = graph.files().flat_map(|file| graph.edges_from(file));
    let mut labels: Vec<&str> = held
        .filter_map(|edge| graph.label(edge.mechanism))
        .collect();
    labels.extend(LABELS);
    let any = |rng: &mut Rng| -> String {
        let path = if rng.usize(0..3) == 0 {
            rng.choice(NEW)
        } else {
            rng.choice(&paths).copied()
        };
        path.unwrap_or("0.py").to_owned()
    };
    for _ in 0..rng.usize(1..=2) {
        let from = any(rng);
        let mut edges = BTreeSet::new();
        for _ in 0..rng.usize(0..=4) {
            let to = any(rng);
            let certainty = if rng.bool() {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            let loads = hop_word(rng.usize(0..3));
            let label = rng.choice(&labels).copied().unwrap_or(STATEMENT);
            edges.insert((to, certainty, loads, label.to_owned(), drawn_line(rng)));
        }
        assumed.edges.insert(from, edges);
    }
    let held = graph.files().flat_map(|file| graph.externals_from(file));
    let mut packages: Vec<&str> = held
        .filter_map(|edge| graph.external_name(edge.package))
        .collect();
    packages.extend(PACKAGES);
    for _ in 0..rng.usize(0..=1) {
        let from = any(rng);
        let mut edges = BTreeSet::new();
        for _ in 0..rng.usize(0..=3) {
            let name = rng.choice(&packages).copied().unwrap_or("aaa_drawn");
            let (loads, means) = entry(rng.usize(0..9));
            edges.insert((name.to_owned(), loads, means, drawn_line(rng)));
        }
        assumed.entering.insert(from, edges);
    }
    assumed
}

/// Returns an overlay drawn from `rng` over `graph` as [`given_whole`]
/// draws one, with up to two of the graph's files that it names nothing of
/// removed; up to two files, the graph's or added, given a module name,
/// one of the graph's names or of [`NAMES`], or none; and up to two names,
/// the graph's or of [`NAMES`], each given what it gives: up to two files,
/// the graph's or added, a package with no file, or nothing; and at most
/// one file, the graph's or added, given up to three missing imports
/// whole, each of a name of the graph's or of [`MISSED`], with a hop word,
/// a line and how it fails drawn.
pub(crate) fn renamed(graph: &Graph<'_, Head>, rng: &mut Rng) -> Assumed {
    let mut assumed = given_whole(graph, rng);
    let paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let ends = assumed.cuts.iter().chain(&assumed.adds);
    let whole = assumed.edges.iter().flat_map(|(from, edges)| {
        std::iter::once(from.clone()).chain(edges.iter().map(|(to, ..)| to.clone()))
    });
    let mentioned: BTreeSet<String> = ends
        .flat_map(|(from, to)| [from.clone(), to.clone()])
        .chain(whole)
        .chain(assumed.files.iter().cloned())
        .chain(assumed.entering.keys().cloned())
        .collect();
    let free: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|path| !mentioned.contains(*path))
        .collect();
    for _ in 0..rng.usize(0..=2) {
        assumed
            .removed
            .extend(rng.choice(&free).map(|path| (*path).to_owned()));
    }
    let left: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|path| !assumed.removed.contains(*path))
        .chain(NEW)
        .collect();
    let mut names: Vec<&str> = graph.given().map(|(name, _)| name).collect();
    names.extend(NAMES);
    for _ in 0..rng.usize(0..=2) {
        let path = rng.choice(&left).copied().unwrap_or("0.py");
        let module = rng.choice(&names).filter(|_| rng.usize(0..4) != 0);
        let module = module.map(|name| (*name).to_owned());
        assumed.modules.insert(path.to_owned(), module);
    }
    for _ in 0..rng.usize(0..=2) {
        let name = rng.choice(&names).copied().unwrap_or("aaa");
        let giving = match rng.usize(0..4) {
            0 => Gives::Package,
            1 => Gives::Nothing,
            _ => {
                let mut files = BTreeSet::new();
                for _ in 0..rng.usize(1..=2) {
                    files.extend(rng.choice(&left).map(|path| (*path).to_owned()));
                }
                Gives::Files(files)
            }
        };
        assumed.names.insert(name.to_owned(), giving);
    }
    let mut missed: Vec<&str> = graph
        .files()
        .flat_map(|file| graph.missing_from(file))
        .map(|missing| missing.name)
        .collect();
    missed.extend(MISSED);
    for _ in 0..rng.usize(0..=1) {
        let path = rng.choice(&left).copied().unwrap_or("0.py");
        let mut missing = BTreeSet::new();
        for _ in 0..rng.usize(0..=3) {
            let name = rng.choice(&missed).copied().unwrap_or(".");
            let fails = Fails::of(rng.u8(0..32)).unwrap_or_default();
            missing.insert((
                name.to_owned(),
                hop_word(rng.usize(0..3)),
                drawn_line(rng),
                fails,
            ));
        }
        assumed.missing.insert(path.to_owned(), missing);
    }
    assumed
}

/// Returns a line drawn from `rng`: none, or one of the first six.
pub(super) fn drawn_line(rng: &mut Rng) -> Option<NonZeroU32> {
    NonZeroU32::new(rng.u32(0..=6))
}

/// Returns what the page's statement on an edge given twice makes of
/// `edges`: one edge for each two files, hop word and mechanism, certain
/// where any of those given is certain.
pub(crate) fn once<'edge>(
    edges: impl IntoIterator<Item = &'edge model::Edge>,
) -> BTreeSet<model::Edge> {
    let mut certain: BTreeMap<_, model::Certainty> = BTreeMap::new();
    for edge in edges {
        let key = (
            edge.from.clone(),
            edge.to.clone(),
            edge.loads,
            edge.mechanism.clone(),
        );
        let held = certain.entry(key).or_insert(edge.certainty);
        if edge.certainty == model::Certainty::Certain {
            *held = model::Certainty::Certain;
        }
    }
    certain
        .into_iter()
        .map(|((from, to, loads, mechanism), certainty)| {
            model::Edge::known(&from, &to, certainty, loads, &mechanism)
        })
        .collect()
}

/// Returns the reference model's graph of `content` that `assumed` assumes:
/// its files and the files added; its edges, less those between a pair cut,
/// with each import added, certain, at import, by an import statement; and
/// its test files, with each file added that the model reads as one. None
/// where the model refuses it.
pub(crate) fn modelled(
    content: &Content,
    assumed: &Assumed,
    added: &BTreeSet<String>,
) -> Option<model::Graph> {
    let held = content.modelled().ok()?;
    let mut files: Vec<String> = held.files().to_vec();
    files.extend(added.iter().cloned());
    let kept = held
        .edges()
        .iter()
        .filter(|edge| !assumed.cuts.contains(&(edge.from.clone(), edge.to.clone())));
    let mut edges: Vec<model::Edge> = kept.cloned().collect();
    for (from, to) in &assumed.adds {
        let edge = model::Edge::known(
            from,
            to,
            model::Certainty::Certain,
            model::Loads::AtImport,
            STATEMENT,
        );
        edges.push(edge);
    }
    let mut tests: Vec<String> = held.tests().to_vec();
    tests.extend(
        added
            .iter()
            .filter(|path| kind_of(path) == Kind::Test)
            .cloned(),
    );
    let graph = model::Graph::new(files, edges, held.units().to_vec()).ok()?;
    graph.with_tests(tests).ok()
}

/// Returns each edge of `graph` as an edge of the model; none where the
/// graph gives an id that it does not read back.
pub(crate) fn model_edges(graph: &Graph<'_, Head>) -> Option<Vec<model::Edge>> {
    let edges = graph.files().flat_map(|file| graph.edges_from(file));
    edges.map(|edge| as_model(graph, edge)).collect()
}

/// Returns `edge`, an edge of `graph`, as an edge of the model; none where
/// the graph does not read back its ids.
pub(crate) fn as_model<R: Role>(graph: &Graph<'_, R>, edge: Edge<R>) -> Option<model::Edge> {
    let certainty = match edge.certainty {
        Certainty::Certain => model::Certainty::Certain,
        Certainty::Possible => model::Certainty::Possible,
    };
    let loads = match edge.loads {
        Loads::AtImport => model::Loads::AtImport,
        Loads::Later => model::Loads::Later,
        Loads::ForTypes => model::Loads::ForTypes,
    };
    Some(model::Edge::known(
        graph.path(edge.from)?,
        graph.path(edge.to)?,
        certainty,
        loads,
        graph.label(edge.mechanism)?,
    ))
}
