// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks that every cache passes: what one run keeps is what the next
//! run of the place reads, and nothing else; each place, repository and
//! extractor is kept apart; and what several threads keep at once is all
//! kept. Each panics where the cache fails it, and its doc lists what it
//! checks, which a test that calls it lists as its outcomes.

use std::sync::Barrier;

use ports::{Cache, Caches, Stored};

use super::kept::{
    EXTRACTOR, OTHER_EXTRACTOR, file, gives, gives_nothing, keep_as_read, keep_made,
    keep_unstamped, opened, place, stamp,
};

/// How many threads keep at once.
const THREADS: u64 = 4;

/// How many files each thread keeps.
const EACH: u64 = 16;

/// Asserts that what one run keeps in `caches` is what the next run of the
/// place reads, and nothing else. It checks that:
///
/// - a place that no run wrote gives nothing;
/// - what a run keeps is not read back by that run;
/// - a run that kept something writes it;
/// - the next run reads each file kept with its stamp by that stamp and
///   by its content id;
/// - a file kept with no stamp is read by its content id alone;
/// - a stamp that differs from the one kept gives nothing;
/// - a stamp kept for another path gives nothing;
/// - a run that keeps what it read, as it read it, writes nothing;
/// - a run that keeps less writes, and the next run reads only what it
///   kept.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_for_the_next_run(caches: &impl Caches) {
    let (here, one, two, three) = (place("/one", "/one"), file(1), file(2), file(3));
    let first = opened(caches, &here, EXTRACTOR);
    assert!(
        [&one, &two, &three]
            .iter()
            .all(|file| gives_nothing(&first, file)),
        "a place that no run wrote gives nothing"
    );
    keep_made(&first, &one);
    keep_unstamped(&first, &two);
    assert!(
        gives_nothing(&first, &one),
        "what a run keeps is not read back by that run"
    );
    assert_eq!(
        first.write(),
        Stored::Written,
        "a run that kept something writes it"
    );
    let second = opened(caches, &here, EXTRACTOR);
    assert!(
        gives(&second, &one),
        "the next run reads a file kept with its stamp by that stamp and by its content id"
    );
    assert_eq!(
        (
            second.by_stamp(&two.path, &two.stamp),
            second.by_content(&two.content)
        ),
        (None, Some(two.facts.as_slice())),
        "a file kept with no stamp is read by its content id alone"
    );
    assert_eq!(
        second.by_stamp(&one.path, &stamp(1, 1)),
        None,
        "a stamp that differs from the one kept gives nothing"
    );
    assert_eq!(
        second.by_stamp(&three.path, &one.stamp),
        None,
        "a stamp kept for another path gives nothing"
    );
    assert!(
        gives_nothing(&second, &three),
        "a file never kept gives nothing"
    );
    keep_as_read(&second, &one);
    keep_unstamped(&second, &two);
    assert_eq!(
        second.write(),
        Stored::Unchanged,
        "a run that keeps what it read, as it read it, writes nothing"
    );
    let third = opened(caches, &here, EXTRACTOR);
    keep_as_read(&third, &one);
    assert_eq!(
        third.write(),
        Stored::Written,
        "a run that keeps less writes"
    );
    let fourth = opened(caches, &here, EXTRACTOR);
    assert!(
        gives(&fourth, &one) && fourth.by_content(&two.content).is_none(),
        "the next run reads only what the last run kept"
    );
}

/// Asserts that `caches` keeps each place, repository and extractor apart,
/// and starts a tree that no run wrote from its repository's newest. It
/// checks that:
///
/// - a tree of another repository reads nothing of what was kept;
/// - the same place read for another extractor reads nothing;
/// - another tree of the same repository, that no run wrote, reads the
///   facts by their content ids, and no stamp;
/// - once a second tree of the repository is written, a third tree reads
///   what the second kept, and not what the first kept alone;
/// - the first tree still reads what it kept.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_each_place_apart(caches: &impl Caches) {
    let (one, two, three) = (file(1), file(2), file(3));
    let first = place("/repository", "/repository");
    let kept = opened(caches, &first, EXTRACTOR);
    keep_made(&kept, &one);
    keep_made(&kept, &two);
    assert_eq!(kept.write(), Stored::Written, "the first tree is written");
    let foreign = opened(caches, &place("/elsewhere", "/repository"), EXTRACTOR);
    assert!(
        gives_nothing(&foreign, &one) && gives_nothing(&foreign, &two),
        "a tree of another repository reads nothing of what was kept"
    );
    let other = opened(caches, &first, OTHER_EXTRACTOR);
    assert!(
        gives_nothing(&other, &one),
        "the same place read for another extractor reads nothing"
    );
    let second = place("/repository", "/worktrees/second");
    let seeded = opened(caches, &second, EXTRACTOR);
    assert_eq!(
        (
            seeded.by_content(&one.content),
            seeded.by_stamp(&one.path, &one.stamp)
        ),
        (Some(one.facts.as_slice()), None),
        "a tree that no run wrote reads its repository's facts by content id, and no stamp"
    );
    keep_as_read(&seeded, &one);
    keep_made(&seeded, &three);
    assert_eq!(
        seeded.write(),
        Stored::Written,
        "the second tree is written"
    );
    let third = opened(caches, &place("/repository", "/worktrees/third"), EXTRACTOR);
    assert_eq!(
        (
            third.by_content(&three.content),
            third.by_content(&two.content)
        ),
        (Some(three.facts.as_slice()), None),
        "a third tree reads what the newest tree of the repository kept"
    );
    let again = opened(caches, &first, EXTRACTOR);
    assert!(
        gives(&again, &one) && gives(&again, &two),
        "the first tree still reads what it kept"
    );
}

/// Asserts that `caches` never starts a tree that no run wrote from what a
/// run that read a part of its tree's files wrote. It checks that:
///
/// - a first tree of the repository is written;
/// - a second, which no run wrote, keeps a file of its own alone and is
///   written as a part;
/// - a third, which no run wrote, reads the first tree's facts by their
///   content ids, and nothing that the second kept;
/// - the second still reads what it kept.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_starts_no_tree_from_a_part(caches: &impl Caches) {
    let (one, two, three) = (file(1), file(2), file(3));
    let first = opened(caches, &place("/parted", "/parted"), EXTRACTOR);
    keep_made(&first, &one);
    keep_made(&first, &two);
    assert_eq!(first.write(), Stored::Written, "the first tree is written");
    let part = place("/parted", "/worktrees/part");
    let second = opened(caches, &part, EXTRACTOR);
    keep_made(&second, &three);
    assert_eq!(
        second.write_part(),
        Stored::Written,
        "the second tree is written as a part"
    );
    let third = opened(caches, &place("/parted", "/worktrees/third"), EXTRACTOR);
    assert_eq!(
        (
            third.by_content(&one.content),
            third.by_content(&two.content),
            third.by_content(&three.content)
        ),
        (Some(one.facts.as_slice()), Some(two.facts.as_slice()), None),
        "a tree that no run wrote starts from the last tree written whole, never from a part"
    );
    let again = opened(caches, &part, EXTRACTOR);
    assert!(
        gives(&again, &three),
        "the second tree still reads what it kept"
    );
}

/// Asserts that what several threads keep at once in one cache of
/// `caches` is all kept. It checks that:
///
/// - the run that kept from several threads writes;
/// - the next run reads every file that each thread kept.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_from_threads<C: Caches>(caches: &C) {
    let here = place("/threads", "/threads");
    let cache = opened(caches, &here, EXTRACTOR);
    let barrier = Barrier::new(usize::try_from(THREADS).unwrap_or(1));
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let (cache, barrier) = (&cache, &barrier);
            scope.spawn(move || {
                barrier.wait();
                (0..EACH).for_each(|each| keep_made(cache, &file(thread * EACH + each)));
            });
        }
    });
    assert_eq!(
        cache.write(),
        Stored::Written,
        "the run that kept from several threads writes"
    );
    let next = opened(caches, &here, EXTRACTOR);
    let lost: Vec<u64> = (0..THREADS * EACH)
        .filter(|number| !gives(&next, &file(*number)))
        .collect();
    assert_eq!(
        lost,
        Vec::<u64>::new(),
        "the next run reads every file that each thread kept"
    );
}
