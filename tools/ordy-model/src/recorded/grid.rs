// SPDX-License-Identifier: MIT OR Apache-2.0
//! The grid of trees: one name held in each of three places as each of five things, at the first part and inside an outer package, one tree for each class under renaming of the places.
//!
//! The places are the roots `a`, `b` and `c`. Every order of the three is
//! recorded, so a tree that only renames the places of another says nothing
//! more: of each class the grid makes the one whose places hold their
//! things in the order of [`KINDS`]. Each class is made three times. Once
//! with a fourth root, `d`, which holds the files that ask and stands last
//! on every order. Once with no fourth root and the files that ask in the
//! places themselves: at the top of each place, and, inside an outer
//! package, in that package's folder of each place, where they ask by a
//! relative name. And, of six classes alone, once with the fourth root as
//! a root like the three, so that it stands in every place of an order.

use super::tree::{Assigned, Text, Tree};

/// What a place holds of the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A package whose `__init__.py` extends its path.
    Extends,
    /// A regular package: an empty `__init__.py`.
    Regular,
    /// A module.
    Module,
    /// A folder with no `__init__.py`.
    Folder,
    /// Nothing of the name.
    Nothing,
}

/// The five things, each with the letter that a tree's name spells it by.
const KINDS: [(Kind, char); 5] = [
    (Kind::Extends, 'E'),
    (Kind::Regular, 'R'),
    (Kind::Module, 'M'),
    (Kind::Folder, 'F'),
    (Kind::Nothing, '0'),
];

/// The three places.
const PLACES: [&str; 3] = ["a", "b", "c"];

/// The statements asked of a first part `p`, each in a file of `d`.
const OF_A_FIRST_PART: [&str; 7] = [
    "import p",
    "import p.x",
    "import p.onlya",
    "import p.onlyb",
    "import p.onlyc",
    "import p.zz",
    "from p import x",
];

/// The statements asked of a part `sub` inside `ns`, each in a file of `d`.
const OF_A_PART_INSIDE: [&str; 8] = [
    "import ns.sub",
    "import ns.sub.x",
    "import ns.sub.onlya",
    "import ns.sub.onlyb",
    "import ns.sub.onlyc",
    "import ns.sub.zz",
    "from ns import sub",
    "from ns.sub import x",
];

/// The statements asked of a part `sub` inside `ns` from the top of a
/// place, each in a file of that place; `{place}` is the place's own
/// letter.
const FROM_A_PLACE: [&str; 3] = [
    "import ns.sub.x",
    "import ns.sub.only{place}",
    "import ns.sub.zz",
];

/// The grid's trees whose fourth root stands in every place of an order,
/// by the names of the trees that they are made as.
const ANYWHERE: [&str; 6] = [
    "first-ERM",
    "first-ERF",
    "first-EMF",
    "first-RMF",
    "under-iE.oR.oM",
    "under-iR.iM.oE",
];

/// The files of a tree, each by its path with what it holds.
type Files = Vec<(String, Text)>;

/// Returns each choice of three of `count` things with repetition, as
/// their places in the list, least first: one for each class under
/// renaming of the three places.
fn classes(count: usize) -> Vec<[usize; 3]> {
    let mut classes = Vec::new();
    for first in 0..count {
        for second in first..count {
            for third in second..count {
                classes.push([first, second, third]);
            }
        }
    }
    classes
}

/// Puts into `files` what the place `place` holds of `name` under
/// `folder`: for a module its file; for a folder and for either package
/// the modules `x` and `only<place>`, and for a package its `__init__.py`.
fn hold(files: &mut Vec<(String, Text)>, folder: &str, name: &str, kind: Kind, place: &str) {
    let init = match kind {
        Kind::Nothing => return,
        Kind::Module => {
            files.push((format!("{folder}/{name}.py"), Text::Nothing));
            return;
        }
        Kind::Folder => None,
        Kind::Regular => Some(Text::Nothing),
        Kind::Extends => Some(Text::Path(Assigned::Plain)),
    };
    files.extend(init.map(|text| (format!("{folder}/{name}/__init__.py"), text)));
    files.push((format!("{folder}/{name}/x.py"), Text::Nothing));
    files.push((format!("{folder}/{name}/only{place}.py"), Text::Nothing));
}

/// Returns the tree `name` of `files`, with a file of `d` for each of
/// `statements` and then the files `relative`, each of which is asked.
fn tree(
    name: String,
    mut files: Vec<(String, Text)>,
    statements: &[&str],
    relative: Vec<String>,
) -> Tree {
    let mut asked = Vec::new();
    for (number, statement) in statements.iter().enumerate() {
        let path = format!("d/u{}.py", number.saturating_add(1));
        files.extend(Text::read(statement).map(|text| (path.clone(), text)));
        asked.push(path);
    }
    asked.extend(relative);
    files.sort();
    Tree {
        name,
        roots: PLACES.iter().map(|place| (*place).to_owned()).collect(),
        last: vec!["d".to_owned()],
        projects: Vec::new(),
        files,
        asked,
    }
}

/// Returns the tree `name` of `files`, under the three places alone, with
/// each of `asked`, a path and its statement, put into it and asked in
/// that order.
fn asked_in_places(name: String, mut files: Files, asked: &[(String, String)]) -> Tree {
    for (path, statement) in asked {
        files.extend(Text::read(statement).map(|text| (path.clone(), text)));
    }
    files.sort();
    Tree {
        name,
        roots: PLACES.iter().map(|place| (*place).to_owned()).collect(),
        last: Vec::new(),
        projects: Vec::new(),
        files,
        asked: asked.iter().map(|(path, _)| path.clone()).collect(),
    }
}

/// Returns what each tree of a first part holds, with the letters that
/// spell it: `p` held in each place as one of the five things, save the
/// tree that holds nothing of it; and each place that holds `p` as a
/// folder or as a package, in which a file can stand inside it.
fn first_parts() -> Vec<(String, Files, Vec<&'static str>)> {
    let mut parts = Vec::new();
    for class in classes(KINDS.len()) {
        let kinds: Vec<(Kind, char)> = class
            .iter()
            .filter_map(|at| KINDS.get(*at))
            .copied()
            .collect();
        if kinds.iter().all(|(kind, _)| *kind == Kind::Nothing) {
            continue;
        }
        let mut files = Vec::new();
        let mut inside = Vec::new();
        for (place, (kind, _)) in PLACES.iter().zip(&kinds) {
            hold(&mut files, place, "p", *kind, place);
            if matches!(kind, Kind::Extends | Kind::Regular | Kind::Folder) {
                inside.push(*place);
            }
        }
        let letters: String = kinds.iter().map(|(_, letter)| *letter).collect();
        parts.push((letters, files, inside));
    }
    parts
}

/// Returns the grid's trees of a first part, asked from the fourth root:
/// each of `first_parts`, and inside `p`, in each place where a file
/// can stand there, a file `r.py` that asks `from . import x`.
#[must_use]
pub fn first() -> Vec<Tree> {
    let mut trees = Vec::new();
    for (letters, mut files, inside) in first_parts() {
        let mut relative = Vec::new();
        for place in inside {
            let path = format!("{place}/p/r.py");
            files.extend(Text::read("from . import x").map(|text| (path.clone(), text)));
            relative.push(path);
        }
        trees.push(tree(
            format!("first-{letters}"),
            files,
            &OF_A_FIRST_PART,
            relative,
        ));
    }
    trees
}

/// Returns the grid's trees of a first part, asked from the places: each
/// of `first_parts` under the three places alone, with each statement
/// that [`first`] asks from the fourth root asked from the top of each
/// place, in a file whose name no other bears.
#[must_use]
pub fn own_first() -> Vec<Tree> {
    let mut trees = Vec::new();
    for (letters, files, _) in first_parts() {
        let mut asked = Vec::new();
        for place in PLACES {
            for (number, statement) in OF_A_FIRST_PART.iter().enumerate() {
                let path = format!("{place}/u{place}{}.py", number.saturating_add(1));
                asked.push((path, (*statement).to_owned()));
            }
        }
        trees.push(asked_in_places(
            format!("own-first-{letters}"),
            files,
            &asked,
        ));
    }
    trees
}

/// Returns what each tree of a part inside an outer package whose name
/// `inits` `__init__.py` bear holds, with the word that spells it: each
/// place holds a folder `ns` with a module of its own, in `inits` of the
/// places an `__init__.py` that extends its path, and `sub` inside it as
/// one of the five things.
fn parts_inside(inits: usize) -> Vec<(String, Files)> {
    let states: Vec<(bool, Kind, char)> = [true, false]
        .into_iter()
        .flat_map(|init| {
            KINDS
                .iter()
                .map(move |(kind, letter)| (init, *kind, *letter))
        })
        .collect();
    let mut parts = Vec::new();
    for class in classes(states.len()) {
        let held: Vec<(bool, Kind, char)> = class
            .iter()
            .filter_map(|at| states.get(*at))
            .copied()
            .collect();
        if held.iter().filter(|(init, ..)| *init).count() != inits {
            continue;
        }
        let mut files = Vec::new();
        let mut spelled = Vec::new();
        for (place, (init, kind, letter)) in PLACES.iter().zip(&held) {
            let folder = format!("{place}/ns");
            files.push((format!("{folder}/own{place}.py"), Text::Nothing));
            if *init {
                files.push((format!("{folder}/__init__.py"), Text::Path(Assigned::Plain)));
            }
            hold(&mut files, &folder, "sub", *kind, place);
            spelled.push(format!("{}{letter}", if *init { 'i' } else { 'o' }));
        }
        parts.push((spelled.join("."), files));
    }
    parts
}

/// Returns the grid's trees of a part inside an outer package whose name
/// `inits` `__init__.py` bear, asked from the fourth root: each of
/// `parts_inside`.
#[must_use]
pub fn under(inits: usize) -> Vec<Tree> {
    let parts = parts_inside(inits).into_iter();
    let trees = parts.map(|(spelled, files)| {
        tree(
            format!("under-{spelled}"),
            files,
            &OF_A_PART_INSIDE,
            Vec::new(),
        )
    });
    trees.collect()
}

/// Returns the grid's trees of a part inside an outer package whose name
/// `inits` `__init__.py` bear, asked from the places: each of
/// `parts_inside` under the three places alone. At the top of each
/// place a file asks each of `FROM_A_PLACE`, under a name that no other
/// file bears. Inside the outer package, each place's folder `ns` holds
/// two files that ask `from . import sub`: `r.py`, one name for the
/// three, so that an order gives that name to one of them alone; and a
/// file of a name of its own.
#[must_use]
pub fn own_under(inits: usize) -> Vec<Tree> {
    let mut trees = Vec::new();
    for (spelled, files) in parts_inside(inits) {
        let mut asked = Vec::new();
        for place in PLACES {
            for (number, statement) in FROM_A_PLACE.iter().enumerate() {
                let path = format!("{place}/u{place}{}.py", number.saturating_add(1));
                asked.push((path, statement.replace("{place}", place)));
            }
            for inside in ["r", &format!("r{place}")] {
                let path = format!("{place}/ns/{inside}.py");
                asked.push((path, "from . import sub".to_owned()));
            }
        }
        trees.push(asked_in_places(
            format!("own-under-{spelled}"),
            files,
            &asked,
        ));
    }
    trees
}

/// Returns the six trees of `ANYWHERE`, each as [`first`] or [`under`]
/// makes it and asked as there, save that the fourth root is a root like
/// the three, so that every order of the four is recorded: the tree's
/// name says so.
#[must_use]
pub fn anywhere() -> Vec<Tree> {
    let made = first().into_iter().chain(under(1)).chain(under(2));
    let mut trees = Vec::new();
    for mut tree in made.filter(|tree| ANYWHERE.contains(&tree.name.as_str())) {
        tree.name = format!("anywhere-{}", tree.name);
        tree.roots.append(&mut tree.last);
        trees.push(tree);
    }
    trees
}
