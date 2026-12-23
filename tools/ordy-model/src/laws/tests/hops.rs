// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges that a rule or a question follows, the edges that files name, and routes and chains on them, read a second time by brute force from the graph page's definitions alone (2.8 to 2.15 and section 3 of `docs/spec/graph.md`).
//!
//! Nothing here calls `rules`, `selector`, the routes of `graph` or the
//! edges it follows: an edge is followed by the page's list of what each
//! point includes, and a route is found by trying the routes that pass no file
//! twice, until one arrives.

use std::collections::BTreeSet;

use crate::graph::{Certainty, Edges, File, Files, Followed, Graph, Loads, Means, Point};

/// Edges into external packages: each a file and the package's dotted name.
pub(super) type Leaving = BTreeSet<(File, String)>;

/// Returns whether `point` includes an edge whose target `loads` so: the
/// hop words that the page lists for it, each point listing those of the
/// one before it.
fn includes(point: Point, loads: Loads) -> bool {
    let at_import = [Loads::AtImport];
    let loaded = [Loads::AtImport, Loads::Later];
    let mentioned = [Loads::AtImport, Loads::Later, Loads::ForTypes];
    match point {
        Point::AtImport => at_import.contains(&loads),
        Point::Loaded => loaded.contains(&loads),
        Point::Mentioned => mentioned.contains(&loads),
    }
}

/// Returns the edges of `graph` between files of `universe` that `followed`
/// follows, read at `certainty`: each certain edge, or each edge, whose hop
/// word the point includes and whose mechanism is named, or of any
/// mechanism where none is named, a set of none naming none.
pub(super) fn edges(
    graph: &Graph,
    certainty: Certainty,
    followed: &Followed,
    universe: &Files,
) -> Edges {
    graph
        .edges()
        .iter()
        .filter(|edge| universe.contains(&edge.from) && universe.contains(&edge.to))
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .filter(|edge| includes(followed.up_to, edge.loads))
        .filter(|edge| match &followed.mechanisms {
            Some(named) if !named.is_empty() => named.contains(&edge.mechanism),
            Some(_) | None => true,
        })
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect()
}

/// Returns the edges of `graph` between files of `universe` that a file
/// names up to `point`, read at `certainty`: each certain edge, or each
/// edge, known by an import statement, the label that the strategies give
/// it, whose hop word the page lists for the point; an edge by a parent
/// package or by any other label is never named.
pub(super) fn named(graph: &Graph, certainty: Certainty, universe: &Files, point: Point) -> Edges {
    graph
        .edges()
        .iter()
        .filter(|edge| universe.contains(&edge.from) && universe.contains(&edge.to))
        .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
        .filter(|edge| includes(point, edge.loads))
        .filter(|edge| edge.mechanism == "import statement")
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect()
}

/// Returns the edges into external packages of `graph` from files of
/// `universe` that `followed` follows, read at `certainty`: each by a
/// statement or a declaration, or each edge, whose hop word the point
/// includes, where no mechanism is named or its own is, a set of none
/// naming none (2.26, 2.70 and 2.74 of the graph page, 3.17 of the selector
/// page).
pub(super) fn leaving(
    graph: &Graph,
    certainty: Certainty,
    followed: &Followed,
    universe: &Files,
) -> Leaving {
    let label = |means: Means| match means {
        Means::Statement => "import statement",
        Means::Declaration => "declared",
        Means::Call => "string",
    };
    graph
        .externals()
        .iter()
        .filter(|edge| universe.contains(&edge.file))
        .filter(|edge| certainty == Certainty::Possible || edge.means != Means::Call)
        .filter(|edge| match &followed.mechanisms {
            Some(named) if !named.is_empty() => named.contains(label(edge.means)),
            Some(_) | None => true,
        })
        .filter(|edge| includes(followed.up_to, edge.loads))
        .map(|edge| (edge.file.clone(), edge.package.clone()))
        .collect()
}

/// Returns the edges into external packages of `graph` from files of
/// `universe` that a file names up to `point`: each by an import statement
/// whose hop word the page lists for the point, whatever mechanisms are
/// followed (2.12 to 2.16 and 2.26 of the graph page).
pub(super) fn named_outside(graph: &Graph, universe: &Files, point: Point) -> Leaving {
    graph
        .externals()
        .iter()
        .filter(|edge| universe.contains(&edge.file) && includes(point, edge.loads))
        .filter(|edge| edge.means == Means::Statement)
        .map(|edge| (edge.file.clone(), edge.package.clone()))
        .collect()
}

/// Returns the missing names that files of `universe` write up to
/// `point` on the graph of `certainty`, each with the file: each missing
/// import whose hop word the page lists for the point, not caught, its
/// missing part looked up in no module, nothing on its way installing
/// names and declared no extension module, of a file that has a module name
/// (1.16 of the selector page), and, on the certain graph, whose missing
/// part's file would stand at no ignored path (2.68 of the graph page).
pub(super) fn written(
    graph: &Graph,
    universe: &Files,
    (point, certainty): (Point, Certainty),
) -> Leaving {
    graph
        .missing()
        .iter()
        .filter(|import| universe.contains(&import.file) && includes(point, import.loads))
        .filter(|import| !import.caught && !import.in_a_module && !import.installed)
        .filter(|import| !import.declared.is_a_module())
        .filter(|import| import.certainty <= certainty)
        .filter(|import| graph.named_files().contains(&import.file))
        .map(|import| (import.file.clone(), import.name.clone()))
        .collect()
}

/// Returns whether some route from `from` to `to` on `edges` passes no file
/// twice, `from` alone where the two are one.
pub(super) fn routed(edges: &Edges, from: &File, to: &File) -> bool {
    arrives(edges, to, &mut vec![from.clone()])
}

/// Extends `route` by each edge out of its last file to a file it does not
/// hold, until one of the routes so made ends at `to`.
fn arrives(edges: &Edges, to: &File, route: &mut Vec<File>) -> bool {
    let last = route.last().cloned().unwrap();
    if last == *to {
        return true;
    }
    for (_, next) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(next) {
            route.push(next.clone());
            let arrived = arrives(edges, to, route);
            route.pop();
            if arrived {
                return true;
            }
        }
    }
    false
}

/// Returns the chain from `from` into the external package `package`: the
/// chain on `edges` to the files that `leaving` gives an edge into it, and
/// then the package, its last hop that edge (3.17 of the graph page);
/// `None` where no file of `from` reaches one of them.
pub(super) fn into(
    (edges, avoided): (&Edges, &Files),
    from: &Files,
    leaving: &Leaving,
    package: &str,
) -> Option<Vec<File>> {
    let entering: Files = leaving
        .iter()
        .filter(|(file, into)| into == package && (!avoided.contains(file) || from.contains(file)))
        .map(|(file, _)| file.clone())
        .collect();
    let mut route = chain((edges, avoided), from, &entering)?;
    route.push(package.to_owned());
    Some(route)
}

/// Returns the one hop by which a file of `from` names `to`, a file or an
/// external package, on `named`: of those files the first by its path, then
/// `to`; `None` where none names it.
pub(super) fn hop(named: &Edges, from: &Files, to: &str) -> Option<Vec<File>> {
    from.iter()
        .find(|file| named.contains(&((*file).clone(), to.to_owned())))
        .map(|file| vec![file.clone(), to.to_owned()])
}

/// Returns the chain from `from` to `to`: of every route from a file of the
/// first to a file of the second that passes no file twice, the shortest,
/// then the first by its paths; of those routes, only those that take no
/// step, a file between the first and the last, in `avoided`.
pub(super) fn chain(
    (edges, avoided): (&Edges, &Files),
    from: &Files,
    to: &Files,
) -> Option<Vec<File>> {
    let mut best = None;
    for start in from {
        shortest((edges, avoided), to, &mut vec![start.clone()], &mut best);
    }
    best
}

/// Extends `route` by every edge out of its last file to a file it does not
/// hold, and that is of `to` or not of `avoided`, keeping in `best` the
/// shortest and first route that ends at a file of `to`. A route stops at
/// the first such file and grows no longer than `best`, since a longer
/// route is never the shortest.
fn shortest(
    (edges, avoided): (&Edges, &Files),
    to: &Files,
    route: &mut Vec<File>,
    best: &mut Option<Vec<File>>,
) {
    if best.as_ref().is_some_and(|best| route.len() > best.len()) {
        return;
    }
    let last = route.last().cloned().unwrap();
    if to.contains(&last) {
        if best
            .as_ref()
            .is_none_or(|best| (route.len(), &*route) < (best.len(), best))
        {
            *best = Some(route.clone());
        }
        return;
    }
    for (_, next) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(next) && (to.contains(next) || !avoided.contains(next)) {
            route.push(next.clone());
            shortest((edges, avoided), to, route, best);
            route.pop();
        }
    }
}
