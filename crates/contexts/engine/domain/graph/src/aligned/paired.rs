// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of two graphs paired by their paths, and across the moves of a change.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use super::Carried;
use crate::graph::Graph;
use crate::id::{Base, FileId, Head};
use crate::snapshot::{Section, Sections, place};

/// Two graphs aligned: each file of the base paired with the file of the
/// head at the same path, or with none, and each file of the head with the
/// file of the base, or with none; and, where it is given the moves of a
/// change, each file that a move takes from the one to the other paired
/// across it (7.11 of `docs/spec/rules.md`).
///
/// It is the one bridge between the ids of the two graphs, whose types
/// never mix: an id of the base gives the id of the head paired with it,
/// and back. It pairs the files by their paths and the moves alone,
/// whatever their kinds, edges, units or names; two graphs of the same
/// paths pair each file with the file at its own place. Its difference
/// reads the files by their paths alone.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Alignment, Base, Builder, Graph, Head, Kind, Overlay};
///
/// let mut builder = Builder::default();
/// builder.file("app.py", Kind::Source);
/// builder.file("billing/ledger.py", Kind::Source);
/// let snapshot = builder.freeze()?;
/// let base: Graph<'_, Base> = Graph::of(&snapshot);
///
/// let mut overlay = Overlay::default();
/// overlay.file("billing/audit.py");
/// let overlaid = base.overlaid(&overlay)?;
/// let head: Graph<'_, Head> = Graph::of(&overlaid);
///
/// let aligned = Alignment::of(base, head);
/// let ledger = base.file("billing/ledger.py").ok_or("the base holds the file")?;
/// let audit = head.file("billing/audit.py").ok_or("the head holds the file")?;
///
/// assert_eq!(aligned.head_file(ledger), head.file("billing/ledger.py"));
/// assert_eq!(aligned.base_file(audit), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct Alignment<'base, 'head> {
    /// The base.
    pub(super) base: Graph<'base, Base>,
    /// The head.
    pub(super) head: Graph<'head, Head>,
    /// How the files are paired by their paths.
    files: Paired,
    /// The files paired across a move, each by its place: for each file
    /// of the base that a move takes to the head, the head's file, and for
    /// each such file of the head, the base's.
    pub(super) moved: Moved,
}

/// The files of two graphs paired across moves, each by its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Moved {
    /// The base's files that a move takes to the head, each with the
    /// head's file.
    heads: BTreeMap<u32, u32>,
    /// The head's files that a move brings from the base, each with the
    /// base's file.
    pub(super) bases: BTreeMap<u32, u32>,
}

/// Returns the `__init__.py` of each folder that the moves `paired` take to
/// one folder alone, which they take no other folder to, with that of the
/// folder: a move takes each folder of its first path below which the rest
/// of the path ends its second to the folder of its second above that end
/// (7.11 of `docs/spec/rules.md`).
fn packages(paired: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut taken: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut brought: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for &(mut from, mut to) in paired {
        while from != to && name(from) == name(to) {
            (from, to) = (folder(from), folder(to));
            taken.entry(from).or_default().insert(to);
            brought.entry(to).or_default().insert(from);
        }
    }
    let init = |folder: &str| {
        format!("{folder}/__init__.py")
            .trim_start_matches('/')
            .to_owned()
    };
    taken
        .iter()
        .filter_map(|(from, to)| Some((*from, *to.first().filter(|_| to.len() == 1)?)))
        .filter(|(_, to)| brought.get(to).is_some_and(|from| from.len() == 1))
        .map(|(from, to)| (init(from), init(to)))
        .collect()
}

/// Returns the folder that holds `path`, the empty one at the top.
fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Returns the last name of `path`.
fn name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// How the files of two graphs are paired.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Paired {
    /// Each file with the file at its own place: the two graphs hold the
    /// same paths.
    Same,
    /// Each file by its path.
    Merged {
        /// For each file of the base, the place of the head's file at its
        /// path, or the number that stands for none.
        heads: Vec<u32>,
        /// For each file of the head, the place of the base's file at its
        /// path, or the number that stands for none.
        bases: Vec<u32>,
    },
}

/// The number that stands for no file paired.
pub(super) const NONE: u32 = u32::MAX;

impl<'base, 'head> Alignment<'base, 'head> {
    /// Returns `base` and `head` aligned: their files paired by one merge
    /// of their paths, which each graph keeps in order, or with no merge
    /// where the two hold the same paths.
    #[must_use]
    pub fn of(base: Graph<'base, Base>, head: Graph<'head, Head>) -> Self {
        let (old, new) = (base.sections(), head.sections());
        let files = match texts_paired(&old, &new, Section::PathOffsets, Section::PathText) {
            None => Paired::Same,
            Some((heads, bases)) => Paired::Merged { heads, bases },
        };
        Self {
            base,
            head,
            files,
            moved: Moved::default(),
        }
    }

    /// Returns the same alignment with `moves`, each from a path of the
    /// base to a path of the head, pairing their files: a move pairs where
    /// the base holds a file at its first path and none at its second, the
    /// head a file at its second and none at its first, and no other move
    /// names either path, a move given twice read once; any other move
    /// pairs nothing; and an `__init__.py` that no move names is paired as
    /// a move pairs with that of the one folder that the moves take its own
    /// to, which they take no other to. So the answer is the same whatever
    /// order the moves are given in (7.11 and 8.1 of `docs/spec/rules.md`).
    #[must_use]
    pub fn moved<'m>(mut self, moves: impl IntoIterator<Item = (&'m str, &'m str)>) -> Self {
        let given: BTreeSet<(&str, &str)> = moves.into_iter().collect();
        let mut named: BTreeMap<&str, usize> = BTreeMap::new();
        for (from, to) in &given {
            *named.entry(from).or_default() += 1;
            *named.entry(to).or_default() += 1;
        }
        let once = |path: &str| named.get(path) == Some(&1);
        self.moved = Moved::default();
        let mut paired = Vec::new();
        for (from, to) in given {
            if once(from) && once(to) && self.pair(from, to) {
                paired.push((from, to));
            }
        }
        for (from, to) in packages(&paired) {
            if !named.contains_key(from.as_str()) && !named.contains_key(to.as_str()) {
                self.pair(&from, &to);
            }
        }
        self
    }

    /// Pairs the base's file at `from` with the head's at `to`, where the
    /// base holds a file at `from` and none at `to`, and the head one at
    /// `to` and none at `from`; returns whether it did.
    fn pair(&mut self, from: &str, to: &str) -> bool {
        let (base, head) = (self.base, self.head);
        let (Some(old), Some(new)) = (base.file(from), head.file(to)) else {
            return false;
        };
        let apart = head.file(from).is_none() && base.file(to).is_none();
        if apart {
            self.moved.heads.insert(old.index(), new.index());
            self.moved.bases.insert(new.index(), old.index());
        }
        apart
    }

    /// Returns the base.
    #[must_use]
    pub const fn base(&self) -> Graph<'base, Base> {
        self.base
    }

    /// Returns the head.
    #[must_use]
    pub const fn head(&self) -> Graph<'head, Head> {
        self.head
    }

    /// Returns the same alignment, its base reading what `carried` carries,
    /// as [`Graph::with_moves`] reads it: the pairing is the same.
    #[must_use]
    pub fn carrying<'carried>(self, carried: &'carried Carried) -> Alignment<'carried, 'head>
    where
        'base: 'carried,
    {
        Alignment {
            base: self.base.with_moves(carried),
            head: self.head,
            files: self.files,
            moved: self.moved,
        }
    }

    /// Returns whether a move pairs any file of the two graphs.
    #[must_use]
    pub fn holds_moves(&self) -> bool {
        !self.moved.heads.is_empty()
    }

    /// Returns whether each file is paired with the file at its own place:
    /// the two graphs hold the same paths.
    #[must_use]
    pub fn same_files(&self) -> bool {
        self.files == Paired::Same
    }

    /// Returns the head's file paired with `file`, a file of the base: the
    /// one at its path, or the one that a move takes it to; none where the
    /// head holds neither, or the base holds no such file.
    #[must_use]
    pub fn head_file(&self, file: FileId<Base>) -> Option<FileId<Head>> {
        self.head_at_path(file).or_else(|| {
            let moved = self.moved.heads.get(&file.index())?;
            self.head.file_at(*moved)
        })
    }

    /// Returns the base's file paired with `file`, a file of the head: the
    /// one at its path, or the one that a move brings it from; none where
    /// the base holds neither, or the head holds no such file.
    #[must_use]
    pub fn base_file(&self, file: FileId<Head>) -> Option<FileId<Base>> {
        self.base_at_path(file).or_else(|| {
            let moved = self.moved.bases.get(&file.index())?;
            self.base.file_at(*moved)
        })
    }

    /// Returns the head's file at the path of `file`, a file of the base;
    /// none where the head holds no file there, or the base holds no such
    /// file.
    pub(super) fn head_at_path(&self, file: FileId<Base>) -> Option<FileId<Head>> {
        let paired = match &self.files {
            Paired::Same => Some(file.index()),
            Paired::Merged { heads, .. } => heads.get(place(file.index())).copied(),
        };
        self.head.file_at(paired.filter(|at| *at != NONE)?)
    }

    /// Returns the base's file at the path of `file`, a file of the head;
    /// none where the base holds no file there, or the head holds no such
    /// file.
    pub(super) fn base_at_path(&self, file: FileId<Head>) -> Option<FileId<Base>> {
        let paired = match &self.files {
            Paired::Same => Some(file.index()),
            Paired::Merged { bases, .. } => bases.get(place(file.index())).copied(),
        };
        self.base.file_at(paired.filter(|at| *at != NONE)?)
    }
}

/// Returns, for each text of the base's list bounded by `offsets` in
/// `text`, the place of the same text in the head's list, and for each of
/// the head's the place in the base's, each the number that stands for
/// none where the other list lacks it: one merge of the two lists, each in
/// the order of its texts' bytes. None where the two lists are the same
/// bytes, and each text stands at its own place in both.
pub(super) fn texts_paired(
    old: &Sections<'_>,
    new: &Sections<'_>,
    offsets: Section,
    text: Section,
) -> Option<(Vec<u32>, Vec<u32>)> {
    if old.bytes(offsets) == new.bytes(offsets) && old.bytes(text) == new.bytes(text) {
        return None;
    }
    let (olds, news) = (old.texts(offsets, text), new.texts(offsets, text));
    let mut heads = vec![NONE; olds.len()];
    let mut bases = vec![NONE; news.len()];
    let (mut at, mut to) = (0, 0);
    while let (Some(left), Some(right)) = (olds.bytes(at), news.bytes(to)) {
        match left.cmp(right) {
            Ordering::Less => at += 1,
            Ordering::Greater => to += 1,
            Ordering::Equal => {
                if let (Some(head), Some(base)) = (heads.get_mut(at), bases.get_mut(to)) {
                    *head = u32::try_from(to).unwrap_or(NONE);
                    *base = u32::try_from(at).unwrap_or(NONE);
                }
                (at, to) = (at + 1, to + 1);
            }
        }
    }
    Some((heads, bases))
}
