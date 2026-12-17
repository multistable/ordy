// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census of the recorded files: every tree of the grid and every tree made by hand, with every order of its roots and every file asked, has its answer, each under a name that the roots give the file's path or as a script, and the files hold nothing else and name the interpreter that the hub names.

use std::collections::BTreeSet;

use crate::written::writable;

use super::super::{Recording, Tree, families, read, written};
use super::FILES;

/// The hub of this part, which names the interpreter that recorded the
/// files.
const HUB: &str = include_str!("../AGENTS.md");

/// Returns the interpreter that the hub names as the one that answered:
/// what stands in backticks between `are what` and `itself answered`.
fn named_by_the_hub() -> Option<&'static str> {
    let (_, after) = HUB.split_once("are what `")?;
    let (interpreter, _) = after.split_once("` itself answered")?;
    Some(interpreter)
}

/// Returns each root of `tree`, those that stand last among them.
fn roots(tree: &Tree) -> impl Iterator<Item = &String> {
    tree.roots.iter().chain(&tree.last)
}

/// Returns the names that the roots of `tree` give the path `file`, by
/// the path alone: under each root that holds the file, the folders of
/// the path below that root and then the file's own name less its
/// ending, or the folders alone for an `__init__.py`, joined by dots,
/// where each is an identifier; none under a root in which the file is
/// the root's own `__init__.py`.
fn names(tree: &Tree, file: &str) -> BTreeSet<String> {
    let under = |root: &String| {
        let below = if root == "." {
            file
        } else {
            file.strip_prefix(root.as_str())?.strip_prefix('/')?
        };
        let mut parts: Vec<&str> = below.strip_suffix(".py")?.split('/').collect();
        if parts.last() == Some(&"__init__") {
            parts.pop();
        }
        let named = !parts.is_empty() && parts.iter().all(|part| writable(part));
        named.then(|| parts.join("."))
    };
    roots(tree).filter_map(under).collect()
}

/// Returns whether the dotted name `name` and each of its prefixes is
/// one path's alone in `tree`: under all the roots together, one file
/// of that name or one folder of that name that holds a file, and no
/// second. Every order of the roots then gives the name that one path.
fn one_paths_alone(tree: &Tree, name: &str) -> bool {
    let parts: Vec<&str> = name.split('.').collect();
    let bearers = |count: usize| {
        let prefix = parts.iter().take(count).copied().collect::<Vec<_>>();
        let mut found = BTreeSet::new();
        for root in roots(tree) {
            let top = if root == "." {
                String::new()
            } else {
                format!("{root}/")
            };
            let module = format!("{top}{}.py", prefix.join("/"));
            let folder = format!("{top}{}/", prefix.join("/"));
            let held = |path: &String| *path == module || path.starts_with(&folder);
            let paths = tree
                .files
                .iter()
                .map(|(path, _)| path)
                .filter(|path| held(path));
            found.extend(paths.map(|path| if *path == module { &module } else { &folder }.clone()));
        }
        found.len()
    };
    (1..=parts.len()).all(|count| bearers(count) == 1)
}

/// Returns what `files`, texts by their families' names, owe or hold
/// beyond `made`, the families of trees that they are held to, each in
/// one line: a family with no file, and what each family's text owes, as
/// [`owed_by`] says.
fn owed(made: &[(&str, Vec<Tree>)], files: &[(&str, String)]) -> Vec<String> {
    let mut owed = Vec::new();
    let named: Vec<&str> = files.iter().map(|(name, _)| *name).collect();
    let families: Vec<&str> = made.iter().map(|(name, _)| *name).collect();
    if named != families {
        owed.push(format!(
            "the files are {named:?}, and the families {families:?}"
        ));
    }
    for ((name, trees), (_, text)) in made.iter().zip(files) {
        owed.extend(owed_by(name, trees, text));
    }
    owed
}

/// Returns what `text`, the text of the family `name` whose trees are
/// `trees`, owes or holds beyond them, each in one line: a text that is
/// no recorded file or is not written as the recorder writes it, a tree
/// that is not recorded as it is made or that is not made, and a file
/// asked whose answers on an order of its tree are not those that
/// [`unanswered`] asks.
fn owed_by(name: &str, trees: &[Tree], text: &str) -> Vec<String> {
    let mut owed = Vec::new();
    let recording = match read(text) {
        Ok(recording) => recording,
        Err(fault) => return vec![format!("{name}: {fault}")],
    };
    if written(&recording) != *text {
        owed.push(format!("{name}: the text is not as the recorder writes it"));
    }
    let recorded: Vec<&Tree> = recording
        .trees
        .iter()
        .map(|recorded| &recorded.tree)
        .collect();
    if recorded.len() != trees.len() || recorded.iter().zip(trees).any(|(one, other)| *one != other)
    {
        let by_name = |trees: &mut dyn Iterator<Item = &Tree>| -> BTreeSet<String> {
            trees.map(|tree| tree.name.clone()).collect()
        };
        let lacking = by_name(&mut trees.iter().filter(|tree| !recorded.contains(tree)));
        let beyond = by_name(
            &mut recorded
                .iter()
                .copied()
                .filter(|tree| !trees.contains(tree)),
        );
        owed.push(format!(
            "{name}: the trees are not those made, in their order: {lacking:?} are not recorded as they are made, and {beyond:?} are not made so"
        ));
    }
    owed.extend(
        unanswered(&recording)
            .into_iter()
            .map(|line| format!("{name}: {line}")),
    );
    owed
}

/// Returns, in one line each, each file asked in `recording` whose
/// answers on an order of its tree are not these: one at least; no two
/// that ran as one module; each under a name that the roots give the
/// file's path ([`names`]), or as a script, and then no other beside it;
/// and one under each of those names that is that path's alone
/// ([`one_paths_alone`]). Which of several paths an order gives a name
/// that they share is Python's to say, and is not held here.
fn unanswered(recording: &Recording) -> Vec<String> {
    let mut lines = Vec::new();
    for recorded in &recording.trees {
        let tree = &recorded.tree;
        let asked: Vec<&String> = recorded
            .questions
            .iter()
            .map(|question| &question.file)
            .collect();
        if asked != tree.asked.iter().collect::<Vec<_>>() {
            lines.push(format!(
                "{}: the questions are not the files asked",
                tree.name
            ));
        }
        for question in &recorded.questions {
            let given = names(tree, &question.file);
            let own: Vec<&String> = given
                .iter()
                .filter(|name| one_paths_alone(tree, name))
                .collect();
            for order in tree.orders() {
                let on_order = question.answers.iter().filter(|(of, _)| *of == order);
                let modules: Vec<_> = on_order.map(|(_, answer)| &answer.module).collect();
                let distinct: BTreeSet<_> = modules.iter().collect();
                if modules.is_empty() || distinct.len() != modules.len() {
                    let spelled = tree.spelled(&order);
                    lines.push(format!(
                        "{} {} on {spelled}: {} answers, as {} modules",
                        tree.name,
                        question.file,
                        modules.len(),
                        distinct.len()
                    ));
                }
                let spelled = tree.spelled(&order);
                let at = format!("{} {} on {spelled}", tree.name, question.file);
                let named = modules.iter().filter_map(|module| module.as_ref());
                for name in named.filter(|name| !given.contains(*name)) {
                    lines.push(format!(
                        "{at}: an answer as `{name}`, a name that no root gives this path"
                    ));
                }
                if modules.len() > 1 && modules.iter().any(|module| module.is_none()) {
                    lines.push(format!("{at}: an answer as a script beside another"));
                }
                let lacks = |name: &&&String| !modules.contains(&&Some((**name).clone()));
                for name in own.iter().filter(|name| !modules.is_empty() && lacks(name)) {
                    lines.push(format!(
                        "{at}: no answer as `{name}`, a name that is this path's alone"
                    ));
                }
            }
        }
    }
    lines
}

/// Returns the committed files, each text owned, so that a test changes
/// one.
fn committed() -> Vec<(&'static str, String)> {
    FILES
        .iter()
        .map(|(name, text)| (*name, (*text).to_owned()))
        .collect()
}

/// The two families whose committed files a test changes: the trees of a
/// first part and the trees made by hand.
const CHANGED: [&str; 2] = ["first", "hand"];

/// Returns the committed files of the two families of [`CHANGED`], with
/// the text of `family` made by `change` from its recording.
fn changed(family: &str, change: impl Fn(&mut Recording)) -> Vec<(&'static str, String)> {
    let mut files = committed();
    files.retain(|(name, _)| CHANGED.contains(name));
    for (name, text) in &mut files {
        if *name == family {
            let mut recording = read(text).unwrap();
            change(&mut recording);
            *text = written(&recording);
        }
    }
    files
}

/// Returns the committed files, all of them, with the text of the family
/// that stands last made by `change` from its recording.
fn changed_last(change: impl Fn(&mut Recording)) -> Vec<(&'static str, String)> {
    let mut files = committed();
    if let Some((_, text)) = files.last_mut() {
        let mut recording = read(text).unwrap();
        change(&mut recording);
        *text = written(&recording);
    }
    files
}

/// Every tree of the grid and every tree made by hand is recorded as it is made, with an answer for every order and every file asked, by the interpreter that the hub names.
///
/// Scenario: The eighteen committed files of `tests/python/` are read, and held to the families that the grid and the list of trees made by hand give. Seven are asked from a fourth root or made by hand: the trees of a first part, one for each choice of three of five things with repetition less the one of nothing; those of a part inside an outer package whose name 0, 1, 2 and 3 `__init__.py` bear, of the 220 choices of three of ten states, those of 2 in two files; and the trees made by hand. Ten hold the same trees of the grid asked from the places: those of a first part in one file, and those of a part inside an outer package in nine, of 18, 38, 25 and 18 trees at most for 0, 1, 2 and 3 `__init__.py`. The last holds the six trees whose fourth root stands in every place of an order. The hub of this part is read for the interpreter that it names as the one that answered.
///
/// Expected behavior:
/// - nothing is owed: each file is a recorded file, written as the recorder writes it, its trees are those made, in their order, with their roots, their files and the files asked, and on each order of its tree each file asked has its answers, each under a name that the roots give its path or one alone as a script, no two under one name, and one under each name that is that path's alone;
/// - the families asked from a fourth root or made by hand hold 34, 35, 75, 45, 30, 35 and 12 trees;
/// - those asked from the places hold 34 trees, then 18 and 17, 38 and 37, three times 25, and 18 and 17; and the last family holds 6;
/// - the hub names one interpreter by its implementation and its version, and each of the eighteen files names that one.
#[test]
fn every_tree_order_and_question_of_the_grid_and_of_the_trees_made_by_hand_has_its_answer() {
    let files = committed();

    let owed = owed(&families(), &files);

    assert_eq!(owed, Vec::<String>::new());
    let counts: Vec<usize> = families().iter().map(|(_, trees)| trees.len()).collect();
    assert_eq!(counts[..7], [34, 35, 75, 45, 30, 35, 12]);
    assert_eq!(counts[7..], [34, 18, 17, 38, 37, 25, 25, 25, 18, 17, 6]);
    let hub = named_by_the_hub().unwrap();
    let words: Vec<&str> = hub.split(' ').collect();
    assert!(
        matches!(words.as_slice(), [implementation, version] if !implementation.is_empty() && version.split('.').count() == 3),
        "{hub}"
    );
    let interpreters: Vec<String> = files
        .iter()
        .map(|(_, text)| read(text).unwrap().interpreter)
        .collect();
    assert_eq!(interpreters, [hub; 18]);
}

/// A recorded text that is cut short is no recorded file.
///
/// Scenario: The committed file of the trees of a first part is cut three ways: its last line is taken off; it is cut after its first 400 lines; and one line of an answer in its middle is taken out, so that its last line counts one answer more than it holds.
///
/// Expected behavior:
/// - the text without its last line is refused at the line after its last, as cut short;
/// - the text of 400 lines is refused at line 401, as cut short;
/// - the text that lacks one line of an answer is refused at its last line, whose counts are not what the text holds.
#[test]
fn a_recorded_text_that_is_cut_short_is_no_recorded_file() {
    let (_, text) = FILES[0];
    let lines: Vec<&str> = text.lines().collect();
    let joined = |lines: &[&str]| format!("{}\n", lines.join("\n"));
    let answer = lines
        .iter()
        .position(|line| line.starts_with("  "))
        .unwrap();

    let without_last = read(&joined(&lines[..lines.len() - 1])).unwrap_err();
    let half = read(&joined(&lines[..400])).unwrap_err();
    let one_less = read(&joined(&[&lines[..answer], &lines[answer + 1..]].concat())).unwrap_err();

    assert_eq!(without_last.line, lines.len());
    assert!(
        without_last.what.starts_with("the text is cut short"),
        "{without_last}"
    );
    assert_eq!(half.line, 401);
    assert!(half.what.starts_with("the text is cut short"), "{half}");
    assert_eq!(one_less.line, lines.len() - 1);
    assert!(
        one_less.what.ends_with("its last line counts otherwise"),
        "{one_less}"
    );
}

/// A recorded text whose first lines are gone, or say otherwise, is no recorded file.
///
/// Scenario: The committed file of the trees made by hand is changed three ways: its first line is taken off; its first 28 lines, the whole opening, are taken off; and the line that names the interpreter is left with no name.
///
/// Expected behavior:
/// - the text without its first line is refused at line 1, where the opening has the licence's line;
/// - the text without its opening is refused at line 1;
/// - the text that names no interpreter is refused at line 4, where the opening names it.
#[test]
fn a_recorded_text_whose_first_lines_are_gone_is_no_recorded_file() {
    let (_, text) = FILES[6];
    let lines: Vec<&str> = text.lines().collect();
    let interpreter = read(text).unwrap().interpreter;

    let without_first = read(&lines[1..].join("\n")).unwrap_err();
    let without_opening = read(&lines[28..].join("\n")).unwrap_err();
    let unnamed = read(&text.replacen(&interpreter, "", 1)).unwrap_err();

    assert_eq!(without_first.line, 1);
    assert_eq!(
        without_first.what,
        concat!(
            "the opening has `# SPDX-License",
            "-Identifier: MIT OR Apache-2.0` here"
        )
    );
    assert_eq!(without_opening.line, 1);
    assert_eq!(unnamed.line, 4);
}

/// What the grid and the trees made by hand do not hold, and what they hold that is not recorded, is owed.
///
/// Scenario: The eighteen committed files are held to the families as they stand. Then the files of the trees of a first part and of the trees made by hand are held to their two families, one of the two changed, one way at a time, through what the reader gives of it, written again: the answer of one order is dropped from the first question of the first tree of a first part; that tree is given one more empty file; the last tree made by hand is dropped; the first answer of that file is given once more as the same module's; and in the text of the trees of a first part the first two lines of answers change places. Last, all eighteen files are held to the families once more, the file of the family that stands last, the trees whose fourth root stands anywhere, written again without its last tree.
///
/// Expected behavior:
/// - the committed files owe nothing;
/// - the dropped answer is owed by its tree, its file and its order, and nothing else is;
/// - the tree with one more file is not recorded as it is made, and is not made so;
/// - the dropped tree is not recorded;
/// - two answers as one module are owed by their order;
/// - the text whose lines changed places is not as the recorder writes it;
/// - the tree dropped from the family that stands last is not recorded, and nothing else of the eighteen files is owed.
#[test]
fn what_the_grid_and_the_trees_made_by_hand_do_not_hold_is_owed() {
    let dropped = changed("first", |recording| {
        recording.trees[0].questions[0].answers.remove(2);
    });
    let grown = changed("first", |recording| {
        let files = &mut recording.trees[0].tree.files;
        files.push(("a/p/y.py".to_owned(), super::super::Text::Nothing));
        files.sort();
    });
    let fewer = changed("hand", |recording| {
        recording.trees.pop();
    });
    let twice = changed("hand", |recording| {
        let answers = &mut recording.trees[0].questions[0].answers;
        let again = answers[0].clone();
        answers.insert(1, again);
    });
    let mut swapped = changed("first", |_| {});
    let lines: Vec<&str> = FILES[0].1.lines().collect();
    let answer = lines
        .iter()
        .position(|line| line.starts_with("  "))
        .unwrap();
    let mut moved = lines.clone();
    moved.swap(answer, answer + 1);
    swapped[0].1 = format!("{}\n", moved.join("\n"));
    let last = changed_last(|recording| {
        recording.trees.pop();
    });
    let made = families();
    let two: Vec<(&str, Vec<Tree>)> = made
        .iter()
        .filter(|(name, _)| CHANGED.contains(name))
        .cloned()
        .collect();

    assert_eq!(owed(&made, &committed()), Vec::<String>::new());
    assert_eq!(
        owed(&two, &dropped),
        ["first: first-EEE d/u1.py on b>a>c: 0 answers, as 0 modules"]
    );
    assert_eq!(
        owed(&two, &grown),
        [
            "first: the trees are not those made, in their order: {\"first-EEE\"} are not recorded as they are made, and {\"first-EEE\"} are not made so"
        ]
    );
    assert_eq!(
        owed(&two, &fewer),
        [
            "hand: the trees are not those made, in their order: {\"what-a-namespace-init-makes\"} are not recorded as they are made, and {} are not made so"
        ]
    );
    assert_eq!(
        owed(&two, &twice),
        [
            "hand: two-roots-of-one-project one/src/p/r.py on one/src>one/lib: 2 answers, as 1 modules"
        ]
    );
    assert_eq!(
        owed(&two, &swapped),
        ["first: the text is not as the recorder writes it"]
    );
    assert_eq!(
        owed(&made, &last),
        [
            "anywhere: the trees are not those made, in their order: {\"anywhere-under-iR.iM.oE\"} are not recorded as they are made, and {} are not made so"
        ]
    );
}

/// An answer under a name that no root gives its file's path, a file with no answer under a name that is its path's alone, and an answer as a script beside another, are each owed.
///
/// Scenario: The recorded file of the trees made by hand is read and changed, one way at a time, and its answers are held to the names that each tree's roots give each file's path. The first answer of `one/src/p/r.py`, of two roots of one project, is given once more as the module `p.q`, a name that no root gives that path. The file `inner/n.py` of a project inside a project, whose path the two roots give the names `inner.n` and `n`, each that path's alone, loses its answer as `inner.n` on the order that has the top first. And the answer of `one/lib/p/r.py`, which ran as a script on the order that gives the name `p.r` to another file, is given once more as the module `p.r`.
///
/// Expected behavior:
/// - the file as committed owes nothing;
/// - the answer under a name that no root gives the path is owed by that name, on its order;
/// - the file that lacks an answer under a name that is its path's alone is owed it by that name, on that order alone;
/// - the answer as a script that stands beside another is owed, on its order.
#[test]
fn an_answer_is_held_to_the_names_that_the_roots_give_its_file_s_path() {
    let changed = |change: &dyn Fn(&mut Recording)| {
        let mut recording = read(FILES[6].1).unwrap();
        change(&mut recording);
        unanswered(&recording)
    };

    let committed = changed(&|_| {});
    let unnamed = changed(&|recording| {
        let answers = &mut recording.trees[0].questions[0].answers;
        let mut again = answers[0].clone();
        again.1.module = Some("p.q".to_owned());
        answers.insert(0, again);
    });
    let lacking = changed(&|recording| {
        let answers = &mut recording.trees[2].questions[1].answers;
        answers.retain(|(order, answer)| {
            order.first().map(String::as_str) != Some(".")
                || answer.module.as_deref() != Some("inner.n")
        });
    });
    let beside = changed(&|recording| {
        let answers = &mut recording.trees[0].questions[1].answers;
        let mut again = answers[0].clone();
        again.1.module = Some("p.r".to_owned());
        answers.insert(1, again);
    });

    assert_eq!(committed, Vec::<String>::new());
    assert_eq!(
        unnamed,
        [
            "two-roots-of-one-project one/src/p/r.py on one/src>one/lib: an answer as `p.q`, a name that no root gives this path"
        ]
    );
    assert_eq!(
        lacking,
        [
            "a-project-inside-a-project inner/n.py on .>inner: no answer as `inner.n`, a name that is this path's alone"
        ]
    );
    assert_eq!(
        beside,
        [
            "two-roots-of-one-project one/lib/p/r.py on one/src>one/lib: an answer as a script beside another"
        ]
    );
}
