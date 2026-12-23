// SPDX-License-Identifier: MIT OR Apache-2.0
//! The difference of two graphs aligned: the edges, and the edges into external packages, that the base holds and the head does not, and those that the head holds and the base does not.
//!
//! It reads the files by their paths alone, and no move pairs any: an
//! edge of the one is held by the other where the other holds an edge
//! between the files at the same two paths, of the same label, hop word and
//! certainty; an edge into an external package, where the other's file at
//! the same path has one into the package of the same name, at the same hop
//! word. A line is no part of what is compared. A file's edges are read one
//! by one only where its edge rows do not read the same in both.

use std::cmp::Ordering;

use super::paired::{Alignment, NONE, texts_paired};
use crate::edge::{Certainty, Edge, Entry, Loads};
use crate::graph::External;
use crate::id::{Base, FileId, Head};
use crate::snapshot::{Section, Sections, Target, between, place, target, target_set};

/// The difference of two graphs aligned, a base and a head: what each holds
/// and the other does not.
///
/// An edge whose certainty is not the same in both is in both lists: as
/// the base holds it, and as the head does. Each list is in its graph's
/// order, which is that of the paths, the labels and the names, so that
/// the difference is the same whatever order the graphs were built in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Difference {
    /// The edges of the base that the head does not hold.
    pub removed: Vec<Edge<Base>>,
    /// The edges of the head that the base does not hold.
    pub added: Vec<Edge<Head>>,
    /// The edges into external packages of the base that the head does
    /// not hold.
    pub removed_externals: Vec<External<Base>>,
    /// The edges into external packages of the head that the base does not
    /// hold.
    pub added_externals: Vec<External<Head>>,
}

impl Difference {
    /// Returns whether the two graphs hold the same edges and the same
    /// edges into external packages.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.removed.is_empty()
            && self.added.is_empty()
            && self.removed_externals.is_empty()
            && self.added_externals.is_empty()
    }
}

/// The sections that hold the edges: where the two graphs hold them as the
/// same bytes, and the same files and labels, they hold the same edges.
const ROWS: [Section; 5] = [
    Section::RowOffsets,
    Section::RowTargets,
    Section::RowManners,
    Section::TargetOffsets,
    Section::TargetFiles,
];

/// The sections that hold the edges into external packages: where the two
/// graphs hold them as the same bytes, and the same files and packages,
/// they hold the same such edges.
const OUTSIDE: [Section; 3] = [
    Section::ExternalOffsets,
    Section::ExternalTargets,
    Section::ExternalLoads,
];

/// The labels and the target sets of a base paired with a head's: for each
/// of the base's, the head's place of the same, or the number that stands for
/// none; none where each stands at its own place in both.
struct Pairs {
    /// The labels, by their texts.
    labels: Option<Vec<u32>>,
    /// The target sets, by the paths of their files.
    sets: Option<Vec<u32>>,
}

/// An edge as the two graphs compare it: its target's place in the head,
/// its label's place in the head, its hop word and its certainty.
type Told = (u32, u32, Loads, Certainty);

impl Alignment<'_, '_> {
    /// Returns the difference of the two graphs: the edges and the edges
    /// into external packages that each holds and the other does not.
    #[must_use]
    pub fn difference(&self) -> Difference {
        let (old, new) = (self.base.sections(), self.head.sections());
        let labels = texts_paired(&old, &new, Section::LabelOffsets, Section::LabelText);
        let labels = labels.map(|(heads, _)| heads);
        let packages = texts_paired(
            &old,
            &new,
            Section::ExternalNameOffsets,
            Section::ExternalNameText,
        );
        let packages = packages.map(|(heads, _)| heads);
        let same = |sections: &[Section]| {
            self.same_files()
                && sections
                    .iter()
                    .all(|section| old.bytes(*section) == new.bytes(*section))
        };
        let rows = labels.is_none() && same(&ROWS);
        let outside = packages.is_none() && same(&OUTSIDE);
        let paired = Pairs {
            labels,
            sets: if rows { None } else { self.sets_paired() },
        };
        let mut difference = Difference::default();
        for file in self.base.files() {
            let Some(head) = self.head_at_path(file) else {
                difference.removed.extend(self.base.edges_from(file));
                difference
                    .removed_externals
                    .extend(self.base.externals_from(file));
                continue;
            };
            if !rows && !self.same_rows(file, head, &paired) {
                self.edges_of(file, head, paired.labels.as_deref(), &mut difference);
            }
            if !outside {
                self.externals_of(file, head, packages.as_deref(), &mut difference);
            }
        }
        for file in self
            .head
            .files()
            .filter(|file| self.base_at_path(*file).is_none())
        {
            difference.added.extend(self.head.edges_from(file));
            difference
                .added_externals
                .extend(self.head.externals_from(file));
        }
        difference.removed.sort_unstable();
        difference.added.sort_unstable();
        difference.removed_externals.sort_unstable();
        difference.added_externals.sort_unstable();
        difference
    }

    /// Returns, for each target set of the base, the head's target set of
    /// the files at the same paths, or the number that stands for none; none
    /// where the two hold the same files and the same target sets, each at
    /// its own place. Each set of the base is read once, and found among the
    /// head's by one search, since a pairing of files keeps their order.
    fn sets_paired(&self) -> Option<Vec<u32>> {
        let (old, new) = (self.base.sections(), self.head.sections());
        let sections = [Section::TargetOffsets, Section::TargetFiles];
        if self.same_files()
            && sections
                .iter()
                .all(|section| old.bytes(*section) == new.bytes(*section))
        {
            return None;
        }
        let offsets = old.numbers(Section::TargetOffsets);
        let files = old.numbers(Section::TargetFiles);
        let mut paired = Vec::with_capacity(offsets.len().saturating_sub(1));
        let mut heads = Vec::new();
        for set in 0..offsets.len().saturating_sub(1) {
            let held = between(offsets, set)
                .and_then(|range| files.get(range))
                .unwrap_or_default();
            heads.clear();
            for file in held {
                let at_path = self
                    .base
                    .file_at(file.get())
                    .and_then(|file| self.head_at_path(file));
                heads.extend(at_path.map(FileId::index));
            }
            let whole = heads.len() == held.len();
            let found = whole.then(|| target_set(&new, &heads)).flatten();
            paired.push(found.unwrap_or(NONE));
        }
        Some(paired)
    }

    /// Returns whether the edge rows of `file`, of the base, read the same
    /// as those of `head`, of the head: the same manners, each label at its
    /// place in the head, and the same targets, a file at the same path or
    /// a target set paired with the head's. Rows that read the same hold the
    /// same edges; rows that do not may too, split by other lines. It reads
    /// each edge row once, and no target set's files.
    fn same_rows(&self, file: FileId<Base>, head: FileId<Head>, paired: &Pairs) -> bool {
        let (old, new) = (self.base.sections(), self.head.sections());
        let rows = |sections: &Sections<'_>, at: u32| {
            between(sections.numbers(Section::RowOffsets), place(at)).unwrap_or_default()
        };
        let (left, right) = (rows(&old, file.index()), rows(&new, head.index()));
        if left.len() != right.len() {
            return false;
        }
        let number = |sections: &Sections<'_>, section: Section, at: usize| {
            sections.numbers(section).get(at).map(|word| word.get())
        };
        left.zip(right).all(|(at, to)| {
            let (Some(was), Some(is)) = (
                number(&old, Section::RowManners, at),
                number(&new, Section::RowManners, to),
            ) else {
                return false;
            };
            let labels = paired.labels.as_deref();
            let label = labels.map_or(Some(was >> 16), |labels| {
                labels.get(place(was >> 16)).copied()
            });
            let manner =
                label.is_some_and(|label| label != NONE && (was & 0xFFFF) | (label << 16) == is);
            let (Some(was), Some(is)) = (
                number(&old, Section::RowTargets, at),
                number(&new, Section::RowTargets, to),
            ) else {
                return false;
            };
            manner && self.same_target(target(was), target(is), paired.sets.as_deref())
        })
    }

    /// Returns whether the base's target `was` and the head's `is` are the
    /// files at the same paths: a file at the same path, or a target set
    /// paired with the other by `sets`, each at its own place where that is
    /// none.
    fn same_target(&self, was: Target, is: Target, sets: Option<&[u32]>) -> bool {
        match (was, is) {
            (Target::File(was), Target::File(is)) => {
                let file = u32::try_from(was)
                    .ok()
                    .and_then(|was| self.base.file_at(was));
                let paired = file.and_then(|file| self.head_at_path(file));
                paired.is_some_and(|paired| place(paired.index()) == is)
            }
            (Target::Set(was), Target::Set(is)) => {
                let paired = sets.map_or(u32::try_from(was).ok(), |sets| sets.get(was).copied());
                paired.is_some_and(|paired| paired != NONE && place(paired) == is)
            }
            (Target::File(_), Target::Set(_)) | (Target::Set(_), Target::File(_)) => false,
        }
    }

    /// Puts in `difference` the edges of `file`, of the base, that `head`,
    /// of the head, does not hold, and those of `head` that `file` does not.
    fn edges_of(
        &self,
        file: FileId<Base>,
        head: FileId<Head>,
        labels: Option<&[u32]>,
        difference: &mut Difference,
    ) {
        let mut was: Vec<(Told, Edge<Base>)> = Vec::new();
        for edge in self.base.edges_from(file) {
            let to = self.head_at_path(edge.to).map(FileId::index);
            let label = edge.mechanism.index();
            let label = labels.map_or(Some(label), |labels| labels.get(place(label)).copied());
            match (to, label.filter(|label| *label != NONE)) {
                (Some(to), Some(label)) => {
                    was.push(((to, label, edge.loads, edge.certainty), edge));
                }
                _ => difference.removed.push(edge),
            }
        }
        let mut is: Vec<(Told, Edge<Head>)> = self
            .head
            .edges_from(head)
            .map(|edge| {
                (
                    (
                        edge.to.index(),
                        edge.mechanism.index(),
                        edge.loads,
                        edge.certainty,
                    ),
                    edge,
                )
            })
            .collect();
        was.sort_unstable_by_key(|(told, _)| *told);
        is.sort_unstable_by_key(|(told, _)| *told);
        merged(&was, &is, &mut difference.removed, &mut difference.added);
    }

    /// Puts in `difference` the edges into external packages of `file`, of
    /// the base, that `head`, of the head, does not hold, and those of
    /// `head` that `file` does not.
    fn externals_of(
        &self,
        file: FileId<Base>,
        head: FileId<Head>,
        packages: Option<&[u32]>,
        difference: &mut Difference,
    ) {
        let mut was: Vec<((u32, Entry), External<Base>)> = Vec::new();
        for edge in self.base.externals_from(file) {
            let package = edge.package.index();
            let package = packages.map_or(Some(package), |packages| {
                packages.get(place(package)).copied()
            });
            match package.filter(|package| *package != NONE) {
                Some(package) => was.push(((package, (edge.loads, edge.means)), edge)),
                None => difference.removed_externals.push(edge),
            }
        }
        let is: Vec<((u32, Entry), External<Head>)> = self
            .head
            .externals_from(head)
            .map(|edge| ((edge.package.index(), (edge.loads, edge.means)), edge))
            .collect();
        merged(
            &was,
            &is,
            &mut difference.removed_externals,
            &mut difference.added_externals,
        );
    }
}

/// Puts each item of `was` whose key `is` lacks in `removed`, and each of
/// `is` whose key `was` lacks in `added`; both are sorted by their keys,
/// none twice.
fn merged<K: Ord + Copy, A: Copy, B: Copy>(
    was: &[(K, A)],
    is: &[(K, B)],
    removed: &mut Vec<A>,
    added: &mut Vec<B>,
) {
    let (mut at, mut to) = (0, 0);
    loop {
        match (was.get(at), is.get(to)) {
            (Some((left, old)), Some((right, new))) => match left.cmp(right) {
                Ordering::Less => {
                    removed.push(*old);
                    at += 1;
                }
                Ordering::Greater => {
                    added.push(*new);
                    to += 1;
                }
                Ordering::Equal => (at, to) = (at + 1, to + 1),
            },
            (Some((_, old)), None) => {
                removed.push(*old);
                at += 1;
            }
            (None, Some((_, new))) => {
                added.push(*new);
                to += 1;
            }
            (None, None) => return,
        }
    }
}
