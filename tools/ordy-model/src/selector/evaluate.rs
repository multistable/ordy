// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names on a reading of a graph, with the member in hand, and what a graph's files name on it (sections 1 to 4 and 7 of `docs/spec/selector.md`).

use std::collections::BTreeSet;

use crate::graph::{
    Certainty, Edges, External, Files, Followed, Graph, Means, Point, dependents_avoiding,
    importers, imports, reach_avoiding,
};

use super::named::{Join, Node, Nodes, Set};
use super::path;
use super::set::{Own, Selector};

/// A reading of a graph: the graph read at every positive position, and
/// the one read at every negative position (5.1 of `docs/spec/rules.md`),
/// with the edges that a reach or a dependents follows for what it is not
/// given itself: the rule's, or every edge outside a rule (3.7). The right
/// part of a difference and a set to avoid are read with the two swapped
/// (4.4).
#[derive(Clone, Copy, Debug)]
pub struct Reading<'c> {
    /// The graph that reach and dependents follow at a positive position.
    pub positive: Certainty,
    /// The graph that reach and dependents follow at a negative position.
    pub negative: Certainty,
    /// The edges that a reach or a dependents follows for what it is not
    /// given itself.
    pub followed: &'c Followed,
}

impl Reading<'_> {
    /// Returns the reading with its two graphs swapped: the reading of a
    /// place of the other sign.
    #[must_use]
    pub const fn flipped(self) -> Self {
        Self {
            positive: self.negative,
            negative: self.positive,
            followed: self.followed,
        }
    }

    /// Returns the reading with `followed` as the edges that a reach or a
    /// dependents follows for what it is not given itself.
    #[must_use]
    pub const fn following(self, followed: &Followed) -> Reading<'_> {
        Reading {
            positive: self.positive,
            negative: self.negative,
            followed,
        }
    }
}

/// The member in hand: the files that `self` names, and those that
/// `siblings(self)` names, as the subject is read at each sign. The positive
/// side is the subject read on the same reading as the place where the name
/// stands, so that a name in the second part of a difference, read with the
/// binding flipped, takes the subject as the other reading gives it.
#[derive(Clone, Copy, Debug)]
pub struct Binding<'m> {
    /// The files of the member in hand, as the reading gives the subject.
    pub member: &'m Files,
    /// The files of every other member, as the reading gives the subject.
    pub siblings: &'m Files,
    /// The files of the member in hand, as the flipped reading gives the
    /// subject: none where that reading holds no such member.
    pub member_flipped: &'m Files,
    /// The files of every other member, as the flipped reading gives the
    /// subject.
    pub siblings_flipped: &'m Files,
}

impl Binding<'_> {
    /// Returns the binding with its two readings of the subject swapped.
    #[must_use]
    pub const fn flipped(self) -> Self {
        Self {
            member: self.member_flipped,
            siblings: self.siblings_flipped,
            member_flipped: self.member,
            siblings_flipped: self.siblings,
        }
    }
}

/// Says that `self` or `siblings(self)` stands where no member is in hand,
/// so the rule that holds it is an error, judged on no graph (4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unbound;

/// Returns the files of the set that `selector` names on `graph`, read as
/// `reading` gives, with `binding` as the member in hand: the files that a
/// set of units stands for, and no external package.
///
/// # Errors
///
/// Returns [`Unbound`] where the selector holds `self` or `siblings(self)`
/// and `binding` is `None`.
pub fn evaluate(
    selector: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    binding: Option<Binding<'_>>,
) -> Result<Files, Unbound> {
    Ok(set(selector, graph, reading, binding)?.files(graph))
}

/// Returns the set that `selector` names on `graph`, read as `reading`
/// gives, with `binding` as the member in hand.
///
/// # Errors
///
/// Returns [`Unbound`] as [`evaluate`] does.
pub fn set(
    selector: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    binding: Option<Binding<'_>>,
) -> Result<Set, Unbound> {
    let of = |part: &Selector| set(part, graph, reading, binding);
    let flipped = |part: &Selector| {
        set(
            part,
            graph,
            reading.flipped(),
            binding.map(Binding::flipped),
        )
    };
    let avoided = |own: &Own| {
        own.avoiding.as_deref().map_or_else(
            || Ok(Nodes::new()),
            |set| flipped(set).map(|avoided| avoided.nodes(graph)),
        )
    };
    Ok(match selector {
        Selector::Paths(paths) => Set::Files(
            graph
                .file_set()
                .into_iter()
                .filter(|file| paths.iter().any(|path| path::names(path, file)))
                .map(Node::File)
                .collect(),
        ),
        Selector::Unit(name) => Set::Units(
            graph
                .units()
                .iter()
                .filter(|unit| path::is_named(name, &unit.name))
                .map(|unit| unit.name.clone())
                .collect(),
        ),
        Selector::Kind(kind) => Set::of(&graph.files_of(*kind)),
        Selector::External(name) => Set::Files(
            graph
                .externals()
                .iter()
                .filter(|edge| path::holds_package(name, &edge.package))
                .map(|edge| Node::External(edge.package.clone()))
                .collect(),
        ),
        Selector::Missing(name) => missing(graph, name.as_deref()),
        Selector::Union(first, second) => of(first)?.joined(&of(second)?, graph, Join::Union),
        Selector::Intersection(first, second) => {
            of(first)?.joined(&of(second)?, graph, Join::Intersection)
        }
        Selector::Difference(first, second) => {
            of(first)?.joined(&flipped(second)?, graph, Join::Difference)
        }
        Selector::Reach(part, own) => Set::Files(reach_avoiding(
            &of(part)?.nodes(graph),
            &routed(graph, reading, &own.over(reading.followed)),
            &avoided(own)?,
        )),
        Selector::Dependents(part, own) => Set::Files(dependents_avoiding(
            &of(part)?.nodes(graph),
            &routed(graph, reading, &own.over(reading.followed)),
            &avoided(own)?,
        )),
        Selector::Imports(part, own) => Set::Files(imports(
            &of(part)?.nodes(graph),
            &naming(graph, reading, *own),
        )),
        Selector::Importers(part, own) => Set::Files(importers(
            &of(part)?.nodes(graph),
            &naming(graph, reading, *own),
        )),
        Selector::Units(part) => Set::Units(of(part)?.units(graph)),
        Selector::Files(part) => Set::of(&of(part)?.files(graph)),
        Selector::Member => Set::of(binding.ok_or(Unbound)?.member),
        Selector::Siblings => Set::of(binding.ok_or(Unbound)?.siblings),
    })
}

/// Edges between files and external packages.
type Hops = BTreeSet<(Node, Node)>;

/// Returns the edges that a route follows on the graph that `reading` reads
/// at a positive place: those of `followed`, with the edges into external
/// packages that it follows there (3.17).
fn routed(graph: &Graph, reading: Reading<'_>, followed: &Followed) -> Hops {
    let outside = graph
        .externals()
        .iter()
        .filter(|edge| followed.follows_out(edge, reading.positive));
    hops(graph.followed(reading.positive, followed), outside)
}

/// Returns what the files of `graph` name, as [`names`] gives it, with the
/// external packages that a statement of theirs names up to the same point
/// (3.17, 3.20).
fn naming(graph: &Graph, reading: Reading<'_>, own: Option<Point>) -> Hops {
    let point = own.unwrap_or(reading.followed.up_to);
    let outside = graph
        .externals()
        .iter()
        .filter(|edge| edge.means == Means::Statement && point.includes(edge.loads));
    hops(names(graph, reading, own), outside)
}

/// Returns `edges` between files, and `outside` into external packages.
fn hops<'e>(edges: Edges, outside: impl Iterator<Item = &'e External>) -> Hops {
    edges
        .into_iter()
        .map(|(before, after)| (Node::File(before), Node::File(after)))
        .chain(outside.map(|edge| {
            (
                Node::File(edge.file.clone()),
                Node::External(edge.package.clone()),
            )
        }))
        .collect()
}

/// Returns what the files of `graph` name on the graph that `reading` reads
/// at a positive place, up to `own`, or the reading's point where it is
/// none: its edges by an import statement whose hop word the point
/// includes, of no other mechanism that the reading follows (2.12 to 2.16
/// of `docs/spec/graph.md`, 3.11 of `docs/spec/selector.md`).
pub(crate) fn names(graph: &Graph, reading: Reading<'_>, own: Option<Point>) -> Edges {
    let point = own.unwrap_or(reading.followed.up_to);
    #[cfg(test)]
    let point = if crate::rules::fault::carries(crate::rules::fault::Fault::NamesIgnoreThePoint) {
        Point::Mentioned
    } else {
        point
    };
    graph.named(reading.positive, point)
}

/// Returns the missing names that the files of `graph` write, of the dotted
/// name `name` and under it, or every one where it is given none (1.16,
/// 1.17).
fn missing(graph: &Graph, name: Option<&str>) -> Set {
    Set::Files(
        graph
            .writing_names()
            .filter(|import| name.is_none_or(|name| path::holds_package(name, &import.name)))
            .map(|import| Node::Missing(import.name.clone()))
            .collect(),
    )
}
