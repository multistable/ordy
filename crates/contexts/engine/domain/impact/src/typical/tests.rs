// SPDX-License-Identifier: MIT OR Apache-2.0
//! A typical change by hand: the quartiles of one, two, three, four and sixty counts; which commits are changes that count; the two counts of a change, by the edges that each follows; the bounds of the reading, with what each end says; and each count asked again without what a cut takes at its own point.

use graph::{Builder, Certainty, Cut, Graph, Head, Kind, Loads, Set, Snapshot};

use super::{AFFECTED, AT_IMPORT, Affected, Changes, Quartiles, Unknown, quartiles};

/// Returns the quartiles of `counts`, the least first.
fn told(counts: &[u64]) -> [u64; 3] {
    let Quartiles {
        lower,
        median,
        upper,
        ..
    } = quartiles(counts.to_vec());
    [lower, median, upper]
}

/// Returns the graph of `rates.py` and `tax.py`, and of `tests`, each of which imports `rates.py`.
fn kept(tests: &[&str]) -> Snapshot {
    frozen(built(tests))
}

/// Returns `builder`'s graph.
fn frozen(builder: Builder) -> Snapshot {
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the builder of the graph of [`kept`].
fn built(tests: &[&str]) -> Builder {
    let mut builder = Builder::default();
    builder.file("rates.py", Kind::Source);
    builder.file("tax.py", Kind::Source);
    for test in tests {
        builder.file(test, Kind::Test);
        let loads = (Certainty::Certain, Loads::AtImport);
        builder.edge(test, "rates.py", loads.0, loads.1, "import statement", None);
    }
    builder
}

/// Returns what `changes` say, the history cut.
fn cut(mut changes: Changes<'_, '_>) -> super::Typical {
    changes.cut();
    changes.typical()
}

/// Returns `paths` as the paths of a commit.
fn commit(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

/// Each quartile is the count at the rank of its quarter of the counts, rounded up, so the median of an even number is the lower of the two in the middle.
///
/// Scenario: the quartiles of one count, of two, of three and of four, each given out of order, and of the sixty counts 1 to 60, given from the most.
///
/// Expected behavior:
/// - of `7`, all three are `7`;
/// - of `9, 3`, they are `3`, `3` and `9`;
/// - of `5, 1, 3`, `1`, `3` and `5`;
/// - of `4, 2, 1, 3`, `1`, `2` and `3`;
/// - of 1 to 60, `15`, `30` and `45`: the 15th, the 30th and the 45th.
#[test]
fn each_quartile_is_the_count_at_the_rank_of_its_quarter_rounded_up() {
    let sixty: Vec<u64> = (1..=60).rev().collect();

    assert_eq!(told(&[7]), [7, 7, 7]);
    assert_eq!(told(&[9, 3]), [3, 3, 9]);
    assert_eq!(told(&[5, 1, 3]), [1, 3, 5]);
    assert_eq!(told(&[4, 2, 1, 3]), [1, 2, 3]);
    assert_eq!(told(&sixty), [15, 30, 45]);
}

/// A commit is a change that counts where the head holds one of its files as a source file, and a change counts the tests that can load any of its files.
///
/// Scenario: on the graph of `rates.py`, `tax.py` and `test_rates.py`, which imports `rates.py`, five commits are read: one of `rates.py`; one of `test_rates.py` alone; one of no file, as a commit that deletes alone gives; one of `README.md` and `gone.py`, which the head does not hold; and one of `tax.py` and `test_rates.py`.
///
/// Expected behavior:
/// - the first and the last are the changes, each affected by the one test, the last through the test itself;
/// - two changes are too few: the history whole, they say `few`, and cut, `cut`, each with the two changes and the one test.
#[test]
fn a_commit_is_a_change_where_the_head_holds_one_of_its_files_as_a_source_file() {
    let kept = kept(&["test_rates.py"]);
    let head: Graph<'_, Head> = Graph::of(&kept);
    let mut changes = Changes::new(&head);
    let read = [
        commit(&["rates.py"]),
        commit(&["test_rates.py"]),
        commit(&[]),
        commit(&["README.md", "gone.py"]),
        commit(&["tax.py", "test_rates.py"]),
    ];

    for paths in &read {
        assert!(changes.read(paths).is_continue());
    }

    assert_eq!(changes.affected(AFFECTED, &Cut::of([])), [1, 1]);
    let whole = changes.typical();
    assert_eq!(
        (whole.changes, whole.tests, whole.affect),
        (2, 1, Err(Unknown::Few))
    );
    let cut = cut(changes);
    assert_eq!(
        (cut.changes, cut.tests, cut.affect),
        (2, 1, Err(Unknown::Cut))
    );
}

/// A change can affect a test that loads one of its files only later, by an import inside a function, and that test is not among those that it can affect as soon as they load; one that may load it by a possible edge alone is in neither count, and one that imports it at import, certainly, is in both.
///
/// Scenario: on the graph of `rates.py`, `tax.py`, `fees.py` and `test_rates.py`, which imports `rates.py` at import, `tax.py` inside a function, and may import `fees.py` at import, twelve commits are read, of `tax.py`, `rates.py` and `fees.py` in turn.
///
/// Expected behavior:
/// - by the certain graph up to `loaded`, a change of `tax.py` or `rates.py` can affect the one test, and up to `at-import`, a change of `rates.py` alone; a change of `fees.py`, none in either;
/// - the twelve say `0`, `1` and `1`, adding up to `8`, and `0`, `0` and `1` as soon as they load, adding up to `4`.
#[test]
fn a_file_reached_only_later_is_in_the_first_count_alone_and_a_possible_one_in_neither() {
    let mut builder = built(&["test_rates.py"]);
    let (test, why) = ("test_rates.py", "import statement");
    let possibly = (Certainty::Possible, Loads::AtImport);
    builder.file("fees.py", Kind::Source);
    builder.edge(test, "tax.py", Certainty::Certain, Loads::Later, why, None);
    builder.edge(test, "fees.py", possibly.0, possibly.1, why, None);
    let kept = frozen(builder);
    let head: Graph<'_, Head> = Graph::of(&kept);
    let mut changes = Changes::new(&head);
    for path in ["tax.py", "rates.py", "fees.py"].repeat(4) {
        assert!(changes.read(&commit(&[path])).is_continue());
    }
    let at_import = [0, 1, 0].repeat(4);

    assert_eq!(
        changes.affected(AFFECTED, &Cut::of([])),
        [1, 1, 0].repeat(4)
    );
    assert_eq!(changes.affected(AT_IMPORT, &Cut::of([])), at_import);
    let (loaded, at_import) = (
        quartiles([0, 1, 1].repeat(4)),
        quartiles([0, 0, 1].repeat(4)),
    );
    assert_eq!((loaded.sum, at_import.sum), (8, 4));
    assert_eq!(changes.typical().affect, Ok(Affected { loaded, at_import }));
}

/// The reading breaks at the sixtieth change or at the thousandth commit, ten changes are told whether the history is cut or not, and a head with no test module says so first.
///
/// Scenario: on the graph with its test, sixty commits of `rates.py` are read; then, afresh, a thousand commits of no file; then ten commits of `tax.py`, the history cut after them, and nine; and on the graph with no test, twelve commits of `rates.py`.
///
/// Expected behavior:
/// - the sixtieth change breaks the reading, and the sixty say `1`, `1` and `1`, which add up to `60`;
/// - the thousandth commit breaks it, with no change, which is `few`;
/// - ten changes of a cut history say `0`, `0` and `0`, and nine say `cut`;
/// - twelve changes on a head with no test module say `no_tests`, with no test.
#[test]
fn the_reading_breaks_at_sixty_changes_or_a_thousand_commits() {
    let (tested, untested) = (kept(&["test_rates.py"]), kept(&[]));
    let (head, bare): (Graph<'_, Head>, Graph<'_, Head>) =
        (Graph::of(&tested), Graph::of(&untested));
    let read = |graph, paths: &[&str], times: usize| {
        let mut changes = Changes::new(graph);
        let broke: Vec<bool> = (0..times)
            .map(|_| changes.read(&commit(paths)).is_break())
            .collect();
        (changes, broke.iter().position(|broke| *broke))
    };
    let every = |count, sum| {
        let all = Quartiles {
            lower: count,
            median: count,
            upper: count,
            sum,
        };
        Ok(Affected {
            loaded: all,
            at_import: all,
        })
    };

    let (sixty, broke) = read(&head, &["rates.py"], 60);
    assert_eq!((broke, sixty.typical().affect), (Some(59), every(1, 60)));
    let (empty, broke) = read(&head, &[], 1_000);
    assert_eq!(
        (broke, empty.typical().affect),
        (Some(999), Err(Unknown::Few))
    );
    let (ten, nine) = (
        read(&head, &["tax.py"], 10).0,
        read(&head, &["tax.py"], 9).0,
    );
    assert_eq!(cut(ten).affect, every(0, 0));
    assert_eq!(cut(nine).affect, Err(Unknown::Cut));
    let bare = cut(read(&bare, &["rates.py"], 12).0);
    assert_eq!(
        (bare.changes, bare.tests, bare.affect),
        (12, 0, Err(Unknown::NoTests))
    );
}

/// A typical change without a cut asks each count again without what the cut takes at that count's own point: the first without a cut up to `loaded`, the second without one up to `at-import`.
///
/// Scenario: on the graph of `app/core`, with its `__init__.py`, `db.py` and `cache.py`, and of `tests/test_core.py`, which imports `app.core.db` at import and `app.core.cache` inside a function, each import loading `app/core/__init__.py` on its way at its own hop word, ten commits are read: the first adds every file, six change `__init__.py` and three `db.py`. The typical change is asked, and asked without `--cut tests --to app/core/db.py`.
///
/// Expected behavior:
/// - without the cut, each change affects the one test in both counts: `1`, `1` and `1`, adding up to `10`;
/// - with it, the first count keeps `__init__.py`, which the import inside a function still loads, and says `0`, `1` and `1`, adding up to `7`; the second loses it with `db.py`, and says `0`, `0` and `0`, adding up to `1`, the first commit's, through the test itself.
#[test]
fn a_cut_asks_each_count_again_without_what_it_takes_at_that_counts_point() {
    let (init, db, test) = (
        "app/core/__init__.py",
        "app/core/db.py",
        "tests/test_core.py",
    );
    let mut builder = Builder::default();
    for path in [init, db, "app/core/cache.py"] {
        builder.file(path, Kind::Source);
    }
    builder.file(test, Kind::Test);
    for (module, loads) in [(db, Loads::AtImport), ("app/core/cache.py", Loads::Later)] {
        builder.edge(
            test,
            module,
            Certainty::Certain,
            loads,
            "import statement",
            None,
        );
        builder.edge(
            test,
            init,
            Certainty::Certain,
            loads,
            "parent package",
            None,
        );
    }
    let snapshot = frozen(builder);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut changes = Changes::new(&graph);
    let _ = changes.read(&commit(&[init, db, "app/core/cache.py", test]));
    for path in [[init]; 6].iter().chain(&[[db]; 3]) {
        let _ = changes.read(&commit(path));
    }
    let set = |name: &str| {
        let files = graph
            .files()
            .filter(|file| graph.path(*file).is_some_and(|it| it.starts_with(name)));
        Set::of_files(files.collect::<Vec<_>>(), [])
    };
    let told = |typical: super::Typical| {
        let both = |Affected { loaded, at_import }: Affected| [loaded, at_import];
        let each = |told: Quartiles| [told.lower, told.median, told.upper, told.sum];
        typical.affect.map(|affected| both(affected).map(each))
    };

    let real = told(changes.typical());
    let assumed = told(changes.assumed(&set("tests"), &set(db)));

    assert_eq!(real, Ok([[1, 1, 1, 10]; 2]));
    assert_eq!(assumed, Ok([[0, 1, 1, 7], [0, 0, 0, 1]]));
}
