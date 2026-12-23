// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing imports of a head whose stub a change left: declared an extension module by a stub alone, of a module whose source a base held (2.90 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use super::modules::Given;
use super::outside::{Declared, Fails};
use super::view::Graph;
use crate::id::{Base, Head, Role};
use crate::snapshot::Section;

/// The missing imports of a head that a stub alone declares an extension
/// module, and a part of whose name, past the longest that the head gives
/// something for, a base gives as a file: the module's source, which the
/// change takes away while its stub stands (2.90 of `docs/spec/graph.md`).
/// A stub without its source may be an extension module's, or one that a
/// change forgot; so each is read, where the head is compared with its
/// bases, as writing its missing name possibly, and the head as linked,
/// with the snapshot that keeps it, stays a reading of its own tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StubsLeft {
    /// The places of those missing imports among the head's.
    places: BTreeSet<usize>,
}

impl StubsLeft {
    /// Returns the missing imports of `head` whose stub is left against
    /// `bases`, of which one that holds the module's source is enough.
    #[must_use]
    pub fn of(head: &Graph<'_, Head>, bases: &[Graph<'_, Base>]) -> Self {
        let sections = head.sections();
        let names = sections.texts(Section::MissingNameOffsets, Section::MissingNameText);
        let stub = |byte: &u8| {
            Fails::of(*byte).is_some_and(|fails| match fails.declared {
                Declared::Stub => true,
                Declared::Nothing | Declared::Cython => false,
            })
        };
        let stubs = sections.bytes(Section::MissingFails).iter().enumerate();
        let left = stubs.filter(|(_, byte)| stub(byte)).filter(|(at, _)| {
            names
                .text(*at)
                .is_some_and(|name| sourced(head, bases, name))
        });
        Self {
            places: left.map(|(at, _)| at).collect(),
        }
    }

    /// Returns whether the missing import at `at` is one.
    pub(super) fn holds(&self, at: usize) -> bool {
        self.places.contains(&at)
    }
}

/// Returns whether a part of `name`, past the longest that `head` gives
/// something for, is a module that one of `bases` gives as a file.
fn sourced(head: &Graph<'_, Head>, bases: &[Graph<'_, Base>], name: &str) -> bool {
    let given = head
        .resolve(name)
        .map_or(0, |resolved| resolved.module().split('.').count());
    let parts = name
        .match_indices('.')
        .filter_map(|(end, _)| name.get(..end));
    let mut past = parts.chain([name]).skip(given);
    past.any(|part| bases.iter().any(|base| a_file(base.gives(part))))
}

/// Returns whether `given` is a file, or several.
const fn a_file<R: Role>(given: Given<R>) -> bool {
    match given {
        Given::File(_) | Given::Several(_) => true,
        Given::Package | Given::Nothing => false,
    }
}
