// SPDX-License-Identifier: MIT OR Apache-2.0
//! The source of numbers is fixed by its seed, so that a case is the same on every machine.

use crate::laws::Random;

/// The source gives `SplitMix64`'s numbers for its seed.
///
/// Scenario: the first three numbers of the source of the seed 0 are asked, twice from two sources.
///
/// Expected behavior:
/// - they are `SplitMix64`'s first three of the seed 0: 16294208416658607535, 7960286522194355700 and 487617019471545679;
/// - two sources of one seed give the same numbers.
#[test]
fn the_source_gives_splitmix64_s_numbers_for_its_seed() {
    let (mut first, mut second) = (Random::new(0), Random::new(0));

    let numbers = [first.next(), first.next(), first.next()];

    assert_eq!(
        numbers,
        [
            16_294_208_416_658_607_535,
            7_960_286_522_194_355_700,
            487_617_019_471_545_679
        ]
    );
    assert_eq!([second.next(), second.next(), second.next()], numbers);
}

/// A number below a bound is below it, a bound of zero gives zero, and a shuffle keeps every item.
///
/// Scenario: from the source of the seed 1, a hundred numbers below 3 are asked, one below 0, one in zero times, and the list 0 to 9 is shuffled.
///
/// Expected behavior:
/// - every number below 3 is 0, 1 or 2, and each of the three comes at least once;
/// - below 0 gives 0, and one in zero times is never;
/// - the shuffled list holds 0 to 9, each once.
#[test]
fn a_number_below_a_bound_is_below_it_and_a_shuffle_keeps_every_item() {
    let mut random = Random::new(1);

    let numbers: Vec<usize> = (0..100).map(|_| random.below(3)).collect();
    let (none, never) = (random.below(0), random.one_in(0));
    let mut items: Vec<u8> = (0..10).collect();
    random.shuffle(&mut items);

    assert!(numbers.iter().all(|number| *number < 3));
    assert!((0..3).all(|number| numbers.contains(&number)));
    assert_eq!((none, never), (0, false));
    items.sort_unstable();
    assert_eq!(items, (0..10).collect::<Vec<u8>>());
}
