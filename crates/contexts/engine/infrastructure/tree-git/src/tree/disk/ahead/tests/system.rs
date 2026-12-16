// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the look ahead asks of the system, counted, on disks drawn by
//! hand: nothing beneath a link, under another spelling, or beneath a
//! nested repository, whatever an earlier request read.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ports::{TreeError, TreePath};
use rayon::ThreadPool;

use super::super::{Asked, Disk, Listed, Sight, Sighting, What};
use super::{NOWHERE, beside_a_link, disk_of, listing, read_of, stamp};
use crate::tree::fold::Fold;
use crate::tree::handle::started;

/// Answers what the look ahead asks from a disk drawn by hand, and counts
/// each ask.
#[derive(Default)]
struct Counted {
    /// What stands at each path, by the path.
    looks: BTreeMap<Vec<u8>, Sight>,
    /// What each folder lists, by its path.
    reads: BTreeMap<Vec<u8>, BTreeMap<Vec<u8>, What>>,
    /// Each ask, as `look <path>` or `read <path>`.
    asked: Mutex<Vec<String>>,
}

impl Counted {
    /// Returns a disk drawn by hand where `looks` stand and `reads` are
    /// listed.
    fn of(looks: &[(&str, Sight)], reads: &[(&str, &[(&str, What)])]) -> Self {
        Self {
            looks: looks
                .iter()
                .map(|(path, sight)| (path.as_bytes().to_vec(), *sight))
                .collect(),
            reads: reads
                .iter()
                .map(|(path, names)| (path.as_bytes().to_vec(), listing(names)))
                .collect(),
            asked: Mutex::default(),
        }
    }

    /// Returns each ask so far, in the order of their words.
    fn asked(&self) -> Vec<String> {
        let mut asked = self.asked.lock().unwrap().clone();
        asked.sort();
        asked
    }
}

impl Asked for Counted {
    fn look(&self, _: &Path, path: &[u8]) -> Sighting {
        let ask = format!("look {}", String::from_utf8_lossy(path));
        self.asked.lock().unwrap().push(ask);
        Ok(self.looks.get(path).copied())
    }

    fn read(
        &self,
        _: &Path,
        _: Option<&Path>,
        folder: &[u8],
        _: &Path,
    ) -> Result<Listed, TreeError> {
        let ask = format!("read {}", String::from_utf8_lossy(folder));
        self.asked.lock().unwrap().push(ask);
        let names = self
            .reads
            .get(folder)
            .cloned()
            .ok_or_else(|| TreeError::Unreadable {
                what: "A folder drawn by hand".to_owned(),
                why: "it lists nothing".to_owned(),
            })?;
        Ok(read_of(names))
    }
}

/// Returns two threads to look ahead on.
fn two() -> ThreadPool {
    started(NonZeroUsize::new(2).unwrap()).unwrap()
}

/// Runs the look ahead of `disk` on two threads, asking `counted`, and
/// then looks at `files`, the index's files, as a window does.
fn looked_ahead(disk: &mut Disk, counted: &Counted, files: &[&str]) -> Vec<Option<Sighting>> {
    let pool = two();
    let _ = disk.look_ahead_by(|| Some(&pool), counted);
    disk.look_at_files_by(&pool, &window(files), counted)
}

/// Returns `paths` as the listing makes the index's paths, each a path of
/// a tree or why it is none.
fn window(paths: &[&str]) -> Vec<Result<TreePath, TreeError>> {
    paths.iter().map(|path| TreePath::new(*path)).collect()
}

/// The look ahead hands the system a file of the index only beneath a folder that it read, by the exact bytes of the file's name there, and nothing beneath a link or under another spelling.
///
/// Scenario: in a repository that folds case, a look ahead read the top, which lists the folder `pkg` and the link `gone`, and `pkg`, which lists `a.py`, and saw a link at `gone`; on two threads, it looks at `gone/g.py`, `gone/h.py`, `pkg/a.py`, `PKG/a.py`, `pkg/A.py` and `a.py`, each look counted; and again at `pkg/a.py` once the listing has taken the read of `pkg`.
///
/// Expected behavior:
/// - it asks the system to look at `pkg/a.py` alone, and gives a look for it alone;
/// - it asks the same once the listing holds the read of `pkg`.
#[test]
fn the_look_ahead_hands_the_system_no_path_beneath_a_link_nor_under_another_spelling() {
    let mut disk = beside_a_link(Fold {
        case: true,
        composed: false,
    });
    let paths = window(&[
        "gone/g.py",
        "gone/h.py",
        "pkg/a.py",
        "PKG/a.py",
        "pkg/A.py",
        "a.py",
    ]);
    let (pool, counted) = (two(), Counted::default());

    let looks = disk.look_at_files_by(&pool, &paths, &counted);
    let before = counted.asked();
    let read = disk.ahead.take_read(b"pkg").unwrap().unwrap();
    disk.listed.insert(b"pkg".to_vec(), read);
    let _ = disk.look_at_files_by(&pool, &window(&["pkg/a.py"]), &counted);

    assert_eq!(before, ["look pkg/a.py"]);
    assert_eq!(looks.iter().filter(|look| look.is_some()).count(), 1);
    assert!(looks.get(2).is_some_and(Option::is_some));
    assert_eq!(counted.asked(), ["look pkg/a.py", "look pkg/a.py"]);
    assert_eq!(
        PathBuf::from(NOWHERE).join("pkg/a.py"),
        disk.handed(&TreePath::new("pkg/a.py").unwrap()).unwrap()
    );
}

/// The look ahead goes down through no folder that this listing's look saw as a link, whatever an earlier request on the tree read there, and hands the system nothing beneath it.
///
/// Scenario: the index holds `x/d.py`, `x/c/f.py` and `x/c/e/g.py`; an earlier request on the tree read the top, `x` and `x/c`; since then, `x` was made a link to a folder outside the tree, where `c` and `c/e` stand and `c/e` lists `outside-only.txt`. The look ahead runs on two threads, and then looks at the index's three files.
///
/// Expected behavior:
/// - the system is asked to look at `x` alone: no folder beneath it is looked at or read, and no file is looked at.
#[test]
fn the_look_ahead_goes_down_no_folder_that_its_look_saw_as_a_link_whatever_an_earlier_read_listed()
{
    let mut disk = disk_of(
        &["x", "x/c", "x/c/e"],
        &[],
        &["x/d.py", "x/c/f.py", "x/c/e/g.py"],
        &[
            ("", &[("x", What::Folder)]),
            ("x", &[("c", What::Folder), ("d.py", What::File)]),
            ("x/c", &[("e", What::Folder), ("f.py", What::File)]),
        ],
    );
    let counted = Counted::of(
        &[
            ("x", Sight::Link),
            ("x/c", Sight::Folder),
            ("x/c/e", Sight::Folder),
            ("x/d.py", Sight::File(stamp(1))),
        ],
        &[("x/c/e", &[("outside-only.txt", What::File)])],
    );

    let _ = looked_ahead(&mut disk, &counted, &["x/c/e/g.py", "x/c/f.py", "x/d.py"]);

    assert_eq!(counted.asked(), ["look x"]);
}

/// On a tree that no request has read, the look ahead reads no folder that its look saw as a link, and hands the system nothing beneath it.
///
/// Scenario: the index holds `a.py` and `x/b.py`; the top lists the file `a.py` and the folder `x`, at which a look sees a link. The look ahead runs on two threads, and then looks at the index's two files.
///
/// Expected behavior:
/// - the system is asked to read the top and to look at `x` and at `a.py`, and nothing else: `x` is not read, and `x/b.py` is not looked at.
#[test]
fn the_look_ahead_reads_no_folder_that_its_look_saw_as_a_link() {
    let mut disk = disk_of(&["x"], &[], &["a.py", "x/b.py"], &[]);
    let counted = Counted::of(
        &[("x", Sight::Link), ("a.py", Sight::File(stamp(1)))],
        &[("", &[("a.py", What::File), ("x", What::Folder)])],
    );

    let _ = looked_ahead(&mut disk, &counted, &["a.py", "x/b.py"]);

    assert_eq!(counted.asked(), ["look a.py", "look x", "read "]);
}

/// The look ahead reads no folder that the index holds as a nested repository, and hands the system nothing beneath it, as the listing reads none.
///
/// Scenario: the index holds `pkg/inner` as a nested repository and `pkg/inner/x.py`, as a conflict between a nested repository and a folder leaves it, and `pkg/inner/x.py` stands on disk. The look ahead runs on two threads, and then looks at the index's two paths.
///
/// Expected behavior:
/// - the system is asked to read the top and `pkg`, and to look at `pkg` and at `pkg/inner`, as the listing looks at an index's path: `pkg/inner` is not read, and `pkg/inner/x.py` is not looked at.
#[test]
fn the_look_ahead_reads_no_folder_that_the_index_holds_as_a_nested_repository() {
    let mut disk = disk_of(
        &["pkg", "pkg/inner"],
        &["pkg/inner"],
        &["pkg/inner", "pkg/inner/x.py"],
        &[],
    );
    let counted = Counted::of(
        &[
            ("pkg", Sight::Folder),
            ("pkg/inner", Sight::Folder),
            ("pkg/inner/x.py", Sight::File(stamp(1))),
        ],
        &[
            ("", &[("pkg", What::Folder)]),
            ("pkg", &[("inner", What::Folder)]),
            ("pkg/inner", &[("x.py", What::File)]),
        ],
    );

    let _ = looked_ahead(&mut disk, &counted, &["pkg/inner", "pkg/inner/x.py"]);

    assert_eq!(
        counted.asked(),
        ["look pkg", "look pkg/inner", "read ", "read pkg"]
    );
}

/// The look ahead asks the system nothing for an index path that no tree holds, which the listing refuses before it looks.
///
/// Scenario: a look ahead read the top, which lists the folder `pkg` and the link `gone`, and `pkg`, which lists `a.py`; on two threads, it looks at the index's paths `/pkg`, `pkg/./a.py`, `pkg/../pkg` and `pkg/a.py`, as the listing makes them, each look counted.
///
/// Expected behavior:
/// - it asks the system to look at `pkg/a.py` alone: nothing at `/pkg`, outside the tree, nor at the other two.
#[test]
fn the_look_ahead_asks_nothing_for_an_index_path_that_no_tree_holds() {
    let disk = beside_a_link(Fold::default());
    let (pool, counted) = (two(), Counted::default());

    let _ = disk.look_at_files_by(
        &pool,
        &window(&["/pkg", "pkg/./a.py", "pkg/../pkg", "pkg/a.py"]),
        &counted,
    );

    assert_eq!(counted.asked(), ["look pkg/a.py"]);
}

/// Returns the disk of a tree whose index holds `x/c/f.py`, whose memory
/// was given, with the top read anew, as every listing reads it, and every
/// other folder taken from the memory, save those of `changed`, which the
/// listing reads anew.
fn remembered(changed: &[&str]) -> Disk {
    let mut disk = disk_of(
        &["x", "x/c"],
        &[],
        &["x/c/f.py"],
        &[
            ("", &[("x", What::Folder)]),
            ("x", &[("c", What::Folder)]),
            ("x/c", &[("f.py", What::File)]),
        ],
    );
    disk.kept = Some((0, BTreeMap::new()));
    for (path, kept) in &mut disk.listed {
        kept.recalled = !path.is_empty();
    }
    for path in changed {
        disk.listed.remove(path.as_bytes());
    }
    disk
}

/// The look ahead starts no threads and asks the system nothing where the memory of the tree's folders covers every folder that the index holds paths beneath, and starts them where it does not.
///
/// Scenario: the index holds `x/c/f.py`; the memory was given, and the top is read anew, as every listing reads it. On one tree `x` and `x/c` are taken from the memory; on another `x/c` changed, and is not; on a third no memory was given; on a fourth, which folds case, the memory holds them as `X` and `X/c`. The look ahead is asked to run on each, with threads that a counter starts.
///
/// Expected behavior:
/// - where the memory covers `x` and `x/c`, no threads are started and nothing is asked;
/// - where `x/c` is not taken from it, the threads are started once, `x` is looked at and `x/c` is read;
/// - where no memory was given, the threads are started once;
/// - where the repository folds case and the memory holds `X` and `X/c`, whose paths fold to the index's `x` and `x/c`, no threads are started and nothing is asked.
#[test]
fn the_look_ahead_starts_no_threads_and_asks_nothing_where_the_memory_covers_the_index_s_folders() {
    let pool = two();
    let run = |mut disk: Disk| {
        let counted = Counted::of(&[("x", Sight::Folder)], &[("x/c", &[("f.py", What::File)])]);
        let starts = Cell::new(0);
        let start = || {
            starts.set(starts.get() + 1);
            Some(&pool)
        };
        let _ = disk.look_ahead_by(start, &counted);
        (starts.get(), counted.asked())
    };
    let mut no_memory = remembered(&[]);
    no_memory.kept = None;
    let mut folded = remembered(&[]);
    folded.fold = Fold {
        case: true,
        composed: false,
    };
    for (lower, upper) in [("x", "X"), ("x/c", "X/c")] {
        let kept = folded.listed.remove(lower.as_bytes()).unwrap();
        folded.listed.insert(upper.as_bytes().to_vec(), kept);
    }

    let (covered, changed, given_none) = (
        run(remembered(&[])),
        run(remembered(&["x/c"])),
        run(no_memory),
    );
    let in_another_case = run(folded);

    assert_eq!(covered, (0, Vec::<String>::new()));
    assert_eq!(changed.0, 1);
    assert_eq!(changed.1, ["look x", "read x/c"]);
    assert_eq!(given_none.0, 1);
    assert_eq!(in_another_case, (0, Vec::<String>::new()));
}
