// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase read on several threads: the same codebase, and the same refusal, as one thread reads, on trees drawn by the test; each file's bytes read once, on the readers and never on the thread that asked; and the number of threads that a setting asks for.

use std::ffi::OsStr;
use std::num::NonZeroUsize;
use std::sync::Mutex;
use std::thread::ThreadId;

use ports::{
    Entry, MemoryParser, MemoryProjects, MemoryTree, Place, Reading, Revision, Stamp, StatedRoot,
    Token, Tree, TreeError, TreePath,
};

use super::{NO_CACHE, at, blank, importing, profile_of};
use crate::build::{NotRead, Threads, read};

/// Returns the next number that `state` draws, by xorshift, and moves it on.
fn drawn(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Returns a number below `bound` that `state` draws, and moves it on.
fn below(state: &mut u64, bound: usize) -> usize {
    usize::try_from(drawn(state) % u64::try_from(bound).unwrap()).unwrap()
}

/// Returns `count` threads.
pub(super) fn threads(count: usize) -> Threads {
    Threads::new(NonZeroUsize::new(count).unwrap())
}

/// Returns a tree of `count` files drawn from `seed`, with the parser that reads each and the reader of its projects' files.
///
/// Each file stands in one of three packages or at the top, a test file
/// among them now and then, and imports up to two modules of the tree,
/// or one that it does not hold; two files of one text hold one pair of
/// bytes. Beside them stand a project's file in a package, which states
/// the top as its root, a link to a file and one to a package, which are
/// read through, a link that leads outside, a nested tree, and a file
/// whose path is no text.
pub(super) fn drawn_tree(seed: u64, count: usize) -> (MemoryTree, MemoryParser, MemoryProjects) {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut tree = MemoryTree::new(Revision::Working);
    let mut parser = MemoryParser::new(blank());
    let mut paths = Vec::new();
    for file in 0..count {
        let folder = ["", "pkg0/", "pkg1/", "pkg2/", "tests/"][below(&mut state, 5)];
        let name = if folder == "tests/" {
            format!("test_{file}")
        } else {
            format!("m{file}")
        };
        paths.push(format!("{folder}{name}.py"));
    }
    for path in &paths {
        let mut text = String::new();
        let mut facts = blank();
        for _ in 0..below(&mut state, 3) {
            let other = paths.get(below(&mut state, paths.len() + 1));
            let module = other.map_or("nowhere.at_all".to_owned(), |other| {
                other.trim_end_matches(".py").replace('/', ".")
            });
            text.push_str("import ");
            text.push_str(&module);
            text.push('\n');
            facts.imports.extend(importing(&module).imports);
        }
        tree = tree.with_file(at(path.as_bytes()), text.clone()).unwrap();
        parser = parser.with(text.as_bytes(), facts);
    }
    if let Some(first) = paths.first() {
        tree = tree.with_link(at(b"alias.py"), first.clone()).unwrap();
    }
    let projects = MemoryProjects::new().with(
        b"[project]\n",
        Reading::Roots(vec![StatedRoot::itself(".")]),
    );
    let tree = tree
        .with_file(at(b"pkg1/pyproject.toml"), "[project]\n")
        .and_then(|tree| tree.with_link(at(b"mirror"), "pkg2"))
        .and_then(|tree| tree.with_link(at(b"venv"), "/opt/env"))
        .and_then(|tree| tree.with_nested(at(b"vendor/lib")))
        .and_then(|tree| tree.with_file(at(b"odd\xff.py"), "x = 1\n"))
        .unwrap();
    (tree, parser, projects)
}

/// A codebase read on several threads is the one that one thread reads, on every tree drawn.
///
/// Scenario: trees of 0, 1, 2, 7, 64 and 300 files, three of each size drawn from seeds of their own, each with a project's file, links read through and left out, a nested tree and a file whose path is no text, are read on one thread and then on 2 and 3.
///
/// Expected behavior:
/// - on each number of threads, each tree is read into the codebase that one thread reads: its files with their facts, in the same order, what it leaves out and its projects;
/// - and its profile is the one of the codebase that one thread reads.
#[test]
fn a_codebase_read_on_several_threads_is_the_one_that_one_thread_reads() {
    for count in [0, 1, 2, 7, 64, 300] {
        for seed in 0..3 {
            let (tree, parser, projects) = drawn_tree(seed, count);
            let one = read(&tree, &parser, &projects, Threads::ONE, NO_CACHE).unwrap();
            let profile = profile_of(&one, &[]).unwrap();
            for many in [2, 3] {
                let read = read(&tree, &parser, &projects, threads(many), NO_CACHE).unwrap();

                assert_eq!(read, one, "{count} files, seed {seed}, {many} threads");
                assert_eq!(profile_of(&read, &[]).unwrap(), profile);
            }
        }
    }
}

/// A tree that refuses the bytes of the files at some paths, and keeps the thread that each file's bytes were asked on; it stands where its tree stands, with its stamps.
pub(super) struct Refusing {
    /// The tree that answers.
    tree: MemoryTree,
    /// The paths whose bytes it refuses.
    refused: Vec<&'static str>,
    /// Each path whose bytes were asked, with the thread it was asked on.
    asked: Mutex<Vec<(String, ThreadId)>>,
}

impl Refusing {
    /// Returns `tree`, refusing the bytes of the files at `refused`.
    pub(super) fn of(tree: MemoryTree, refused: &[&'static str]) -> Self {
        Self {
            tree,
            refused: refused.to_vec(),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// Returns each path whose bytes were asked, in the order of the paths, and each thread that they were asked on, once.
    pub(super) fn asked(self) -> (Vec<String>, Vec<ThreadId>) {
        let mut asked = self.asked.into_inner().unwrap();
        asked.sort_by(|one, other| one.0.cmp(&other.0));
        let mut on: Vec<ThreadId> = Vec::new();
        for (_, thread) in &asked {
            if !on.contains(thread) {
                on.push(*thread);
            }
        }
        (asked.into_iter().map(|(path, _)| path).collect(), on)
    }
}

impl Tree for Refusing {
    fn revision(&self) -> Revision {
        self.tree.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        self.tree.entries()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.tree.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        let on = std::thread::current().id();
        self.asked.lock().unwrap().push((path.to_string(), on));
        if self.refused.contains(&path.to_string().as_str()) {
            return Err(TreeError::Unreadable {
                what: format!("The file `{path}`"),
                why: "it is locked".to_owned(),
            });
        }
        self.tree.bytes(path)
    }

    fn place(&self) -> Option<Place> {
        self.tree.place()
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.tree.stamp(path)
    }
}

/// Returns a tree that holds a file at each of `paths`, each saying nothing.
pub(super) fn plain(paths: &[&str]) -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working);
    for path in paths {
        tree = tree.with_file(at(path.as_bytes()), "x = 1\n").unwrap();
    }
    tree
}

/// Returns the refusal of the bytes of the file at `path`, as `Refusing` gives it.
fn locked(path: &str) -> NotRead {
    NotRead::Tree(TreeError::Unreadable {
        what: format!("The file `{path}`"),
        why: "it is locked".to_owned(),
    })
}

/// On any number of threads, a tree that refuses the bytes of several files refuses the codebase for the first of them in the order of the paths, a project's file among them.
///
/// Scenario: a tree holds `a.py`, `b.py`, `c/pyproject.toml`, `d.py` and `e.py`, and is read on 1, 2, 3 and 8 threads: first refusing the bytes of `d.py` and `b.py`, then those of `e.py` and `c/pyproject.toml`, then those of `d.py` and `c/pyproject.toml`.
///
/// Expected behavior:
/// - the first is refused for `b.py`, on each number of threads;
/// - the second for `c/pyproject.toml`, on each;
/// - the third for `c/pyproject.toml`, on each, though `d.py` was read ahead.
#[test]
fn a_tree_that_refuses_several_files_refuses_the_codebase_for_the_first_in_the_order_of_paths() {
    let paths = ["a.py", "b.py", "c/pyproject.toml", "d.py", "e.py"];
    let parser = MemoryParser::new(blank());
    let refused = |refused: &[&'static str], many: usize| {
        let tree = Refusing::of(plain(&paths), refused);
        read(
            &tree,
            &parser,
            &MemoryProjects::new(),
            threads(many),
            NO_CACHE,
        )
        .err()
    };

    for many in [1, 2, 3, 8] {
        assert_eq!(
            refused(&["d.py", "b.py"], many),
            Some(locked("b.py")),
            "{many}"
        );
        assert_eq!(
            refused(&["e.py", "c/pyproject.toml"], many),
            Some(locked("c/pyproject.toml"))
        );
        assert_eq!(
            refused(&["d.py", "c/pyproject.toml"], many),
            Some(locked("c/pyproject.toml"))
        );
    }
}

/// One thread reads every file's bytes on one reader, each once, and none on the thread that asked for the codebase.
///
/// Scenario: a tree of `a.py`, `b.py`, `c.py` and `d.py`, with the link `e.py` to `a.py`, is read on one thread.
///
/// Expected behavior:
/// - the bytes of `a.py`, `b.py`, `c.py` and `d.py` are asked, each once, and none by the link's path;
/// - each on one thread, which is not the thread that asked for the codebase.
#[test]
fn one_thread_reads_every_file_on_one_reader_each_once_and_none_on_the_thread_that_asked() {
    let tree = plain(&["a.py", "b.py", "c.py", "d.py"])
        .with_link(at(b"e.py"), "a.py")
        .unwrap();
    let tree = Refusing::of(tree, &[]);

    read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    let (asked, on) = tree.asked();
    assert_eq!(asked, ["a.py", "b.py", "c.py", "d.py"]);
    assert_eq!(on.len(), 1);
    assert!(!on.contains(&std::thread::current().id()));
}

/// Several threads read every file's bytes, each once, and none on the thread that asked for the codebase.
///
/// Scenario: a tree of `a.py`, `b.py`, `c.py` and `d.py`, with the link `e.py` to `a.py`, is read on 2 threads.
///
/// Expected behavior:
/// - the bytes of `a.py`, `b.py`, `c.py` and `d.py` are asked, each once, and none by the link's path;
/// - none on the thread that asked for the codebase;
/// - on 2 threads at most.
#[test]
fn several_threads_read_every_file_each_once_and_none_on_the_thread_that_asked() {
    let tree = plain(&["a.py", "b.py", "c.py", "d.py"])
        .with_link(at(b"e.py"), "a.py")
        .unwrap();
    let tree = Refusing::of(tree, &[]);

    read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        threads(2),
        NO_CACHE,
    )
    .unwrap();

    let (asked, on) = tree.asked();
    assert_eq!(asked, ["a.py", "b.py", "c.py", "d.py"]);
    assert!(!on.contains(&std::thread::current().id()));
    assert!(on.len() <= 2, "{} threads", on.len());
}

/// A codebase of one file is read on one reader, and not on the thread that asked for it, however many threads are asked for.
///
/// Scenario: a tree of the one file `a.py` is read on 8 threads.
///
/// Expected behavior:
/// - the bytes of `a.py` are asked once, on one thread, which is not the thread that asked for the codebase.
#[test]
fn a_codebase_of_one_file_is_read_on_one_reader_and_not_on_the_thread_that_asked_for_it() {
    let tree = Refusing::of(plain(&["a.py"]), &[]);

    read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        threads(8),
        NO_CACHE,
    )
    .unwrap();

    let (asked, on) = tree.asked();
    assert_eq!(asked, ["a.py"]);
    assert_eq!(on.len(), 1);
    assert!(!on.contains(&std::thread::current().id()));
}

/// The threads that a run reads with are the machine's, or fewer where the setting asks for fewer in digits, and one where the machine's are not known.
///
/// Scenario: the threads are asked on a machine of 8 threads with no setting, and with the settings `2`, `02`, `8`, `9`, `64`, `0`, an empty one, `+2`, ` 2`, `2x`, `-1`, `two` and a value that is no text; and on a machine whose threads are not known, with no setting and with `4`.
///
/// Expected behavior:
/// - with no setting, 8;
/// - with `2` and with `02`, 2; with `8`, `9` and `64`, 8;
/// - with `0`, an empty setting, `+2`, ` 2`, `2x`, `-1`, `two` and the value that is no text, 8;
/// - where the machine's threads are not known, 1, with no setting and with `4`.
#[test]
fn the_threads_are_the_machine_s_or_fewer_where_the_setting_asks_for_fewer() {
    use std::os::unix::ffi::OsStrExt as _;

    let eight = NonZeroUsize::new(8);
    let of = |asked: &str| Threads::of(eight, Some(OsStr::new(asked))).get();

    assert_eq!(Threads::of(eight, None).get(), 8);
    assert_eq!(
        [of("2"), of("02"), of("8"), of("9"), of("64")],
        [2, 2, 8, 8, 8]
    );
    let refused = ["0", "", "+2", " 2", "2x", "-1", "two"].map(of);
    assert_eq!(refused, [8; 7]);
    assert_eq!(
        Threads::of(eight, Some(OsStr::from_bytes(b"\xff"))).get(),
        8
    );
    assert_eq!(Threads::of(None, None).get(), 1);
    assert_eq!(Threads::of(None, Some(OsStr::new("4"))).get(), 1);
}
