// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--cut A --to B` takes from the graph read up to a point: each edge by which a file of the first set loads a file of the second by its name, and each edge to a package that only the import statements so taken loaded on their way; and how many imports that is (13.8 to 13.10 of `docs/spec/profile.md`).

use std::collections::BTreeSet;

use graph::{
    BASEDIR, CONFTEST, Certainty, Cut, Edge, FileId, Graph, IMPORT_STATEMENT, MechanismId, Node,
    PARENT_PACKAGE, Point, Role, Set,
};

#[cfg(test)]
mod tests;

/// How a cut reads an edge of a file of its first set (2.7 of
/// `docs/spec/graph.md`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Manner {
    /// By an import statement, or through a basedir, to the file that it
    /// names: the edges that load the packages on their way.
    Imported,
    /// By its name otherwise: a string, a declaration, a discovery or a
    /// child program.
    Named,
    /// To a package loaded on the way, of the hop word of the statements
    /// that give it: by a parent package, or through a basedir to a
    /// package under whose folder the file reaches another file through
    /// one, of the same hop word (2.24, 2.79).
    OnTheWay,
    /// By where a file stands: pytest's loading of a conftest.
    Placed,
}

/// The two sets of a cut, as files of one graph, with the mechanisms that
/// the cut tells apart.
struct Ends<R: Role> {
    /// The files of the first set.
    from: BTreeSet<FileId<R>>,
    /// The files of the second set.
    to: BTreeSet<FileId<R>>,
    /// The mechanisms of a parent package, a conftest, an import statement
    /// and a basedir.
    mechanisms: [Option<MechanismId<R>>; 4],
}

impl<R: Role> Ends<R> {
    /// Returns the ends that `from` and `to` name on `graph`: their files,
    /// and neither's external packages, which are no files.
    fn of(graph: &Graph<'_, R>, from: &Set<R>, to: &Set<R>) -> Self {
        let mechanisms = [PARENT_PACKAGE, CONFTEST, IMPORT_STATEMENT, BASEDIR];
        Self {
            from: from.files(graph).collect(),
            to: to.files(graph).collect(),
            mechanisms: mechanisms.map(|label| graph.mechanism(label)),
        }
    }

    /// Returns the edges of `file` on `graph`, in order, each with how the
    /// cut reads it.
    fn read(&self, graph: &Graph<'_, R>, file: FileId<R>) -> Vec<(Edge<R>, Manner)> {
        let [parent, conftest, statement, basedir] = self.mechanisms;
        let by = |id: Option<MechanismId<R>>, edge: &Edge<R>| id == Some(edge.mechanism);
        let mut edges: Vec<Edge<R>> = graph.edges_from(file).collect();
        edges.sort_unstable();
        let packs = |edge: &Edge<R>| {
            let path = graph.path(edge.to).unwrap_or_default();
            let under = |other: &Edge<R>| {
                let within = graph
                    .path(other.to)
                    .is_some_and(|it| it.starts_with(&folder(path)));
                by(basedir, other) && other.loads == edge.loads && other.to != edge.to && within
            };
            path.ends_with("__init__.py") && edges.iter().any(under)
        };
        let manner = |edge: &Edge<R>| {
            if by(parent, edge) || by(basedir, edge) && packs(edge) {
                Manner::OnTheWay
            } else if by(conftest, edge) {
                Manner::Placed
            } else if by(statement, edge) || by(basedir, edge) {
                Manner::Imported
            } else {
                Manner::Named
            }
        };
        edges.iter().map(|edge| (*edge, manner(edge))).collect()
    }

    /// Returns whether the cut takes `edge`, read as `manner`: one by which
    /// a file of the first set loads a file of the second by its name, of
    /// any certainty and hop word, save one between two files that each
    /// stand in both.
    fn takes(&self, (edge, manner): &(Edge<R>, Manner)) -> bool {
        matches!(manner, Manner::Imported | Manner::Named)
            && self.from.contains(&edge.from)
            && self.to.contains(&edge.to)
            && !(self.to.contains(&edge.from) && self.from.contains(&edge.to))
    }
}

/// Returns the folder of the package that the file at `path` is, with its
/// last `/`: `a/b/` for `a/b/__init__.py`, and for a module `a/b.py`, and
/// none for an `__init__.py` that stands in the top.
fn folder(path: &str) -> String {
    match path.strip_suffix("__init__.py") {
        Some(folder) => folder.to_owned(),
        None => format!("{}/", path.strip_suffix(".py").unwrap_or(path)),
    }
}

/// Returns the cut of `graph`, read as the certain graph that both counts
/// of a typical change read, up to `point`, that takes away what a file
/// of `from` loads of a file of `to` by its name.
///
/// An edge goes where it loads its file by its name, by an import
/// statement, a string, a declaration, a basedir, a discovery or a child
/// program, of any certainty and hop word, from a file of `from` into a file
/// of `to`, save one between two files that each stand in both (13.8).
/// pytest's loading of a conftest stays. And a file's edge of a hop word to
/// a package loaded on the way goes where an edge of an import statement
/// that goes, of that hop word, named a file under the package's folder, and
/// none that the file keeps of that hop word does, of any certainty; never
/// where the package's folder holds the file itself (13.9). The point only
/// says which edges are followed: a pair of files is cut where each edge
/// between them that the point follows on the certain graph goes.
#[must_use]
pub fn taken<R: Role>(graph: &Graph<'_, R>, from: &Set<R>, to: &Set<R>, point: Point) -> Cut<R> {
    let ends = Ends::of(graph, from, to);
    let mut cut = Vec::new();
    for file in &ends.from {
        let edges = ends.read(graph, *file);
        if !edges.iter().any(|edge| ends.takes(edge)) {
            continue;
        }
        let path = graph.path(*file).unwrap_or_default();
        let goes = |edge: &&(Edge<R>, Manner)| match edge.1 {
            Manner::OnTheWay => {
                let folder = graph.path(edge.0.to).map_or_else(String::new, folder);
                let under = |taken: bool| {
                    edges.iter().any(|(other, manner)| {
                        let within = graph
                            .path(other.to)
                            .is_some_and(|it| it.starts_with(&folder));
                        let named = *manner == Manner::Imported && other.loads == edge.0.loads;
                        named && within && ends.takes(&(*other, *manner)) == taken
                    })
                };
                !path.starts_with(&folder) && under(true) && !under(false)
            }
            Manner::Placed => false,
            Manner::Imported | Manner::Named => ends.takes(edge),
        };
        for pair in edges.chunk_by(|one, next| one.0.to == next.0.to) {
            let mut followed = pair
                .iter()
                .filter(|(edge, _)| {
                    edge.certainty == Certainty::Certain && point.includes(edge.loads)
                })
                .peekable();
            if followed.peek().is_some() && followed.all(|edge| goes(&edge)) {
                cut.extend(pair.first().map(|(edge, _)| (*file, Node::File(edge.to))));
            }
        }
    }
    Cut::of(cut)
}

/// Returns how many imports the cut of [`taken`] takes: each pair of a file
/// of `from` and a file of `to` that the cut takes an edge between, of an
/// import statement or a basedir, of any certainty and hop word, or certain
/// by another mechanism, counted once, and no edge to a package loaded on
/// the way; so that where it is none, neither count can move (13.10).
#[must_use]
pub fn imports_taken<R: Role>(graph: &Graph<'_, R>, from: &Set<R>, to: &Set<R>) -> u64 {
    let ends = Ends::of(graph, from, to);
    let sure = |(edge, manner): &(Edge<R>, Manner)| match manner {
        Manner::Imported => true,
        Manner::Named => edge.certainty == Certainty::Certain,
        Manner::OnTheWay | Manner::Placed => false,
    };
    let pairs: BTreeSet<(FileId<R>, FileId<R>)> = ends
        .from
        .iter()
        .flat_map(|file| ends.read(graph, *file))
        .filter(|edge| sure(edge) && ends.takes(edge))
        .map(|(edge, _)| (edge.from, edge.to))
        .collect();
    u64::try_from(pairs.len()).unwrap_or(u64::MAX)
}
