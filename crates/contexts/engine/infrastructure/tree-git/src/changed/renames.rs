// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two trees, each file that left a path of the base paired with one that reached a path of the head as git's rename detection pairs them: the same bytes first, then a file of the same name alike, then the files most alike.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ports::{Carried, Changes, Entry, Moved, Stands, Token, Tree, TreeError, TreePath};

use super::spans::Read;

/// The least score of two files paired by their likeness: half of
/// [`MAX_SCORE`](super::spans::MAX_SCORE), git's default.
const LEAST: u64 = 30_000;

/// The score that two files of the same name must reach to be paired before
/// the others: halfway from [`LEAST`] to the whole score.
const LEAST_OF_A_NAME: u64 = 45_000;

/// The most same-bytes files of the base that one file of the head looks
/// at.
const SAME_BYTES_LOOKED_AT: usize = 100;

/// How many files of the base each file of the head keeps as its best.
const KEPT: usize = 4;

/// The most files of the head and of the base, each count multiplied by
/// itself, whose every pair is scored: past it, no file is paired by its
/// likeness alone.
const LIMIT: usize = 1000;

/// What stands at a place, with a file's token: what two trees are compared
/// by, and what git's rename detection takes as a candidate.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Stood {
    /// A file, by its token.
    File(Token),
    /// A link, by its target.
    Link(Vec<u8>),
    /// A nested tree.
    Nested,
}

/// Returns what stands at a file that holds no byte, which git, asked for
/// no empty file, takes as no candidate.
fn empty() -> Stood {
    Stood::File(Token::new(
        gix::ObjectId::empty_blob(gix::hash::Kind::Sha1).as_bytes(),
    ))
}

/// Returns what changed from `base` to `head`, two trees of one
/// repository, whose tokens are the ids of git's objects.
///
/// A path of one tree alone is removed or added, and a path of both is
/// changed where what stands there differs, or something moved in the
/// nested tree there, as [`Tree::nested`] of each tells, or one tree alone
/// holds the file there as one that may be run ([`Tree::executable`]);
/// but not where one of the two is a working tree and the file's line ends
/// alone differ ([`Changes::but_for_line_ends`]).
///
/// Then what the base alone holds is paired with what the head alone
/// holds, as git's rename detection pairs them with its defaults, its
/// similarity at 50%, and with no copy and no empty file: each pair of two
/// files is a move, that carried its bytes whole where the two share a
/// token and is alike otherwise. A link and a nested tree are candidates
/// as git takes them, counted by its name rule and its limit, and never
/// move: a link that git pairs with a link of the same target is removed,
/// and the other added.
///
/// # Errors
///
/// As [`Tree::entries`], [`Tree::tokens`] and [`Tree::bytes`], of either
/// tree.
pub(crate) fn between<B: Tree, H: Tree>(base: &B, head: &H) -> Result<Changes, TreeError> {
    let empty = empty();
    let before: BTreeMap<TreePath, Stood> = stood(base, base.entries()?)?.into_iter().collect();
    let after: BTreeMap<TreePath, Stood> = stood(head, head.entries()?)?.into_iter().collect();
    let mut changes = Changes::default();
    let mut sources: Vec<(TreePath, Stood)> = Vec::new();
    let mut destinations: Vec<(TreePath, Stood)> = Vec::new();
    for (path, was) in &before {
        match after.get(path) {
            Some(is) if is != was => changes.changed.push(path.clone()),
            Some(Stood::Nested) if base.nested(path) != head.nested(path) => {
                changes.changed.push(path.clone());
            }
            Some(Stood::File(_)) if base.executable(path) != head.executable(path) => {
                changes.changed.push(path.clone());
            }
            Some(_) => {}
            None if *was == empty => changes.removed.push(path.clone()),
            None => sources.push((path.clone(), was.clone())),
        }
    }
    for (path, is) in &after {
        if before.contains_key(path) {
            continue;
        }
        if *is == empty {
            changes.added.push(path.clone());
        } else {
            destinations.push((path.clone(), is.clone()));
        }
    }
    changes.moved = paired(base, head, &sources, &destinations)?.moves(&sources, &destinations);
    let left: BTreeSet<TreePath> = changes.moved.iter().map(|one| one.from.clone()).collect();
    let reached: BTreeSet<TreePath> = changes.moved.iter().map(|one| one.to.clone()).collect();
    changes.removed.extend(
        sources
            .into_iter()
            .map(|(path, _)| path)
            .filter(|path| !left.contains(path)),
    );
    changes.added.extend(
        destinations
            .into_iter()
            .map(|(path, _)| path)
            .filter(|path| !reached.contains(path)),
    );
    Ok(changes.but_for_line_ends(base, head).sorted())
}

/// Returns the moves from `base` to `head`, two trees of one repository,
/// whose tokens are the ids of git's objects: those of [`between`], found
/// from what one tree alone holds at its path, with no token read of a
/// path that both hold. Each tree is listed as [`Tree::entries`] lists it,
/// a working tree from the disk again.
///
/// # Errors
///
/// As [`Tree::entries`], [`Tree::tokens`] and [`Tree::bytes`], of either
/// tree.
pub(crate) fn moved<B: Tree, H: Tree>(base: &B, head: &H) -> Result<Vec<Moved>, TreeError> {
    let (olds, news) = (base.entries()?, head.entries()?);
    let paths = |entries: &[Entry]| -> BTreeSet<TreePath> {
        entries.iter().map(|entry| entry.path.clone()).collect()
    };
    let (held_before, held_after) = (paths(&olds), paths(&news));
    let sources = alone(base, olds, &held_after)?;
    let destinations = alone(head, news, &held_before)?;
    let found = paired(base, head, &sources, &destinations)?;
    let mut moves = found.moves(&sources, &destinations);
    moves.sort();
    Ok(moves)
}

/// Returns what stands at each path of `entries`, of `tree`, that `other`
/// does not hold, in the order of the paths, each file with its token, and
/// no file that holds no byte.
fn alone<T: Tree>(
    tree: &T,
    entries: Vec<Entry>,
    other: &BTreeSet<TreePath>,
) -> Result<Vec<(TreePath, Stood)>, TreeError> {
    let empty = empty();
    let mut entries: Vec<Entry> = entries
        .into_iter()
        .filter(|entry| !other.contains(&entry.path))
        .collect();
    entries.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(stood(tree, entries)?
        .into_iter()
        .filter(|(_, stood)| *stood != empty)
        .collect())
}

/// Returns what of `sources`, of the base alone, is paired with what of
/// `destinations`, of the head alone: the same bytes first, then a file of
/// the same name alike, then the files most alike.
fn paired<B: Tree, H: Tree>(
    base: &B,
    head: &H,
    sources: &[(TreePath, Stood)],
    destinations: &[(TreePath, Stood)],
) -> Result<Found, TreeError> {
    let mut found = Found::new(sources.len(), destinations.len());
    found.same_bytes(sources, destinations);
    let files = |candidates: &[(TreePath, Stood)]| -> Vec<Option<TreePath>> {
        candidates
            .iter()
            .map(|(path, stood)| matches!(stood, Stood::File(_)).then(|| path.clone()))
            .collect()
    };
    let mut spans = Read::new(base, head, files(sources), files(destinations));
    found.same_names(sources, destinations, &mut spans)?;
    found.most_alike(sources, destinations, &mut spans)?;
    Ok(found)
}

/// The pairs found so far, of what the base alone holds, each a source,
/// and what the head alone holds, each a destination: files, links and
/// nested trees, as git takes them.
struct Found {
    /// For each destination, the source that it is paired with, by its
    /// place, and how the move is known.
    paired: Vec<Option<(usize, Carried)>>,
    /// For each source, whether it is paired.
    used: Vec<bool>,
}

/// A source scored for a destination: its score, whether the two share
/// their name, and the two by their places.
#[derive(Clone, Copy)]
struct Scored {
    /// The score.
    score: u64,
    /// Whether the two share their name, the part of their paths after the
    /// last slash.
    same_name: bool,
    /// The destination, by its place.
    destination: usize,
    /// The source, by its place.
    source: usize,
}

impl Found {
    /// Returns no pair, of `sources` sources and `destinations`
    /// destinations.
    fn new(sources: usize, destinations: usize) -> Self {
        Self {
            paired: vec![None; destinations],
            used: vec![false; sources],
        }
    }

    /// Returns each move found: each destination that is a file with the
    /// source that it is paired with, in the order of the destinations. A
    /// link paired with a link is no move.
    fn moves(
        &self,
        sources: &[(TreePath, Stood)],
        destinations: &[(TreePath, Stood)],
    ) -> Vec<Moved> {
        destinations
            .iter()
            .zip(&self.paired)
            .filter_map(|((to, stood), paired)| {
                let (at, carried) = (*paired)?;
                let (from, _) = sources.get(at)?;
                matches!(stood, Stood::File(_)).then(|| Moved {
                    from: from.clone(),
                    to: to.clone(),
                    carried,
                })
            })
            .collect()
    }

    /// Pairs the source at `source` with the destination at `destination`,
    /// known as `carried`.
    fn pair(&mut self, source: usize, destination: usize, carried: Carried) {
        if let Some(slot) = self.paired.get_mut(destination) {
            *slot = Some((source, carried));
        }
        if let Some(used) = self.used.get_mut(source) {
            *used = true;
        }
    }

    /// Returns whether the source at `source` is paired.
    fn is_used(&self, source: usize) -> bool {
        self.used.get(source).copied().unwrap_or(true)
    }

    /// Returns whether the destination at `destination` is paired.
    fn is_paired(&self, destination: usize) -> bool {
        self.paired.get(destination).is_none_or(Option::is_some)
    }

    /// Pairs each destination, in the order of the paths, with a source not
    /// yet paired that holds the same bytes, a link with a link of the same
    /// target: one of the same name before any other, and otherwise the
    /// first by its path, among the first hundred looked at. A nested tree
    /// is paired with none.
    fn same_bytes(&mut self, sources: &[(TreePath, Stood)], destinations: &[(TreePath, Stood)]) {
        let mut by_bytes: BTreeMap<&Stood, Vec<usize>> = BTreeMap::new();
        for (at, (_, stood)) in sources.iter().enumerate() {
            if *stood != Stood::Nested {
                by_bytes.entry(stood).or_default().push(at);
            }
        }
        for (destination, (to, stood)) in destinations.iter().enumerate() {
            let Some(alike) = by_bytes.get(stood) else {
                continue;
            };
            let mut best: Option<(usize, u8)> = None;
            let mut looked = 0;
            for &source in alike {
                if self.is_used(source) {
                    continue;
                }
                let named = sources
                    .get(source)
                    .is_some_and(|(from, _)| same_name(from, to));
                let rank = 1 + u8::from(named);
                if best.is_none_or(|(_, top)| rank > top) {
                    best = Some((source, rank));
                    if rank == 2 {
                        break;
                    }
                }
                looked += 1;
                if looked == SAME_BYTES_LOOKED_AT {
                    break;
                }
            }
            if let Some((source, _)) = best {
                self.pair(source, destination, Carried::Whole);
            }
        }
    }

    /// Pairs each source not yet paired whose name no other such source
    /// holds with the destination not yet paired whose name is the same and
    /// that no other holds, where its score reaches [`LEAST_OF_A_NAME`]. A
    /// link and a nested tree hold a name here, and score nothing.
    fn same_names<B: Tree, H: Tree>(
        &mut self,
        sources: &[(TreePath, Stood)],
        destinations: &[(TreePath, Stood)],
        spans: &mut Read<'_, B, H>,
    ) -> Result<(), TreeError> {
        let mut theirs: BTreeMap<&[u8], Option<usize>> = BTreeMap::new();
        for (at, (path, _)) in destinations.iter().enumerate() {
            if !self.is_paired(at) {
                theirs
                    .entry(name(path))
                    .and_modify(|one| *one = None)
                    .or_insert(Some(at));
            }
        }
        let mut ours: BTreeMap<&[u8], Option<usize>> = BTreeMap::new();
        for (at, (path, _)) in sources.iter().enumerate() {
            if !self.is_used(at) {
                ours.entry(name(path))
                    .and_modify(|one| *one = None)
                    .or_insert(Some(at));
            }
        }
        for (name, one) in ours {
            let (Some(source), Some(Some(destination))) = (one, theirs.get(name).copied()) else {
                continue;
            };
            if spans.score(source, destination, LEAST_OF_A_NAME)? >= LEAST_OF_A_NAME {
                self.pair(source, destination, Carried::Alike);
            }
        }
        Ok(())
    }

    /// Pairs the sources and destinations not yet paired by their
    /// likeness, unless there are more than [`LIMIT`] squared pairs of
    /// them, links and nested trees counted: each destination keeps the
    /// [`KEPT`] sources with the best scores, and the pairs kept are taken
    /// from the best score down, one of the same name first among those of
    /// one score, each while neither of the two is paired and its score
    /// reaches [`LEAST`].
    fn most_alike<B: Tree, H: Tree>(
        &mut self,
        sources: &[(TreePath, Stood)],
        destinations: &[(TreePath, Stood)],
        spans: &mut Read<'_, B, H>,
    ) -> Result<(), TreeError> {
        let left: Vec<usize> = (0..sources.len()).filter(|at| !self.is_used(*at)).collect();
        let arrived: Vec<usize> = (0..destinations.len())
            .filter(|at| !self.is_paired(*at))
            .collect();
        if left.is_empty() || arrived.is_empty() || left.len() * arrived.len() > LIMIT * LIMIT {
            return Ok(());
        }
        let mut kept: Vec<Option<Scored>> = Vec::with_capacity(arrived.len() * KEPT);
        for &destination in &arrived {
            let mut best: [Option<Scored>; KEPT] = [None; KEPT];
            for &source in &left {
                let same_name = match (sources.get(source), destinations.get(destination)) {
                    (Some((from, _)), Some((to, _))) => same_name(from, to),
                    (None, _) | (_, None) => false,
                };
                let scored = Scored {
                    score: spans.score(source, destination, LEAST)?,
                    same_name,
                    destination,
                    source,
                };
                kept_if_better(&mut best, scored);
            }
            kept.extend(best);
        }
        kept.sort_by_key(|scored| rank(scored.as_ref()));
        for scored in kept {
            let Some(scored) = scored.filter(|scored| scored.score >= LEAST) else {
                break;
            };
            if !self.is_paired(scored.destination) && !self.is_used(scored.source) {
                self.pair(scored.source, scored.destination, Carried::Alike);
            }
        }
        Ok(())
    }
}

/// Returns where `scored` stands among the pairs kept, the best first: a
/// pair before no pair, a higher score before a lower, and of one score a
/// pair of the same name first.
fn rank(scored: Option<&Scored>) -> (bool, Reverse<u64>, Reverse<bool>) {
    match scored {
        Some(scored) => (false, Reverse(scored.score), Reverse(scored.same_name)),
        None => (true, Reverse(0), Reverse(false)),
    }
}

/// Keeps `scored` among `best` in place of the worst, the first of the
/// worst by place, where that is worse than `scored`.
fn kept_if_better(best: &mut [Option<Scored>; KEPT], scored: Scored) {
    let mut worst = 0;
    for (at, one) in best.iter().enumerate().skip(1) {
        if best
            .get(worst)
            .is_some_and(|other| rank(one.as_ref()) > rank(other.as_ref()))
        {
            worst = at;
        }
    }
    if let Some(slot) = best.get_mut(worst)
        && rank(slot.as_ref()) > rank(Some(&scored))
    {
        *slot = Some(scored);
    }
}

/// Returns whether `one` and `other` share their name.
fn same_name(one: &TreePath, other: &TreePath) -> bool {
    name(one) == name(other)
}

/// Returns the name of `path`: the part of its bytes after its last slash.
fn name(path: &TreePath) -> &[u8] {
    let bytes = path.as_bytes();
    bytes.rsplit(|byte| *byte == b'/').next().unwrap_or(bytes)
}

/// Returns what stands at each path of `entries`, of `tree`, each file
/// with its token.
fn stood<T: Tree>(tree: &T, entries: Vec<Entry>) -> Result<Vec<(TreePath, Stood)>, TreeError> {
    let files: Vec<TreePath> = entries
        .iter()
        .filter(|entry| entry.stands == Stands::File)
        .map(|entry| entry.path.clone())
        .collect();
    let mut tokens = tree.tokens(&files)?.into_iter();
    let mut stood = Vec::with_capacity(entries.len());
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
        stood.push((path, what));
    }
    Ok(stood)
}
