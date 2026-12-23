// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree: its longest path, the leaves nearest to a name, and the next actions it offers.

use formats::NextAction;

use crate::Tree;
use crate::tree::stand_in;

/// The nearest leaves are at most three, the nearest first, and leaves equally near keep the order of the tree.
///
/// Scenario: a tree of five leaves, `check`, `why`, `reach`, `scope` and `chek`, is asked for the leaves nearest to `chec`.
///
/// Expected behavior:
/// - `check` and `chek` are each one character away, and come first, in the order of the tree;
/// - the third is `why`, three characters away;
/// - `reach` and `scope`, each four away, are not given: no fourth leaf is.
#[test]
fn the_nearest_leaves_are_at_most_three_nearest_first_and_ties_keep_the_tree_s_order() {
    let tree = stand_in(&["check", "why", "reach", "scope", "chek"]);

    assert_eq!(tree.nearest("chec"), ["check", "chek", "why"]);
}

/// The first words of a path, asked alone, give the leaves beneath them and no other, however near another is by spelling.
///
/// Scenario: a tree of the leaves `rule`, `rules migrate`, `ruler`, `rules freeze`, `rules list` and `rules show` is asked for the leaves nearest to `rules`; one of `reach`, `rules migrate` and `rules freeze`, for those nearest to `rules`, `rule` and `rules freez`.
///
/// Expected behavior:
/// - the first gives `rules migrate`, `rules freeze` and `rules list`, the first three beneath `rules` in the order of the tree, and neither `rule` nor `ruler`, each one character away;
/// - the second gives `rules migrate` and `rules freeze` alone for `rules`;
/// - `rule` is no whole word of a path, and `rules freez` opens none, so each is measured by spelling: `reach` is the nearest to the first and `rules freeze` to the second.
#[test]
fn the_first_words_of_a_path_give_the_leaves_beneath_them_and_no_other() {
    let many = [
        "rule",
        "rules migrate",
        "ruler",
        "rules freeze",
        "rules list",
        "rules show",
    ];
    let two = stand_in(&["reach", "rules migrate", "rules freeze"]);

    assert_eq!(
        stand_in(&many).nearest("rules"),
        ["rules migrate", "rules freeze", "rules list"]
    );
    assert_eq!(two.nearest("rules"), ["rules migrate", "rules freeze"]);
    assert_eq!(two.nearest("rule")[0], "reach");
    assert_eq!(two.nearest("rules freez")[0], "rules freeze");
}

/// A tree of one leaf gives that leaf as the nearest to any name.
///
/// Scenario: a tree whose one leaf is `describe` is asked for the leaves nearest to `nope`, and a tree with no leaf for the same.
///
/// Expected behavior:
/// - the one leaf is given, however far it is;
/// - the empty tree gives none.
#[test]
fn a_tree_of_one_leaf_gives_that_leaf_as_the_nearest_to_any_name() {
    assert_eq!(stand_in(&["describe"]).nearest("nope"), ["describe"]);
    assert_eq!(stand_in(&[]).nearest("nope"), Vec::<&str>::new());
}

/// The longest path of the tree is counted in words.
///
/// Scenario: a tree with the paths `graph` and `graph reach`, and a tree with no leaf, are asked for their longest path.
///
/// Expected behavior:
/// - the first gives `2`;
/// - the empty tree gives `1`, so that a command line's first word is still read as a path.
#[test]
fn the_longest_path_of_the_tree_is_counted_in_words() {
    assert_eq!(stand_in(&["graph", "graph reach"]).longest(), 2);
    assert_eq!(stand_in(&[]).longest(), 1);
}

/// The next actions of a refusal are made from the tree, and never from what was asked.
///
/// Scenario: a tree whose leaves are `describe` and `check` is asked for the next actions of a refusal of `chek; rm -r x`, and then for the next action that describes `check`.
///
/// Expected behavior:
/// - the actions describe `check`, then `describe`, the nearest first, and then list the tree;
/// - each command is the program's name, `describe` and a path of the tree, and holds no word of what was asked;
/// - the next action that describes `check` is the command `ordy describe check`, and says ``Describe `check`: its template, its parameters and its refusals.``.
#[test]
fn the_next_actions_of_a_refusal_are_made_from_the_tree_and_never_from_what_was_asked() {
    let tree = stand_in(&["describe", "check"]);

    assert_eq!(
        tree.near("chek; rm -r x"),
        [
            NextAction::new(
                "ordy describe check",
                "Describe `check`, the leaf nearest to what was asked."
            ),
            NextAction::new(
                "ordy describe describe",
                "Describe `describe`, the leaf nearest to what was asked."
            ),
            NextAction::new(
                "ordy describe",
                "List every leaf of the tree, and the options that every command takes."
            ),
        ]
    );
    assert_eq!(
        Tree::describing("check"),
        NextAction::new(
            "ordy describe check",
            "Describe `check`: its template, its parameters and its refusals."
        )
    );
}
