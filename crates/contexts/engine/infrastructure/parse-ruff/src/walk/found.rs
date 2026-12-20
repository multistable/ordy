// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a module's statements say, as the walk of `statements.rs` finds it.

use facts::{
    Call, Catching, Chain, Definition, Enclosure, Fixture, Folded, Import, Literal, Names, Pragma,
    Request,
};

/// Holds what a module's statements say: what `facts::Facts` holds after
/// its header.
#[derive(Default)]
pub(crate) struct Read {
    /// Each body and guard that something of the facts stands in, once.
    pub(crate) enclosures: Vec<Enclosure>,
    /// Each definition, in the order written.
    pub(crate) definitions: Vec<Definition>,
    /// Each import, in the order written.
    pub(crate) imports: Vec<Import>,
    /// Each statement that changes `__lazy_modules__`, in the order written.
    pub(crate) lazy_modules: Vec<Names>,
    /// Each statement that changes `__all__`, in the order written.
    pub(crate) all: Vec<Names>,
    /// Each string literal that reads as a dotted name, once in each
    /// innermost enclosure.
    pub(crate) strings: Vec<Literal>,
    /// Each chain on a name that an import binds, once in each innermost
    /// enclosure.
    pub(crate) chains: Vec<Chain>,
    /// Each fixture, in the order written.
    pub(crate) fixtures: Vec<Fixture>,
    /// Each request of a fixture, in the order written.
    pub(crate) requests: Vec<Request>,
    /// Each statement that changes `pytest_plugins`, in the order written.
    pub(crate) pytest_plugins: Vec<Names>,
    /// Each directive in a comment, in the order written: read from the
    /// comments, and not from the statements (`syntax/pragmas.rs`).
    pub(crate) pragmas: Vec<Pragma>,
    /// Where each of `pragmas` stands, in their order: the innermost body
    /// or guard around the innermost statement whose lines hold its line,
    /// and none at the top level (`within.rs`).
    pub(crate) pragmas_within: Vec<Option<u32>>,
    /// Each computed string's kept value, once for each anchor and value
    /// in each innermost enclosure: folded before the walk (`folded/`).
    pub(crate) folded: Vec<Folded>,
    /// Each `try` clause kept as an enclosure that catches an import's
    /// failure, in the order of their indices, with which failures it
    /// catches (`caught.rs`).
    pub(crate) catching: Vec<Catching>,
    /// Whether the module installs names at load (`installs.rs`).
    pub(crate) installs: bool,
    /// Each main guard kept as an enclosure, in the order of their indices
    /// (`within.rs`).
    pub(crate) main_guards: Vec<u32>,
    /// Each call that imports, lists or runs modules by their names, at
    /// each place, in the order of where they start (`strings.rs`).
    pub(crate) calls: Vec<Call>,
}

impl Read {
    /// Returns nothing found yet but `pragmas`, the directives of the
    /// module's comments, each at the top level until a statement holds
    /// its line.
    pub(super) fn holding(pragmas: Vec<Pragma>) -> Self {
        Self {
            pragmas_within: vec![None; pragmas.len()],
            pragmas,
            ..Self::default()
        }
    }
}
