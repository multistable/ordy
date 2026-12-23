// SPDX-License-Identifier: MIT OR Apache-2.0
//! The plain comparison of two trees, and what a caller makes of its
//! answer.

use super::given::{Put, files, path, tree};
use crate::tree::{Carried, Changes, MemoryTree, Moved, Revision, Tree};

/// Returns the move from `from` to `to` that carried its bytes as `carried` says.
fn moved(from: &str, to: &str, carried: Carried) -> Moved {
    Moved {
        from: path(from),
        to: path(to),
        carried,
    }
}

/// The plain comparison tells what was added, removed and changed.
///
/// Scenario: a base holds `kept.py`, `edited.py` and `gone.py`; the head holds `kept.py` with the same bytes, `edited.py` with other bytes, and `added.py`, whose bytes no file of the base has.
///
/// Expected behavior:
/// - `added.py` is added, `gone.py` removed and `edited.py` changed, and nothing is moved;
/// - the head compared with itself changed in nothing.
#[test]
fn the_plain_comparison_tells_what_was_added_removed_and_changed() {
    let base = files(&[
        ("kept.py", "kept"),
        ("edited.py", "one"),
        ("gone.py", "gone"),
    ]);
    let head = files(&[
        ("kept.py", "kept"),
        ("edited.py", "two"),
        ("added.py", "added"),
    ]);

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("added.py")],
            removed: vec![path("gone.py")],
            changed: vec![path("edited.py")],
            moved: Vec::new(),
        })
    );
    assert_eq!(head.changed_since(&head), Ok(Changes::default()));
}

/// The same bytes at another path are a move that carried them whole.
///
/// Scenario: a base holds `a/one.py` and `a/two.py` with the same bytes, and `z.py` with other bytes; the head holds those same bytes at `b/one.py` and `b/two.py`, and the bytes of `z.py` at no path, with `new.py` of bytes that the base has nowhere.
///
/// Expected behavior:
/// - the two files of the same bytes are moved in the order of their paths, `a/one.py` to `b/one.py` and `a/two.py` to `b/two.py`, each carried whole;
/// - `z.py` is removed and `new.py` added, and nothing is changed;
/// - with no move, the four paths of the moves are two removals and two additions beside those.
#[test]
fn the_same_bytes_at_another_path_are_a_move_that_carried_them_whole() {
    let base = files(&[("a/one.py", "same"), ("a/two.py", "same"), ("z.py", "left")]);
    let head = files(&[
        ("b/one.py", "same"),
        ("b/two.py", "same"),
        ("new.py", "arrived"),
    ]);

    let changes = head
        .changed_since(&base)
        .expect("two trees in memory are compared");

    assert_eq!(
        changes.moved,
        [
            moved("a/one.py", "b/one.py", Carried::Whole),
            moved("a/two.py", "b/two.py", Carried::Whole)
        ]
    );
    assert_eq!(
        (&changes.added, &changes.removed, &changes.changed),
        (&vec![path("new.py")], &vec![path("z.py")], &Vec::new())
    );
    assert_eq!(
        changes.with_no_move(),
        Changes {
            added: vec![path("b/one.py"), path("b/two.py"), path("new.py")],
            removed: vec![path("a/one.py"), path("a/two.py"), path("z.py")],
            changed: Vec::new(),
            moved: Vec::new(),
        }
    );
}

/// More files that left than arrived with the same bytes leave the rest removed.
///
/// Scenario: a base holds `a.py`, `b.py` and `c.py` with the same bytes; the head holds those bytes at `x.py` alone.
///
/// Expected behavior:
/// - `a.py`, the first path, is moved to `x.py`;
/// - `b.py` and `c.py` are removed, and nothing is added.
#[test]
fn more_files_that_left_than_arrived_leave_the_rest_removed() {
    let base = files(&[("a.py", "same"), ("b.py", "same"), ("c.py", "same")]);
    let head = files(&[("x.py", "same")]);

    let changes = head
        .changed_since(&base)
        .expect("two trees in memory are compared");

    assert_eq!(changes.moved, [moved("a.py", "x.py", Carried::Whole)]);
    assert_eq!(
        (changes.removed, changes.added),
        (vec![path("b.py"), path("c.py")], Vec::new())
    );
}

/// Files are paired by their bytes, whatever the order of their paths.
///
/// Scenario: the members are two pairs of trees, in each of which two files move and the paths and the bytes stand in opposite orders, on the side that the files left in the first pair and on the side that they reached in the second: `a.py` of `zz` and `b.py` of `aa` become `x.py` of `aa` and `y.py` of `zz`; and `a.py` of `aa` and `b.py` of `zz` become `x.py` of `zz` and `y.py` of `aa`.
///
/// Expected behavior:
/// - in each pair, `a.py` is moved to `y.py` and `b.py` to `x.py`, each carried whole, and nothing is added, removed or changed.
#[test]
fn files_are_paired_by_their_bytes_whatever_the_order_of_their_paths() {
    let pairs = [
        [
            ("a.py", "zz"),
            ("b.py", "aa"),
            ("x.py", "aa"),
            ("y.py", "zz"),
        ],
        [
            ("a.py", "aa"),
            ("b.py", "zz"),
            ("x.py", "zz"),
            ("y.py", "aa"),
        ],
    ];

    for [first, second, third, fourth] in pairs {
        let base = files(&[first, second]);
        let head = files(&[third, fourth]);

        let changes = head.changed_since(&base);

        assert_eq!(
            changes,
            Ok(Changes {
                moved: vec![
                    moved("a.py", "y.py", Carried::Whole),
                    moved("b.py", "x.py", Carried::Whole)
                ],
                ..Changes::default()
            }),
            "{first:?} {second:?}"
        );
    }
}

/// Files that arrived with lesser bytes than a file that left are added, and the file is still paired.
///
/// Scenario: a base holds `p.py` of the bytes `mm`; the head holds `x.py` of `aa` and `y.py` of `bb`, both of which sort before `mm`, and `z.py` of `mm`.
///
/// Expected behavior:
/// - `p.py` is moved to `z.py`, carried whole;
/// - `x.py` and `y.py` are added, and nothing is removed.
#[test]
fn files_that_arrived_with_lesser_bytes_than_one_that_left_are_added_and_it_is_still_paired() {
    let base = files(&[("p.py", "mm")]);
    let head = files(&[("x.py", "aa"), ("y.py", "bb"), ("z.py", "mm")]);

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("x.py"), path("y.py")],
            moved: vec![moved("p.py", "z.py", Carried::Whole)],
            ..Changes::default()
        })
    );
}

/// A file added with the bytes of one that stays is added: a copy is no move.
///
/// Scenario: a base holds `kept.py`; the head holds `kept.py` with the same bytes, and `copy.py` with those bytes too.
///
/// Expected behavior:
/// - `copy.py` is added, and nothing is moved, removed or changed.
#[test]
fn a_file_added_with_the_bytes_of_one_that_stays_is_added_and_no_move() {
    let base = files(&[("kept.py", "same")]);
    let head = files(&[("kept.py", "same"), ("copy.py", "same")]);

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("copy.py")],
            ..Changes::default()
        })
    );
}

/// An empty file removed here and another added there are a removal and an addition, and no move.
///
/// Scenario: a base holds an empty `a/__init__.py` and `a/mod.py` of one line; the head holds an empty `b/__init__.py` and that line at `b/mod.py`.
///
/// Expected behavior:
/// - `a/mod.py` is moved to `b/mod.py`, carried whole;
/// - `a/__init__.py` is removed and `b/__init__.py` added: an empty file never moves.
#[test]
fn an_empty_file_removed_here_and_another_added_there_are_no_move() {
    let base = files(&[("a/__init__.py", ""), ("a/mod.py", "x = 1\n")]);
    let head = files(&[("b/__init__.py", ""), ("b/mod.py", "x = 1\n")]);

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("b/__init__.py")],
            removed: vec![path("a/__init__.py")],
            changed: Vec::new(),
            moved: vec![moved("a/mod.py", "b/mod.py", Carried::Whole)],
        })
    );
}

/// A place where another thing stands, or whose link names another target, is changed; a link and a nested tree are added and removed, and never moved.
///
/// Scenario: a base holds a link `link` to `a.py`, a file `swap`, a nested tree `vendor`, a link `old` to `t`, and a nested tree `gone_tree`; the head holds `link` to `b.py`, a link `swap` to `a.py`, a file `vendor`, a link `new` to `t`, a nested tree `new_tree`, and a file `copy.txt` whose bytes are `t`, the text of the old link's target.
///
/// Expected behavior:
/// - `link`, `swap` and `vendor` are changed;
/// - `gone_tree` and `old` are removed, and `copy.txt`, `new` and `new_tree` added, with no move, though the two links state one target, the file holds its text, and a nested tree left as one arrived.
#[test]
fn a_place_where_another_thing_stands_is_changed_and_a_link_or_a_nested_tree_is_never_moved() {
    let base = tree(&[
        ("link", Put::Link("a.py")),
        ("swap", Put::File("a file")),
        ("vendor", Put::Nested),
        ("old", Put::Link("t")),
        ("gone_tree", Put::Nested),
    ]);
    let head = tree(&[
        ("link", Put::Link("b.py")),
        ("swap", Put::Link("a.py")),
        ("vendor", Put::File("a file")),
        ("new", Put::Link("t")),
        ("new_tree", Put::Nested),
        ("copy.txt", Put::File("t")),
    ]);

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("copy.txt"), path("new"), path("new_tree")],
            removed: vec![path("gone_tree"), path("old")],
            changed: vec![path("link"), path("swap"), path("vendor")],
            moved: Vec::new(),
        })
    );
}

/// A nested tree in which something moved is changed.
///
/// Scenario: a base holds the nested trees `kept`, `moved` and `gone`, each of which holds `one`; the head holds `kept` as it was, `moved` holding `two`, and `new` holding what `gone` held.
///
/// Expected behavior:
/// - `moved` is changed, `gone` removed and `new` added, with no move, and `kept` is not among the changes.
#[test]
fn a_nested_tree_in_which_something_moved_is_changed() {
    let holding = |put: [(&str, &str); 3]| {
        let empty = MemoryTree::new(Revision::Working);
        put.into_iter().try_fold(empty, |tree, (at, held)| {
            tree.with_nested_holding(path(at), held)
        })
    };
    let base = holding([("gone", "one"), ("kept", "one"), ("moved", "one")]);
    let base = base.expect("the base can hold them");
    let head = holding([("kept", "one"), ("moved", "two"), ("new", "one")]);
    let head = head.expect("the head can hold them");

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("new")],
            removed: vec![path("gone")],
            changed: vec![path("moved")],
            moved: Vec::new(),
        })
    );
}

/// A file that one tree alone holds as one that may be run is changed, though its bytes are the same.
///
/// Scenario: two trees hold `run.sh`, `kept.sh` and `plain.txt` with the same bytes; both say that `kept.sh` may be run, and the head alone says so of `run.sh`.
///
/// Expected behavior:
/// - `run.sh` is changed and nothing else is, whichever tree is the head;
/// - the base compared with itself changed in nothing.
#[test]
fn a_file_that_one_tree_alone_says_may_be_run_is_changed() {
    let files = files(&[("kept.sh", "one"), ("plain.txt", "one"), ("run.sh", "one")]);
    let base = files.with_executable(path("kept.sh"));
    let head = base.clone().with_executable(path("run.sh"));
    let only = Changes {
        changed: vec![path("run.sh")],
        ..Changes::default()
    };

    assert_eq!(head.changed_since(&base), Ok(only.clone()));
    assert_eq!(base.changed_since(&head), Ok(only));
    assert_eq!(base.changed_since(&base), Ok(Changes::default()));
}

/// With no guess, a move that carried its bytes whole stays, and a move told by likeness is a removal and an addition.
///
/// Scenario: changes that hold `x` added, `y` removed, a move from `a` to `b` that carried its bytes whole and a move from `c` to `d` told by likeness are asked for with no guess, and with no move.
///
/// Expected behavior:
/// - with no guess, the whole move stays, and `c` is removed and `d` added beside `y` and `x`, each list in the order of its paths;
/// - with no move, `a` and `c` are removed and `b` and `d` added beside them, and nothing is moved.
#[test]
fn with_no_guess_a_whole_move_stays_and_a_move_told_by_likeness_is_a_removal_and_an_addition() {
    let changes = Changes {
        added: vec![path("x")],
        removed: vec![path("y")],
        changed: Vec::new(),
        moved: vec![
            moved("a", "b", Carried::Whole),
            moved("c", "d", Carried::Alike),
        ],
    };

    let no_guess = changes.clone().with_no_guess();

    assert_eq!(
        no_guess,
        Changes {
            added: vec![path("d"), path("x")],
            removed: vec![path("c"), path("y")],
            changed: Vec::new(),
            moved: vec![moved("a", "b", Carried::Whole)],
        }
    );
    assert_eq!(
        changes.with_no_move(),
        Changes {
            added: vec![path("b"), path("d"), path("x")],
            removed: vec![path("a"), path("c"), path("y")],
            changed: Vec::new(),
            moved: Vec::new(),
        }
    );
}

/// Sorted changes hold each list in the order of its paths.
///
/// Scenario: changes whose four lists each hold two items, the later path first, are sorted.
///
/// Expected behavior:
/// - each of the four lists holds its two items with the earlier path first, the moves by the paths that they left.
#[test]
fn sorted_changes_hold_each_list_in_the_order_of_its_paths() {
    let changes = Changes {
        added: vec![path("b"), path("a")],
        removed: vec![path("d"), path("c")],
        changed: vec![path("f"), path("e")],
        moved: vec![
            moved("h", "i", Carried::Whole),
            moved("g", "j", Carried::Whole),
        ],
    };

    let sorted = changes.sorted();

    assert_eq!(
        sorted,
        Changes {
            added: vec![path("a"), path("b")],
            removed: vec![path("c"), path("d")],
            changed: vec![path("e"), path("f")],
            moved: vec![
                moved("g", "j", Carried::Whole),
                moved("h", "i", Carried::Whole),
            ],
        }
    );
}

/// Changes are empty only where each of their four lists is.
///
/// Scenario: the members are five changes: one with nothing in it, and four that each hold one item in one list, an addition, a removal, a change and a move.
///
/// Expected behavior:
/// - the first is empty, and none of the other four is.
#[test]
fn changes_are_empty_only_where_each_of_their_four_lists_is() {
    let one = || vec![path("a")];
    let cases = [
        (Changes::default(), true),
        (
            Changes {
                added: one(),
                ..Changes::default()
            },
            false,
        ),
        (
            Changes {
                removed: one(),
                ..Changes::default()
            },
            false,
        ),
        (
            Changes {
                changed: one(),
                ..Changes::default()
            },
            false,
        ),
        (
            Changes {
                moved: vec![moved("a", "b", Carried::Whole)],
                ..Changes::default()
            },
            false,
        ),
    ];

    for (changes, empty) in cases {
        assert_eq!(changes.is_empty(), empty, "{changes:?}");
    }
}
