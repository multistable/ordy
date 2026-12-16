// SPDX-License-Identifier: MIT OR Apache-2.0
//! The look ahead by hand, with no disk: which folders it goes down into,
//! and which of them it looks at, by what a folder's read or memory says
//! stands at each name and by the folders that the index holds paths
//! beneath; and that a listing takes every read and every look that it
//! made, from a look ahead drawn by hand under a top that no system holds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use gix::ignore::Search;
use ports::{Stamp, TreeError, TreePath};

use super::{Ahead, At, Glance, Held, Kept, Passed, Reach, Read, Sight, Sighting, read_after};

mod system;
use crate::tree::disk::{Disk, Listed, What};
use crate::tree::fold::Fold;
use crate::tree::rules::Excludes;

/// Returns the folder `pkg` as the look ahead is at it, in a tree whose
/// top is `/top`.
fn pkg() -> At {
    At {
        path: b"pkg".to_vec(),
        key: b"pkg".to_vec(),
        place: PathBuf::from("/top/pkg"),
        passed: Passed::Looked,
    }
}

/// Returns `names`, each with what stands there, as a folder's read or
/// memory gives them.
fn listing(names: &[(&str, What)]) -> BTreeMap<Vec<u8>, What> {
    names
        .iter()
        .map(|(name, what)| (name.as_bytes().to_vec(), *what))
        .collect()
}

/// Returns the names of `pkg`: `.git`, a folder `sub` that the index holds
/// paths beneath, a folder `venv` that it holds none beneath, a file
/// `a.py` and a link `l`.
fn names() -> BTreeMap<Vec<u8>, What> {
    listing(&[
        (".git", What::Folder),
        ("sub", What::Folder),
        ("venv", What::Folder),
        ("a.py", What::File),
        ("l", What::Link),
    ])
}

/// Returns, of each folder of `below`, its path as text and whether the
/// listing looks at it as it passes it.
fn gone_down(below: &[At]) -> Vec<(String, Passed)> {
    below
        .iter()
        .map(|at| (String::from_utf8_lossy(&at.path).into_owned(), at.passed))
        .collect()
}

/// The look ahead goes down into each folder that a folder lists and the index holds paths beneath, `.git` save, and looks at it where the folder was read.
///
/// Scenario: the folder `pkg` lists `.git`, `sub`, `venv`, `a.py` and `l`, in a repository that folds no name and whose index holds paths beneath `pkg/sub` and `pkg/.git`; the reach is asked of its names once as a folder read, and once as one taken from a memory.
///
/// Expected behavior:
/// - `pkg/sub` alone is gone down into: not `venv`, which the index holds nothing beneath, nor `.git`, nor the file or the link;
/// - it is looked at where `pkg` was read, and not where it was taken from a memory, whose read says that a folder stands there.
#[test]
fn the_look_ahead_goes_down_each_folder_of_the_index_and_looks_at_it_where_its_folder_was_read() {
    let tracked = BTreeSet::from([b"pkg".to_vec(), b"pkg/sub".to_vec(), b"pkg/.git".to_vec()]);
    let reach = Reach {
        fold: Fold::default(),
        tracked: &tracked,
        pinned: &BTreeSet::new(),
    };

    let read = reach.below(&pkg(), &names(), Held::Read);
    let remembered = reach.below(&pkg(), &names(), Held::Remembered);

    assert_eq!(gone_down(&read), [("pkg/sub".to_owned(), Passed::Looked)]);
    assert_eq!(
        gone_down(&remembered),
        [("pkg/sub".to_owned(), Passed::Unlooked)]
    );
}

/// The look ahead goes down into a name only where its folder's read says that a folder stands there, by the path folded.
///
/// Scenario: in a repository that folds case, whose index holds paths beneath `pkg/sub`, the folder `pkg` lists `Sub`, once as a folder and once as a link.
///
/// Expected behavior:
/// - `pkg/Sub` is gone down into where a folder stands there, by its own path and the folded key `pkg/sub`;
/// - nothing is gone down into where a link stands there.
#[test]
fn the_look_ahead_goes_down_a_folder_where_the_index_holds_paths_beneath_its_folded_path() {
    let tracked = BTreeSet::from([b"pkg".to_vec(), b"pkg/sub".to_vec()]);
    let reach = Reach {
        fold: Fold {
            case: true,
            composed: false,
        },
        tracked: &tracked,
        pinned: &BTreeSet::new(),
    };

    let folder = reach.below(&pkg(), &listing(&[("Sub", What::Folder)]), Held::Read);
    let link = reach.below(&pkg(), &listing(&[("Sub", What::Link)]), Held::Read);

    let keys: Vec<(&[u8], &[u8])> = folder
        .iter()
        .map(|at| (&at.path[..], &at.key[..]))
        .collect();
    assert_eq!(keys, [(&b"pkg/Sub"[..], &b"pkg/sub"[..])]);
    assert!(link.is_empty());
}

/// A top that no system holds: a read or a look that a listing does not take from its look ahead finds nothing there.
const NOWHERE: &str = "/nowhere/of/a/tree/drawn/by/hand";

/// Returns the next number that `state` draws, by xorshift, and moves it on.
fn drawn(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Returns a stamp of a file whose fields count from `first`.
fn stamp(first: u64) -> Stamp {
    Stamp {
        size: first,
        modified: i128::from(first) + 1,
        changed: i128::from(first) + 2,
        device: 1,
        record: first + 3,
        mode: 0o100_644,
    }
}

/// Holds a tree drawn by hand: its disk, with a look ahead that read and
/// looked at every folder, and its files, each with its stamp, every one
/// held by the index.
struct Drawn {
    /// The disk, under [`NOWHERE`].
    disk: Disk,
    /// Each file's path and its stamp.
    files: Vec<(Vec<u8>, Stamp)>,
}

/// What each folder of a tree drawn by hand lists, by the folder's path.
type Folders = BTreeMap<Vec<u8>, BTreeMap<Vec<u8>, What>>;

/// Returns a tree of 40 files drawn from `seed`, in folders up to two
/// deep, every one held by the index.
fn drawn_tree(seed: u64) -> Drawn {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let at = ["", "a", "b", "a/c", "a/d", "b/c"];
    let files: Vec<(Vec<u8>, Stamp)> = (0..40_u64)
        .map(|count| {
            let folder = at[usize::try_from(drawn(&mut state) % 6).unwrap()];
            let name = format!("f{count}.py");
            let path = if folder.is_empty() {
                name
            } else {
                format!("{folder}/{name}")
            };
            (path.into_bytes(), stamp(count))
        })
        .collect();
    let mut listed = Folders::new();
    for (path, _) in &files {
        let parts: Vec<&[u8]> = path.split(|byte| *byte == b'/').collect();
        for depth in 0..parts.len() {
            let what = if depth + 1 == parts.len() {
                What::File
            } else {
                What::Folder
            };
            let names = listed.entry(parts[..depth].join(&b'/')).or_default();
            names.insert(parts[depth].to_vec(), what);
        }
    }
    let read = |names: BTreeMap<Vec<u8>, What>| Listed {
        names,
        repository: false,
        rules: None,
        stamp: Some(stamp(1_000)),
        recalled: false,
    };
    let tracked: BTreeSet<Vec<u8>> = listed
        .keys()
        .filter(|path| !path.is_empty())
        .cloned()
        .collect();
    let folders = listed
        .into_iter()
        .map(|(path, names)| {
            let look = (!path.is_empty()).then_some(Glance::Folder);
            let read = Read::Held(Box::new(Ok(read(names))));
            (path, Kept { read, look })
        })
        .collect();
    let disk = Disk {
        top: PathBuf::from(NOWHERE),
        fold: Fold::default(),
        tracked,
        pinned: BTreeSet::new(),
        files: files.iter().map(|file| file.0.clone()).collect(),
        links: BTreeSet::new(),
        own: None,
        listed: BTreeMap::new(),
        passed: BTreeSet::new(),
        kept: None,
        ahead: Ahead {
            folders,
            file: None,
        },
    };
    Drawn { disk, files }
}

/// A listing takes every read and every look that its look ahead made, and lists each file with the stamp that the look at it saw.
///
/// Scenario: three trees of 40 files, each drawn from a seed of its own, in folders up to two deep, every file held by the index, stand under a top that no system holds, with a look ahead that read and looked at every folder; each file of the index is found as the listing finds it, handed the look ahead's look at it, and then the untracked paths are walked, with rules that ignore nothing.
///
/// Expected behavior:
/// - each file is found as a file, with its drawn stamp;
/// - the walk finds no untracked path;
/// - the look ahead held a read and a look of each folder, and holds none once the walk is done: the listing took every one.
#[test]
fn a_listing_takes_every_read_and_every_look_that_its_look_ahead_made() {
    for seed in 0..3 {
        let Drawn { mut disk, files } = drawn_tree(seed);
        let held = |ahead: &Ahead| {
            let reads = ahead
                .folders
                .values()
                .filter(|kept| matches!(kept.read, Read::Held(_)))
                .count();
            let looks = ahead
                .folders
                .values()
                .filter(|kept| kept.look.is_some())
                .count();
            (reads, looks, ahead.file.is_some())
        };
        let held_before = held(&disk.ahead);
        let none_in_the_index = |_: &[u8]| -> Result<Option<Vec<u8>>, TreeError> { Ok(None) };
        let mut rules = Excludes::over(&none_in_the_index, &Search::default(), Fold::default());

        let mut found: Vec<(Vec<u8>, What, Option<Stamp>)> = Vec::new();
        for (path, stamp) in &files {
            let look = Some(Ok(Some(Sight::File(*stamp))));
            let file = disk
                .tracked(&TreePath::new(path.clone()).unwrap(), look)
                .unwrap()
                .unwrap();
            found.push((file.path, file.what, file.stamp));
        }
        let untracked = disk.untracked(&BTreeSet::new(), &mut rules).unwrap();

        let drawn: Vec<_> = files
            .iter()
            .map(|(path, stamp)| (path.clone(), What::File, Some(*stamp)))
            .collect();
        assert_eq!(found, drawn, "seed {seed}");
        assert!(untracked.is_empty(), "seed {seed}");
        let folders = disk.listed.len() - 1;
        assert_eq!(held_before, (folders + 1, folders, false), "seed {seed}");
        assert_eq!(held(&disk.ahead), (0, 0, false), "seed {seed}");
    }
}

/// Returns a disk under [`NOWHERE`] of a repository that folds names as
/// `fold` says, whose index holds `pkg/a.py`, with a look ahead that read
/// the top, which lists the folder `pkg` and the link `gone`, and `pkg`,
/// which lists `a.py`, and saw a folder at `pkg` and a link at `gone`.
fn beside_a_link(fold: Fold) -> Disk {
    let listing_of = |names: &[(&str, What)]| Listed {
        names: listing(names),
        repository: false,
        rules: None,
        stamp: Some(stamp(1_000)),
        recalled: false,
    };
    let top = listing_of(&[("pkg", What::Folder), ("gone", What::Link)]);
    let pkg = listing_of(&[("a.py", What::File)]);
    let kept = |read: Option<Listed>, look: Option<Sighting>| Kept {
        read: read.map_or(Read::Unread, |read| Read::Held(Box::new(Ok(read)))),
        look: look.map(Glance::of),
    };
    let folders = BTreeMap::from([
        (Vec::new(), kept(Some(top), None)),
        (
            b"pkg".to_vec(),
            kept(Some(pkg), Some(Ok(Some(Sight::Folder)))),
        ),
        (b"gone".to_vec(), kept(None, Some(Ok(Some(Sight::Link))))),
    ]);
    Disk {
        top: PathBuf::from(NOWHERE),
        fold,
        tracked: BTreeSet::from([b"pkg".to_vec()]),
        pinned: BTreeSet::new(),
        files: BTreeSet::from([b"pkg/a.py".to_vec()]),
        links: BTreeSet::new(),
        own: None,
        listed: BTreeMap::new(),
        passed: BTreeSet::new(),
        kept: None,
        ahead: Ahead {
            folders,
            file: None,
        },
    }
}

/// The look ahead reads a folder only where its look saw a folder there, or where it did not look, and never through a link.
///
/// Scenario: whether the look ahead reads a folder is asked after no look, as at the top or beneath a folder that a memory holds, and after a look that saw a folder, a link, a file, something else, nothing, or was refused.
///
/// Expected behavior:
/// - it reads after no look, and after a look that saw a folder;
/// - it reads after none of the others, a link among them.
#[test]
fn the_look_ahead_reads_a_folder_only_where_its_look_saw_one_and_never_through_a_link() {
    let refused = TreeError::NoSuchFile {
        path: TreePath::new("gone").unwrap(),
    };
    let after = |look: Option<Sighting>| read_after(look.as_ref());

    assert!(after(None));
    assert!(after(Some(Ok(Some(Sight::Folder)))));
    assert!(!after(Some(Ok(Some(Sight::Link)))));
    assert!(!after(Some(Ok(Some(Sight::File(stamp(1)))))));
    assert!(!after(Some(Ok(Some(Sight::Other)))));
    assert!(!after(Some(Ok(None))));
    assert!(!after(Some(Err(refused))));
}

/// A look that the look ahead made under the index's spelling of a path is not taken for another spelling that the disk lists.
///
/// Scenario: in a repository that folds case, whose index holds `pkg/a.py`, under a top that no system holds and with a look ahead that read the top and `pkg`, the listing finds the index's path `PKG/A.py`, handed a look that saw a file there with a stamp of its own; and, on the same tree made again, `pkg/a.py`, handed the same look.
///
/// Expected behavior:
/// - `PKG/A.py` is found under the disk's spelling `pkg/a.py`, which the look was not made at: the listing looks there itself, where no system holds anything, and finds nothing;
/// - `pkg/a.py` is found as a file with the stamp of the look that it was handed.
#[test]
fn a_look_made_under_one_spelling_is_not_taken_for_another_that_the_disk_lists() {
    let case = Fold {
        case: true,
        composed: false,
    };
    let planted = || Some(Ok(Some(Sight::File(stamp(7)))));
    let found = |path: &str| {
        let mut disk = beside_a_link(case);
        disk.tracked(&TreePath::new(path).unwrap(), planted())
            .unwrap()
            .map(|found| (found.path, found.stamp))
    };

    assert_eq!(found("PKG/A.py"), None);
    assert_eq!(
        found("pkg/a.py"),
        Some((b"pkg/a.py".to_vec(), Some(stamp(7))))
    );
}

/// Returns the read of a folder that lists `names`, as a folder's read
/// gives it, with a stamp of its own.
fn read_of(names: BTreeMap<Vec<u8>, What>) -> Listed {
    Listed {
        names,
        repository: false,
        rules: None,
        stamp: Some(stamp(1_000)),
        recalled: false,
    }
}

/// Returns a disk under [`NOWHERE`] of a repository that folds no name,
/// whose index holds paths beneath the folders `tracked`, the nested
/// repositories `pinned` and the files `files`, and that holds `listed`
/// from an earlier request, with an empty look ahead.
fn disk_of(
    tracked: &[&str],
    pinned: &[&str],
    files: &[&str],
    listed: &[(&str, &[(&str, What)])],
) -> Disk {
    let set = |paths: &[&str]| paths.iter().map(|path| path.as_bytes().to_vec()).collect();
    Disk {
        top: PathBuf::from(NOWHERE),
        fold: Fold::default(),
        tracked: set(tracked),
        pinned: set(pinned),
        files: set(files),
        links: BTreeSet::new(),
        own: None,
        listed: listed
            .iter()
            .map(|(path, names)| (path.as_bytes().to_vec(), read_of(listing(names))))
            .collect(),
        passed: BTreeSet::new(),
        kept: None,
        ahead: Ahead::default(),
    }
}

/// The look ahead goes down into no folder that the index holds as a nested repository, whatever else the index holds beneath it.
///
/// Scenario: the folder `pkg` lists the folders `inner` and `sub`, in a repository that folds no name and whose index holds paths beneath `pkg/inner` and `pkg/sub`, and holds `pkg/inner` as a nested repository too, as a conflict between a nested repository and a folder leaves it; the reach is asked of `pkg`'s names, read.
///
/// Expected behavior:
/// - `pkg/sub` alone is gone down into, and not `pkg/inner`.
#[test]
fn the_look_ahead_goes_down_into_no_folder_that_the_index_holds_as_a_nested_repository() {
    let tracked = BTreeSet::from([b"pkg".to_vec(), b"pkg/inner".to_vec(), b"pkg/sub".to_vec()]);
    let pinned = BTreeSet::from([b"pkg/inner".to_vec()]);
    let reach = Reach {
        fold: Fold::default(),
        tracked: &tracked,
        pinned: &pinned,
    };
    let names = listing(&[("inner", What::Folder), ("sub", What::Folder)]);

    let below = reach.below(&pkg(), &names, Held::Read);

    assert_eq!(gone_down(&below), [("pkg/sub".to_owned(), Passed::Looked)]);
}
