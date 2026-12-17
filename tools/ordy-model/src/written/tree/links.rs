// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a tree through its links: where each link leads, read from the entries alone, what stands at each path, each link left out at a path with why, and whether the reading is cut at the bound (1.33 to 1.66 of `docs/spec/graph.md`). The model's reading of a codebase asks it.

use super::{Entry, Stands};

/// The least that the bound is in paths: what links may add to a tree that
/// lists fewer entries (1.60).
const LEAST: usize = 10_000;

/// The least that the bound is in bytes: what the paths that links add may
/// hold where the paths that the tree lists hold fewer (1.61).
const LEAST_BYTES: usize = 1_048_576;

/// Why a link is left out at a path (1.64).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotThrough {
    /// It leads outside the tree (1.41 to 1.43, 1.48).
    Outside,
    /// It leads to nothing (1.44 to 1.46, 1.48).
    Nothing,
    /// It is a loop there: it leads nowhere (1.47, 1.48), or it leads to a
    /// folder that 1.54 or 1.55 names at that path.
    Loop,
    /// It is past the bound there (1.62, 1.63).
    Bound,
}

/// Why entries are no tree's, with the first path, in the order of paths,
/// that shows it (1.66).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotATree {
    /// The path is given twice.
    Twice(Vec<u8>),
    /// The path lies beneath one at which an entry stands.
    Beneath(Vec<u8>),
}

/// A tree read through its links (1.33).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Through {
    /// Each file that stands, in the order of the paths: the path, and the
    /// path of the file whose bytes it holds, which is its own for a file
    /// that the tree lists (1.58).
    pub files: Vec<(Vec<u8>, Vec<u8>)>,
    /// Each nested tree, at its own path or at a path through a link.
    pub nested: Vec<Vec<u8>>,
    /// Each link that is left out, at each path at which it is, with why
    /// (1.64).
    pub left_out: Vec<(Vec<u8>, NotThrough)>,
    /// Whether the reading is cut at the bound: a link is left out as past
    /// it (1.65).
    pub cut: bool,
}

/// What links add, in paths and in bytes (1.59 to 1.61).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Added {
    /// How many paths.
    paths: usize,
    /// How many bytes those paths hold together.
    bytes: usize,
}

impl Added {
    /// Returns whether this is more than `bound` allows, in paths or in
    /// bytes (1.62).
    fn passes(self, bound: Self) -> bool {
        self.paths > bound.paths || self.bytes > bound.bytes
    }
}

/// A place inside a tree that a link leads to (1.40).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Place {
    /// A folder, by its path; the top's is empty.
    Folder(Vec<u8>),
    /// A file of the tree, by its path.
    File(Vec<u8>),
}

/// Returns `path` as the folder in which it stands, the top's path being
/// empty, and its own name.
fn parted(path: &[u8]) -> (&[u8], &[u8]) {
    let mut parts = path.rsplitn(2, |byte| *byte == b'/');
    let name = parts.next().unwrap_or(path);
    (parts.next().unwrap_or_default(), name)
}

/// Returns the path of `name` in `folder`.
fn joined(folder: &[u8], name: &[u8]) -> Vec<u8> {
    if folder.is_empty() {
        name.to_vec()
    } else {
        [folder, b"/", name].concat()
    }
}

/// Returns the path of `path` from `folder`, where it stands under it,
/// each name whole.
fn under<'path>(folder: &[u8], path: &'path [u8]) -> Option<&'path [u8]> {
    if folder.is_empty() {
        return Some(path);
    }
    path.strip_prefix(folder)?.strip_prefix(b"/")
}

/// Returns what stands at `place` of `entries`.
fn stands<'tree>(entries: &'tree [Entry], place: &[u8]) -> Option<&'tree Stands> {
    let found = entries.iter().find(|entry| entry.path == place);
    found.map(|entry| &entry.stands)
}

/// Returns whether `place` is a folder of `entries`: the top, or a place
/// under which an entry stands (1.39).
fn is_folder(entries: &[Entry], place: &[u8]) -> bool {
    let holds = |entry: &Entry| under(place, &entry.path).is_some();
    place.is_empty() || entries.iter().any(holds)
}

/// Returns where the link at `link` of `entries` leads by its `target`,
/// read from the folder in which the tree lists it (1.36 to 1.48);
/// `reading` are the links whose targets are being read, this one's on the
/// way to them.
fn leads(
    entries: &[Entry],
    link: &[u8],
    target: &[u8],
    reading: &mut Vec<Vec<u8>>,
) -> Result<Place, NotThrough> {
    if target.is_empty() {
        return Err(NotThrough::Nothing);
    }
    if target.starts_with(b"/") {
        return Err(NotThrough::Outside);
    }
    if reading.iter().any(|read| read == link) {
        return Err(NotThrough::Loop);
    }
    reading.push(link.to_vec());
    let mut place = Place::Folder(parted(link).0.to_vec());
    for part in target.split(|byte| *byte == b'/') {
        let Place::Folder(folder) = &place else {
            return Err(NotThrough::Nothing);
        };
        place = match part {
            b"" | b"." => continue,
            b".." if folder.is_empty() => return Err(NotThrough::Outside),
            b".." => Place::Folder(parted(folder).0.to_vec()),
            name => {
                let at = joined(folder, name);
                match stands(entries, &at) {
                    Some(Stands::File) => Place::File(at),
                    Some(Stands::Nested) => return Err(NotThrough::Outside),
                    Some(Stands::Link(next)) => leads(entries, &at, next, reading)?,
                    None if is_folder(entries, &at) => Place::Folder(at),
                    None => return Err(NotThrough::Nothing),
                }
            }
        };
    }
    reading.pop();
    Ok(place)
}

/// Returns whether a link that leads to `folder` is left out as a loop
/// where the links read through on the way to it, itself among them, are
/// listed in the folders `stood`: the folder is one of those, or a folder
/// above one (1.54, 1.55).
fn is_loop(folder: &[u8], stood: &[Vec<u8>]) -> bool {
    let open = |held: &Vec<u8>| held == folder || under(folder, held).is_some();
    stood.iter().any(open)
}

/// Puts into `read` what stands under `folder` at the same paths under
/// `at`, a path at which a link that leads to it is read through
/// (1.52, 1.53, 1.55); `stood` are the folders of the links read through
/// on the way. Each path met is counted into `with`, with its bytes
/// (1.59). Returns whether `with` stays within `bound`.
fn stands_under(
    entries: &[Entry],
    (at, folder): (&[u8], &[u8]),
    stood: &[Vec<u8>],
    bound: Added,
    with: &mut Added,
    read: &mut Through,
) -> bool {
    for entry in entries {
        let Some(rest) = under(folder, &entry.path) else {
            continue;
        };
        let here = joined(at, rest);
        with.paths += 1;
        with.bytes += here.len();
        if with.passes(bound) {
            return false;
        }
        match &entry.stands {
            Stands::File => read.files.push((here, entry.path.clone())),
            Stands::Nested => read.nested.push(here),
            Stands::Link(target) => match leads(entries, &entry.path, target, &mut Vec::new()) {
                Err(why) => read.left_out.push((here, why)),
                Ok(Place::File(of)) => read.files.push((here, of)),
                Ok(Place::Folder(next)) => {
                    let mut stood = stood.to_vec();
                    stood.push(parted(&entry.path).0.to_vec());
                    if is_loop(&next, &stood) {
                        read.left_out.push((here, NotThrough::Loop));
                    } else if !stands_under(entries, (&here, &next), &stood, bound, with, read) {
                        return false;
                    }
                }
            },
        }
    }
    true
}

/// Returns why `entries` are no tree's, where they are none: the first
/// path, in the order of paths, that is given twice or that lies beneath a
/// path at which an entry stands, and as given twice where it is both
/// (1.66).
fn no_tree(entries: &[Entry]) -> Option<NotATree> {
    let mut paths: Vec<&[u8]> = entries.iter().map(|entry| entry.path.as_slice()).collect();
    paths.sort_unstable();
    for (place, path) in paths.iter().enumerate() {
        // In their order, a path that is given twice stands beside itself.
        if paths.get(place + 1) == Some(path) {
            return Some(NotATree::Twice(path.to_vec()));
        }
        let slashes = (0..path.len()).filter(|at| path.get(*at) == Some(&b'/'));
        let mut above = slashes.filter_map(|slash| path.get(..slash));
        if above.any(|above| paths.binary_search(&above).is_ok()) {
            return Some(NotATree::Beneath(path.to_vec()));
        }
    }
    None
}

/// Returns `entries` read through their links: each file and each nested
/// tree that stands, at its own path and at each path through a link
/// (1.51 to 1.53, 1.57), each file with the path of the file whose bytes
/// it holds (1.58), and each link that is left out at a path, with why
/// (1.64), the links to folders taken in the order of their paths and
/// held to the bound in paths and in bytes (1.59 to 1.63, 1.65).
///
/// # Errors
///
/// [`NotATree`], where a path is given twice or lies beneath a path at
/// which an entry stands (1.66).
pub fn through(entries: &[Entry]) -> Result<Through, NotATree> {
    if let Some(why) = no_tree(entries) {
        return Err(why);
    }
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort();
    let listed = entries.iter().map(|entry| entry.path.len());
    let bound = Added {
        paths: entries.len().max(LEAST),
        bytes: listed.sum::<usize>().max(LEAST_BYTES),
    };
    let mut read = Through::default();
    let mut added = Added::default();
    for Entry { path, stands } in sorted {
        let target = match stands {
            Stands::File => {
                read.files.push((path.clone(), path.clone()));
                continue;
            }
            Stands::Nested => {
                read.nested.push(path.clone());
                continue;
            }
            Stands::Link(target) => target,
        };
        let stood = [parted(path).0.to_vec()];
        match leads(entries, path, target, &mut Vec::new()) {
            Err(why) => read.left_out.push((path.clone(), why)),
            Ok(Place::File(of)) => read.files.push((path.clone(), of)),
            Ok(Place::Folder(folder)) if is_loop(&folder, &stood) => {
                read.left_out.push((path.clone(), NotThrough::Loop));
            }
            Ok(Place::Folder(_)) if read.cut => {
                read.left_out.push((path.clone(), NotThrough::Bound));
            }
            Ok(Place::Folder(folder)) => {
                let (mut beneath, mut with) = (Through::default(), added);
                let places = (path.as_slice(), folder.as_slice());
                if stands_under(entries, places, &stood, bound, &mut with, &mut beneath) {
                    added = with;
                    read.files.append(&mut beneath.files);
                    read.nested.append(&mut beneath.nested);
                    read.left_out.append(&mut beneath.left_out);
                } else {
                    read.cut = true;
                    read.left_out.push((path.clone(), NotThrough::Bound));
                }
            }
        }
    }
    read.files.sort();
    read.nested.sort();
    read.left_out.sort();
    Ok(read)
}
