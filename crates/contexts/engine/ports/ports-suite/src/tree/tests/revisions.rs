// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies that the checks of a history's trees must find. Each history
//! holds the suite's base as the revision `r1` under the names `main` and
//! `v1`, and its head as `r2` under `next`.

use super::history::{Kept, Lie, MAIN_MADE, NEXT_MADE, planted};
use crate::tree::{
    Prepared, assert_dates, assert_gives, assert_is_cut, assert_knows_no, assert_names_one_revision,
};

/// A history that gives a tree for a name that it does not hold fails the check of a name that is not there.
///
/// Scenario: a whole history that answers a name that it does not hold with the tree under `main` is asked for `nope`.
///
/// Expected behavior:
/// - the check panics at the tree at `nope`.
#[test]
#[should_panic(expected = "the tree at nope")]
fn a_history_that_gives_a_tree_for_a_name_that_it_does_not_hold_fails_the_check() {
    assert_knows_no(&planted(Kept::Whole, Lie::GivesATree), "nope");
}

/// A whole history that refuses as a cut one fails the check of a name that is not there.
///
/// Scenario: a whole history that refuses a name that it does not hold as a cut history does is asked for `nope`.
///
/// Expected behavior:
/// - the check panics at the tree at `nope`: the refusal is not that of a whole history.
#[test]
#[should_panic(expected = "the tree at nope")]
fn a_whole_history_that_refuses_as_a_cut_one_fails_the_check_of_a_name_that_is_not_there() {
    assert_knows_no(&planted(Kept::Whole, Lie::CutThoughWhole), "nope");
}

/// A history whose trees of one revision say that they are the working tree fails the check of the ids.
///
/// Scenario: a history whose trees under `main` and `v1` each say that they are the working tree is held to the ids of `main` and `v1`, two names of one revision, and of `next`, a name of another.
///
/// Expected behavior:
/// - the check panics, saying that each tree is a fixed revision.
#[test]
#[should_panic(expected = "each tree is a fixed revision")]
fn a_history_whose_trees_of_one_revision_say_that_they_are_the_working_tree_fails_the_check_of_the_ids()
 {
    assert_names_one_revision(
        &planted(Kept::Whole, Lie::NamesSayWorking),
        &["main", "v1"],
        "next",
    );
}

/// A history whose tree of the other revision says that it is the working tree fails the check of the ids.
///
/// Scenario: a history whose tree under `next` says that it is the working tree is held to the ids of `main` and `v1`, two names of one revision, and of `next`, a name of another.
///
/// Expected behavior:
/// - the check panics, saying that each tree is a fixed revision.
#[test]
#[should_panic(expected = "each tree is a fixed revision")]
fn a_history_whose_tree_of_the_other_revision_says_that_it_is_the_working_tree_fails_the_check_of_the_ids()
 {
    assert_names_one_revision(
        &planted(Kept::Whole, Lie::OtherSaysWorking),
        &["main", "v1"],
        "next",
    );
}

/// One name of a revision is not held to one id.
///
/// Scenario: a history with no lie is held to the ids of `main` alone, one name of one revision, and of `next`.
///
/// Expected behavior:
/// - the check panics, saying that two names or more of one revision are asked.
#[test]
#[should_panic(expected = "two names or more of one revision are asked")]
fn one_name_of_a_revision_is_not_held_to_one_id() {
    assert_names_one_revision(&planted(Kept::Whole, Lie::None), &["main"], "next");
}

/// A history whose trees say the name asked as their id fails the check of the ids.
///
/// Scenario: a history whose trees each say the name that was asked as their id is held to the ids of `main` and `v1`, two names of one revision, and of `next`, a name of another.
///
/// Expected behavior:
/// - the check panics, saying that the names of one revision give one id.
#[test]
#[should_panic(expected = "the names of one revision give one id")]
fn a_history_whose_trees_say_the_name_asked_as_their_id_fails_the_check_of_the_ids() {
    assert_names_one_revision(
        &planted(Kept::Whole, Lie::IdIsTheName),
        &["main", "v1"],
        "next",
    );
}

/// A history whose trees all say one id fails the check of the ids.
///
/// Scenario: a history whose trees each say the id `one`, whatever their revision, is held to the ids of `main` and `v1`, two names of one revision, and of `next`, a name of another.
///
/// Expected behavior:
/// - the check panics, saying that a name of another revision gives another id.
#[test]
#[should_panic(expected = "a name of another revision gives another id")]
fn a_history_whose_trees_all_say_one_id_fails_the_check_of_the_ids() {
    assert_names_one_revision(
        &planted(Kept::Whole, Lie::OneIdForAll),
        &["main", "v1"],
        "next",
    );
}

/// A cut history that refuses as a whole one fails the check of a cut history.
///
/// Scenario: a cut history that refuses a name that it does not hold as a whole history does is held to what a cut history answers for `main`, which it holds, and for `main~5`, which it does not.
///
/// Expected behavior:
/// - the check panics at the tree at `main~5`: the refusal is not that of a cut history.
#[test]
#[should_panic(expected = "the tree at main~5")]
fn a_cut_history_that_refuses_as_a_whole_one_fails_the_check_of_a_cut_history() {
    assert_is_cut(&planted(Kept::Cut, Lie::WholeThoughCut), "main", "main~5");
}

/// A cut history that refuses a name that it holds fails the check of a cut history.
///
/// Scenario: a cut history that refuses every name as a cut history refuses one that it does not hold is held to what a cut history answers for `main`, which it holds, and for `main~5`, which it does not.
///
/// Expected behavior:
/// - the check panics, saying that a cut history gives a revision that it holds.
#[test]
#[should_panic(expected = "a cut history gives a revision that it holds")]
fn a_cut_history_that_refuses_a_name_that_it_holds_fails_the_check_of_a_cut_history() {
    assert_is_cut(
        &planted(Kept::Cut, Lie::RefusesWhatItHolds),
        "main",
        "main~5",
    );
}

/// A history that gives one revision's files under every name fails the check of what a name gives.
///
/// Scenario: a history that gives the files of `main` under every name, each under the id of the name's own revision, is held to give the suite's head under `next`.
///
/// Expected behavior:
/// - the check panics, saying that the entries are the prepared ones.
#[test]
#[should_panic(expected = "the entries are the prepared ones")]
fn a_history_that_gives_one_revision_s_files_under_every_name_fails_the_check_of_what_a_name_gives()
{
    assert_gives(
        &planted(Kept::Whole, Lie::FilesOfMain),
        "next",
        &Prepared::head(),
    );
}

/// A name that is not there fails the check of what a name gives.
///
/// Scenario: a history with no lie is held to give the suite's head under `nope`, which it does not hold.
///
/// Expected behavior:
/// - the check panics, saying that the tree at `nope` is given.
#[test]
#[should_panic(expected = "the tree at nope is given")]
fn a_name_that_is_not_there_fails_the_check_of_what_a_name_gives() {
    assert_gives(&planted(Kept::Whole, Lie::None), "nope", &Prepared::head());
}

/// A history whose names of one revision give other files fails the check of the ids.
///
/// Scenario: a history that gives the files of `next` under `v1`, under the id of `v1`'s own revision, is held to the ids of `main` and `v1`, two names of one revision, and of `next`.
///
/// Expected behavior:
/// - the check panics, saying that the names of one revision list the same entries.
#[test]
#[should_panic(expected = "the names of one revision list the same entries")]
fn a_history_whose_names_of_one_revision_give_other_files_fails_the_check_of_the_ids() {
    assert_names_one_revision(
        &planted(Kept::Whole, Lie::OneNameGivesOtherFiles),
        &["main", "v1"],
        "next",
    );
}

/// A history whose names of one revision give other bytes fails the check of the ids.
///
/// Scenario: a history that gives, under `v1`, the entries of its own revision with other bytes in `README.md` is held to the ids of `main` and `v1`, two names of one revision, and of `next`.
///
/// Expected behavior:
/// - the check panics, saying that the names of one revision give the same bytes.
#[test]
#[should_panic(expected = "the names of one revision give the same bytes")]
fn a_history_whose_names_of_one_revision_give_other_bytes_fails_the_check_of_the_ids() {
    assert_names_one_revision(
        &planted(Kept::Whole, Lie::OneNameGivesOtherBytes),
        &["main", "v1"],
        "next",
    );
}

/// An honest history says when each commit was made, by a name and by its id, and refuses a name that it does not hold.
///
/// Scenario: a whole history with no lie, whose commits under `main` and `next` were made an hour apart, is held to those times and to `nope`, which it does not hold.
///
/// Expected behavior:
/// - the check passes.
#[test]
fn an_honest_history_says_when_each_commit_was_made() {
    let dated = [("main", MAIN_MADE), ("next", NEXT_MADE)];
    assert_dates(&planted(Kept::Whole, Lie::None), &dated, "nope");
}

/// A history that says that every commit was made at the start of 1970 fails the check of when each was made.
///
/// Scenario: a history that answers when any commit that it holds was made with 0 is held to the times of `main` and `next`.
///
/// Expected behavior:
/// - the check panics at when `main` was made.
#[test]
#[should_panic(expected = "when main was made")]
fn a_history_that_dates_every_commit_at_zero_fails_the_check() {
    let dated = [("main", MAIN_MADE), ("next", NEXT_MADE)];
    assert_dates(&planted(Kept::Whole, Lie::MadeAtZero), &dated, "nope");
}
