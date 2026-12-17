// SPDX-License-Identifier: MIT OR Apache-2.0
//! The model's reading under given roots held to each recorded answer (2.36 and 2.54 of `docs/spec/graph.md`), and the judge held to find, in a recorded answer and in a reading, each thing more and each thing less than the other gives, on an answer that a bound names as on one that none names.

use std::collections::BTreeSet;

use super::super::{
    Answer, BOUNDS, Bound, Differs, Fails, Given, Gives, Judged, States, Tree, expected, families,
    judge,
};
use super::{modelled, recording};
use crate::graph::Certainty;

/// Returns how many statements the family `family` asks: for each of its
/// trees, one for each order of its roots and each file asked.
fn statements(family: &str) -> usize {
    let families = families();
    let (_, trees) = families.iter().find(|(name, _)| *name == family).unwrap();
    let asked = |tree: &Tree| tree.orders().len() * tree.asked.len();
    trees.iter().map(asked).sum()
}

/// Returns what holding the model's reading to the recorded file of
/// `family` finds.
fn held(family: &str) -> Judged {
    judge(&recording(family), modelled)
}

/// Under roots given in each order, the model reads each statement asked of a first part as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a first part is read: 34 trees, the part `p` held in each of three places as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders of its three places, the model reads the tree with its roots given in that order, and what it gives each file asked is held to Python's answer: seven statements from the top in a file of a fourth root, and `from . import x` in a file inside each folder and each package.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as, or none; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of each file asked.
#[test]
fn the_model_reads_each_statement_of_a_first_part_as_python_answered_on_each_order() {
    let judged = held("first");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("first"));
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name no `__init__.py` bear as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a part inside an outer package whose name no `__init__.py` bear is read: 35 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in none of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of eight files.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_no_init_as_python_answered() {
    let judged = held("under-0");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("under-0"));
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name one `__init__.py` bears as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a part inside an outer package whose name one `__init__.py` bears is read: 75 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in one of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of eight files.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_one_init_as_python_answered() {
    let judged = held("under-1");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("under-1"));
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name two `__init__.py` bear as Python answered it.
///
/// Scenario: The two recorded files of the grid's trees of a part inside an outer package whose name two `__init__.py` bear are read: 75 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in two of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing; 45 in whose third place, the one with no `__init__.py`, `sub` is a package or a module, and 30 in which it is a folder or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the 45 trees is at odds, as the tests of the other families say it, and each is judged: for each tree, six orders of eight files;
/// - none of the 30 trees, and each is judged.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_two_inits_as_python_answered() {
    for family in ["under-2-held", "under-2-bare"] {
        let judged = held(family);

        assert_eq!(judged.odds, Vec::<String>::new(), "{family}");
        assert_eq!(judged.judged, statements(family), "{family}");
    }
}

/// Under roots given in each order, the model reads each statement asked of a part inside an outer package whose name three `__init__.py` bear as Python answered it.
///
/// Scenario: The recorded file of the grid's trees of a part inside an outer package whose name three `__init__.py` bear is read: 35 trees, each place holding a folder `ns`, with an `__init__.py` that extends its path in three of the three places, and `sub` inside it as a package that extends its path, a regular package, a module, a folder with no `__init__.py` or nothing. For each tree and each of the six orders, the model reads the tree with its roots given in that order, and what it gives each of the eight files asked, each of one statement from the top, is held to Python's answer.
///
/// Expected behavior:
/// - no statement is at odds: the file's module name is the name that Python ran it as; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of the family is judged: for each tree, six orders of eight files.
#[test]
fn the_model_reads_each_statement_of_a_part_inside_a_package_of_three_inits_as_python_answered() {
    let judged = held("under-3");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("under-3"));
}

/// Under roots given in each order, the model reads each statement of the trees made by hand as Python answered it, or exactly as the entry of the list of bounds that names it says.
///
/// Scenario: The recorded file of the trees made by hand is read: two roots of one project, a root that two projects give, a project inside a project, each level of a relative name, each form of statement, what an `__init__.py` makes, each place of an assignment to `__path__`, a part that a namespace package lacks inside a regular package and at the top, and an `__init__.py` that extends its path and makes a name. For each tree and each order of its roots, the model reads the tree with its roots given in that order, and what it gives each file asked is held to Python's answer and to the list of bounds.
///
/// Expected behavior:
/// - no statement is at odds: what the model gives is what Python's answer gives, or, for a statement that a bound names, that with each thing put in that the bound says the reading gives more, and each taken out that it says the reading gives less, and nothing else;
/// - every statement of the family is judged;
/// - every entry of the list of bounds is met by an answer of this family, and the list holds eight entries at most.
#[test]
fn the_model_reads_each_statement_of_the_trees_made_by_hand_as_python_answered_or_as_a_bound_says()
{
    let judged = held("hand");

    assert_eq!(judged.odds, Vec::<String>::new());
    assert_eq!(judged.judged, statements("hand"));
    assert_eq!(judged.met, (0..BOUNDS.len()).collect::<BTreeSet<usize>>());
    assert!(BOUNDS.len() <= 8, "{}", BOUNDS.len());
}

/// A recorded answer that a bound names, changed, is at odds with the reading that its bound described.
///
/// Scenario: The recorded file of the trees made by hand is changed, one way at a time, in the answer of a statement that the list of bounds names, on the first order of its tree, and the model's reading is held to it. Of `from w import c`, whose module Python never loaded, the answer is given `a/w/c.py` as loaded. Of `from s import c`, the module loaded is said to be `a/s/t.py`. Of `import p.__init__`, the answer is said to have raised `ModuleNotFoundError` for `p.__init__`. Of `import in_except.only`, the error is taken off and `b/in_except/only.py` is given as loaded. Of `import itself.only`, the package's file is said to be `a/plain/__init__.py`, another package's.
///
/// Expected behavior:
/// - the recorded file as committed puts no statement at odds;
/// - each change puts one statement at odds, the one whose answer changed, on that order.
#[test]
fn a_recorded_answer_that_a_bound_names_is_held_as_the_other_answers_are() {
    let changed = |tree: &str, file: &str, change: &dyn Fn(&mut Answer)| {
        let mut recording = recording("hand");
        let trees = &mut recording.trees;
        let recorded = trees.iter_mut().find(|one| one.tree.name == tree).unwrap();
        let questions = &mut recorded.questions;
        let question = questions.iter_mut().find(|one| one.file == file).unwrap();
        change(&mut question.answers[0].1);
        judge(&recording, modelled).odds
    };
    let path = |path: &str| Some(path.to_owned());

    let committed = held("hand").odds;
    let never_loaded = changed("what-an-init-makes", "d/u7.py", &|answer| {
        answer.loaded.push(path("a/w/c.py"));
    });
    let another_module = changed("what-an-init-makes", "d/u3.py", &|answer| {
        answer.loaded[1] = path("a/s/t.py");
    });
    let raised = changed("forms", "d/u16.py", &|answer| {
        answer.fails = Some(Fails::NoModule("p.__init__".to_owned()));
    });
    let found = changed("path-assigned", "d/u05.py", &|answer| {
        answer.fails = None;
        answer.loaded.push(path("b/in_except/only.py"));
    });
    let another_package = changed("path-assigned", "d/u10.py", &|answer| {
        answer.loaded[0] = path("a/plain/__init__.py");
    });

    assert_eq!(committed, Vec::<String>::new());
    for (odds, at) in [
        (never_loaded, "what-an-init-makes d/u7.py on a: "),
        (another_module, "what-an-init-makes d/u3.py on a: "),
        (raised, "forms d/u16.py on a: "),
        (found, "path-assigned d/u05.py on a>b: "),
        (another_package, "path-assigned d/u10.py on a>b: "),
    ] {
        assert_eq!(odds.len(), 1, "{at}{odds:?}");
        assert!(odds[0].starts_with(at), "{odds:?}");
    }
}

/// The judge finds a reading that gives one thing more or one thing less than Python's answer gives, or than its bound says.
///
/// Scenario: The recorded file of the trees made by hand is held to the model's reading changed for one file asked, one way at a time. In the tree of each form of statement, which no bound names save for its last file: `import mod` is given one more certain edge, to `a/p/m.py`; `import p.sub.n` loses its certain edge to `a/p/sub/__init__.py`; the edge of `from p import m` to `a/p/m.py` is given as possible and not certain; `from p import *` is given a missing import; `from p.zz import n` loses the one that it writes; `from mod import *` is given an external package; and `from zz import *` loses the one that it names. Of two statements that a bound names: `import p.__init__` loses its missing import, so that it gives what Python's answer gives; and `from p import c` in the tree of what an `__init__.py` makes is given a certain edge to `a/c.py` beside the possible edge that its bound states.
///
/// Expected behavior:
/// - the model's reading as it is puts no statement at odds;
/// - each change puts one statement at odds, the one of the file changed.
#[test]
fn the_judge_finds_each_thing_that_a_reading_gives_more_or_less_than_python_answered() {
    let hand = recording("hand");
    let planted = |tree: &str, file: &str, plant: &dyn Fn(&mut Gives)| {
        let read = |of: &Tree, order: &[String]| {
            let mut gives = modelled(of, order);
            if of.name == tree {
                plant(gives.get_mut(file).unwrap());
            }
            gives
        };
        judge(&hand, read).odds
    };
    let name = |name: &str| name.to_owned();

    let unchanged = planted("forms", "d/u01.py", &|_| {});
    let edge_more = planted("forms", "d/u01.py", &|gives| {
        gives.certain.insert(name("a/p/m.py"));
    });
    let edge_less = planted("forms", "d/u02.py", &|gives| {
        gives.certain.remove("a/p/sub/__init__.py");
    });
    let possible = planted("forms", "d/u03.py", &|gives| {
        gives.certain.remove("a/p/m.py");
        gives.possible.insert(name("a/p/m.py"));
    });
    let missing_more = planted("forms", "d/u09.py", &|gives| {
        gives.missing.insert(name("p.gone"));
    });
    let missing_less = planted("forms", "d/u08.py", &|gives| gives.missing.clear());
    let external_more = planted("forms", "d/u11.py", &|gives| {
        gives.external.insert(name("mod.gone"));
    });
    let external_less = planted("forms", "d/u12.py", &|gives| gives.external.clear());
    let as_python = planted("forms", "d/u16.py", &|gives| gives.missing.clear());
    let beyond_its_bound = planted("what-an-init-makes", "d/u1.py", &|gives| {
        gives.certain.insert(name("a/c.py"));
    });

    assert_eq!(unchanged, Vec::<String>::new());
    for (odds, at) in [
        (edge_more, "forms d/u01.py on a: "),
        (edge_less, "forms d/u02.py on a: "),
        (possible, "forms d/u03.py on a: "),
        (missing_more, "forms d/u09.py on a: "),
        (missing_less, "forms d/u08.py on a: "),
        (external_more, "forms d/u11.py on a: "),
        (external_less, "forms d/u12.py on a: "),
        (as_python, "forms d/u16.py on a: "),
        (beyond_its_bound, "what-an-init-makes d/u1.py on a: "),
    ] {
        assert_eq!(odds.len(), 1, "{at}{odds:?}");
        assert!(odds[0].starts_with(at), "{odds:?}");
    }
}

/// The judge finds a file that Python did not load, a module name that Python does not give, and an error that Python did not raise.
///
/// Scenario: The recorded file of the trees of a first part is changed in its first tree, in which each place holds `p` as a package that extends its path, on the order `a>b>c`, one way at a time: the answer of `import p.x` is given `c/p/x.py` as one more file loaded; the answer of `from . import x` in `a/p/r.py` is said to have run as `q.r`; and the answer of `import p` is said to have raised `ModuleNotFoundError` for `p`. The model's reading is held to each.
///
/// Expected behavior:
/// - the recorded file as committed puts no statement at odds;
/// - each change puts one statement at odds, the one changed, on that order.
#[test]
fn the_judge_finds_a_file_a_module_name_and_an_error_that_python_did_not_give() {
    let changed = |file: &str, change: &dyn Fn(&mut super::super::Answer)| {
        let mut recording = recording("first");
        let questions = &mut recording.trees[0].questions;
        let question = questions
            .iter_mut()
            .find(|question| question.file == file)
            .unwrap();
        change(&mut question.answers[0].1);
        judge(&recording, modelled).odds
    };

    let committed = held("first").odds;
    let loaded = changed("d/u2.py", &|answer| {
        answer.loaded.push(Some("c/p/x.py".to_owned()));
    });
    let named = changed("a/p/r.py", &|answer| {
        answer.module = Some("q.r".to_owned());
    });
    let raised = changed("d/u1.py", &|answer| {
        answer.fails = Some(Fails::NoModule("p".to_owned()));
    });

    assert_eq!(committed, Vec::<String>::new());
    for (odds, file) in [
        (loaded, "d/u2.py"),
        (named, "a/p/r.py"),
        (raised, "d/u1.py"),
    ] {
        assert_eq!(odds.len(), 1, "{odds:?}");
        assert!(
            odds[0].starts_with(&format!("first-EEE {file} on a>b>c: ")),
            "{odds:?}"
        );
    }
}

/// A bound on whose answer the reading does not differ, and a statement with no reading, are each at odds.
///
/// Scenario: The recorded file of the trees made by hand is held to two readings that are not the model's: one that gives each file asked exactly what Python's answer gives, so that nothing differs anywhere; and one that gives no file anything.
///
/// Expected behavior:
/// - the reading that never differs is at odds on as many statements as the bounds name, and meets no bound;
/// - the reading that gives nothing is at odds on every statement.
#[test]
fn a_bound_on_whose_answer_nothing_differs_and_a_statement_with_no_reading_are_at_odds() {
    let hand = recording("hand");
    let as_python = |tree: &Tree, order: &[String]| {
        let recorded = hand
            .trees
            .iter()
            .find(|recorded| recorded.tree == *tree)
            .unwrap();
        let gives = recorded.questions.iter().map(|question| {
            let (_, answer) = question.answers.iter().find(|(of, _)| of == order).unwrap();
            (
                question.file.clone(),
                expected(tree, &question.file, answer),
            )
        });
        gives.collect()
    };

    let never = judge(&hand, as_python);
    let nothing = judge(&hand, |_, _| std::collections::BTreeMap::new());

    let bounded = hand.trees.iter().map(|recorded| {
        let tree = &recorded.tree;
        let named = |file: &&String| super::super::bound(&tree.name, file).is_some();
        tree.orders().len() * tree.asked.iter().filter(named).count()
    });
    assert_eq!(never.odds.len(), bounded.sum::<usize>());
    assert_eq!(never.met, BTreeSet::new());
    assert_eq!(nothing.odds.len(), statements("hand"));
}

/// A bound says something of an answer only where the answer gives each thing that the bound states as less and none that it states as more.
///
/// Scenario: Five bounds are made by hand and applied to what an answer gives: a certain edge to `a/x.py`, and the external package `ns.zz`. One bound states the certain edge as less and a possible edge to the same file as more; one states the external package as less and a missing import `ns.zz` as more; one states as less a certain edge to `a/y.py`, which the answer does not give; one states as more the certain edge that the answer gives already; and one states no difference.
///
/// Expected behavior:
/// - the first gives the answer with the edge possible and not certain;
/// - the second gives it with the missing import in the place of the external package;
/// - the bound whose thing less the answer does not give says nothing of it;
/// - nor does the bound whose thing more the answer gives already;
/// - nor does the bound that states no difference.
#[test]
fn a_bound_says_nothing_of_an_answer_that_lacks_what_it_states_as_less() {
    let set = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    let python = Gives {
        module: Some("u".to_owned()),
        certain: set(&["a/x.py"]),
        possible: set(&[]),
        external: set(&["ns.zz"]),
        missing: set(&[]),
    };
    let bound = |differs: &'static [Differs]| Bound {
        tree: "by-hand",
        file: "d/u.py",
        states: States::Makes,
        differs,
    };
    let possible = bound(&[
        Differs::Less(Given::Edge(Certainty::Certain, "a/x.py")),
        Differs::More(Given::Edge(Certainty::Possible, "a/x.py")),
    ])
    .applied(&python);
    let written = bound(&[
        Differs::Less(Given::External("ns.zz")),
        Differs::More(Given::Missing("ns.zz")),
    ])
    .applied(&python);
    let less_not_given = bound(&[Differs::Less(Given::Edge(Certainty::Certain, "a/y.py"))]);
    let more_given = bound(&[Differs::More(Given::Edge(Certainty::Certain, "a/x.py"))]);
    let nothing = bound(&[]);

    let edge_possible = Gives {
        certain: set(&[]),
        possible: set(&["a/x.py"]),
        ..python.clone()
    };
    assert_eq!(possible, Some(edge_possible));
    let import_missing = Gives {
        external: set(&[]),
        missing: set(&["ns.zz"]),
        ..python.clone()
    };
    assert_eq!(written, Some(import_missing));
    assert_eq!(less_not_given.applied(&python), None);
    assert_eq!(more_given.applied(&python), None);
    assert_eq!(nothing.applied(&python), None);
}

/// A recorded answer that lacks what its bound states as less, and a reading with one possible edge that nothing states, are each at odds.
///
/// Scenario: The recorded file of the trees made by hand is held to the model's reading twice. Once with the answer of `import in_except.only` changed on the first order of its tree: its error is taken off, so that Python's answer no longer names the external package that the bound of that statement states as less than the reading gives. And once as committed, with the model's reading of `import mod`, which no bound names, given a possible edge to `a/p/m.py` beside what it gives, nothing taken away.
///
/// Expected behavior:
/// - the changed answer puts one statement at odds, its own, on that order;
/// - the possible edge puts one statement at odds, the one of the file changed.
#[test]
fn an_answer_that_lacks_what_its_bound_states_as_less_and_a_possible_edge_more_are_at_odds() {
    let mut changed = recording("hand");
    let trees = &mut changed.trees;
    let recorded = trees
        .iter_mut()
        .find(|one| one.tree.name == "path-assigned")
        .unwrap();
    let questions = &mut recorded.questions;
    let question = questions
        .iter_mut()
        .find(|one| one.file == "d/u05.py")
        .unwrap();
    question.answers[0].1.fails = None;
    let with_a_possible_edge = |of: &Tree, order: &[String]| {
        let mut gives = modelled(of, order);
        if of.name == "forms" {
            let read = gives.get_mut("d/u01.py").unwrap();
            read.possible.insert("a/p/m.py".to_owned());
        }
        gives
    };

    let lacking = judge(&changed, modelled).odds;
    let possible = judge(&recording("hand"), with_a_possible_edge).odds;

    assert_eq!(lacking.len(), 1, "{lacking:?}");
    assert!(
        lacking[0].starts_with("path-assigned d/u05.py on a>b: "),
        "{lacking:?}"
    );
    assert_eq!(possible.len(), 1, "{possible:?}");
    assert!(
        possible[0].starts_with("forms d/u01.py on a: "),
        "{possible:?}"
    );
}
