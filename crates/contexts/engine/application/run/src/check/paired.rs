// SPDX-License-Identifier: MIT OR Apache-2.0
//! The imports of the base that an exception's imports of the head pair with across the change's moves: its two files paired as 7.11 pairs them, an external package by its name, and a missing import by its file (16.2 of `docs/spec/rules.md`).

use graph::{Alignment, Base, Head, Node, Packages};
use rules::Imports;

/// Returns the imports of the base, `aligned`'s, that `masked`, imports of
/// the head, pair with by `aligned` and `packages` (7.11 of
/// `docs/spec/rules.md`): of each whose file the base holds, the base's
/// file to the base's file, package or missing name that it goes to there.
pub(super) fn paired(
    (aligned, packages): (&Alignment<'_, '_>, &Packages),
    masked: &Imports<Head>,
) -> Imports<Base> {
    let mut imports = Imports::default();
    for (from, to) in &masked.edges {
        let Some(at) = aligned.base_file(*from) else {
            continue;
        };
        let paired: Vec<Node<Base>> = match to {
            Node::File(file) => aligned
                .base_file(*file)
                .map(Node::File)
                .into_iter()
                .collect(),
            Node::External(package) => packages.bases(*package).map(Node::External).collect(),
        };
        imports
            .edges
            .extend(paired.into_iter().map(|paired| (at, paired)));
    }
    for (from, name) in &masked.missing {
        if let Some(at) = aligned.base_file(*from) {
            imports.missing.insert((at, name.clone()));
        }
    }
    imports
}
