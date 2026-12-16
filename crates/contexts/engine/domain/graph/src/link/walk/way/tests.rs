// SPDX-License-Identifier: MIT OR Apache-2.0
//! Ways that are alike made one, held on drawn ways to what the files of the one way are said to be, read file by file (2.54 of `docs/spec/graph.md`).

use std::collections::BTreeSet;
use std::sync::Arc;

use fastrand::Rng;

use super::super::super::lookup::Path;
use super::super::super::order::{NOTHING, Orders};
use super::{Way, merged};

/// Returns a way that loads the files `every` on every order and `some` on some, alike with each other that this gives.
fn loading(every: &[usize], some: &[usize]) -> Way {
    Way {
        path: Path::nowhere(),
        part: None,
        lacks: None,
        open: true,
        passes: false,
        every: every.into(),
        some: some.into(),
        group: NOTHING,
    }
}

/// Returns the files that `way` is said to load: those on every order, each as many times as it loads it, and those on some.
fn files(way: &Way) -> (Arc<[usize]>, Arc<[usize]>) {
    (way.every.files().into(), Arc::clone(&way.some))
}

/// Ways that are alike are one way, which loads a file on every order as many times as the fewest of them, and on some where one of them does, or loads it once more.
///
/// Scenario: 500 times, two to four ways that are alike are drawn from the seeds 0 to 499, each with none to nine loads on every order, of three files, and none to two of the files loaded on some. They are made one by one visit of each file, and beside it each of the three files is counted in each way: the judge, which goes over every way once for each file.
///
/// Expected behavior:
/// - the ways are one, and its files are the judge's: on every order each file the fewest times that a way loads it; and on some, once, each file that a way loads on some or more often than the fewest;
/// - the draws hold at least 200 in which a file that every way loads is loaded oftener by one of them, and 100 in which such a file is loaded by every way at least twice.
#[test]
fn ways_that_are_alike_are_one_way_of_the_files_that_each_loads_and_those_that_some_load() {
    let mut census = [0_usize; 2];
    for seed in 0..500 {
        let mut rng = Rng::with_seed(seed);
        let drawn = |rng: &mut Rng, most: usize| {
            let mut files: Vec<usize> = (0..rng.usize(0..=most)).map(|_| rng.usize(0..3)).collect();
            files.sort_unstable();
            files
        };
        let mut ways = Vec::new();
        for _ in 0..rng.usize(2..=4) {
            let every = drawn(&mut rng, 9);
            let mut some = drawn(&mut rng, 2);
            some.dedup();
            ways.push(loading(&every, &some));
        }
        let mut orders = Orders::of(Vec::new());

        let one = merged(ways.clone(), &mut orders);

        let (mut every, mut some) = (Vec::new(), BTreeSet::new());
        let (mut oftener, mut twice) = (false, false);
        for file in 0..3 {
            let times = |way: &Way| way.every.files().iter().filter(|met| **met == file).count();
            let least = ways.iter().map(times).min().unwrap();
            let most = ways.iter().map(times).max().unwrap();
            every.extend(std::iter::repeat_n(file, least));
            let on_some = ways.iter().any(|way| way.some.contains(&file));
            some.extend((on_some || most > least).then_some(file));
            oftener |= least > 0 && most > least;
            twice |= least > 1;
        }
        let expected = (Arc::from(every), some.into_iter().collect());
        let found: Vec<_> = one.iter().map(files).collect();
        assert_eq!(found, [expected], "seed {seed}");
        census[0] += usize::from(oftener);
        census[1] += usize::from(twice);
    }
    assert!(census[0] >= 200 && census[1] >= 100, "{census:?}");
}
