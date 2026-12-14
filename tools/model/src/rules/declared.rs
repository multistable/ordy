// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a rule's declaration matches nothing on a head: a pattern that names no file, and a rule that can have no member (1.23 to 1.29 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::{File, Files, Graph, Kind};
use crate::selector::{Selector, Set, Unbound, is_named, path_names};

use super::rule::{Form, Rule};
use super::universe::{Plain, Universe};

/// What matches nothing in a rule's declaration: a finding of the
/// declarations, of the rule (1.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unmatched {
    /// A path of one of the rule's sets, at which the graph has no file
    /// (1.23).
    Path(File),
    /// A unit of one of the rule's sets, which names no file of the graph
    /// (1.23).
    Unit(String),
    /// The rule itself: it has a subject, whose set holds, at the places of
    /// its own sign, paths, units and kinds alone, none of which names a
    /// file of its universe (1.24).
    Rule,
}

/// The findings of one declaration: what of it matches nothing, each once.
pub type Declared = BTreeSet<Unmatched>;

/// A path, a unit or a kind that a set holds.
#[derive(Clone, Copy)]
enum Atom<'s> {
    /// A path.
    Path(&'s File),
    /// A unit, by its name.
    Unit(&'s str),
    /// A kind.
    Kind(Kind),
}

impl Atom<'_> {
    /// Returns the files of `graph` that the atom names (1.2, 1.3, 1.6, 1.8,
    /// 1.11 and 1.13 of `docs/spec/selector.md`).
    fn files(self, graph: &Graph) -> Files {
        match self {
            Self::Path(path) => graph
                .file_set()
                .into_iter()
                .filter(|file| path_names(path, file))
                .collect(),
            Self::Unit(name) => Set::Units(
                graph
                    .units()
                    .iter()
                    .map(|unit| unit.name.clone())
                    .filter(|unit| is_named(name, unit))
                    .collect(),
            )
            .files(graph),
            Self::Kind(kind) => graph.files_of(kind),
        }
    }

    /// Returns the atom as what matches nothing, where it is a pattern: a
    /// path or a unit, and never a kind (1.23).
    fn pattern(self) -> Option<Unmatched> {
        match self {
            Self::Path(path) => Some(Unmatched::Path(path.clone())),
            Self::Unit(name) => Some(Unmatched::Unit(name.to_owned())),
            Self::Kind(_) => None,
        }
    }
}

/// Returns the paths, the units and the kinds that `set` holds, at any
/// depth.
fn atoms(set: &Selector) -> Vec<Atom<'_>> {
    match set {
        Selector::Paths(paths) => paths.iter().map(Atom::Path).collect(),
        Selector::Unit(name) => vec![Atom::Unit(name)],
        Selector::Kind(kind) => vec![Atom::Kind(*kind)],
        Selector::Union(first, second)
        | Selector::Intersection(first, second)
        | Selector::Difference(first, second) => [atoms(first), atoms(second)].concat(),
        Selector::Reach(part, own) | Selector::Dependents(part, own) => [
            atoms(part),
            own.avoiding.as_deref().map_or_else(Vec::new, atoms),
        ]
        .concat(),
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => atoms(part),
        Selector::External(_) | Selector::Missing(_) | Selector::Member | Selector::Siblings => {
            Vec::new()
        }
    }
}

/// The sign of a place of a set, against the set's own (4.4).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sign {
    /// The set's own.
    Own,
    /// The other: the second part of a difference, or a set to avoid.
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

/// Returns the paths, the units and the kinds that `set` holds at the places
/// of the sign `sign`, at any depth, the second part of a difference and a
/// set to avoid at the other sign (4.4); none where an external package or
/// missing names stand at one of those places (1.24).
fn own_side(set: &Selector, sign: Sign) -> Option<Vec<Atom<'_>>> {
    let own = sign == Sign::Own;
    match set {
        Selector::Paths(_) | Selector::Unit(_) | Selector::Kind(_) => {
            Some(if own { atoms(set) } else { Vec::new() })
        }
        Selector::External(_) | Selector::Missing(_) => (!own).then(Vec::new),
        Selector::Member | Selector::Siblings => Some(Vec::new()),
        Selector::Union(first, second) | Selector::Intersection(first, second) => {
            Some([own_side(first, sign)?, own_side(second, sign)?].concat())
        }
        Selector::Difference(first, second) => {
            Some([own_side(first, sign)?, own_side(second, sign.flipped())?].concat())
        }
        Selector::Reach(part, walk) | Selector::Dependents(part, walk) => {
            let avoided = match walk.avoiding.as_deref() {
                Some(avoided) => own_side(avoided, sign.flipped())?,
                None => Vec::new(),
            };
            Some([own_side(part, sign)?, avoided].concat())
        }
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => own_side(part, sign),
    }
}

/// Returns the paths, the units and the kinds that `set`, which names a
/// universe, holds, at any depth.
fn named(set: &Plain) -> Vec<Atom<'_>> {
    match set {
        Plain::Paths(paths) => paths.iter().map(Atom::Path).collect(),
        Plain::Unit(name) => vec![Atom::Unit(name)],
        Plain::Kind(kind) => vec![Atom::Kind(*kind)],
        Plain::Union(first, second)
        | Plain::Intersection(first, second)
        | Plain::Difference(first, second) => [named(first), named(second)].concat(),
        Plain::Units(part) | Plain::Files(part) => named(part),
    }
}

/// Returns what of the declaration of `rule` matches nothing on `head`:
/// each path and each unit of its sets that names no file of the graph,
/// whatever the rule's universe (1.23), and the rule itself, where it has a
/// subject whose set holds, at the places of its own sign, paths, units and
/// kinds alone, no external package and no missing names, and none of them
/// names a file of its universe (1.24). It reads the head's files, their
/// kinds and its units, and no edge (1.25).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand: of a rule that is an error, no finding is stated
/// (1.29).
pub fn declared(rule: &Rule, head: &Graph) -> Result<Declared, Unbound> {
    let (subject, other, avoiding) = match &rule.form {
        Form::Forbid {
            subject,
            to,
            avoiding,
            ..
        } => (Some(subject), Some(to), avoiding.as_ref()),
        Form::Acyclic { subject, avoiding } => (Some(subject), None, avoiding.as_ref()),
        Form::Bound { subject, count, .. } => (subject.as_ref(), Some(count), None),
    };
    let out_of_place = subject.map_or_else(
        || other.is_some_and(Selector::names_a_member),
        |subject| subject.set.names_a_member(),
    ) || avoiding.is_some_and(Selector::names_a_member);
    if out_of_place {
        return Err(Unbound);
    }
    let judged = rule.universe.of(head).file_set();
    let naming = match &rule.universe {
        Universe::Named(set) => named(set),
        Universe::Sources | Universe::WithTests => Vec::new(),
    };
    let members = subject.map(|subject| atoms(&subject.set));
    #[cfg(test)]
    let whole = &super::fault::held_to(head, &judged);
    #[cfg(not(test))]
    let whole = head;
    let mut found: Declared = [
        &Some(naming),
        &members,
        &other.map(atoms),
        &avoiding.map(atoms),
    ]
    .into_iter()
    .flatten()
    .flatten()
    .filter(|atom| atom.files(whole).is_empty())
    .filter_map(|atom| atom.pattern())
    .collect();
    let nothing = subject
        .and_then(|subject| own_side(&subject.set, Sign::Own))
        .is_some_and(|atoms| {
            !atoms.is_empty()
                && atoms
                    .iter()
                    .all(|atom| atom.files(head).is_disjoint(&judged))
        });
    #[cfg(test)]
    let nothing = nothing || super::fault::emptied(rule, head);
    if nothing {
        found.insert(Unmatched::Rule);
    }
    Ok(found)
}
