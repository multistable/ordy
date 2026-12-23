// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking in pieces held equal to linking in turn: a codebase drawn from a seed, its files read in pieces run backwards, gives the content that reading every file in turn gives, its snapshot's bytes and what is kept beside it.

use std::sync::atomic::{AtomicUsize, Ordering};

use std::num::NonZeroU32;

use facts::{Call, Callee, Facts, Place, Values};
use fastrand::Rng;
use ordy_graph::{Builder, Codebase, Declaring, Spread, link_ignoring, link_spread};

use super::relink::fuller;
use crate::written::{Written, in_projects, written};

/// Runs each piece on the thread that asks, the last piece first, and
/// counts the pieces that it ran and the most that it was given at once.
struct Backwards {
    /// How many pieces it says that it runs at once.
    width: usize,
    /// How many pieces it ran.
    ran: AtomicUsize,
    /// The most pieces that it was given at once.
    most: AtomicUsize,
}

impl Backwards {
    /// Returns a spread of `width`, nothing run yet.
    const fn of(width: usize) -> Self {
        Self {
            width,
            ran: AtomicUsize::new(0),
            most: AtomicUsize::new(0),
        }
    }
}

impl Spread for Backwards {
    fn width(&self) -> usize {
        self.width
    }

    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U> {
        self.ran.fetch_add(items.len(), Ordering::Relaxed);
        self.most.fetch_max(items.len(), Ordering::Relaxed);
        let mut given: Vec<U> = items.iter().rev().map(one).collect();
        given.reverse();
        given
    }
}

/// Returns whether the repository's own ignore rules ignore `path`, as
/// one hash of it says of one path in two.
fn ignored(path: &str) -> bool {
    path.bytes().fold(0_u8, u8::wrapping_add) % 2 == 0
}

/// Returns `files`, each third of them with a call more that imports a
/// module whose name it does not work out: an open value with no start.
fn unworked(mut files: Vec<(String, Facts)>) -> Vec<(String, Facts)> {
    let line = NonZeroU32::new(906).unwrap_or(NonZeroU32::MIN);
    let place = Place {
        line,
        column: NonZeroU32::MIN,
    };
    for (_, facts) in files.iter_mut().step_by(3) {
        facts.calls.push(Call {
            callee: Callee::ImportModule,
            called: None,
            start: None,
            value: Values::Open {
                prefix: String::new(),
                suffix: String::new(),
            },
            place,
            last: line,
            within: None,
        });
    }
    files
}

/// Returns what `builder` holds, frozen, and beside its content: the
/// snapshot's bytes or why it does not freeze, the statements counted, the
/// names that several files bear, the missing imports at an ignored path,
/// the names that each file asked, the declarations and the calls not
/// worked out; and how many calls not worked out it holds.
fn held(builder: Builder) -> (String, usize) {
    let unworked = builder.unresolved_calls().len();
    let beside = format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        builder.statements(),
        builder.borne(),
        builder.ignored(),
        builder.asks(),
        builder.declarations(),
        builder.unresolved_calls()
    );
    let frozen = builder
        .freeze()
        .map(|snapshot| snapshot.as_bytes().to_vec());
    (format!("{frozen:?} {beside}"), unworked)
}

/// Returns the codebase of `files` under the roots of `drawn`, linked by
/// `link`, and what it holds.
fn linked(
    drawn: &Written,
    files: &[(String, Facts)],
    link: &dyn Fn(&Codebase<'_>) -> Option<Builder>,
) -> Option<(String, usize)> {
    let found = drawn.found_to_link();
    let written = files.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: Written::kind(path),
        facts,
    });
    let codebase = Codebase {
        files: written.collect(),
        found: &found,
        lazy: drawn.lazy,
    };
    link(&codebase).map(held)
}

/// A codebase linked in pieces gives the content that linking each file in turn gives.
///
/// Scenario: 300 codebases are drawn from the seeds 0 to 299, the even seeds by `written`, under given roots, and the odd ones by `in_projects`, under the roots of several projects, each with conftests, test modules, strings, declarations and calls drawn from the seed, and one file in three with a call more whose module's name it does not work out; one path in two is said to be ignored. Each is linked in turn, and in pieces on spreads that say that they run 2, 3 and 7 at once, each of which runs its pieces on the thread that asks, the last piece first.
///
/// Expected behavior:
/// - each codebase linked in pieces freezes to the bytes that it froze to in turn, or is refused alike, and keeps beside it the same statement counts, names that several files bear, missing imports at an ignored path, names asked, declarations and calls not worked out;
/// - the spreads ran at least 10,000 pieces;
/// - the codebases linked in turn hold at least 500 calls not worked out.
#[test]
fn linking_in_pieces_gives_the_content_that_linking_in_turn_gives() {
    let (mut ran, mut unworked_calls) = (0, 0);
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let files = unworked(fuller(&drawn, &mut rng));
        let in_turn = linked(&drawn, &files, &|codebase| {
            link_ignoring(codebase, &ignored).ok()
        });

        for width in [2, 3, 7] {
            let spread = Backwards::of(width);
            let pieces = linked(&drawn, &files, &|codebase| {
                link_spread(codebase, (&ignored, &Declaring::default()), &spread).ok()
            });

            assert_eq!(pieces, in_turn, "seed {seed}, width {width}");
            ran += spread.ran.load(Ordering::Relaxed);
        }
        unworked_calls += in_turn.map_or(0, |(_, calls)| calls);
    }

    assert!(ran >= 10_000, "{ran} pieces ran");
    assert!(
        unworked_calls >= 500,
        "{unworked_calls} calls not worked out"
    );
}

/// Linking reads at most eight pieces at once, however wide the spread.
///
/// Scenario: 40 codebases drawn from the seeds 0 to 39, each with conftests, test modules, strings, declarations and calls, are linked in pieces on spreads that say that they run 4 and 18 at once, each of which notes the most pieces that it was given at once.
///
/// Expected behavior:
/// - the spread of 4 is given 4 pieces at once at most, and some codebase gives it 4;
/// - the spread of 18 is given 8 at most, and some codebase gives it 8.
#[test]
fn linking_reads_at_most_eight_pieces_at_once() {
    let (four, eighteen) = (Backwards::of(4), Backwards::of(18));
    for seed in 0..40 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let files = fuller(&drawn, &mut rng);
        for spread in [&four, &eighteen] {
            let _ = linked(&drawn, &files, &|codebase| {
                link_spread(codebase, (&ignored, &Declaring::default()), spread).ok()
            });
        }
    }

    let most = [&four, &eighteen].map(|spread| spread.most.load(Ordering::Relaxed));

    assert_eq!(most, [4, 8]);
}
