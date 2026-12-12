// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walk: for each file of the base that reaches one of some files, the one that its chain ends at, how many hops away, how surely, and the next hop of its chain, from one walk back of the certain graph and, where that reaches too little, one of the possible graph; with the edges of the mechanism `recorded` that a recording joins to it, where one is given.

use std::collections::BTreeSet;

use graph::{Base, Certainty, Edge, FileId, Followed, Graph, Point};

use crate::seen::{By, Seen};

/// What a file's chain to the nearest of some files is, its hops not told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Near {
    /// Where the chain ends.
    pub(crate) end: Ended,
    /// How many hops the chain has.
    pub(crate) hops: usize,
    /// How sure the chain is.
    pub(crate) certainty: Certainty,
}

/// Where a chain ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    /// At a file of the base.
    File(FileId<Base>),
    /// At a path that the base holds no file at, by its place among those
    /// of [`Seen::beyond`].
    Beyond(usize),
}

/// The next hop of a file's chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// An edge of the base's graph, from the file.
    Edge(Edge<Base>),
    /// An edge of the mechanism `recorded`, from the file to this one.
    Recorded(FileId<Base>),
    /// An edge of the mechanism `recorded`, from the file to the path that
    /// the chain ends at.
    Beyond(usize),
}

/// What one walk found: each file's chain, and the next hop of each, one
/// list for the certain graph and one for the possible graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Walked {
    /// The chain of each file of the base, by its index.
    near: Vec<Option<Near>>,
    /// The next hop of each file's chain on the certain graph, then on the
    /// possible graph, by its index.
    next: [Vec<Option<Next>>; 2],
}

/// Returns what the selection follows: the edges of every mechanism and of
/// every hop word, so that it misses none that the code could load by.
pub(crate) const fn followed() -> Followed {
    Followed::up_to(Point::Mentioned)
}

/// Returns, for each file of `base`, the chain from it to the nearest file
/// of `to`, none where it reaches none: the witness from the file to `to`
/// (3.14 of `docs/spec/graph.md`), on the certain graph where there is one
/// and else on the possible one. The possible graph is walked only where a
/// file of `asked` is left without one. Where `seen` is given, its edges are
/// walked too, as certain ones, and, where its flag is set, each path of it
/// that the base holds no file at is one more end, one hop from who used it.
///
/// A walk goes back from `to` a layer at a time, each layer in the order of
/// its paths: the first file of a layer that a file has an edge into is the
/// least, and so the next of its chain, the shortest and the first of the
/// shortest (3.5, 3.6, 3.18); an edge of the graph before one of `seen` into
/// the same file, and a path of `seen` after every file of its layer.
pub(crate) fn nearest(
    base: &Graph<'_, Base>,
    to: &BTreeSet<FileId<Base>>,
    asked: &[FileId<Base>],
    seen: Option<(&Seen, bool)>,
) -> Walked {
    let files = base.files().len();
    let mut walked = Walked {
        near: vec![None; files],
        next: [Vec::new(), Vec::new()],
    };
    let passes = [Certainty::Certain, Certainty::Possible];
    for (slot, certainty) in passes.into_iter().enumerate() {
        let (found, next) = on(base, certainty, to, seen);
        for (held, reached) in walked.near.iter_mut().zip(found) {
            *held = held.or(reached);
        }
        if let Some(kept) = walked.next.get_mut(slot) {
            *kept = next;
        }
        if asked.iter().all(|file| walked.of(*file).is_some()) {
            break;
        }
    }
    walked
}

impl Walked {
    /// Returns the chain of `file`, its hops not told.
    pub(crate) fn of(&self, file: FileId<Base>) -> Option<Near> {
        self.near.get(place(file)).copied().flatten()
    }

    /// Returns the hops of the chain of `file`, from it, as the walk took
    /// them, each on the graph that the chain was found on.
    pub(crate) fn hops(&self, file: FileId<Base>) -> Vec<Next> {
        let Some(near) = self.of(file) else {
            return Vec::new();
        };
        let pass = usize::from(near.certainty == Certainty::Possible);
        let next = self.next.get(pass).map_or(&[][..], Vec::as_slice);
        let mut hops = Vec::with_capacity(near.hops);
        let mut at = file;
        while hops.len() < near.hops {
            let Some(step) = next.get(place(at)).copied().flatten() else {
                break;
            };
            hops.push(step);
            at = match step {
                Next::Edge(edge) => edge.to,
                Next::Recorded(to) => to,
                Next::Beyond(_) => break,
            };
        }
        hops
    }
}

/// Returns, for each file of `base` by its index, its chain to the nearest
/// file of `to` on the graph read at `certainty`, and its next hop, with
/// the edges and the ends of `seen` where it is given.
fn on(
    base: &Graph<'_, Base>,
    certainty: Certainty,
    to: &BTreeSet<FileId<Base>>,
    seen: Option<(&Seen, bool)>,
) -> (Vec<Option<Near>>, Vec<Option<Next>>) {
    let followed = followed();
    let view = base.view(certainty, &followed);
    let files = base.files().len();
    let mut walk = Walk {
        near: vec![None; files],
        next: vec![None; files],
        expanded: vec![false; seen.map_or(0, |(seen, _)| seen.folders.len())],
    };
    let mut layer: Vec<(FileId<Base>, Ended)> =
        to.iter().map(|end| (*end, Ended::File(*end))).collect();
    let mut hops = 0;
    for (file, end) in &layer {
        walk.hold(*file, (*end, hops, certainty), None);
    }
    while !layer.is_empty() || hops == 0 {
        hops += 1;
        let mut next = Vec::new();
        for (after, end) in &layer {
            for edge in view.edges_to(*after) {
                if walk.hold(edge.from, (*end, hops, certainty), Some(Next::Edge(edge))) {
                    next.push((edge.from, *end));
                }
            }
            let Some((seen, _)) = seen else {
                continue;
            };
            for by in seen.into.get(after).into_iter().flatten() {
                let step = Next::Recorded(*after);
                next.extend(walk.by(seen, *by, (*end, hops, certainty), step));
            }
        }
        if let Some((seen, true)) = seen
            && hops == 1
        {
            for (index, (_, users, _)) in seen.beyond.iter().enumerate() {
                let end = Ended::Beyond(index);
                for by in users {
                    let step = Next::Beyond(index);
                    next.extend(walk.by(seen, *by, (end, hops, certainty), step));
                }
            }
        }
        next.sort_unstable_by_key(|(file, _)| *file);
        layer = next;
    }
    (walk.near, walk.next)
}

/// One walk under way: each file's chain and next hop held so far, and
/// which folders' tests it has held.
struct Walk {
    /// The chain of each file, by its index.
    near: Vec<Option<Near>>,
    /// The next hop of each file's chain, by its index.
    next: Vec<Option<Next>>,
    /// Whether the tests of each folder of [`Seen::folders`] are held.
    expanded: Vec<bool>,
}

impl Walk {
    /// Holds that the chain of `file` ends at the first of `chain`, has so
    /// many hops and is so sure, its next hop `step`; returns whether none
    /// was held.
    fn hold(
        &mut self,
        file: FileId<Base>,
        chain: (Ended, usize, Certainty),
        step: Option<Next>,
    ) -> bool {
        let (end, hops, certainty) = chain;
        match (
            self.near.get_mut(place(file)),
            self.next.get_mut(place(file)),
        ) {
            (Some(held @ None), Some(next)) => {
                *held = Some(Near {
                    end,
                    hops,
                    certainty,
                });
                *next = step;
                true
            }
            _ => false,
        }
    }

    /// Holds the chain of each file that `by` stands for, by `step`, and
    /// returns those that none was held for, each with where it ends: a
    /// folder's tests the first time that it is asked, and never again,
    /// since the first time holds each of them at its least.
    fn by(
        &mut self,
        seen: &Seen,
        by: By,
        chain: (Ended, usize, Certainty),
        step: Next,
    ) -> Vec<(FileId<Base>, Ended)> {
        let files: &[FileId<Base>] = match by {
            By::File(ref file) => std::slice::from_ref(file),
            By::Folder(folder) => match self.expanded.get_mut(folder) {
                Some(done @ false) => {
                    *done = true;
                    seen.folders.get(folder).map_or(&[][..], |(_, tests)| tests)
                }
                Some(true) | None => &[],
            },
        };
        let mut held = Vec::new();
        for file in files {
            if self.hold(*file, chain, Some(step)) {
                held.push((*file, chain.0));
            }
        }
        held
    }
}

/// Returns the place of `file` in a list of its graph's files.
fn place(file: FileId<Base>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}
