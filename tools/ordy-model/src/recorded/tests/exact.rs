// SPDX-License-Identifier: MIT OR Apache-2.0
//! The model's reading where no root is given, held equal to the fold of Python's recorded answers with the own project first, statement by statement, on every recorded file, and on three trees of the fold's own tests whose like no recorded file holds.

use super::super::{Gives, Policy, Recorded, families, folded};
use super::fold::allowed::of_one_project;
use super::fold::counted::{OF_ONE_NAME, OF_TWO_NAMES, under_a_deeper_root};
use super::{gives, modelled_by_projects, recording};

/// Returns, over the families whose name opens with one of `openings`:
/// each statement on which the model's reading with no root given is not
/// what the fold with the own project first says that a reading must
/// give, said in one line, a statement that has no reading or no fold
/// among them; and how many statements were compared.
fn compared(openings: &[&str]) -> (Vec<String>, usize) {
    let (mut apart, mut statements) = (Vec::new(), 0);
    let names = families().into_iter().map(|(name, _)| name);
    for family in names.filter(|name| openings.iter().any(|opening| name.starts_with(opening))) {
        for recorded in &recording(family).trees {
            let tree = &recorded.tree;
            let gives = modelled_by_projects(tree);
            for file in &tree.asked {
                statements += 1;
                let fold = folded(recorded, file, &Policy::OwnFirst).map(|fold| fold.gives);
                let reading = gives.get(file);
                if fold.is_none() || fold.as_ref() != reading {
                    apart.push(format!(
                        "{family} {} {file}: the fold gives {fold:?}, and the model {reading:?}",
                        tree.name
                    ));
                }
            }
        }
    }
    (apart, statements)
}

/// Where no root is given, the model reads each statement asked from a fourth root, and each of the trees made by hand, exactly as the fold of Python's answers says.
///
/// Scenario: The recorded files whose trees are asked from a fourth root or made by hand are read. Each tree is read by the model with no root given, each of its projects rooted as the tree's description says, and what the model gives each file asked, its module name, its certain and its possible edges, its external packages and its missing imports, is compared with the fold of that file's recorded answers over the orders that are allowed with its own project first.
///
/// Expected behavior:
/// - the model gives each file asked exactly what the fold gives it, and each has its reading and its fold;
/// - every file asked of every tree is compared, 2,145 of them.
#[test]
fn where_no_root_is_given_the_model_reads_as_the_fold_says_from_a_fourth_root() {
    let (apart, statements) = compared(&["first", "under-", "hand"]);

    assert_eq!(apart, Vec::<String>::new());
    assert_eq!(statements, 301 + 1760 + 84);
}

/// Where no root is given, the model reads each statement asked from the places, and each of the trees whose fourth root stands anywhere, exactly as the fold of Python's answers says.
///
/// Scenario: The recorded files whose trees are asked from the places, or have their fourth root in every place of an order, are read. Each tree is read by the model with no root given, each root a project of its own, and what the model gives each file asked is compared with the fold of that file's recorded answers over the orders that are allowed with its own project first.
///
/// Expected behavior:
/// - the model gives each file asked exactly what the fold gives it, and each has its reading and its fold;
/// - every file asked of every tree is compared: 714 of a first part, 3,300 of a part inside an outer package, and 53 of the trees whose fourth root stands anywhere.
#[test]
fn where_no_root_is_given_the_model_reads_as_the_fold_says_from_the_places() {
    let (apart, statements) = compared(&["own-", "anywhere"]);

    assert_eq!(apart, Vec::<String>::new());
    assert_eq!(statements, 714 + 3300 + 53);
}

/// Returns, for the file `file` asked of the tree of `recorded`: what
/// the model reads with no root given, and what the fold of Python's
/// answers gives with the own project first.
fn both(recorded: &Recorded, file: &str) -> (Gives, Gives) {
    let model = modelled_by_projects(&recorded.tree).remove(file).unwrap();
    let python = folded(recorded, file, &Policy::OwnFirst).unwrap().gives;
    (model, python)
}

/// Where one project gives both roots that hold an `__init__.py` of a namespace package, the model keeps the importing file's own project first.
///
/// Scenario: One project gives two roots, `one/src` and then `one/lib`, and each holds a package `ns` whose `__init__.py` extends its path, the later root's with a module `y`; a second project holds a folder `ns` with a module `y` and no `__init__.py`. A file at the top of the second project asks `import ns.y`, and so does a file at the top of `one/src`. Two roots hold an `__init__.py` of `ns`, and one project alone gives them. The model reads the tree with no root given, and the fold is taken of what Python answered each file on each order of the three roots.
///
/// Expected behavior:
/// - for the second project's file, the earlier root's `__init__.py` and its own project's `y` are certain edges, and the `y` of the later root gets none;
/// - for the first project's file, the earlier root's `__init__.py` and the later root's `y` are certain edges, and the second project's `y` gets none;
/// - each is what the fold of Python's answers gives.
#[test]
fn the_model_keeps_the_own_project_first_where_one_project_gives_both_roots_that_hold_an_init() {
    let recorded = of_one_project();

    let (another, of_another) = both(&recorded, "two/u.py");
    let (its_own, of_its_own) = both(&recorded, "one/src/v.py");

    let own = gives("u", "one/src/ns/__init__.py two/ns/y.py", "", "", "");
    assert_eq!(another, own);
    let later = gives("v", "one/lib/ns/y.py one/src/ns/__init__.py", "", "", "");
    assert_eq!(its_own, later);
    assert_eq!((of_another, of_its_own), (another, its_own));
}

/// The model gives a file the one module name that the orders with its own project first give it, also where a statement of it is read with the projects in any order.
///
/// Scenario: The project `a` gives its own folder as its root, and the project `b` its own and then `a/sub`, a folder of `a`; each holds a package `ns` whose `__init__.py` extends its path; and `a/sub/m.py`, of the project `a`, asks `import ns`, beside a module `m` at the top of `a`. In a second tree a module `sub` stands at the top of `a` too, so that no order with `a` first gives the file by a name. The model reads each tree with no root given, and the fold is taken of what Python answered on each order of the three roots.
///
/// Expected behavior:
/// - in the first tree the file is `sub.m`, and each `__init__.py` is a possible edge, though the order that has `b` first gives the file as `m` too;
/// - in the second the file has no module name, and each `__init__.py` is a possible edge, though the order that has `b` first gives the file as `m`;
/// - each is what the fold of Python's answers gives.
#[test]
fn the_model_gives_a_file_the_one_name_that_the_orders_with_its_own_project_first_give_it() {
    let two_names = under_a_deeper_root(&[], &OF_TWO_NAMES);
    let one_name = under_a_deeper_root(&[("a/sub.py", "")], &OF_ONE_NAME);

    let (named, of_named) = both(&two_names, "a/sub/m.py");
    let (unnamed, of_unnamed) = both(&one_name, "a/sub/m.py");

    let inits = "a/ns/__init__.py b/ns/__init__.py";
    assert_eq!(named, gives("sub.m", "", inits, "", ""));
    assert_eq!(unnamed, gives("", "", inits, "", ""));
    assert_eq!((of_named, of_unnamed), (named, unnamed));
}
