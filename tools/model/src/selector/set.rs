// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector: its atoms, its operators, what reach and dependents are given of their own, and the two names of a member in hand (1.2 to 1.4, 1.6, 1.9, 1.13, 1.14, 3.7, 3.10, 3.21, 7.1 and 7.3 of `docs/spec/selector.md`).

use std::collections::BTreeSet;

use crate::graph::{File, Followed, Kind, Mechanism, Point};

/// A selector: an atom, an operator over selectors, or a name of the member
/// in hand. Nothing else builds one (1.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selector {
    /// The files that these paths and globs name (1.2, 1.8, 1.11), each from
    /// the codebase's top, its parts joined by `/`, the top's own path the
    /// empty one.
    Paths(Vec<File>),
    /// The units of this name or this glob, and none where no unit has it
    /// (1.3, 1.13).
    Unit(String),
    /// The files of this kind, and none where the graph has none (1.6).
    Kind(Kind),
    /// The external package of this dotted name, and each under it (1.14).
    External(String),
    /// The missing names that the graph's files write, of this dotted name
    /// and under it, or every one where it is given none (1.16, 1.17).
    Missing(Option<String>),
    /// The union of two sets (2.1).
    Union(Box<Self>, Box<Self>),
    /// The intersection of two sets (2.2).
    Intersection(Box<Self>, Box<Self>),
    /// The difference of two sets: the files of the first not in the second (2.3).
    Difference(Box<Self>, Box<Self>),
    /// The reach of a set (3.1), following the edges up to its own point
    /// and of its own mechanisms, each where it is given one (3.7).
    Reach(Box<Self>, Own),
    /// The dependents of a set (3.1), following the edges as reach does.
    Dependents(Box<Self>, Own),
    /// The imports of a set: the files that its files name, by one hop, up
    /// to its own point where it is given one (3.10, 3.11).
    Imports(Box<Self>, Option<Point>),
    /// The importers of a set: the files that name its files, by one hop,
    /// up to its own point where it is given one (3.10, 3.11).
    Importers(Box<Self>, Option<Point>),
    /// The units that hold a file of a set (7.1).
    Units(Box<Self>),
    /// The files of a set of units (7.3).
    Files(Box<Self>),
    /// `self`: the files of the member in hand (4.1).
    Member,
    /// `siblings(self)`: the files of every other member of the subject (4.2).
    Siblings,
}

impl Selector {
    /// Returns whether the set is a set of units: a unit, a `units(…)`, or
    /// an operation all of whose operands are sets of units (1.3 of
    /// `docs/spec/rules.md`).
    #[must_use]
    pub fn names_units(&self) -> bool {
        match self {
            Self::Unit(_) | Self::Units(_) => true,
            Self::Union(one, two) | Self::Intersection(one, two) | Self::Difference(one, two) => {
                one.names_units() && two.names_units()
            }
            Self::Paths(_)
            | Self::Kind(_)
            | Self::External(_)
            | Self::Missing(_)
            | Self::Reach(..)
            | Self::Dependents(..)
            | Self::Imports(..)
            | Self::Importers(..)
            | Self::Files(_)
            | Self::Member
            | Self::Siblings => false,
        }
    }

    /// Returns the selector of the files at `paths`.
    #[must_use]
    pub fn paths(paths: &[&str]) -> Self {
        Self::Paths(paths.iter().map(|&path| path.to_owned()).collect())
    }

    /// Returns the selector of the unit `name`.
    #[must_use]
    pub fn unit(name: &str) -> Self {
        Self::Unit(name.to_owned())
    }

    /// Returns the selector of the files of `kind`.
    #[must_use]
    pub const fn kind(kind: Kind) -> Self {
        Self::Kind(kind)
    }

    /// Returns the selector of the external package `name`.
    #[must_use]
    pub fn external(name: &str) -> Self {
        Self::External(name.to_owned())
    }

    /// Returns the selector of the missing names under `name`, or of every
    /// one where it is given none.
    #[must_use]
    pub fn missing(name: Option<&str>) -> Self {
        Self::Missing(name.map(str::to_owned))
    }

    /// Returns the units of `set`.
    #[must_use]
    pub fn units_of(set: Self) -> Self {
        Self::Units(Box::new(set))
    }

    /// Returns the files of `set`.
    #[must_use]
    pub fn files_of(set: Self) -> Self {
        Self::Files(Box::new(set))
    }

    /// Returns the union of `first` and `second`.
    #[must_use]
    pub fn union(first: Self, second: Self) -> Self {
        Self::Union(Box::new(first), Box::new(second))
    }

    /// Returns the intersection of `first` and `second`.
    #[must_use]
    pub fn intersection(first: Self, second: Self) -> Self {
        Self::Intersection(Box::new(first), Box::new(second))
    }

    /// Returns the difference of `first` and `second`.
    #[must_use]
    pub fn difference(first: Self, second: Self) -> Self {
        Self::Difference(Box::new(first), Box::new(second))
    }

    /// Returns the reach of `set`, given no point and no mechanism.
    #[must_use]
    pub fn reach(set: Self) -> Self {
        Self::Reach(Box::new(set), Own::default())
    }

    /// Returns the dependents of `set`, given no point and no mechanism.
    #[must_use]
    pub fn dependents(set: Self) -> Self {
        Self::Dependents(Box::new(set), Own::default())
    }

    /// Returns the imports of `set`, given no point.
    #[must_use]
    pub fn imports(set: Self) -> Self {
        Self::Imports(Box::new(set), None)
    }

    /// Returns the importers of `set`, given no point.
    #[must_use]
    pub fn importers(set: Self) -> Self {
        Self::Importers(Box::new(set), None)
    }

    /// Returns the imports of `set` given the point `point`.
    #[must_use]
    pub fn imports_up_to(set: Self, point: Point) -> Self {
        Self::Imports(Box::new(set), Some(point))
    }

    /// Returns the importers of `set` given the point `point`.
    #[must_use]
    pub fn importers_up_to(set: Self, point: Point) -> Self {
        Self::Importers(Box::new(set), Some(point))
    }

    /// Returns the reach of `set` given the point of `followed`, and its
    /// mechanisms where it names any.
    #[must_use]
    pub fn reach_following(set: Self, followed: Followed) -> Self {
        Self::Reach(Box::new(set), Own::of(followed))
    }

    /// Returns the dependents of `set` given the point of `followed`, and
    /// its mechanisms where it names any.
    #[must_use]
    pub fn dependents_following(set: Self, followed: Followed) -> Self {
        Self::Dependents(Box::new(set), Own::of(followed))
    }

    /// Returns the reach of `set` avoiding `avoided`, given no point and no
    /// mechanism.
    #[must_use]
    pub fn reach_avoiding(set: Self, avoided: Self) -> Self {
        Self::Reach(Box::new(set), Own::avoiding(avoided))
    }

    /// Returns the dependents of `set` avoiding `avoided`, given no point and
    /// no mechanism.
    #[must_use]
    pub fn dependents_avoiding(set: Self, avoided: Self) -> Self {
        Self::Dependents(Box::new(set), Own::avoiding(avoided))
    }

    /// Returns whether the selector holds `self` or `siblings(self)`.
    #[must_use]
    pub fn names_a_member(&self) -> bool {
        match self {
            Self::Paths(_)
            | Self::Unit(_)
            | Self::Kind(_)
            | Self::External(_)
            | Self::Missing(_) => false,
            Self::Member | Self::Siblings => true,
            Self::Union(first, second)
            | Self::Intersection(first, second)
            | Self::Difference(first, second) => first.names_a_member() || second.names_a_member(),
            Self::Reach(set, own) | Self::Dependents(set, own) => {
                set.names_a_member() || own.avoiding.as_deref().is_some_and(Self::names_a_member)
            }
            Self::Imports(set, _)
            | Self::Importers(set, _)
            | Self::Units(set)
            | Self::Files(set) => set.names_a_member(),
        }
    }
}

/// What a reach or a dependents is given of its own: a point, a set of
/// mechanisms and a set to avoid, each of which it may lack (3.7, 3.21).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Own {
    /// Its point, if it is given one.
    pub when: Option<Point>,
    /// Its mechanisms, if it names any; a set of none names none.
    pub mechanisms: Option<BTreeSet<Mechanism>>,
    /// The set that its routes avoid, if it is given one.
    pub avoiding: Option<Box<Selector>>,
}

impl Own {
    /// Returns the point of `followed` given, and its mechanisms where it
    /// names any.
    #[must_use]
    pub fn of(followed: Followed) -> Self {
        Self {
            when: Some(followed.up_to),
            mechanisms: followed.mechanisms,
            avoiding: None,
        }
    }

    /// Returns `set` given as the set to avoid, and nothing else.
    #[must_use]
    pub fn avoiding(set: Selector) -> Self {
        Self {
            avoiding: Some(Box::new(set)),
            ..Self::default()
        }
    }

    /// Returns the edges followed: up to the point given, or `around`'s, and
    /// of the mechanisms named, or `around`'s where none is named (3.7).
    #[must_use]
    pub fn over(&self, around: &Followed) -> Followed {
        Followed {
            up_to: self.when.unwrap_or(around.up_to),
            mechanisms: self
                .mechanisms
                .clone()
                .filter(|named| !named.is_empty())
                .or_else(|| around.mechanisms.clone()),
        }
    }
}
