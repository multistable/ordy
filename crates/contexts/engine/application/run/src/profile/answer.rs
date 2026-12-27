// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile of a graph, with how many files of each kind it holds, the roots it was read under, what its statements name outside it, its cycles, and what was not read whole.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use impact::Typical;
use ports::Revision;

use super::cycle::Cycle;
use super::found::{Imports, Roots};

/// Holds how many files of each kind a graph holds, and how many of them stand at paths through links.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Files {
    /// How many source files.
    pub source: u64,
    /// How many test files.
    pub test: u64,
    /// How many of the files stand at paths through links: each is counted in `source` or in `test` too.
    pub through_links: u64,
}

/// Holds what of a tree was not read whole: each list by path, each path once; and whether the reading of the tree's links is cut at the bound.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    not_admitted: Vec<String>,
    capped: Vec<String>,
    left_out: LeftOut,
    cut: bool,
}

/// Says why a link is left out at a path (1.64 of `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotThrough {
    /// It leads outside the tree.
    Outside,
    /// It leads to nothing.
    Nothing,
    /// It is a loop there.
    Loop,
    /// It is past the bound there.
    Bound,
}

/// Holds what a tree holds and its codebase leaves out, each entry by its written path: each list in the order of the written paths, each path once, a link with why it is left out at that path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    links: Vec<(String, NotThrough)>,
    nested: Vec<String>,
    environments: Vec<String>,
    not_text: Vec<String>,
}

impl LeftOut {
    /// Returns what was left out: the links that are left out, each at a path at which it stands, with why; the nested trees; and the files whose name ends in `.py` and whose path is no text, each by its written path, each once and in the order of the written paths.
    #[must_use]
    pub fn new(
        links: impl IntoIterator<Item = (String, NotThrough)>,
        nested: impl IntoIterator<Item = String>,
        not_text: impl IntoIterator<Item = String>,
    ) -> Self {
        let links: BTreeMap<String, NotThrough> = links.into_iter().collect();
        Self {
            links: links.into_iter().collect(),
            nested: ordered(nested),
            environments: Vec::new(),
            not_text: ordered(not_text),
        }
    }

    /// Returns what was left out with `environments`, the folders of the environments, by their written paths, each once and in their order: no file under one is the codebase's (1.80 of `docs/spec/graph.md`).
    #[must_use]
    pub fn with_environments(mut self, environments: impl IntoIterator<Item = String>) -> Self {
        self.environments = ordered(environments);
        self
    }

    /// Returns the links that are left out, each by the written path at which it is, with why, in the order of those paths.
    #[must_use]
    pub fn links(&self) -> &[(String, NotThrough)] {
        &self.links
    }

    /// Returns the written paths of the nested trees, in their order.
    #[must_use]
    pub fn nested(&self) -> &[String] {
        &self.nested
    }

    /// Returns the written paths of the environments' folders, in their order.
    #[must_use]
    pub fn environments(&self) -> &[String] {
        &self.environments
    }

    /// Returns the written paths of the files whose path is no text, in their order.
    #[must_use]
    pub fn not_text(&self) -> &[String] {
        &self.not_text
    }
}

/// Returns `count` as a profile counts and the published language carries a count: a whole number of 64 bits, the greatest one where `count` is past it.
pub(crate) fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Returns `paths`, each once and in the order of the paths.
fn ordered(paths: impl IntoIterator<Item = String>) -> Vec<String> {
    paths
        .into_iter()
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

impl Unread {
    /// Returns what was not read whole: the files that are not admitted, and the capped files, each read but for its part past a cap, each path once and in the order of the paths; nothing is left out.
    #[must_use]
    pub fn new(
        not_admitted: impl IntoIterator<Item = String>,
        capped: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            not_admitted: ordered(not_admitted),
            capped: ordered(capped),
            left_out: LeftOut::default(),
            cut: false,
        }
    }

    /// Returns what was not read, said to be of a reading of the tree's links that is cut at the bound, as the reading itself says it.
    #[must_use]
    pub fn cut_at_the_bound(self) -> Self {
        Self { cut: true, ..self }
    }

    /// Returns whether the reading of the tree's links is cut at the bound.
    #[must_use]
    pub const fn cut_at_bound(&self) -> bool {
        self.cut
    }

    /// Returns what was not read, with `left_out` as what the tree holds and the codebase leaves out.
    #[must_use]
    pub fn with_left_out(self, left_out: LeftOut) -> Self {
        Self { left_out, ..self }
    }

    /// Returns the paths of the files that are not admitted, in their order.
    #[must_use]
    pub fn not_admitted(&self) -> &[String] {
        &self.not_admitted
    }

    /// Returns the paths of the capped files, each read but for its part past a cap, in their order.
    #[must_use]
    pub fn capped(&self) -> &[String] {
        &self.capped
    }

    /// Returns what the tree holds and the codebase leaves out.
    #[must_use]
    pub const fn left_out(&self) -> &LeftOut {
        &self.left_out
    }
}

/// Holds a call that loads a module whose name its file does not work out (2.86 of `docs/spec/graph.md`), with how many tests reach its file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnresolvedCall {
    /// The path of the file that writes the call.
    pub path: String,
    /// The line that the call starts on.
    pub line: NonZeroU32,
    /// What is called, as written.
    pub called: String,
    /// How many tests reach the file: those that every change that leaves it alone owes for the call.
    pub tests: u64,
}

/// Holds what a profile says of a typical change without what `--cut` takes, of the same changes and tests (13.8 to 13.12 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assumed {
    /// The first set, as it was given.
    pub from: String,
    /// The second set, as it was given.
    pub to: String,
    /// How many imports the cut takes.
    pub imports: u64,
    /// The typical change without what the cut takes.
    pub impact: Typical,
}

/// Holds the profile of a graph: which state of the files it was read from, its digest, how many files of each kind it holds, the roots it was read under, what its statements name outside it, its cycles, the largest first, those that only possible edges close, what was not read whole, the calls whose names it did not work out, and what it says of a typical change, where it was read, and of one without what a cut takes, where one was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    revision: Revision,
    digest: [u8; 32],
    files: Files,
    roots: Roots,
    imports: Imports,
    cycles: Vec<Cycle>,
    possible: Vec<Cycle>,
    unread: Unread,
    unresolved: Vec<UnresolvedCall>,
    impact: Option<Typical>,
    assumed: Option<Assumed>,
}

/// Returns `cycles` each once, the largest first, and cycles of one size in the order of their files' paths.
fn largest_first(mut cycles: Vec<Cycle>) -> Vec<Cycle> {
    cycles.sort_by(|left, right| {
        right
            .size()
            .cmp(&left.size())
            .then_with(|| left.files().cmp(right.files()))
    });
    cycles.dedup();
    cycles
}

impl Profile {
    /// Returns the profile of a graph read from the files as they stand in a folder, whose digest is `digest`, which holds `files`, with `cycles` and what is `unread`.
    #[must_use]
    pub fn working(digest: [u8; 32], files: Files, cycles: Vec<Cycle>, unread: Unread) -> Self {
        Self::of(Revision::Working, digest, files, cycles, unread)
    }

    /// Returns the profile of a graph read from the files of the revision that a history holds under `id`, whose digest is `digest`, which holds `files`, with `cycles` and what is `unread`.
    #[must_use]
    pub fn fixed(
        id: impl Into<String>,
        digest: [u8; 32],
        files: Files,
        cycles: Vec<Cycle>,
        unread: Unread,
    ) -> Self {
        Self::of(Revision::Fixed(id.into()), digest, files, cycles, unread)
    }

    /// Returns the profile of a graph read from the files at `revision`, whose digest is `digest`, which holds `files`, with `cycles` and what is `unread`.
    ///
    /// The cycles are kept each once, the largest first, and cycles of one
    /// size in the order of their files' paths, whatever order they are
    /// given in.
    pub(crate) fn of(
        revision: Revision,
        digest: [u8; 32],
        files: Files,
        cycles: Vec<Cycle>,
        unread: Unread,
    ) -> Self {
        Self {
            revision,
            digest,
            files,
            roots: Roots::default(),
            imports: Imports::default(),
            cycles: largest_first(cycles),
            possible: Vec::new(),
            unread,
            unresolved: Vec::new(),
            impact: None,
            assumed: None,
        }
    }

    /// Returns the profile with `impact`, what it says of a typical change.
    #[must_use]
    pub fn with_impact(self, impact: Typical) -> Self {
        Self {
            impact: Some(impact),
            ..self
        }
    }

    /// Returns what the profile says of a typical change, where it was read.
    #[must_use]
    pub const fn impact(&self) -> Option<&Typical> {
        self.impact.as_ref()
    }

    /// Returns the profile with `assumed`, what it says of a typical change without what a cut takes, where one was asked.
    #[must_use]
    pub fn with_assumed(self, assumed: Option<Assumed>) -> Self {
        Self { assumed, ..self }
    }

    /// Returns what the profile says of a typical change without what a cut takes, where one was asked.
    #[must_use]
    pub const fn assumed(&self) -> Option<&Assumed> {
        self.assumed.as_ref()
    }

    /// Returns the profile with `unresolved` as the calls whose names their files do not work out, kept in the order given: whoever makes them owes the order of their paths, then of their lines, then of what is called, each once.
    #[must_use]
    pub fn with_unresolved(self, unresolved: Vec<UnresolvedCall>) -> Self {
        Self { unresolved, ..self }
    }

    /// Returns the profile with `roots` as the roots that the graph was read under, and the projects passed over.
    #[must_use]
    pub fn with_roots(self, roots: Roots) -> Self {
        Self { roots, ..self }
    }

    /// Returns the profile with `imports` as what its statements name outside the graph.
    #[must_use]
    pub fn with_imports(self, imports: Imports) -> Self {
        Self { imports, ..self }
    }

    /// Returns the profile with `possible` as the cycles that only possible edges close, kept as its cycles are.
    #[must_use]
    pub fn with_possible(self, possible: Vec<Cycle>) -> Self {
        Self {
            possible: largest_first(possible),
            ..self
        }
    }

    /// Returns which state of the files the graph was read from, in the context's own word for it.
    pub(crate) const fn revision(&self) -> &Revision {
        &self.revision
    }

    /// Returns the graph's digest: the 32 bytes of its SHA-256.
    #[must_use]
    pub const fn digest(&self) -> &[u8; 32] {
        &self.digest
    }

    /// Returns the calls whose names their files do not work out, each with how many tests reach its file, in the order of their paths, then of their lines, then of what is called.
    #[must_use]
    pub fn unresolved(&self) -> &[UnresolvedCall] {
        &self.unresolved
    }

    /// Returns how many files of each kind the graph holds.
    #[must_use]
    pub const fn files(&self) -> Files {
        self.files
    }

    /// Returns the graph's cycles: the largest first, and cycles of one size in the order of their files' paths.
    #[must_use]
    pub fn cycles(&self) -> &[Cycle] {
        &self.cycles
    }

    /// Returns the roots that the graph was read under, and the projects passed over.
    #[must_use]
    pub const fn roots(&self) -> &Roots {
        &self.roots
    }

    /// Returns what the graph's statements name outside it.
    #[must_use]
    pub const fn imports(&self) -> &Imports {
        &self.imports
    }

    /// Returns the cycles that only possible edges close: the largest first, and cycles of one size in the order of their files' paths.
    #[must_use]
    pub fn possible(&self) -> &[Cycle] {
        &self.possible
    }

    /// Returns what was not read whole.
    #[must_use]
    pub const fn unread(&self) -> &Unread {
        &self.unread
    }
}
