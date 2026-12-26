// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of the questions, in the engine's own words: the chain that `why` finds, and the members that `reach`, `dependents` and `select` list.

use crate::calls::UnresolvedCalls;

/// How surely a chain, an edge or a member holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sure {
    /// Certain edges alone make it.
    Certain,
    /// A possible edge takes part.
    Possible,
}

/// When the target of an edge loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HopWord {
    /// At import.
    AtImport,
    /// Later.
    Later,
    /// For types only.
    ForTypes,
}

/// One hop of a witness: the file that it leaves and the line there, the
/// file or the package that it reaches, and the certainty, hop word and
/// mechanism of the edge that it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    /// The path of the file that it leaves, from the top.
    pub file: String,
    /// The line that it shows, where its edge keeps one.
    pub line: Option<u32>,
    /// The path of the file that it reaches, or `ext:` and a package's
    /// dotted name.
    pub imports: String,
    /// Whether the edge that it shows is certain.
    pub sure: Sure,
    /// When that edge's target loads.
    pub when: HopWord,
    /// The label of that edge's mechanism.
    pub mechanism: String,
}

/// The witness of a `why`: whether it is certain, its weakest hop word,
/// its first and last nodes, and its hops in the route's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// Whether every hop shows a certain edge.
    pub sure: Sure,
    /// The weakest hop word of its hops; none for a witness of no hop.
    pub weakest: Option<HopWord>,
    /// The path of its first file, or `ext:` and a package's name.
    pub start: String,
    /// The path of its last file, or `ext:` and a package's name.
    pub end: String,
    /// Its hops.
    pub hops: Vec<Hop>,
}

/// What the sets of a question name, where each is one node: what a next
/// action may name, as the program found it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The one file that the set asked of names, where it names one file
    /// and nothing else, written `//` and its path.
    pub asked: Option<String>,
    /// The one file or package that the second set of a `why` names, where
    /// it names one and nothing else, written `//` and its path or `ext:`
    /// and its name.
    pub to: Option<String>,
    /// The parts that the question was asked with beside its sets, each
    /// where it was given, as the program wrote it.
    pub given: Given,
}

/// A question as the program wrote it: the canonical form of the set asked
/// of, of the second set where it is given, and the other parts given,
/// which a next action that asks the same question again carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Posed {
    /// The canonical form of the set asked of.
    pub asked: String,
    /// The canonical form of the second set of a `why`.
    pub to: Option<String>,
    /// The other parts given.
    pub given: Given,
}

/// The parts of a question beside its sets, each where it was given: the
/// point, the canonical forms of the set to avoid, of the set kept and of
/// the set dropped, and the commit whose files were read, which a next
/// action that asks the same question carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Given {
    /// The point, as a selector writes it.
    pub when: Option<String>,
    /// The canonical form of the set to avoid.
    pub avoiding: Option<String>,
    /// The canonical form of the set kept, `--only`'s.
    pub only: Option<String>,
    /// The canonical form of the set dropped, `--exclude`'s.
    pub exclude: Option<String>,
    /// The commit whose files were read, by the id that its history gives
    /// it, where `--at` named one: never the name that `--at` was given.
    pub at: Option<String>,
}

/// What `why` answers: the canonical forms of its sets, its point, and the
/// witness where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// The first set's canonical form.
    pub from: String,
    /// The second set's canonical form, narrowed as it was asked.
    pub to: String,
    /// The point, as a selector writes it.
    pub when: String,
    /// The set avoided's canonical form, where one was given.
    pub avoiding: Option<String>,
    /// The witness, where there is one.
    pub witness: Option<Witness>,
    /// Where no certain route was found, the unresolved calls in the files
    /// that the first set reaches; none where the graph's calls are not
    /// known (2.2 of `docs/spec/questions.md`).
    pub unresolved: Option<UnresolvedCalls>,
    /// What the sets name, where each is one node.
    pub found: Found,
}

/// What `reach`, `dependents` and `select` answer: the canonical form of the
/// set listed, its point, and its files and packages, each with how surely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members {
    /// The canonical form of the set listed.
    pub selector: String,
    /// The point, as a selector writes it.
    pub when: String,
    /// The files, by their paths from the top, in the order of the paths.
    pub files: Counted,
    /// The external packages, by their dotted names, in the order of the
    /// names.
    pub packages: Counted,
    /// The unresolved calls that could add a member, of `reach` and
    /// `dependents`; none of `select`, and none where the graph's calls are
    /// not known (3.1 of `docs/spec/questions.md`).
    pub unresolved: Option<UnresolvedCalls>,
    /// What the set asked of names, where it is one file.
    pub found: Found,
}

/// The members of one sort that an answer lists: how many there are, how
/// many are certain, and those listed, each with how surely, so that a
/// name is written for a member listed alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// The members listed, in their order: the first, at most
    /// [`Counted::FIRST`], in an engine's answer, which a line writes, and
    /// every one in that of a graph opened again.
    pub listed: Vec<(String, Sure)>,
    /// How many members there are.
    pub total: usize,
    /// How many of them are certain.
    pub certain: usize,
}

impl Counted {
    /// How many members an engine's answer lists, at most: as many as a
    /// published list names, which the spelling holds equal at build.
    pub const FIRST: usize = 100;

    /// How many members the answer of a graph opened again lists, at most:
    /// all, since no line is written of it.
    pub(crate) const EVERY: usize = usize::MAX;

    /// Returns every member of `all`, in its order, counted, the first
    /// [`Counted::FIRST`] kept.
    #[must_use]
    pub fn of(all: Vec<(String, Sure)>) -> Self {
        let total = all.len();
        let certain = all
            .iter()
            .filter(|(_, sure)| *sure == Sure::Certain)
            .count();
        let mut listed = all;
        listed.truncate(Self::FIRST);
        Self {
            listed,
            total,
            certain,
        }
    }
}
