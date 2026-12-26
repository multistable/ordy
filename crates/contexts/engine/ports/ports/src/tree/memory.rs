// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a tree and of the revisions that give one: what
//! stands for the outside world in tests; `folders.rs`, the disk that holds
//! them.

use std::collections::{BTreeMap, BTreeSet};

use super::entry::{Entry, Stands, Token};
use super::error::TreeError;
use super::ignoring::Ignoring;
use super::path::TreePath;
use super::place::{Place, Stamp};
use super::port::{DefaultBase, OFFERED, ORIGIN, Revisions, Tree};
use super::revision::Revision;
use super::walked::Walked;

mod folders;
mod ignored;
mod nearest;

pub use folders::MemoryFolders;

/// Holds a tree in memory: what a test states that the outside holds.
///
/// It holds only what a tree can hold: nothing stands beneath a file, a
/// link or a nested tree, and what would is refused. A file's token is its
/// bytes themselves, so two files carry equal tokens exactly where their
/// bytes are equal. It stands at no place unless it is given one, and a
/// file's stamp is its size with the first bytes of its content id, so
/// that a stamp changes whenever the bytes do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryTree {
    /// Which revision the tree is.
    revision: Revision,
    /// What stands at each path.
    held: BTreeMap<TreePath, Held>,
    /// Where the tree stands, where it was given a place.
    place: Option<Place>,
    /// The id under which a history holds its files, where it was given
    /// one.
    files: Option<String>,
    /// Which rule ignores each path that a rule ignores.
    ignoring: BTreeMap<TreePath, Ignoring>,
    /// The paths whose file, where one stands there, may be run.
    executable: BTreeSet<TreePath>,
}

/// What stands at a path of a tree in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    /// A file's bytes.
    File(Vec<u8>),
    /// A link's target.
    Link(Vec<u8>),
    /// A nested tree, with what it holds.
    Nested(Vec<u8>),
}

impl MemoryTree {
    /// Returns a tree at `revision` that holds nothing.
    #[must_use]
    pub const fn new(revision: Revision) -> Self {
        Self {
            revision,
            held: BTreeMap::new(),
            place: None,
            files: None,
            ignoring: BTreeMap::new(),
            executable: BTreeSet::new(),
        }
    }

    /// Returns the same tree, the file at `path`, where one stands there, as
    /// one that may be run ([`Tree::executable`]).
    #[must_use]
    pub fn with_executable(mut self, path: TreePath) -> Self {
        self.executable.insert(path);
        self
    }

    /// Returns the same tree, as one whose files a history holds under
    /// `id` ([`Tree::files_id`]).
    #[must_use]
    pub fn holding_files_as(mut self, id: impl Into<String>) -> Self {
        self.files = Some(id.into());
        self
    }

    /// Returns the same tree, standing at `place`.
    #[must_use]
    pub fn standing_at(mut self, place: Place) -> Self {
        self.place = Some(place);
        self
    }

    /// Returns the same tree, as the revision `revision`.
    #[must_use]
    pub fn at(mut self, revision: Revision) -> Self {
        self.revision = revision;
        self
    }

    /// Returns the tree with a file of `bytes` at `path`, in place of what
    /// stood at that path.
    ///
    /// # Errors
    ///
    /// [`TreeError::Beneath`], when the path lies beneath a file, a link
    /// or a nested tree of the tree, or one of its paths lies beneath it.
    pub fn with_file(self, path: TreePath, bytes: impl Into<Vec<u8>>) -> Result<Self, TreeError> {
        self.with(path, Held::File(bytes.into()))
    }

    /// Returns the tree with a link to `target` at `path`, in place of what
    /// stood at that path.
    ///
    /// # Errors
    ///
    /// As [`MemoryTree::with_file`].
    pub fn with_link(self, path: TreePath, target: impl Into<Vec<u8>>) -> Result<Self, TreeError> {
        self.with(path, Held::Link(target.into()))
    }

    /// Returns the tree with a nested tree at `path` that holds nothing, in
    /// place of what stood at that path.
    ///
    /// # Errors
    ///
    /// As [`MemoryTree::with_file`].
    pub fn with_nested(self, path: TreePath) -> Result<Self, TreeError> {
        self.with_nested_holding(path, [])
    }

    /// Returns the tree with a nested tree at `path` that holds what `held`
    /// stands for, in place of what stood at that path: two nested trees
    /// hold the same files exactly where their `held` are equal.
    ///
    /// # Errors
    ///
    /// As [`MemoryTree::with_file`].
    pub fn with_nested_holding(
        self,
        path: TreePath,
        held: impl Into<Vec<u8>>,
    ) -> Result<Self, TreeError> {
        self.with(path, Held::Nested(held.into()))
    }

    /// Returns the tree with `held` at `path`, or the refusal of a path
    /// that would stand beneath what is no folder.
    fn with(mut self, path: TreePath, held: Held) -> Result<Self, TreeError> {
        let bytes = path.as_bytes();
        let folders = bytes
            .iter()
            .enumerate()
            .filter(|(_, byte)| **byte == b'/')
            .filter_map(|(at, _)| bytes.get(..at));
        for folder in folders {
            let above = TreePath::new(folder)?;
            if self.held.contains_key(&above) {
                return Err(TreeError::Beneath { path, above });
            }
        }
        let below = self.held.keys().find(|other| {
            other
                .as_bytes()
                .strip_prefix(bytes)
                .is_some_and(|rest| rest.starts_with(b"/"))
        });
        if let Some(below) = below {
            return Err(TreeError::Beneath {
                path: below.clone(),
                above: path,
            });
        }
        self.held.insert(path, held);
        Ok(self)
    }

    /// Returns the bytes of the file at `path`, or why there is none.
    fn file(&self, path: &TreePath) -> Result<&Vec<u8>, TreeError> {
        match self.held.get(path) {
            Some(Held::File(bytes)) => Ok(bytes),
            Some(Held::Link(_) | Held::Nested(_)) => {
                Err(TreeError::NotAFile { path: path.clone() })
            }
            None => Err(TreeError::NoSuchFile { path: path.clone() }),
        }
    }
}

impl Tree for MemoryTree {
    fn revision(&self) -> Revision {
        self.revision.clone()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        Ok(self
            .held
            .iter()
            .map(|(path, held)| Entry {
                path: path.clone(),
                stands: match held {
                    Held::File(_) => Stands::File,
                    Held::Link(target) => Stands::Link(target.clone()),
                    Held::Nested(_) => Stands::Nested,
                },
            })
            .collect())
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        paths
            .iter()
            .map(|path| self.file(path).map(|bytes| Token::new(bytes.clone())))
            .collect()
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.file(path).cloned()
    }

    fn nested(&self, path: &TreePath) -> Option<Token> {
        match self.held.get(path)? {
            Held::Nested(held) => Some(Token::new(held.clone())),
            Held::File(_) | Held::Link(_) => None,
        }
    }

    fn executable(&self, path: &TreePath) -> bool {
        self.executable.contains(path) && self.file(path).is_ok()
    }

    fn place(&self) -> Option<Place> {
        self.place.clone()
    }

    fn files_id(&self) -> Option<String> {
        self.files.clone()
    }

    fn ignored(&self, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
        Ok(self.ignoring.get(path).cloned())
    }

    /// Gives the rules that the tree states, each path that one ignores
    /// with the file and the line of the rule, each after its length.
    fn rules_read(&self) -> Vec<u8> {
        let mut read = Vec::new();
        for (path, Ignoring { file, line }) in &self.ignoring {
            for run in [path.as_bytes(), file.as_bytes(), &line.get().to_le_bytes()] {
                read.extend_from_slice(&u64::try_from(run.len()).unwrap_or(u64::MAX).to_le_bytes());
                read.extend_from_slice(run);
            }
        }
        read
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        let bytes = self.file(path).ok()?;
        let content = facts::ContentId::of(bytes);
        let (first, second) = content.bytes().split_at(8);
        let record = u64::from_le_bytes(first.try_into().ok()?);
        let device = u64::from_le_bytes(second.get(..8)?.try_into().ok()?);
        Some(Stamp {
            size: u64::try_from(bytes.len()).ok()?,
            modified: 0,
            changed: 0,
            device,
            record,
            mode: 0,
        })
    }
}

/// Holds trees in memory, each under a name of its revision: what a test
/// states that a history holds.
///
/// A tree keeps the revision that it was made as, so two names that are
/// given one tree name one revision. A history that is cut gives each
/// tree that it holds, as a whole one does, and differs only in what it
/// answers for a name that it does not hold. Each name given a tree is a
/// commit by that id, with the parents given it, none by default; another
/// name may stand for a commit, as `HEAD` or a remote's branch does; and
/// the history may record its upstream's remote and that remote's default
/// branch. A walk along the first parents is cut at a commit whose first
/// parent the history does not hold, as at a shallow clone's cut.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryRevisions {
    /// The tree of each commit, by its id.
    trees: BTreeMap<String, MemoryTree>,
    /// The parents of each commit, by its id.
    parents: BTreeMap<String, Vec<String>>,
    /// When each commit was made, by its id, in seconds; `0` where none is
    /// given.
    times: BTreeMap<String, i64>,
    /// The commit that each other name stands for.
    names: BTreeMap<String, String>,
    /// Whether the history is cut, as a shallow clone's is.
    cut: bool,
    /// The remote of the current branch's upstream, where it has one.
    upstream: Option<String>,
    /// The branch that the remote's `HEAD` names, as git shows it.
    default: Option<String>,
}

impl MemoryRevisions {
    /// Returns a whole history that holds no tree.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the history with `tree` under `name`, a commit of that id
    /// with no parent.
    #[must_use]
    pub fn with(self, name: &str, tree: MemoryTree) -> Self {
        self.with_parents(name, tree, &[])
    }

    /// Returns the history with `tree` under `name`, a commit of that id
    /// whose parents are the commits that `parents` name.
    #[must_use]
    pub fn with_parents(mut self, name: &str, tree: MemoryTree, parents: &[&str]) -> Self {
        self.trees.insert(name.to_owned(), tree);
        let parents = parents.iter().map(|parent| (*parent).to_owned()).collect();
        self.parents.insert(name.to_owned(), parents);
        self
    }

    /// Returns the history with the commit `commit` made at `seconds`.
    #[must_use]
    pub fn with_time(mut self, commit: &str, seconds: i64) -> Self {
        self.times.insert(commit.to_owned(), seconds);
        self
    }

    /// Returns the history with `name` standing for the commit `commit`.
    #[must_use]
    pub fn named(mut self, name: &str, commit: &str) -> Self {
        self.names.insert(name.to_owned(), commit.to_owned());
        self
    }

    /// Returns the history with `remote` as the remote of the current
    /// branch's upstream.
    #[must_use]
    pub fn with_upstream(mut self, remote: &str) -> Self {
        self.upstream = Some(remote.to_owned());
        self
    }

    /// Returns the history with `shown`, a name that it holds, as the
    /// branch that its remote's `HEAD` names.
    #[must_use]
    pub fn with_default(mut self, shown: &str) -> Self {
        self.default = Some(shown.to_owned());
        self
    }

    /// Returns the history as a cut one: a name that it does not hold is
    /// then refused as a shallow clone refuses.
    #[must_use]
    pub fn cut(mut self) -> Self {
        self.cut = true;
        self
    }

    /// Returns the refusal of `name`, which names no commit of the history.
    fn unnamed(&self, name: &str) -> TreeError {
        let revision = name.to_owned();
        if self.cut {
            TreeError::Shallow { revision }
        } else {
            TreeError::NoSuchRevision { revision }
        }
    }

    /// Returns `commit` and every commit that it reaches through the
    /// parents that the history holds.
    fn reached(&self, commit: &str) -> BTreeSet<String> {
        let mut reached = BTreeSet::new();
        let mut waiting = vec![commit.to_owned()];
        while let Some(next) = waiting.pop() {
            if self.trees.contains_key(&next) && reached.insert(next.clone()) {
                waiting.extend(self.parents.get(&next).into_iter().flatten().cloned());
            }
        }
        reached
    }
}

impl Revisions for MemoryRevisions {
    type Tree = MemoryTree;

    fn tree(&self, name: &str) -> Result<MemoryTree, TreeError> {
        let commit = self.commit(name)?;
        self.trees
            .get(&commit)
            .cloned()
            .ok_or_else(|| self.unnamed(name))
    }

    fn commit(&self, name: &str) -> Result<String, TreeError> {
        let commit = self.names.get(name).map_or(name, String::as_str);
        if self.trees.contains_key(commit) {
            Ok(commit.to_owned())
        } else {
            Err(self.unnamed(name))
        }
    }

    fn made(&self, name: &str) -> Result<i64, TreeError> {
        let commit = self.commit(name)?;
        Ok(self.times.get(&commit).copied().unwrap_or(0))
    }

    fn merge_bases(&self, one: &str, other: &str) -> Result<Vec<String>, TreeError> {
        let (one, other) = (self.commit(one)?, self.commit(other)?);
        let both: BTreeSet<String> = self
            .reached(&one)
            .intersection(&self.reached(&other))
            .cloned()
            .collect();
        let below: BTreeSet<String> = both
            .iter()
            .flat_map(|commit| {
                let mut reached = self.reached(commit);
                reached.remove(commit);
                reached
            })
            .collect();
        Ok(both.difference(&below).cloned().collect())
    }

    fn is_cut(&self) -> bool {
        self.cut
    }

    fn first_parents(
        &self,
        name: &str,
        each: &mut dyn FnMut(Vec<String>) -> std::ops::ControlFlow<()>,
    ) -> Walked {
        let Ok(mut commit) = self.commit(name) else {
            return if self.cut { Walked::Cut } else { Walked::Whole };
        };
        loop {
            let parent = self
                .parents
                .get(&commit)
                .and_then(|parents| parents.first());
            let before = match parent.map(|parent| self.trees.get(parent)) {
                Some(None) => return Walked::Cut,
                before => before.flatten(),
            };
            let tree = self.trees.get(&commit).map(|tree| &tree.held);
            let changed = tree.into_iter().flatten().filter(|(path, held)| {
                matches!(held, Held::File(_))
                    && before.and_then(|tree| tree.held.get(path)) != Some(held)
            });
            let paths = changed.filter_map(|(path, _)| path.text().map(str::to_owned));
            if each(paths.collect()).is_break() {
                return Walked::Stopped;
            }
            let Some(parent) = parent else {
                return Walked::Whole;
            };
            commit.clone_from(parent);
        }
    }

    fn default_base(&self) -> Result<DefaultBase, TreeError> {
        let remote = self.upstream.as_deref().unwrap_or(ORIGIN);
        Ok(match &self.default {
            Some(shown) => DefaultBase::Found {
                name: shown.clone(),
                shown: shown.clone(),
            },
            None => DefaultBase::Absent {
                remote: remote.to_owned(),
                branches: self.nearest_first(
                    OFFERED
                        .iter()
                        .map(|branch| format!("{remote}/{branch}"))
                        .filter(|shown| self.commit(shown).is_ok())
                        .collect(),
                ),
            },
        })
    }
}
