// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs that the tests draw from a seed, each given to the reference model as it was drawn and to a builder in a drawn order.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::Fails;
use ordy_graph::{BuildError, Builder, Certainty, Kind, Loads, Means, Snapshot};

/// The paths that a drawn graph takes its files from: names that differ
/// in case, in the characters around `.` in the order of bytes, in depth,
/// and in letters past ASCII.
const PATHS: [&str; 16] = [
    "A.py",
    "a-b.py",
    "a.py",
    "a.pyi",
    "a/b.py",
    "b.py",
    "pkg/__init__.py",
    "pkg/mod.py",
    "pkg/sub/__init__.py",
    "pkg/sub/leaf.py",
    "tests/conftest.py",
    "tests/test_a.py",
    "z.py",
    "zz.py",
    "é.py",
    "名.py",
];

/// The labels that a drawn edge takes its mechanism from.
pub(crate) const LABELS: [&str; 4] = [
    "import statement",
    "parent package",
    "folded string",
    "discovery",
];

/// The names that a drawn unit takes.
const UNITS: [&str; 4] = ["core", "lib", "tests", "αβ"];

/// The module names that a drawn file takes: names that are prefixes of
/// one another at a dot, and names that are not.
const MODULES: [&str; 12] = [
    "a",
    "a.b",
    "a.b.c",
    "ab",
    "pkg",
    "pkg.mod",
    "pkg.sub",
    "pkg.sub.leaf",
    "tests",
    "x.y",
    "z",
    "é.名",
];

/// An edge as it is drawn: its two paths, its manner.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Drawn {
    /// The path that the edge goes from.
    pub(crate) from: String,
    /// The path that it goes to.
    pub(crate) to: String,
    /// How sure the graph is of it.
    pub(crate) certain: bool,
    /// When its target loads: 0 at import, 1 later, 2 for types only.
    pub(crate) loads: usize,
    /// The label of its mechanism.
    pub(crate) label: &'static str,
}

/// The content of a drawn graph, each list in the order drawn.
#[derive(Clone, Debug, Default)]
pub(crate) struct Content {
    /// The files, each once: its path, and whether it is a test file.
    pub(crate) files: Vec<(String, bool)>,
    /// The edges, some of them twice, and some as certain and as possible.
    pub(crate) edges: Vec<Drawn>,
    /// The units: each name, and its paths.
    pub(crate) units: Vec<(String, Vec<String>)>,
    /// The files' module names: each path, and its name; no path and no
    /// name twice.
    pub(crate) modules: Vec<(String, String)>,
    /// What further dotted names give, none of them a module name: each
    /// name once, with the path of the file that it gives, or none for a
    /// package with no file.
    pub(crate) given: Vec<(String, Option<String>)>,
    /// The edges into external packages, some of them twice: each path,
    /// the package's import root, and the hop word with the means.
    pub(crate) externals: Vec<(String, &'static str, usize)>,
    /// The missing imports, some of them twice: each path, the name and
    /// the hop word.
    pub(crate) missing: Vec<(String, &'static str, usize)>,
}

/// The import roots that a drawn edge into an external package takes.
const ROOTS: [&str; 3] = ["attrs", "httpx", "requests"];

/// The names that a drawn missing import takes: names as a relative name
/// is written, dots alone among them, and dotted names from the top, each
/// taken only where it gives nothing and its first part gives something.
const MISSING: [&str; 6] = ["..rel", ".", "a.gone", "a.b.gone", "pkg.gone", "pkg.mod.x"];

/// Returns the hop word that `loads` stands for: 0 at import, 1 later, 2
/// for types only.
pub(crate) const fn hop_word(loads: usize) -> Loads {
    match loads {
        0 => Loads::AtImport,
        1 => Loads::Later,
        _ => Loads::ForTypes,
    }
}

/// Returns the hop word and the means that `drawn`, of 0 to 8, stands for:
/// the hop word that a third of it does, and by what the file names the
/// package, 0 a statement, 1 a declaration, 2 a call.
pub(crate) const fn entry(drawn: usize) -> (Loads, Means) {
    let means = match drawn % 3 {
        0 => Means::Statement,
        1 => Means::Declaration,
        _ => Means::Call,
    };
    (hop_word(drawn / 3), means)
}

/// Returns `means` in the engine's words.
pub(crate) const fn by(means: model::graph::Means) -> Means {
    match means {
        model::graph::Means::Statement => Means::Statement,
        model::graph::Means::Declaration => Means::Declaration,
        model::graph::Means::Call => Means::Call,
    }
}

/// Returns a text drawn from `texts`; the empty text where there is none.
fn one(rng: &mut Rng, texts: &[&'static str]) -> &'static str {
    rng.choice(texts).copied().unwrap_or_default()
}

/// Returns a graph drawn from `rng`: 1 to 10 files of both kinds; up to 24
/// edges of every hop word and of four labels, a third of them a second
/// giving of an earlier edge with a drawn certainty; up to 3 units, each
/// file in one of them or in none; a module name for about half the files;
/// up to 2 further dotted names that each give a file or a package with no
/// file; up to 6 edges into three external packages; and up
/// to 5 missing imports.
pub(crate) fn content(rng: &mut Rng) -> Content {
    let mut paths = PATHS.to_vec();
    rng.shuffle(&mut paths);
    paths.truncate(rng.usize(1..=10));
    let mut content = Content::default();
    for path in &paths {
        content.files.push(((*path).to_owned(), rng.bool()));
    }
    for _ in 0..rng.usize(0..=24) {
        let again = rng.choice(&content.edges).filter(|_| rng.usize(0..3) == 0);
        let mut edge = again.cloned().unwrap_or_else(|| Drawn {
            from: one(rng, &paths).to_owned(),
            to: one(rng, &paths).to_owned(),
            certain: false,
            loads: rng.usize(0..3),
            label: one(rng, &LABELS),
        });
        edge.certain = rng.bool();
        content.edges.push(edge);
    }
    let units = rng.usize(0..=3);
    content.units = UNITS
        .iter()
        .take(units)
        .map(|name| ((*name).to_owned(), Vec::new()))
        .collect();
    for path in &paths {
        let unit = rng.usize(0..=units);
        if let Some((_, files)) = content.units.get_mut(unit) {
            files.push((*path).to_owned());
        }
    }
    let mut names = MODULES.to_vec();
    rng.shuffle(&mut names);
    let mut names = names.into_iter();
    for (path, module) in paths.iter().zip(names.by_ref()) {
        if rng.bool() {
            content
                .modules
                .push(((*path).to_owned(), module.to_owned()));
        }
    }
    for name in names.take(rng.usize(0..=2)) {
        let file = rng.bool().then(|| one(rng, &paths).to_owned());
        content.given.push((name.to_owned(), file));
    }
    let mut held: BTreeSet<String> = content
        .modules
        .iter()
        .map(|(_, name)| name.clone())
        .chain(content.given.iter().map(|(name, _)| name.clone()))
        .collect();
    for name in held.clone() {
        let mut parent = name.as_str();
        while let Some((shorter, _)) = parent.rsplit_once('.') {
            if held.insert(shorter.to_owned()) {
                content.given.push((shorter.to_owned(), None));
            }
            parent = shorter;
        }
    }
    for _ in 0..rng.usize(0..=6) {
        let entering = (
            one(rng, &paths).to_owned(),
            one(rng, &ROOTS),
            rng.usize(0..9),
        );
        content.externals.push(entering);
    }
    for _ in 0..rng.usize(0..=5) {
        let name = one(rng, &MISSING);
        let first = name.split('.').next().unwrap_or_default();
        let fits = name.starts_with('.') || (!held.contains(name) && held.contains(first));
        let missing = (
            one(rng, &paths).to_owned(),
            if fits { name } else { "..rel" },
            rng.usize(0..3),
        );
        content.missing.push(missing);
    }
    content
}

/// One thing that a builder is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Given {
    /// The file at this place of the content's files.
    File(usize),
    /// The edge at this place.
    Edge(usize),
    /// The unit at this place.
    Unit(usize),
    /// The module name at this place.
    Module(usize),
    /// What the dotted name at this place gives.
    Gives(usize),
    /// The edge into an external package at this place.
    External(usize),
    /// The missing import at this place.
    Missing(usize),
}

impl Content {
    /// Returns the content as the reference model takes it, each list in
    /// the order drawn, with its test files; the model's refusal where it
    /// makes no graph.
    pub(crate) fn modelled(&self) -> Result<model::Graph, model::Malformed> {
        let files = self.files.iter().map(|(path, _)| path.clone()).collect();
        let tests = self.files.iter().filter(|(_, test)| *test);
        let tests = tests.map(|(path, _)| path.clone()).collect();
        let edges = self
            .edges
            .iter()
            .map(|edge| {
                let certainty = if edge.certain {
                    model::Certainty::Certain
                } else {
                    model::Certainty::Possible
                };
                let loads = match edge.loads {
                    0 => model::Loads::AtImport,
                    1 => model::Loads::Later,
                    _ => model::Loads::ForTypes,
                };
                model::Edge::known(&edge.from, &edge.to, certainty, loads, edge.label)
            })
            .collect();
        let units = self
            .units
            .iter()
            .map(|(name, files)| model::Unit {
                name: name.clone(),
                files: files.clone(),
            })
            .collect();
        model::Graph::new(files, edges, units)?.with_tests(tests)
    }

    /// Returns the order in which `rng` gives the content to a builder:
    /// everything once, and about a third of the files, of the edges, of
    /// the edges into external packages and of the missing imports a
    /// second time, all shuffled.
    pub(crate) fn order(&self, rng: &mut Rng) -> Vec<Given> {
        let mut order: Vec<Given> = (0..self.files.len())
            .map(Given::File)
            .chain((0..self.edges.len()).map(Given::Edge))
            .chain((0..self.units.len()).map(Given::Unit))
            .chain((0..self.modules.len()).map(Given::Module))
            .chain((0..self.given.len()).map(Given::Gives))
            .chain((0..self.externals.len()).map(Given::External))
            .chain((0..self.missing.len()).map(Given::Missing))
            .collect();
        let twice: Vec<Given> = order
            .iter()
            .copied()
            .filter(|given| match given {
                Given::File(_) | Given::Edge(_) | Given::External(_) | Given::Missing(_) => {
                    rng.usize(0..3) == 0
                }
                Given::Unit(_) | Given::Module(_) | Given::Gives(_) => false,
            })
            .collect();
        order.extend(twice);
        rng.shuffle(&mut order);
        order
    }

    /// Returns the content given to a builder in `order`, each unit's files
    /// shuffled by `rng`, and frozen; the freeze's refusal where it makes
    /// no graph.
    pub(crate) fn frozen(&self, order: &[Given], rng: &mut Rng) -> Result<Snapshot, BuildError> {
        let mut builder = Builder::default();
        for given in order {
            match *given {
                Given::File(at) => {
                    if let Some((path, test)) = self.files.get(at) {
                        builder.file(path, if *test { Kind::Test } else { Kind::Source });
                    }
                }
                Given::Edge(at) => {
                    if let Some(edge) = self.edges.get(at) {
                        let certainty = if edge.certain {
                            Certainty::Certain
                        } else {
                            Certainty::Possible
                        };
                        let loads = hop_word(edge.loads);
                        builder.edge(&edge.from, &edge.to, certainty, loads, edge.label, None);
                    }
                }
                Given::Unit(at) => {
                    if let Some((name, files)) = self.units.get(at) {
                        let mut files: Vec<&str> = files.iter().map(String::as_str).collect();
                        rng.shuffle(&mut files);
                        builder.unit(name, &files);
                    }
                }
                Given::Module(at) => {
                    if let Some((path, module)) = self.modules.get(at) {
                        builder.module(path, module);
                    }
                }
                Given::Gives(at) => match self.given.get(at) {
                    Some((name, Some(path))) => builder.gives(name, path),
                    Some((name, None)) => builder.package(name),
                    None => {}
                },
                Given::External(at) => {
                    if let Some((path, root, loads)) = self.externals.get(at) {
                        builder.external_by(path, root, entry(*loads), None);
                    }
                }
                Given::Missing(at) => {
                    if let Some((path, name, loads)) = self.missing.get(at) {
                        builder.missing(path, name, hop_word(*loads), None, Fails::default());
                    }
                }
            }
        }
        builder.freeze()
    }
}
