// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a base that the moves of a change pair with files of the head, each by its path on the head, which a path that names no file of the base names there (7.1 of `docs/spec/rules.md`).

use super::Alignment;
use crate::id::{FileId, Id, Role};

/// The files of a base that moves pair with files of a head, each by the
/// path at which the head holds it, in the order of those paths: what a
/// path or a glob names on the base where it names no file of the base's
/// own, as [`Graph::with_moves`](crate::Graph::with_moves) reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// Each file's path on the head, with its place on the base.
    files: Vec<(String, u32)>,
}

impl Carried {
    /// Returns the files that the moves carry to the head's paths that
    /// `named` holds of, in the order of their ids.
    pub(crate) fn named<R: Role>(&self, named: impl Fn(&str) -> bool) -> Vec<FileId<R>> {
        let mut files: Vec<FileId<R>> = self
            .files
            .iter()
            .filter(|(path, _)| named(path))
            .map(|(_, place)| FileId::at(*place))
            .collect();
        files.sort_unstable();
        files
    }
}

impl Alignment<'_, '_> {
    /// Returns the files of the base that the alignment pairs with files of
    /// the head across its moves, each by the head's path (7.11 of
    /// `docs/spec/rules.md`): none where it was given no move that pairs.
    #[must_use]
    pub fn carried(&self) -> Carried {
        let files = self.moved.bases.iter().filter_map(|(head, base)| {
            let path = self.head.path(self.head.file_at(*head)?)?;
            Some((path.to_owned(), *base))
        });
        Carried {
            files: files.collect(),
        }
    }
}
