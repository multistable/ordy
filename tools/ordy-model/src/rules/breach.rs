// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach: its identity, its proof and its certainty (sections 2 and 3 of `docs/spec/rules.md`).

use crate::graph::{Certainty, File};
use crate::selector::Node;

use super::route::Route;
use super::rule::Side;

/// A member of a subject, by its file's path or its unit's name (1.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Member {
    /// A member at the grain of files.
    File(File),
    /// A member at the grain of units.
    Unit(String),
}

/// What names a breach, one form each (2.1). It holds no proof, no number
/// and no certainty (2.3).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Identity {
    /// A forbid's breach: the member, and the file or the external package
    /// of the second set that it reaches (1.5, 1.30).
    Forbid {
        /// The rule's id.
        rule: String,
        /// The member.
        member: Member,
        /// The file that it reaches, by its path, or the external package,
        /// by its dotted name.
        reached: Node,
    },
    /// An acyclic rule's breach: two members, each reaching the other.
    Acyclic {
        /// The rule's id.
        rule: String,
        /// The member that comes first.
        first: Member,
        /// The other member.
        second: Member,
    },
    /// A bound's breach: the member over or under its limit, or none for a
    /// bound with no subject.
    Bound {
        /// The bound's id.
        rule: String,
        /// The side.
        side: Side,
        /// The member, or none.
        member: Option<Member>,
    },
}

/// What proves a breach, one form each (3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof {
    /// A forbid's: the chain from the member's files to the file, by its
    /// files' paths, or to the external package, its last hop the edge into
    /// it and its last node the package's dotted name.
    Chain(Vec<File>),
    /// An acyclic rule's: the route from the first member to the second,
    /// and the route back.
    Cycle {
        /// The route from the first member to the second.
        there: Route,
        /// The route from the second member back to the first.
        back: Route,
    },
    /// An upper side's: how many files the count holds, and those files.
    Over {
        /// How many files the count holds.
        count: usize,
        /// The files counted, in the order of their paths.
        counted: Vec<File>,
    },
    /// A lower side's: how many files the count holds, and how many it lacks.
    Under {
        /// How many files the count holds.
        count: usize,
        /// The limit less the count.
        lacks: usize,
    },
}

/// A breach: its identity, its proof, and whether it is certain or possible
/// (5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breach {
    /// What names the breach.
    pub identity: Identity,
    /// What proves it, on the reading that found it (3.2).
    pub proof: Proof,
    /// Certain where the lenient reading finds it; possible where the
    /// strict reading alone does.
    pub certainty: Certainty,
}
