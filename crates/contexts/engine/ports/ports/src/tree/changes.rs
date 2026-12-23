// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two trees: added, removed, changed and moved, and
//! the plain comparison that tells the first three for any two trees.

use std::collections::BTreeMap;

use super::ends::edited;
use super::entry::{Entry, Stands, Token};
use super::error::TreeError;
use super::path::TreePath;
use super::port::Tree;
use super::revision::Revision;

/// Holds what changed from one tree, the base, to another, the head.
///
/// Each list is in the order of its paths, and a path stands in one list at
/// most, a move's two paths counted. A place where a file became a link,
/// or a link a nested tree, is changed; a folder is no entry, so a file
/// that became a folder is removed, and the files under the folder are
/// added. A file added with the bytes of one that stays is added: a copy
/// is no move.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// The paths that the head holds and the base does not.
    pub added: Vec<TreePath>,
    /// The paths that the base holds and the head does not.
    pub removed: Vec<TreePath>,
    /// The paths that both hold, where what stands there differs: other
    /// bytes, another target, a nested tree in which something moved, a
    /// file where a link stood and the like, or the same file, executable
    /// in one tree alone. Where one of the two is a working tree, a file
    /// whose line ends alone differ is none.
    pub changed: Vec<TreePath>,
    /// The files that left one path of the base and stand at another of
    /// the head, in the order of the paths they left.
    pub moved: Vec<Moved>,
}

/// Holds one move: a file of the base that stands at another path of the
/// head.
///
/// A move that carried its bytes whole says that the bytes are the same,
/// and nothing of the file being the same: a file removed here and another
/// of the same bytes added there is one, whatever each was. So what a
/// caller keeps across a move is what depends on the bytes alone, and
/// never what depends on the path. An empty file never moves.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moved {
    /// The path that the file left, which the head does not hold.
    pub from: TreePath,
    /// The path that the file stands at, which the base does not hold.
    pub to: TreePath,
    /// How the move is known.
    pub carried: Carried,
}

/// Names how a move is known, which is how far it can be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Carried {
    /// The same bytes stand at the new path, and they are not empty.
    /// Another file of the same bytes reads the same.
    Whole,
    /// Other bytes stand at the new path, which the adapter takes for the
    /// old file's by their likeness: a guess.
    Alike,
}

impl Changes {
    /// Returns what changed from `base` to `head` by the plain comparison:
    /// every entry of both is read, and the token of every file.
    ///
    /// The two trees are one adapter's, of one place: their tokens are
    /// compared with each other, which the tokens of two adapters, or of
    /// two places, never are.
    ///
    /// A path of one tree alone is removed or added, and a path of both is
    /// changed where what stands there, its link's target, its file's token
    /// or whether it may be run ([`Tree::executable`]), or its nested
    /// tree's token ([`Tree::nested`]) differs, less the files whose line
    /// ends alone do ([`Changes::but_for_line_ends`]).
    ///
    /// Then a removed file and an added file of one token are a move that
    /// carried its bytes whole, paired in the order of their paths where
    /// several share the token. An empty file never moves, since nothing
    /// tells one empty file from another: it is removed, and the other
    /// added. So the one file of each pair is read.
    ///
    /// # Errors
    ///
    /// As [`Tree::entries`], [`Tree::tokens`] and [`Tree::bytes`], of
    /// either tree.
    pub fn between<B: Tree, H: Tree>(base: &B, head: &H) -> Result<Self, TreeError> {
        let before = stood(base)?;
        let after = stood(head)?;
        let mut changes = Self::default();
        let mut left: Vec<(Token, TreePath)> = Vec::new();
        let mut arrived: Vec<(Token, TreePath)> = Vec::new();
        for (path, was) in &before {
            match (after.get(path), was) {
                (Some(is), _) if is != was => changes.changed.push(path.clone()),
                (Some(_), Stood::Nested) if base.nested(path) != head.nested(path) => {
                    changes.changed.push(path.clone());
                }
                (Some(_), Stood::File(_)) if base.executable(path) != head.executable(path) => {
                    changes.changed.push(path.clone());
                }
                (Some(_), _) => {}
                (None, Stood::File(token)) => left.push((token.clone(), path.clone())),
                (None, Stood::Link(_) | Stood::Nested) => changes.removed.push(path.clone()),
            }
        }
        for (path, is) in &after {
            match (before.contains_key(path), is) {
                (true, _) => {}
                (false, Stood::File(token)) => arrived.push((token.clone(), path.clone())),
                (false, Stood::Link(_) | Stood::Nested) => changes.added.push(path.clone()),
            }
        }
        changes
            .but_for_line_ends(base, head)
            .paired(head, left, arrived)
    }

    /// Returns these changes, of `base` and `head`, without each file that
    /// both hold and that differs by its line ends alone ([`edited`]),
    /// where one of the two is a working tree, and as they are where both
    /// are fixed revisions.
    ///
    /// Git writes a file's line ends anew as it checks the file out, where
    /// a setting or an attribute asks for it, and holds the file as clean:
    /// so other line ends in a working tree tell of no edit, where those of
    /// two revisions, which a history holds as they are, do. A file that
    /// one tree alone says may be run stays.
    #[must_use]
    pub fn but_for_line_ends<B: Tree, H: Tree>(mut self, base: &B, head: &H) -> Self {
        if [base.revision(), head.revision()].contains(&Revision::Working) {
            self.changed.retain(|path| {
                base.executable(path) != head.executable(path) || edited((head, path), (base, path))
            });
        }
        self
    }

    /// Returns these changes with each removed file of `left` and each
    /// added file of `arrived`, files of `head`: a move where two share a
    /// token and hold a byte, in the order of their paths, and a removal
    /// or an addition otherwise.
    fn paired<T: Tree>(
        mut self,
        head: &T,
        mut left: Vec<(Token, TreePath)>,
        mut arrived: Vec<(Token, TreePath)>,
    ) -> Result<Self, TreeError> {
        left.sort();
        arrived.sort();
        let mut arrived = arrived.into_iter().peekable();
        for (token, from) in left {
            while let Some((_, to)) = arrived.next_if(|(other, _)| *other < token) {
                self.added.push(to);
            }
            let Some((_, to)) = arrived.next_if(|(other, _)| *other == token) else {
                self.removed.push(from);
                continue;
            };
            if head.bytes(&to)?.is_empty() {
                self.removed.push(from);
                self.added.push(to);
            } else {
                let carried = Carried::Whole;
                self.moved.push(Moved { from, to, carried });
            }
        }
        self.added.extend(arrived.map(|(_, to)| to));
        Ok(self.sorted())
    }

    /// Returns the same changes with no move: each move as the removal of
    /// the path it left and the addition of the path it reached.
    #[must_use]
    pub fn with_no_move(mut self) -> Self {
        for moved in std::mem::take(&mut self.moved) {
            self.removed.push(moved.from);
            self.added.push(moved.to);
        }
        self.sorted()
    }

    /// Returns the same changes with no guess: each move that carried its
    /// bytes whole stays, and each move told by likeness is the removal of
    /// the path it left and the addition of the path it reached.
    #[must_use]
    pub fn with_no_guess(mut self) -> Self {
        for moved in std::mem::take(&mut self.moved) {
            match moved.carried {
                Carried::Whole => self.moved.push(moved),
                Carried::Alike => {
                    self.removed.push(moved.from);
                    self.added.push(moved.to);
                }
            }
        }
        self.sorted()
    }

    /// Returns the same changes, each list in the order of its paths.
    #[must_use]
    pub fn sorted(mut self) -> Self {
        self.added.sort();
        self.removed.sort();
        self.changed.sort();
        self.moved.sort();
        self
    }

    /// Returns whether nothing changed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.removed.is_empty()
            && self.changed.is_empty()
            && self.moved.is_empty()
    }
}

/// What stands at a place, with a file's token: what two trees are compared
/// by.
#[derive(PartialEq, Eq)]
enum Stood {
    /// A file, by its token.
    File(Token),
    /// A link, by its target.
    Link(Vec<u8>),
    /// A nested tree.
    Nested,
}

/// Returns what stands at each path of `tree`, each file with its token.
fn stood<T: Tree>(tree: &T) -> Result<BTreeMap<TreePath, Stood>, TreeError> {
    let entries = tree.entries()?;
    let files: Vec<TreePath> = entries
        .iter()
        .filter(|entry| entry.stands == Stands::File)
        .map(|entry| entry.path.clone())
        .collect();
    let mut tokens = tree.tokens(&files)?.into_iter();
    let mut stood = BTreeMap::new();
    for Entry { path, stands } in entries {
        let what = match stands {
            Stands::File => match tokens.next() {
                Some(token) => Stood::File(token),
                None => {
                    return Err(TreeError::Unreadable {
                        what: format!("The token of `{path}`"),
                        why: "the tree gave fewer tokens than the paths asked".to_owned(),
                    });
                }
            },
            Stands::Link(target) => Stood::Link(target),
            Stands::Nested => Stood::Nested,
        };
        stood.insert(path, what);
    }
    Ok(stood)
}
