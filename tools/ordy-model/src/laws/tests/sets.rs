// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selector page read a second time, by brute force over small graphs and from its definitions alone: a set is a test of each file of a rule's universe, by its operator's definition and the sets of its parts; and the paths, units and kinds that a set holds, as the rules page reads what matches nothing.
//!
//! Nothing here calls `rules`, `selector` or the routes of `graph`: the
//! edges followed, the edges that files name and a route are those of
//! `hops.rs`, read by brute force from the graph page.

use std::collections::BTreeSet;

use crate::graph::{Certainty, Edges, File, Files, Followed, Graph, Kind};
use crate::rules::{Plain, Unmatched};
use crate::selector::Selector;

use super::brute::spelled::{globbed, stands};
use super::hops::{Leaving, edges, leaving, named, named_outside, routed};

/// A reading: the graph at a positive place, then the one at a negative
/// place, the edges that a reach or a dependents follows for what it is not
/// given itself, and the files of the universe that it is asked of.
pub(super) type Reading<'c> = (Certainty, Certainty, &'c Followed, &'c Files);

/// Returns `reading` with its two graphs swapped: the reading of a place of
/// the other sign.
pub(super) const fn flipped(reading: Reading<'_>) -> Reading<'_> {
    (reading.1, reading.0, reading.2, reading.3)
}

/// The member in hand: its files and its siblings', on the reading and on
/// the reading flipped.
#[derive(Clone, Copy)]
pub(super) struct Hand<'h> {
    /// The member's files, as the reading gives the subject.
    pub(super) member: &'h Files,
    /// Its siblings' files, as the reading gives the subject.
    pub(super) siblings: &'h Files,
    /// The member's files, as the flipped reading gives the subject.
    pub(super) member_flipped: &'h Files,
    /// Its siblings' files, as the flipped reading gives the subject.
    pub(super) siblings_flipped: &'h Files,
}

/// Returns the member in hand with its two readings swapped.
pub(super) const fn flip(hand: Hand<'_>) -> Hand<'_> {
    Hand {
        member: hand.member_flipped,
        siblings: hand.siblings_flipped,
        member_flipped: hand.member,
        siblings_flipped: hand.siblings,
    }
}

/// Returns the kind of `file` on `graph`: a test file where the graph gives
/// it as one, and a source file otherwise (1.5 of the graph page).
pub(super) fn kind_of(graph: &Graph, file: &File) -> Kind {
    if graph.tests().contains(file) {
        Kind::Test
    } else {
        Kind::Source
    }
}

/// Returns whether `file` is in the set that `plain`, the selector that
/// names a universe, names on `graph`: by each operator's definition, of
/// the graph's files of either kind (1.18 and 1.19 of the rules page).
pub(super) fn names(plain: &Plain, graph: &Graph, file: &File) -> bool {
    match plain {
        Plain::Paths(paths) => paths.iter().any(|path| stands(path, file)),
        Plain::Unit(name) => graph
            .units()
            .iter()
            .any(|unit| globbed(name, &unit.name) && unit.files.contains(file)),
        Plain::Kind(kind) => kind_of(graph, file) == *kind,
        Plain::Union(one, other) => names(one, graph, file) || names(other, graph, file),
        Plain::Intersection(one, other) => names(one, graph, file) && names(other, graph, file),
        Plain::Difference(one, other) => names(one, graph, file) && !names(other, graph, file),
        Plain::Units(set) => graph.units().iter().any(|unit| {
            unit.files.contains(file) && unit.files.iter().any(|held| names(set, graph, held))
        }),
        Plain::Files(set) => names(set, graph, file),
    }
}

/// Returns each path and each unit that `set` holds, at any depth, as what
/// may match nothing: a kind is no pattern (1.23 of the rules page).
pub(super) fn patterns(set: &Selector) -> Vec<Unmatched> {
    match set {
        Selector::Paths(paths) => paths.iter().cloned().map(Unmatched::Path).collect(),
        Selector::Unit(name) => vec![Unmatched::Unit(name.clone())],
        Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => Vec::new(),
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => [patterns(one), patterns(other)].concat(),
        Selector::Reach(part, own) | Selector::Dependents(part, own) => own
            .avoiding
            .iter()
            .map(|avoided| patterns(avoided))
            .fold(patterns(part), |all, more| [all, more].concat()),
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => patterns(part),
    }
}

/// Returns each path and each unit that `set`, which names a universe,
/// holds, at any depth (1.23 of the rules page).
pub(super) fn naming(set: &Plain) -> Vec<Unmatched> {
    match set {
        Plain::Paths(paths) => paths.iter().cloned().map(Unmatched::Path).collect(),
        Plain::Unit(name) => vec![Unmatched::Unit(name.clone())],
        Plain::Kind(_) => Vec::new(),
        Plain::Union(one, other)
        | Plain::Intersection(one, other)
        | Plain::Difference(one, other) => [naming(one), naming(other)].concat(),
        Plain::Units(set) | Plain::Files(set) => naming(set),
    }
}

/// The sign of a place of a set, against the set's own (4.4 of the rules
/// page).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    /// The set's own.
    Own,
    /// The other: inside the second part of a difference or a set to avoid.
    Other,
}

impl Sign {
    /// Returns the other sign.
    const fn flipped(self) -> Self {
        match self {
            Self::Own => Self::Other,
            Self::Other => Self::Own,
        }
    }
}

/// Returns whether a path, a unit or a kind that `set` holds at a place of
/// the sign `sign`, at any depth, names `file` on `graph` (4.4 and 1.24 of the
/// rules page).
pub(super) fn an_atom_names(set: &Selector, sign: Sign, graph: &Graph, file: &File) -> bool {
    let own = sign == Sign::Own;
    match set {
        Selector::Paths(paths) => own && paths.iter().any(|path| stands(path, file)),
        Selector::Unit(name) => {
            own && graph
                .units()
                .iter()
                .any(|unit| globbed(name, &unit.name) && unit.files.contains(file))
        }
        Selector::Kind(kind) => own && kind_of(graph, file) == *kind,
        Selector::External(_) | Selector::Missing(_) | Selector::Member | Selector::Siblings => {
            false
        }
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            an_atom_names(one, sign, graph, file) || an_atom_names(other, sign, graph, file)
        }
        Selector::Difference(one, other) => {
            an_atom_names(one, sign, graph, file)
                || an_atom_names(other, sign.flipped(), graph, file)
        }
        Selector::Reach(part, walk) | Selector::Dependents(part, walk) => {
            an_atom_names(part, sign, graph, file)
                || walk
                    .avoiding
                    .iter()
                    .any(|avoided| an_atom_names(avoided, sign.flipped(), graph, file))
        }
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => an_atom_names(part, sign, graph, file),
    }
}

/// Returns what stands at the places of the sign `sign` of `set`, at any
/// depth: whether a path, a unit or a kind does, and whether an external
/// package or missing names do (4.4 and 1.24 of the rules page).
pub(super) fn standing(set: &Selector, sign: Sign) -> (bool, bool) {
    let own = sign == Sign::Own;
    let either = |one: (bool, bool), other: (bool, bool)| (one.0 || other.0, one.1 || other.1);
    match set {
        Selector::Paths(paths) => (own && !paths.is_empty(), false),
        Selector::Unit(_) | Selector::Kind(_) => (own, false),
        Selector::External(_) | Selector::Missing(_) => (false, own),
        Selector::Member | Selector::Siblings => (false, false),
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            either(standing(one, sign), standing(other, sign))
        }
        Selector::Difference(one, other) => {
            either(standing(one, sign), standing(other, sign.flipped()))
        }
        Selector::Reach(part, walk) | Selector::Dependents(part, walk) => {
            let avoided = walk
                .avoiding
                .as_deref()
                .map_or((false, false), |avoided| standing(avoided, sign.flipped()));
            either(standing(part, sign), avoided)
        }
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => standing(part, sign),
    }
}

/// The external packages of a set, by their dotted names.
pub(super) type Packages = BTreeSet<String>;

/// Returns the missing names of the set that `selector` names, of those
/// that files of the universe write at any point, `written` giving them:
/// a `missing:` names those of its dotted name and under it by whole
/// parts, or every one where it is bare; a union, an intersection and a
/// difference join them as sets; and every other selector names none,
/// `files` dropping them (1.16, 1.17, 2.1 to 2.3 and 7.4 of the selector
/// page).
pub(super) fn missing_names(selector: &Selector, written: &Leaving) -> Packages {
    let of = |part: &Selector| missing_names(part, written);
    match selector {
        Selector::Missing(prefix) => written
            .iter()
            .map(|(_, name)| name)
            .filter(|name| {
                prefix.as_ref().is_none_or(|prefix| {
                    let (prefix, name): (Vec<&str>, Vec<&str>) =
                        (prefix.split('.').collect(), name.split('.').collect());
                    name.len() >= prefix.len() && name.iter().zip(&prefix).all(|(a, b)| a == b)
                })
            })
            .cloned()
            .collect(),
        Selector::Union(one, other) => of(one).union(&of(other)).cloned().collect(),
        Selector::Intersection(one, other) => of(one).intersection(&of(other)).cloned().collect(),
        Selector::Difference(one, other) => of(one).difference(&of(other)).cloned().collect(),
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Reach(..)
        | Selector::Dependents(..)
        | Selector::Imports(..)
        | Selector::Importers(..)
        | Selector::Units(_)
        | Selector::Files(_)
        | Selector::Member
        | Selector::Siblings => Packages::new(),
    }
}

/// Returns the files of the set that `selector` names on `graph`, read as
/// `reading` gives, with `hand` as the member in hand, as [`nodes`] gives
/// them; `None` where the selector names a member and none is in hand.
pub(super) fn set(
    selector: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    hand: Option<Hand<'_>>,
) -> Option<Files> {
    nodes(selector, graph, reading, hand).map(|(files, _)| files)
}

/// Returns the files and the external packages of the set that `selector`
/// names on `graph`, read as `reading` gives, with `hand` as the member in
/// hand: the sets of its parts, then each file of the reading's universe
/// tested by [`holds`], and each package that a file of the universe names
/// tested by [`holds_package`]; `None` where the selector names a member
/// and none is in hand.
pub(super) fn nodes(
    selector: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    hand: Option<Hand<'_>>,
) -> Option<(Files, Packages)> {
    let of = |part: &Selector| nodes(part, graph, reading, hand);
    let none = || (Files::new(), Packages::new());
    let parts = match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_) => [none(), none()],
        Selector::Union(one, other) | Selector::Intersection(one, other) => [of(one)?, of(other)?],
        Selector::Difference(one, other) => [
            of(one)?,
            nodes(other, graph, flipped(reading), hand.map(flip))?,
        ],
        Selector::Reach(part, own) | Selector::Dependents(part, own) => [
            of(part)?,
            match &own.avoiding {
                Some(avoided) => nodes(avoided, graph, flipped(reading), hand.map(flip))?,
                None => none(),
            },
        ],
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => [of(part)?, none()],
        Selector::Member => [(hand?.member.clone(), Packages::new()), none()],
        Selector::Siblings => [(hand?.siblings.clone(), Packages::new()), none()],
    };
    let hops = match selector {
        Selector::Reach(_, own) | Selector::Dependents(_, own) => {
            let mechanisms = own.mechanisms.as_ref().filter(|named| !named.is_empty());
            let followed = Followed {
                up_to: own.when.unwrap_or(reading.2.up_to),
                mechanisms: mechanisms.or(reading.2.mechanisms.as_ref()).cloned(),
            };
            (
                edges(graph, reading.0, &followed, reading.3),
                leaving(graph, reading.0, &followed, reading.3),
            )
        }
        Selector::Imports(_, own) | Selector::Importers(_, own) => {
            let point = own.unwrap_or(reading.2.up_to);
            (
                named(graph, reading.0, reading.3, point),
                named_outside(graph, reading.3, point),
            )
        }
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Units(_)
        | Selector::Files(_)
        | Selector::Union(..)
        | Selector::Intersection(..)
        | Selector::Difference(..)
        | Selector::Member
        | Selector::Siblings => (Edges::new(), Leaving::new()),
    };
    let mut files = Files::new();
    for file in graph
        .files()
        .iter()
        .filter(|file| reading.3.contains(*file))
    {
        if holds(selector, file, graph, &hops, &parts) {
            files.insert(file.clone());
        }
    }
    let mut packages = Packages::new();
    for edge in graph
        .externals()
        .iter()
        .filter(|edge| reading.3.contains(&edge.file))
    {
        if holds_package(selector, &edge.package, &hops, &parts) {
            packages.insert(edge.package.clone());
        }
    }
    Some((files, packages))
}

/// Returns whether `file` is in the set that `selector` names, by its
/// operator's definition, given its parts' sets and the edges that routes
/// take or that files name, between files and into packages.
fn holds(
    selector: &Selector,
    file: &File,
    graph: &Graph,
    (hops, out): &(Edges, Leaving),
    [one, other]: &[(Files, Packages); 2],
) -> bool {
    let joins = |from: &File, to: &File| hops.contains(&(from.clone(), to.clone()));
    let enters = |from: &File, package: &String| out.contains(&(from.clone(), package.clone()));
    match selector {
        Selector::Paths(paths) => paths.iter().any(|path| stands(path, file)),
        Selector::Unit(name) => graph
            .units()
            .iter()
            .any(|unit| globbed(name, &unit.name) && unit.files.contains(file)),
        Selector::Kind(kind) => kind_of(graph, file) == *kind,
        Selector::Union(..) => one.0.contains(file) || other.0.contains(file),
        Selector::Intersection(..) => one.0.contains(file) && other.0.contains(file),
        Selector::Difference(..) => one.0.contains(file) && !other.0.contains(file),
        Selector::Reach(..) => one
            .0
            .iter()
            .any(|start| routed_past(hops, start, file, &other.0)),
        Selector::Dependents(..) => {
            one.0
                .iter()
                .any(|end| routed_past(hops, file, end, &other.0))
                || one.1.iter().any(|package| {
                    out.iter().any(|(last, into)| {
                        into == package
                            && (last == file || !other.0.contains(last))
                            && routed_past(hops, file, last, &other.0)
                    })
                })
        }
        Selector::Imports(..) => one.0.iter().any(|start| joins(start, file)),
        Selector::Importers(..) => {
            one.0.iter().any(|end| joins(file, end))
                || one.1.iter().any(|package| enters(file, package))
        }
        Selector::Member | Selector::Siblings | Selector::Files(_) => one.0.contains(file),
        Selector::Units(_) => graph.units().iter().any(|unit| {
            unit.files.contains(file) && unit.files.iter().any(|held| one.0.contains(held))
        }),
        Selector::External(_) | Selector::Missing(_) => false,
    }
}

/// Returns whether the external package `package`, which a file of the
/// universe names, is in the set that `selector` names, by its operator's
/// definition: an `ext:` names a package whose dotted name opens with its
/// whole parts; a reach holds a package of its argument and one that a
/// route from a file of it enters by its last hop, past what it avoids; a
/// dependents holds a package of its argument alone, since nothing is
/// reached from a package; an imports holds one that a file of its
/// argument names; and a path, a unit, a kind, the member in hand, an
/// importers, units and files hold none (1.14, 3.17 to 3.20 and 7.3 of the
/// selector page).
fn holds_package(
    selector: &Selector,
    package: &str,
    (hops, out): &(Edges, Leaving),
    [one, other]: &[(Files, Packages); 2],
) -> bool {
    let held = |set: &(Files, Packages)| set.1.contains(package);
    match selector {
        Selector::External(name) => {
            let (name, package): (Vec<&str>, Vec<&str>) =
                (name.split('.').collect(), package.split('.').collect());
            package.len() >= name.len() && package.iter().zip(&name).all(|(a, b)| a == b)
        }
        Selector::Union(..) => held(one) || held(other),
        Selector::Intersection(..) => held(one) && held(other),
        Selector::Difference(..) => held(one) && !held(other),
        Selector::Reach(..) => {
            held(one)
                || one.0.iter().any(|start| {
                    out.iter().any(|(last, into)| {
                        into == package
                            && (last == start || !other.0.contains(last))
                            && routed_past(hops, start, last, &other.0)
                    })
                })
        }
        Selector::Dependents(..) => held(one),
        Selector::Imports(..) => one
            .0
            .iter()
            .any(|start| out.contains(&(start.clone(), package.to_owned()))),
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::Member
        | Selector::Siblings
        | Selector::Importers(..)
        | Selector::Units(_)
        | Selector::Files(_)
        | Selector::Missing(_) => false,
    }
}

/// Returns whether some route from `from` to `to` on `hops` has no file of
/// `avoided` between its two ends (3.21 of the selector page): a route on
/// the hops that enter such a file only as `to`, and leave one only as `from`.
fn routed_past(hops: &Edges, from: &File, to: &File, avoided: &Files) -> bool {
    let past = hops
        .iter()
        .filter(|(before, after)| {
            (before == from || !avoided.contains(before))
                && (after == to || !avoided.contains(after))
        })
        .cloned()
        .collect();
    routed(&past, from, to)
}
