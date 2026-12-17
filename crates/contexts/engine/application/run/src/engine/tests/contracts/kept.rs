// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check keeps for the next run, and takes from an earlier one: the graph of its packages apart from a whole reading's, the whole graph that a profile kept, the facts of the files that it does not read, and the facts that another working tree of the repository starts from (2.11 of `docs/spec/compat.md`).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use facts::{Extractor, Facts};
use ports::{MemoryCaches, MemoryParser, Parser, Place, Tree, TreePath};

use super::super::kept_graph::{Counted, Stamped, here, projects, tree};
use super::{FILES, Locked, engine, parser};
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside};

/// A graph that a check of its packages keeps is taken by the next check, never by a profile, and a check takes the graph that a profile keeps.
///
/// Scenario: the tree of `FILES`, standing at a place, with counted caches in memory that hold nothing, is checked twice, then asked its profile twice, then checked once more.
///
/// Expected behavior:
/// - the first check asks for the cache of the tree's facts, and the second asks for none: it takes the graph that the first kept;
/// - the first profile asks for it, and its profile is the one that a run with caches that hold nothing gives, the cycle of `src/tools/audit.py` and `src/tools/log.py`, files that the check did not read, among it; the second profile asks for none;
/// - the last check asks for none either: it takes the graph that the profile kept; and every check answers alike.
#[test]
fn a_check_takes_the_graph_that_a_profile_keeps_and_a_profile_never_takes_a_check_s() {
    let caches = Counted::default();
    let building = engine("", caches.clone());
    let asked = Asked::at("shop");

    let first = building.check(&asked, None).unwrap();
    let after_first = caches.asked();
    let second = building.check(&asked, None).unwrap();
    let after_second = caches.asked();
    let profile = building.profile(&asked).unwrap();
    let after_profile = caches.asked();
    let again = building.profile(&asked).unwrap();
    let after_again = caches.asked();
    let last = building.check(&asked, None).unwrap();

    assert_eq!(
        (
            after_first,
            after_second,
            after_profile,
            after_again,
            caches.asked()
        ),
        (1, 1, 2, 2, 2)
    );
    let fresh = engine("", MemoryCaches::new()).profile(&asked).unwrap();
    let cycles: Vec<&[String]> = profile
        .cycles()
        .iter()
        .map(crate::profile::Cycle::files)
        .collect();
    assert_eq!(cycles, [["src/tools/audit.py", "src/tools/log.py"]]);
    assert_eq!((&profile, &again), (&fresh, &fresh));
    assert_eq!((&second, &last), (&first, &first));
}

/// Reads as the in-memory parser that it holds, counting the files that it reads.
#[derive(Clone, Debug)]
struct Parsing {
    /// The parser that it reads as.
    parser: MemoryParser,
    /// How many files it read.
    parsed: Arc<AtomicUsize>,
}

impl Parsing {
    /// Returns how many files it read since it was last asked, and starts the count again.
    fn parsed(&self) -> usize {
        self.parsed.swap(0, Ordering::SeqCst)
    }
}

impl Parser for Parsing {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.parsed.fetch_add(1, Ordering::SeqCst);
        self.parser.facts(bytes)
    }

    fn extractor(&self) -> Extractor {
        self.parser.extractor()
    }

    fn stack(&self) -> usize {
        self.parser.stack()
    }
}

/// A check and a profile that alternate on one tree read the facts of no file whose bytes did not change since a run kept them: a check links anew the whole graph that a profile kept, and the profile after it takes it.
///
/// Scenario: the tree of `FILES`, standing at a place, with counted caches in memory that hold nothing, is asked its profile; then its `src/shop/price.py` is edited, and the tree is checked, asked its profile, and checked again.
///
/// Expected behavior:
/// - the first profile reads each of the eight Python files;
/// - the check reads one, the file edited, and asks for the cache of the tree's facts, linking the whole graph anew;
/// - the profile after it reads none and asks for nothing: it takes the graph that the check kept;
/// - the last check reads none and asks for nothing either;
/// - the profile and each check answer as a run of the edited tree with caches that hold nothing does.
#[test]
fn a_check_and_a_profile_that_alternate_read_no_file_whose_bytes_did_not_change() {
    let parsing = Parsing {
        parser: parser(),
        parsed: Arc::default(),
    };
    let caches = Counted::default();
    let edited: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(path, bytes)| match *path {
            "src/shop/price.py" => (*path, "import shop.basket\n"),
            _ => (*path, *bytes),
        })
        .collect();
    let over = |files: &[(&str, &str)], parser: Parsing, caches| {
        Building::new(Outside {
            trees: tree(files, &[], &[], Some(here())),
            parser,
            projects: projects(),
            caches,
            threads: Threads::ONE,
        })
    };
    let asked = Asked::at("shop");
    let _ = over(&FILES, parsing.clone(), caches.clone())
        .profile(&asked)
        .unwrap();
    let primed = (parsing.parsed(), caches.asked());
    let building = over(&edited, parsing.clone(), caches.clone());

    let first = building.check(&asked, None).unwrap();
    let after_first = (parsing.parsed(), caches.asked());
    let profile = building.profile(&asked).unwrap();
    let after_profile = (parsing.parsed(), caches.asked());
    let last = building.check(&asked, None).unwrap();
    let after_last = (parsing.parsed(), caches.asked());

    assert_eq!(primed, (8, 1));
    assert_eq!(
        (after_first, after_profile, after_last),
        ((1, 2), (0, 2), (0, 2))
    );
    let fresh = over(&edited, parsing.clone(), Counted::default());
    assert_eq!(profile, fresh.profile(&asked).unwrap());
    let checked = fresh.check(&asked, None).unwrap();
    assert_eq!((&first, &last), (&checked, &checked));
}

/// A check whose whole build is refused falls back to its packages, answers as a check of a cache that holds nothing does, and keeps the facts of the files that it does not read for the next run.
///
/// Scenario: the tree of `FILES`, standing at a place, with counted caches in memory that hold nothing, is asked its profile; then its `src/shop/price.py` is edited and its `tests/test_cart.py` given the stamp of a later change, and the tree is checked with the bytes of `tests/test_cart.py` refused; then the same tree, its bytes readable, is asked its profile.
///
/// Expected behavior:
/// - the check reads the file edited twice: in its whole build, which is refused at `tests/test_cart.py`, and again in the build of its packages, since a refused build keeps nothing;
/// - it answers as a check of the edited tree with caches that hold nothing;
/// - the profile reads one file, `tests/test_cart.py`, whose stamp changed, and none of `src/tools/log.py` and `src/tools/audit.py`, which the check did not read;
/// - the profile is the one that a run of the tree with caches that hold nothing gives.
#[test]
fn a_check_whose_whole_build_is_refused_falls_back_to_its_packages_and_keeps_what_it_does_not_read()
{
    let parsing = Parsing {
        parser: parser(),
        parsed: Arc::default(),
    };
    let caches = Counted::default();
    let edited: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(path, bytes)| match *path {
            "src/shop/price.py" => (*path, "import shop.basket\n"),
            _ => (*path, *bytes),
        })
        .collect();
    let mut touched = tree(&edited, &[], &[], Some(here()));
    let test = TreePath::new("tests/test_cart.py").unwrap();
    let mut later = touched.tree.stamp(&test).unwrap();
    later.modified += 1_000_000_000;
    touched.stamps.insert(test, later);
    let over = |tree: &Stamped, locked: &'static str, caches| {
        Building::new(Outside {
            trees: Locked {
                tree: tree.clone(),
                locked,
            },
            parser: parsing.clone(),
            projects: projects(),
            caches,
            threads: Threads::ONE,
        })
    };
    let asked = Asked::at("shop");
    let primed = tree(&FILES, &[], &[], Some(here()));
    let _ = over(&primed, "", caches.clone()).profile(&asked).unwrap();
    let _ = parsing.parsed();

    let checked = over(&touched, "tests/test_cart.py", caches.clone())
        .check(&asked, None)
        .unwrap();
    let after_check = parsing.parsed();
    let profile = over(&touched, "", caches.clone()).profile(&asked).unwrap();
    let after_profile = parsing.parsed();

    assert_eq!((after_check, after_profile), (2, 1));
    let fresh = over(&touched, "", Counted::default());
    assert_eq!(checked, fresh.check(&asked, None).unwrap());
    assert_eq!(profile, fresh.profile(&asked).unwrap());
}

/// A check in a new worktree of a repository leaves the facts that a whole reading kept for the next new worktree: what it writes, having read its packages alone, is not what a tree that no run wrote starts from while what the whole reading kept is kept.
///
/// Scenario: three worktrees of one repository, each holding the files of `FILES` at a place of its own, share counted caches in memory that hold nothing: the first is asked its profile, the second is checked, and the third is asked its profile.
///
/// Expected behavior:
/// - the first profile reads each of the eight Python files;
/// - the check reads none: it starts from the facts that the first kept, by their content ids;
/// - the third profile reads none either, though the check did not read `src/tools/log.py`, `src/tools/audit.py` and `tests/test_cart.py`;
/// - the check and the third profile answer as runs with caches that hold nothing do.
#[test]
fn a_check_in_a_new_worktree_leaves_a_whole_reading_s_facts_for_the_next_new_worktree() {
    let parsing = Parsing {
        parser: parser(),
        parsed: Arc::default(),
    };
    let caches = Counted::default();
    let worktree = |path: &str| {
        let place = Place {
            repository: PathBuf::from("/shop/.git"),
            tree: PathBuf::from(path),
        };
        tree(&FILES, &[], &[], Some(place))
    };
    let over = |tree: &Stamped, caches| {
        Building::new(Outside {
            trees: Locked {
                tree: tree.clone(),
                locked: "",
            },
            parser: parsing.clone(),
            projects: projects(),
            caches,
            threads: Threads::ONE,
        })
    };
    let asked = Asked::at("shop");
    let (first, second, third) = (worktree("/shop"), worktree("/w2"), worktree("/w3"));

    let _ = over(&first, caches.clone()).profile(&asked).unwrap();
    let after_first = parsing.parsed();
    let checked = over(&second, caches.clone()).check(&asked, None).unwrap();
    let after_check = parsing.parsed();
    let profile = over(&third, caches.clone()).profile(&asked).unwrap();
    let after_third = parsing.parsed();

    assert_eq!((after_first, after_check, after_third), (8, 0, 0));
    let fresh = over(&third, Counted::default());
    assert_eq!(checked, fresh.check(&asked, None).unwrap());
    assert_eq!(profile, fresh.profile(&asked).unwrap());
}

/// A check in a new worktree of a repository where only checks have run starts from the facts that the first check kept, and a whole reading after them reads only the files that no check read.
///
/// Scenario: three worktrees of one repository, each holding the files of `FILES` at a place of its own, share counted caches in memory that hold nothing: the first is checked, the second is checked, and the third is asked its profile.
///
/// Expected behavior:
/// - the first check reads the five Python files of its packages;
/// - the second check reads none: it starts from the facts that the first kept, by their content ids;
/// - the profile reads only `src/tools/log.py` and `tests/test_cart.py`, which no check read: `src/tools/audit.py`, which none read either, holds the bytes of `src/shop/basket.py`;
/// - the second check and the profile answer as runs with caches that hold nothing do.
#[test]
fn a_check_in_a_new_worktree_where_only_checks_have_run_starts_from_the_first_check_s_facts() {
    let parsing = Parsing {
        parser: parser(),
        parsed: Arc::default(),
    };
    let caches = Counted::default();
    let worktree = |path: &str| {
        let place = Place {
            repository: PathBuf::from("/shop/.git"),
            tree: PathBuf::from(path),
        };
        tree(&FILES, &[], &[], Some(place))
    };
    let over = |tree: &Stamped, caches| {
        Building::new(Outside {
            trees: Locked {
                tree: tree.clone(),
                locked: "",
            },
            parser: parsing.clone(),
            projects: projects(),
            caches,
            threads: Threads::ONE,
        })
    };
    let asked = Asked::at("shop");
    let (first, second, third) = (worktree("/shop"), worktree("/w2"), worktree("/w3"));

    let _ = over(&first, caches.clone()).check(&asked, None).unwrap();
    let after_first = parsing.parsed();
    let checked = over(&second, caches.clone()).check(&asked, None).unwrap();
    let after_second = parsing.parsed();
    let profile = over(&third, caches.clone()).profile(&asked).unwrap();
    let after_profile = parsing.parsed();

    assert_eq!((after_first, after_second, after_profile), (5, 0, 2));
    let fresh = over(&third, Counted::default());
    assert_eq!(checked, fresh.check(&asked, None).unwrap());
    assert_eq!(profile, fresh.profile(&asked).unwrap());
}
