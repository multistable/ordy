// SPDX-License-Identifier: MIT OR Apache-2.0
//! The readers that the files are read on: asked of the system once, as many as the run reads with, each with the stack that the parser states, and read on by every step and every build of an engine; one where the system refuses one of them, and none, and no file read, where it refuses that too; and no file read on the thread that asks. The pieces of linking and of the compatible reading run on the same readers, as many at once as they are, in their order.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

use facts::{Extractor, Facts};
use graph::Spread;
use ports::{MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, Parser, TreePath};

use super::threads::{Refusing, plain, threads};
use super::{NO_CACHE, blank};
use crate::build::facts::{Read, ahead};
use crate::build::{Readers, Threads};
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::question::Unasked;

/// How much of its stack a frame of [`spends`] holds: 16 KiB.
const FRAME: usize = 16 << 10;

/// What a reading of [`Deep`] leaves of the stack that it states: 512 KiB,
/// for the frames of the thread and of the reading around it.
const SPARED: usize = 512 << 10;

/// Returns 0, once it has held `frames` frames of [`FRAME`] bytes, one
/// above the other, on the stack of the thread it runs on.
fn spends(frames: usize) -> usize {
    let held = [0_u8; FRAME];
    let held = std::hint::black_box(&held);
    if frames == 0 {
        return usize::from(held[0]);
    }
    spends(frames - 1) + usize::from(held[FRAME - 1])
}

/// The thread that each file was read on, in the order of the readings.
type On = Arc<Mutex<Vec<ThreadId>>>;

/// Reads as the in-memory parser that it holds, after spending all of the
/// stack that it states but [`SPARED`], and keeps the thread that it read
/// each file on.
struct Deep {
    /// The parser that it reads as.
    parser: MemoryParser,
    /// The thread that each file was read on.
    on: On,
}

impl Deep {
    /// Returns the parser that reads as the in-memory one and states
    /// `stack`, with where it keeps the threads that it reads on.
    fn stating(stack: usize) -> (Self, On) {
        let on = On::default();
        let parser = MemoryParser::new(blank()).with_stack(stack);
        (
            Self {
                parser,
                on: Arc::clone(&on),
            },
            on,
        )
    }
}

impl Parser for Deep {
    fn facts(&self, bytes: &[u8]) -> Facts {
        std::hint::black_box(spends((self.parser.stack() - SPARED) / FRAME));
        self.on.lock().unwrap().push(std::thread::current().id());
        self.parser.facts(bytes)
    }

    fn extractor(&self) -> Extractor {
        self.parser.extractor()
    }

    fn stack(&self) -> usize {
        self.parser.stack()
    }
}

/// Reads as the in-memory parser that it holds, and keeps, for each file, how many threads the pool that read it holds.
struct Pooled {
    /// The parser that it reads as.
    parser: MemoryParser,
    /// How many threads the pool that read each file holds, in the order of the readings.
    sizes: Arc<Mutex<Vec<usize>>>,
}

impl Parser for Pooled {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.sizes
            .lock()
            .unwrap()
            .push(rayon::current_num_threads());
        self.parser.facts(bytes)
    }

    fn extractor(&self) -> Extractor {
        self.parser.extractor()
    }

    fn stack(&self) -> usize {
        self.parser.stack()
    }
}

/// Returns how many files were read, and each thread that one was read on, once.
fn readings(on: &On) -> (usize, HashSet<ThreadId>) {
    let on = on.lock().unwrap();
    (on.len(), on.iter().copied().collect())
}

/// Returns the paths `0.py`, `1.py` and on, `count` of them.
fn named(count: usize) -> Vec<String> {
    (0..count).map(|file| format!("{file}.py")).collect()
}

/// Returns the paths of `names`.
fn paths(names: &[String]) -> Vec<TreePath> {
    names
        .iter()
        .map(|name| TreePath::new(name.as_str()).unwrap())
        .collect()
}

/// Returns the engine over a tree of `count` files at `/repository`, which stands at no place and so keeps no cache, read by `parser` on `threads`.
fn engine<P: Parser + Sync>(
    count: usize,
    parser: P,
    threads: Threads,
) -> Building<MemoryFolders, P, MemoryProjects, MemoryCaches> {
    let names = named(count);
    let tree = plain(&names.iter().map(String::as_str).collect::<Vec<_>>());
    Building::new(Outside {
        trees: MemoryFolders::new().with("/repository", tree),
        parser,
        projects: MemoryProjects::new(),
        caches: MemoryCaches::new(),
        threads,
    })
}

/// An engine's readers are as many as the threads that its outside gives.
///
/// Scenario: an engine over a tree of 8 files, which keeps no cache, is asked for the profile on 1, 3 and 7 threads, by a parser that keeps how many threads the pool that read each file holds.
///
/// Expected behavior:
/// - each is answered with a profile, all 8 files read;
/// - on 1 thread, every file is read on a pool of 1; on 3, of 3; on 7, of 7.
#[test]
fn an_engine_s_readers_are_as_many_as_the_threads_that_its_outside_gives() {
    for many in [1, 3, 7] {
        let sizes = Arc::new(Mutex::new(Vec::new()));
        let parser = Pooled {
            parser: MemoryParser::new(blank()),
            sizes: Arc::clone(&sizes),
        };
        let engine = engine(8, parser, threads(many));

        let profile = engine.profile(&Asked::at("/repository"));

        assert!(profile.is_ok(), "{many} threads");
        assert_eq!(*sizes.lock().unwrap(), [many; 8], "{many} threads");
    }
}

/// The system is asked for the readers once, as many as the run reads with, whatever the files and however many steps read on them, and every file is read as one thread reads it.
///
/// Scenario: readers of 4 and of 64 threads are made through a seam that counts the threads asked of the system and gives each; on each, trees of 6 and of 70 files are read ahead, one after the other, as two steps of a build.
///
/// Expected behavior:
/// - for the readers of 4, 4 threads are asked in all, and for those of 64, 64, whatever the files and the steps;
/// - on each, every file is read once in each step, and its facts are those that one thread reads.
#[test]
fn the_system_is_asked_for_the_readers_once_whatever_the_files_and_the_steps() {
    let parser = MemoryParser::new(blank());
    for many in [4, 64] {
        let counted = Mutex::new(0_usize);
        let readers = Readers::granted(threads(many), parser.stack(), &|_, _| {
            *counted.lock().unwrap() += 1;
            true
        });
        for count in [6, 70] {
            let names = named(count);
            let paths = paths(&names);
            let files: Vec<&TreePath> = paths.iter().collect();
            let plain = || plain(&names.iter().map(String::as_str).collect::<Vec<_>>());
            let alone = Readers::new(Threads::ONE, parser.stack());
            let one = ahead(
                &plain(),
                &parser,
                &files,
                &alone,
                NO_CACHE,
                &mut Read::new(),
            );
            let tree = Refusing::of(plain(), &[]);

            let read = ahead(&tree, &parser, &files, &readers, NO_CACHE, &mut Read::new());

            assert_eq!(read, one, "{count} files, {many} threads");
            let mut sorted = names.clone();
            sorted.sort();
            assert_eq!(tree.asked().0, sorted, "{count} files, {many} threads");
        }
        assert_eq!(counted.into_inner().unwrap(), many, "{many} threads");
    }
}

/// Where the system refuses one of the readers, one reader is asked and every file is read on it; where it refuses that one too, no reader is made.
///
/// Scenario: readers of 4 threads are asked through a seam that gives the first thread that a pool asks for and refuses every other, and then through one that refuses every thread; 8 files are read ahead on the readers made.
///
/// Expected behavior:
/// - with the first given, 3 threads are asked: two for the pool of 4, whose second is refused, and one for the pool of one that is made;
/// - every file is read once, on that one reader and never on the thread that asked, with the facts that one thread reads;
/// - with none given, 2 threads are asked, and no reader is made.
#[test]
fn where_the_system_refuses_a_reader_one_is_asked_and_where_it_refuses_that_none_is_made() {
    let names = named(8);
    let paths = paths(&names);
    let files: Vec<&TreePath> = paths.iter().collect();
    let parser = MemoryParser::new(blank());
    let plain = || plain(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let alone = Readers::new(Threads::ONE, parser.stack());
    let one = ahead(
        &plain(),
        &parser,
        &files,
        &alone,
        NO_CACHE,
        &mut Read::new(),
    );
    let counted = Mutex::new(0_usize);
    let tree = Refusing::of(plain(), &[]);

    let readers = Readers::granted(threads(4), parser.stack(), &|thread, _| {
        *counted.lock().unwrap() += 1;
        thread == 0
    });
    let read = ahead(&tree, &parser, &files, &readers, NO_CACHE, &mut Read::new());
    let refused = Mutex::new(0_usize);
    let none = Readers::granted(threads(4), parser.stack(), &|_, _| {
        *refused.lock().unwrap() += 1;
        false
    });

    assert_eq!(counted.into_inner().unwrap(), 3);
    assert_eq!(read, one);
    let (read_once, on) = tree.asked();
    assert_eq!(read_once, names);
    assert_eq!(on.len(), 1);
    assert!(!on.contains(&std::thread::current().id()));
    assert_eq!(refused.into_inner().unwrap(), 2);
    assert!(none.each(&files, &|_| ()).is_err());
}

/// An engine reads every file on readers with the stack that its parser states, on one thread as on several, and none on the thread that asks.
///
/// Scenario: an engine over a tree of 8 files, which keeps no cache, is asked for the profile by parsers that state 16 MiB and 24 MiB and spend all of it but 512 KiB on each file, on one thread and on 4; the thread that asks is the test's own, whose stack is smaller.
///
/// Expected behavior:
/// - each is answered with a profile, all 8 files read, none on the thread that asked: a reader given less than the parser states would stop the test;
/// - on one thread, every file is read on one reader; on 4, on 4 at most.
#[test]
fn an_engine_reads_on_readers_with_the_parser_s_stack_and_none_on_the_thread_that_asks() {
    let asked = std::thread::current().id();
    for stack in [16 << 20, 24 << 20] {
        for (many, most) in [(Threads::ONE, 1), (threads(4), 4)] {
            let (parser, on) = Deep::stating(stack);
            let engine = engine(8, parser, many);

            let profile = engine.profile(&Asked::at("/repository"));

            assert!(profile.is_ok(), "{stack} bytes, {most} threads");
            let (read, on) = readings(&on);
            assert_eq!(read, 8, "{stack} bytes, {most} threads");
            assert!(!on.contains(&asked), "{stack} bytes, {most} threads");
            assert!(
                !on.is_empty() && on.len() <= most,
                "{stack} bytes, {most} threads"
            );
        }
    }
}

/// An engine reads every build on the readers that its first build made.
///
/// Scenario: an engine over a tree of 8 files, which keeps no cache, so that each question reads every file again, is asked for the profile three times, on 2 threads, by a parser that keeps the thread that it read each file on.
///
/// Expected behavior:
/// - each is answered with a profile, each file read in each of the three builds, 24 readings;
/// - on 2 threads in all, none the thread that asked: no build makes threads of its own.
#[test]
fn an_engine_reads_every_build_on_the_readers_that_its_first_build_made() {
    let (parser, on) = Deep::stating(16 << 20);
    let engine = engine(8, parser, threads(2));
    let at = Asked::at("/repository");

    let answers = [
        engine.profile(&at),
        engine.profile(&at),
        engine.profile(&at),
    ];

    assert!(answers.iter().all(Result::is_ok));
    let (read, on) = readings(&on);
    assert_eq!(read, 24);
    assert!(on.len() <= 2 && !on.contains(&std::thread::current().id()));
}

/// Where the system gives no thread with the stack that the parser states, no file is read and the question is answered as unreadable.
///
/// Scenario: an engine over a tree of 8 files is asked for the profile by a parser that states 1 PiB of stack, which no system gives a thread, on 4 threads.
///
/// Expected behavior:
/// - the profile is refused as unreadable, for `/repository`, in words that say that the system gives no thread to read its files on;
/// - the parser read no file.
#[test]
fn where_the_system_gives_no_thread_of_the_parser_s_stack_the_question_is_unreadable() {
    let (parser, on) = Deep::stating(1 << 50);
    let engine = engine(8, parser, threads(4));

    let profile = engine.profile(&Asked::at("/repository"));

    let Err(Unasked::Unanswered(Unanswered::Unreadable { folder, why })) = profile else {
        panic!("not refused as unreadable: {profile:?}");
    };
    assert_eq!(folder, "/repository");
    assert!(
        why.starts_with("the system gives no thread to read its files on: "),
        "{why}"
    );
    assert_eq!(readings(&on).0, 0);
}

/// The pieces of a check run on the readers, each once, and give what each gave in their order; one piece runs on the thread that asks and makes no pool.
///
/// Scenario: readers of 4 threads, made through a seam that counts the threads asked of the system and gives each, run 300 pieces, each giving its number twice over with the thread that ran it; then readers of 4 that no step has made yet run one piece, and none.
///
/// Expected behavior:
/// - the 300 pieces give 0, 2, 4 and on to 598, in their order;
/// - they run on 4 threads at most, none the thread that asked, and 4 threads are asked of the system;
/// - the one piece gives its own and runs on the thread that asked, and no piece makes the readers' pool.
#[test]
fn the_pieces_of_a_check_run_on_the_readers_in_their_order() {
    let parser = MemoryParser::new(blank());
    let counted = Mutex::new(0_usize);
    let readers = Readers::granted(threads(4), parser.stack(), &|_, _| {
        *counted.lock().unwrap() += 1;
        true
    });
    let pieces: Vec<usize> = (0..300).collect();
    let later = Readers::new(threads(4), parser.stack());

    let ran = Spread::each(&readers, &pieces, &|piece| {
        (piece * 2, std::thread::current().id())
    });
    let alone = Spread::each(&later, &[7_usize], &|piece| {
        (*piece, std::thread::current().id())
    });
    let none = Spread::each(&later, &[] as &[usize], &|piece| *piece);

    let given: Vec<usize> = ran.iter().map(|(given, _)| *given).collect();
    assert_eq!(given, (0..300).map(|piece| piece * 2).collect::<Vec<_>>());
    let on: HashSet<ThreadId> = ran.iter().map(|(_, thread)| *thread).collect();
    assert!(on.len() <= 4);
    assert!(!on.contains(&std::thread::current().id()));
    assert_eq!(counted.into_inner().unwrap(), 4);
    assert_eq!(alone, [(7, std::thread::current().id())]);
    assert_eq!(none, Vec::<usize>::new());
    assert!(!later.asked());
}

/// Where the system gives no reader, the pieces of a check run in turn on the thread that asks, and give what they would on the readers.
///
/// Scenario: readers of 4 threads, made through a seam that refuses every thread, run 5 pieces, each giving its number twice over with the thread that ran it.
///
/// Expected behavior:
/// - the pieces give 0, 2, 4, 6 and 8, in their order, each on the thread that asked.
#[test]
fn where_the_system_gives_no_reader_the_pieces_of_a_check_run_in_turn() {
    let parser = MemoryParser::new(blank());
    let none = Readers::granted(threads(4), parser.stack(), &|_, _| false);
    let pieces: Vec<usize> = (0..5).collect();

    let ran = Spread::each(&none, &pieces, &|piece| {
        (piece * 2, std::thread::current().id())
    });

    let here = std::thread::current().id();
    assert_eq!(
        ran,
        (0..5).map(|piece| (piece * 2, here)).collect::<Vec<_>>()
    );
}

/// The readers say that they run as many pieces at once as they have threads, whether or not the system gave them, so that linking cuts the codebase into as many.
///
/// Scenario: readers of one thread, readers of four made by a system that gives every thread, and readers of four made by one that refuses every thread.
///
/// Expected behavior:
/// - they say that they run one, four and four pieces at once.
#[test]
fn the_readers_run_as_many_pieces_at_once_as_they_have_threads() {
    let parser = MemoryParser::new(blank());
    let one = Readers::new(Threads::ONE, parser.stack());
    let given = Readers::granted(threads(4), parser.stack(), &|_, _| true);
    let refused = Readers::granted(threads(4), parser.stack(), &|_, _| false);

    let widths = [&one, &given, &refused].map(Spread::width);

    assert_eq!(widths, [1, 4, 4]);
}
