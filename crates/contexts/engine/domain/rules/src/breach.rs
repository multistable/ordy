// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach: its identity, its proof and its certainty (sections 2 and 3 of `docs/spec/rules.md`).

use graph::{Certainty, Hop, Role, Witness};

/// A member of a subject, by its file's path or its unit's name (1.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Member {
    /// A member at the grain of files, by its file's path.
    File(String),
    /// A member at the grain of units, by its unit's name.
    Unit(String),
}

impl Member {
    /// Returns the member's name: its file's path or its unit's name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::File(name) | Self::Unit(name) => name,
        }
    }
}

/// What a forbid's breach reaches, or names, beside its member: a file of
/// the second set, by its path, an external package of it, by its dotted
/// name as the graph names it, or a missing name of it, as the graph keeps
/// it (2.1, 1.30, 1.37).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Forbidden {
    /// A file, by its path.
    File(String),
    /// An external package, by its dotted name.
    Package(String),
    /// A missing name that a file of the member writes.
    Missing(String),
}

impl Forbidden {
    /// Returns its name: the file's path, the package's dotted name or the
    /// missing name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::File(name) | Self::Package(name) | Self::Missing(name) => name,
        }
    }
}

/// What names a breach, one form each (2.1): text alone, no id of a graph,
/// so that the breaches of two graphs compare by it. It holds no proof, no
/// number and no certainty (2.3).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Identity {
    /// A forbid's breach: the member, and the file or the external package
    /// of the second set that it reaches, or names.
    Forbid {
        /// The rule's id.
        rule: String,
        /// The member.
        member: Member,
        /// The file or the package that it reaches or names.
        reached: Forbidden,
    },
    /// An acyclic rule's breach: two members, each reaching the other.
    Acyclic {
        /// The rule's id.
        rule: String,
        /// The member whose name comes first by code point.
        first: Member,
        /// The other member.
        second: Member,
    },
}

impl Identity {
    /// Returns the id of the rule that the breach breaks.
    #[must_use]
    pub fn rule(&self) -> &str {
        match self {
            Self::Forbid { rule, .. } | Self::Acyclic { rule, .. } => rule,
        }
    }

    /// Returns what names the breach within its rule, in the order of 2.1's
    /// table: a forbid's member and the file or the package that it
    /// reaches, by its name; an acyclic
    /// rule's two members, the first first. With the rule's id, it is the
    /// breach's identity.
    #[must_use]
    pub fn fingerprint(&self) -> [&str; 2] {
        match self {
            Self::Forbid {
                member, reached, ..
            } => [member.name(), reached.name()],
            Self::Acyclic { first, second, .. } => [first.name(), second.name()],
        }
    }
}

/// What proves a breach, one form each (3.1), read on the graph of the
/// reading that found it (3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof<R: Role> {
    /// A forbid's: the chain from the member's files to the file, or to
    /// the external package, its last hop the edge into it.
    Chain(Witness<R>),
    /// A forbid's with `direct = true`: the edge by which a file of the
    /// member names the file or the package, of the member's files that
    /// name it the one whose path comes first, and of its edges to it the
    /// one that comes first (3.11 of `docs/spec/graph.md`); or the missing
    /// import by which such a file writes the missing name, the one whose
    /// hop word comes first.
    Hop(Hop<R>),
    /// An acyclic rule's: the route from the first member to the second,
    /// and the route back.
    Cycle {
        /// The route from the first member to the second.
        there: Route<R>,
        /// The route from the second member back to the first.
        back: Route<R>,
    },
}

impl<R: Role> Proof<R> {
    /// Returns its chains: a forbid's one, its hop, or each chain of an
    /// acyclic rule's route there and then of its route back.
    pub(crate) fn chains(&self) -> impl Iterator<Item = &[Hop<R>]> {
        let (first, cycle) = match self {
            Self::Chain(witness) => (witness.hops.as_slice(), None),
            Self::Hop(hop) => (std::slice::from_ref(hop), None),
            Self::Cycle { there, back } => (&[][..], Some(there.chains().chain(back.chains()))),
        };
        let first = cycle.is_none().then_some(first);
        first.into_iter().chain(cycle.into_iter().flatten())
    }

    /// Returns its routes that pass no member, each by its hops: a
    /// forbid's, or an acyclic rule's route there and route back, each
    /// where it is its chain alone.
    pub(crate) fn routes(&self) -> impl Iterator<Item = &[Hop<R>]> {
        let (first, second) = match self {
            Self::Chain(witness) => (Some(witness.hops.as_slice()), None),
            Self::Hop(hop) => (Some(std::slice::from_ref(hop)), None),
            Self::Cycle { there, back } => (there.alone(), back.alone()),
        };
        first.into_iter().chain(second)
    }

    /// Returns its hops, in the chains' order.
    pub(crate) fn hops(&self) -> impl Iterator<Item = &Hop<R>> {
        self.chains().flatten()
    }
}

/// A route of an acyclic rule's breach from one member to another (3.1):
/// the chain to the other member, or to the first member that the route
/// passes, and each member that it passes, with the chain from it on, the
/// last of which ends at the other member. A route that comes to a file of
/// a member it passes goes on from any of its files (1.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route<R: Role> {
    /// The chain from the first member's files.
    pub chain: Witness<R>,
    /// Each member passed, in the route's order, with the chain from its
    /// files to the next member's.
    pub passed: Vec<(Member, Witness<R>)>,
}

impl<R: Role> Route<R> {
    /// Returns the route that passes no member: `chain` alone.
    #[must_use]
    pub const fn direct(chain: Witness<R>) -> Self {
        Self {
            chain,
            passed: Vec::new(),
        }
    }

    /// Returns its chains, in its order.
    pub fn witnesses(&self) -> impl Iterator<Item = &Witness<R>> {
        let passed = self.passed.iter().map(|(_, chain)| chain);
        std::iter::once(&self.chain).chain(passed)
    }

    /// Returns its chains' hops, chain by chain, in its order.
    pub fn chains(&self) -> impl Iterator<Item = &[Hop<R>]> {
        self.witnesses().map(|chain| chain.hops.as_slice())
    }

    /// Returns its hops where it passes no member: its chain's.
    fn alone(&self) -> Option<&[Hop<R>]> {
        self.passed.is_empty().then_some(self.chain.hops.as_slice())
    }
}

/// A breach: its identity, its proof, and whether it is certain or possible
/// (5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breach<R: Role> {
    /// What names the breach.
    pub identity: Identity,
    /// What proves it, on the reading that found it.
    pub proof: Proof<R>,
    /// Certain where the lenient reading finds it; possible where the
    /// strict reading alone does.
    pub certainty: Certainty,
}
