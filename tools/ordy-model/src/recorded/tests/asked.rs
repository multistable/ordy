// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded answers of the files asked from the places, and of the trees whose fourth root stands in every place of an order: the model's reading under given roots held to each of them, the fold under given roots held equal to that reading on every recorded file, and the place of a root that holds nothing asked for shown to change no answer.

use super::super::{Policy, Recorded, families, folded, judge};
use super::{modelled, recording};

/// Returns the names of the families whose name opens with one of
/// `openings`, in the families' order.
fn named(openings: &[&str]) -> Vec<&'static str> {
    let names = families().into_iter().map(|(name, _)| name);
    let opens = |name: &&str| openings.iter().any(|opening| name.starts_with(opening));
    names.filter(opens).collect()
}

/// Returns, for the family `family`, each statement that the model's
/// reading under given roots puts at odds with its recorded answer, how
/// many statements were judged, and how many the family asks: for each
/// of its trees, one for each order of its roots and each file asked.
fn held(family: &str) -> (Vec<String>, usize, usize) {
    let recording = recording(family);
    let asked = |recorded: &Recorded| recorded.tree.orders().len() * recorded.tree.asked.len();
    let statements = recording.trees.iter().map(asked).sum();
    let judged = judge(&recording, modelled);
    (judged.odds, judged.judged, statements)
}

/// Returns, for the family `family`, each statement of which the fold
/// under the roots given in an order is not what the model reads under
/// those roots, in one line, and how many statements were compared.
fn folded_apart(family: &str) -> (Vec<String>, usize) {
    let mut apart = Vec::new();
    let mut compared = 0_usize;
    for recorded in &recording(family).trees {
        let tree = &recorded.tree;
        for order in tree.orders() {
            let read = modelled(tree, &order);
            for file in &tree.asked {
                compared += 1;
                let fold = folded(recorded, file, &Policy::Given(order.clone()));
                let fold = fold.map(|fold| fold.gives);
                if fold.as_ref() != read.get(file) {
                    let spelled = tree.spelled(&order);
                    apart.push(format!("{} {file} on {spelled}: {fold:?}", tree.name));
                }
            }
        }
    }
    (apart, compared)
}

/// Returns, over the families `families`, each statement that the
/// model's reading under given roots puts at odds with its recorded
/// answer, how many statements were judged, and how many the families
/// ask.
fn held_to(families: &[&str]) -> (Vec<String>, usize, usize) {
    let (mut odds, mut judged, mut statements) = (Vec::new(), 0, 0);
    for family in families {
        let (of_family, judged_of_it, asked) = held(family);
        odds.extend(of_family);
        judged += judged_of_it;
        statements += asked;
    }
    (odds, judged, statements)
}

/// Returns, over the families `families`, each statement of which the
/// fold under given roots is not what the model reads, and how many
/// statements were compared.
fn apart(families: &[&str]) -> (Vec<String>, usize) {
    let (mut lines, mut compared) = (Vec::new(), 0);
    for family in families {
        let (of_family, compared_of_it) = folded_apart(family);
        lines.extend(of_family);
        compared += compared_of_it;
    }
    (lines, compared)
}

/// Under roots given in each order, the model reads each statement asked from the places of a first part, and each of the trees whose fourth root stands anywhere, as Python answered it.
///
/// Scenario: Two recorded files are read. One holds the 34 trees of the grid of a first part under the three places alone, with each of seven statements from the top asked from a file at the top of each place. The other holds six trees of the grid, four of a first part and two of a part inside an outer package, whose fourth root is a root like the three, so that each is recorded on the 24 orders of four roots. For each tree and each order, the model reads the tree with its roots given in that order, and what it gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement asked from the places is at odds, and each is judged: 34 trees, six orders, 21 files;
/// - none of the trees whose fourth root stands anywhere, and each is judged: 53 files on 24 orders.
#[test]
fn the_model_reads_each_statement_asked_from_the_places_of_a_first_part_as_python_answered() {
    let from_the_places = held("own-first");
    let anywhere = held("anywhere");

    assert_eq!(from_the_places, (Vec::new(), 34 * 6 * 21, 34 * 6 * 21));
    assert_eq!(anywhere, (Vec::new(), 53 * 24, 53 * 24));
}

/// Under roots given in each order, the model reads each statement asked from the places of a part inside an outer package whose name one `__init__.py` bears at most as Python answered it.
///
/// Scenario: The four recorded files of the grid's trees of a part inside an outer package whose name no `__init__.py` bears, or one, asked from the places, are read: 110 trees under the three places alone. In each, a file at the top of each place asks each of three statements from the top, and inside the outer package each place's folder holds two files that ask `from . import sub`, one named `r.py` in all three places and one of a name of its own. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the 15 files asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the four files is at odds: a file named `r.py` that the order gives no module name writes the missing import of its dots, as Python raises for a file with no package;
/// - every statement is judged, 9,900 of them.
#[test]
fn the_model_reads_each_statement_asked_from_the_places_inside_a_package_of_one_init_at_most() {
    let held = held_to(&named(&["own-under-0", "own-under-1"]));

    assert_eq!(held, (Vec::new(), 110 * 6 * 15, 110 * 6 * 15));
}

/// Under roots given in each order, the model reads each statement asked from the places of a part inside an outer package whose name several `__init__.py` bear as Python answered it.
///
/// Scenario: The five recorded files of the grid's trees of a part inside an outer package whose name two `__init__.py` bear, or three, asked from the places, are read: 110 trees under the three places alone, each asked as the trees of one `__init__.py` are. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the 15 files asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the five files is at odds;
/// - every statement is judged, 9,900 of them.
#[test]
fn the_model_reads_each_statement_asked_from_the_places_inside_a_package_of_several_inits() {
    let held = held_to(&named(&["own-under-2", "own-under-3"]));

    assert_eq!(held, (Vec::new(), 110 * 6 * 15, 110 * 6 * 15));
}

/// Under given roots the fold of one order gives what the model reads of each statement of a first part, of a part inside an outer package of one `__init__.py` at most, and of the trees made by hand, each asked from a fourth root.
///
/// Scenario: Four recorded files are read: the trees of a first part and of a part inside an outer package whose name no `__init__.py` bears, or one, asked from a fourth root, and the trees made by hand. For each tree, each order of its roots and each file asked, the fold is taken with the roots given in that order, and held to what the model reads the file as giving under those roots, which the tests of `given.rs` hold to Python's answers and to the list of bounds.
///
/// Expected behavior:
/// - no statement is given otherwise by the fold than by the model: the same module name, certain and possible edges, external package and missing import, a statement that a bound names among them;
/// - every statement of the four files is compared: 1,806, 1,680, 3,600 and 146.
#[test]
fn under_given_roots_the_fold_gives_what_the_model_reads_from_a_fourth_root_and_by_hand() {
    let compared = apart(&["first", "under-0", "under-1", "hand"]);

    assert_eq!(compared, (Vec::new(), 1806 + 1680 + 3600 + 146));
}

/// Under given roots the fold of one order gives what the model reads of each statement of a part inside an outer package of several `__init__.py`, asked from a fourth root.
///
/// Scenario: Three recorded files are read: the trees of a part inside an outer package whose name two `__init__.py` bear, in two files, or three, asked from a fourth root. For each tree, each of the six orders and each of the eight files asked, the fold is taken with the roots given in that order, and held to what the model reads the file as giving under those roots.
///
/// Expected behavior:
/// - no statement is given otherwise by the fold than by the model;
/// - every statement of the three files is compared: 2,160, 1,440 and 1,680.
#[test]
fn under_given_roots_the_fold_gives_what_the_model_reads_from_a_fourth_root_of_several_inits() {
    let compared = apart(&["under-2-held", "under-2-bare", "under-3"]);

    assert_eq!(compared, (Vec::new(), 2160 + 1440 + 1680));
}

/// Under given roots the fold of one order gives what the model reads of each statement asked from the places of a first part, and of the trees whose fourth root stands anywhere.
///
/// Scenario: Two recorded files are read: the trees of a first part asked from the places, and the six trees whose fourth root stands in every place of an order. For each tree, each order of its roots and each file asked, the fold is taken with the roots given in that order, and held to what the model reads the file as giving under those roots.
///
/// Expected behavior:
/// - no statement is given otherwise by the fold than by the model;
/// - every statement of the two files is compared: 4,284 and 1,272.
#[test]
fn under_given_roots_the_fold_gives_what_the_model_reads_from_the_places_of_a_first_part() {
    let compared = apart(&["own-first", "anywhere"]);

    assert_eq!(compared, (Vec::new(), 4284 + 1272));
}

/// Under given roots the fold of one order gives what the model reads of each statement asked from the places inside an outer package of one `__init__.py` at most.
///
/// Scenario: The four recorded files of the trees of a part inside an outer package whose name no `__init__.py` bears, or one, asked from the places, are read. For each tree, each of the six orders and each of the 15 files asked, the fold is taken with the roots given in that order, and held to what the model reads the file as giving under those roots.
///
/// Expected behavior:
/// - no statement is given otherwise by the fold than by the model;
/// - every statement of the four files is compared, 9,900 of them.
#[test]
fn under_given_roots_the_fold_gives_what_the_model_reads_from_the_places_of_one_init_at_most() {
    let compared = apart(&named(&["own-under-0", "own-under-1"]));

    assert_eq!(compared, (Vec::new(), 9900));
}

/// Under given roots the fold of one order gives what the model reads of each statement asked from the places inside an outer package of several `__init__.py`.
///
/// Scenario: The five recorded files of the trees of a part inside an outer package whose name two `__init__.py` bear, or three, asked from the places, are read. For each tree, each of the six orders and each of the 15 files asked, the fold is taken with the roots given in that order, and held to what the model reads the file as giving under those roots.
///
/// Expected behavior:
/// - no statement is given otherwise by the fold than by the model;
/// - every statement of the five files is compared, 9,900 of them.
#[test]
fn under_given_roots_the_fold_gives_what_the_model_reads_from_the_places_of_several_inits() {
    let compared = apart(&named(&["own-under-2", "own-under-3"]));

    assert_eq!(compared, (Vec::new(), 9900));
}

/// Where a root that holds nothing asked for stands in the order changes no answer.
///
/// Scenario: The recorded file of the six trees whose fourth root stands in every place of an order is read: in each, the fourth root holds files that ask and nothing that is asked for, and no other root holds a file of their names. Each answer of each file asked, on each of the 24 orders, is held to the answers of the same file on the order that has the other three roots as they stand and the fourth root last; and each answer on an order that has the fourth root last is held to the answer that the grid's tree of the same files, recorded with that root last on every order, has on that order.
///
/// Expected behavior:
/// - on every order, each file's answers are those of the order that has the fourth root moved last: 53 files on 24 orders;
/// - with the fourth root last, they are the answers of the grid's own tree: 53 files on six orders.
#[test]
fn where_a_root_that_holds_nothing_asked_for_stands_changes_no_answer() {
    let grid = [
        recording("first"),
        recording("under-1"),
        recording("under-2-held"),
    ];
    let grid: Vec<&Recorded> = grid.iter().flat_map(|recording| &recording.trees).collect();
    let (mut moved, mut last) = (0, 0);
    for recorded in &recording("anywhere").trees {
        let tree = &recorded.tree;
        let name = tree.name.strip_prefix("anywhere-").unwrap();
        let of_the_grid = grid.iter().find(|one| one.tree.name == name).unwrap();
        for (question, asked) in recorded.questions.iter().zip(&of_the_grid.questions) {
            let answers = |order: &[String]| -> Vec<_> {
                let on_order = question.answers.iter().filter(|(of, _)| of == order);
                on_order.map(|(_, answer)| answer).collect()
            };
            for order in tree.orders() {
                let mut with_it_last: Vec<String> = order.clone();
                with_it_last.retain(|root| root != "d");
                with_it_last.push("d".to_owned());

                assert_eq!(answers(&order), answers(&with_it_last), "{name} {order:?}");
                moved += 1;
                if order == with_it_last {
                    let recorded_so = asked.answers.iter().filter(|(of, _)| *of == order);
                    let recorded_so: Vec<_> = recorded_so.map(|(_, answer)| answer).collect();

                    assert_eq!(question.file, asked.file);
                    assert_eq!(answers(&order), recorded_so, "{name} {order:?}");
                    last += 1;
                }
            }
        }
    }
    assert_eq!((moved, last), (53 * 24, 53 * 6));
}
