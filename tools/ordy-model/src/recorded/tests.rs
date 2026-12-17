// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded files of `tests/python/`: `census.rs` holds them to the grid and to the trees made by hand, and a text that is cut, opened otherwise or written otherwise to be no recorded file; `given.rs` and `asked.rs` hold the model's reading under given roots to each recorded answer, the judge to find what is planted, and the fold under given roots to that reading; `fold.rs` works the fold by hand; `exact.rs` holds the model's reading where no root is given equal to the fold, on every recorded statement; and `consequences.rs` works each consequence of the rule on one small tree.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::Certainty;
use crate::written::{Codebase, module_name, read as read_codebase};

use super::{Gives, Recording, Tree, read};

mod asked;
mod census;
mod consequences;
mod exact;
mod fold;
mod given;
mod projects;

/// The recorded files, each with its family's name, in the order of
/// [`super::families`].
const FILES: [(&str, &str); 18] = [
    ("first", include_str!("../../tests/python/first.txt")),
    ("under-0", include_str!("../../tests/python/under-0.txt")),
    ("under-1", include_str!("../../tests/python/under-1.txt")),
    (
        "under-2-held",
        include_str!("../../tests/python/under-2-held.txt"),
    ),
    (
        "under-2-bare",
        include_str!("../../tests/python/under-2-bare.txt"),
    ),
    ("under-3", include_str!("../../tests/python/under-3.txt")),
    ("hand", include_str!("../../tests/python/hand.txt")),
    (
        "own-first",
        include_str!("../../tests/python/own-first.txt"),
    ),
    (
        "own-under-0-a",
        include_str!("../../tests/python/own-under-0-a.txt"),
    ),
    (
        "own-under-0-b",
        include_str!("../../tests/python/own-under-0-b.txt"),
    ),
    (
        "own-under-1-a",
        include_str!("../../tests/python/own-under-1-a.txt"),
    ),
    (
        "own-under-1-b",
        include_str!("../../tests/python/own-under-1-b.txt"),
    ),
    (
        "own-under-2-a",
        include_str!("../../tests/python/own-under-2-a.txt"),
    ),
    (
        "own-under-2-b",
        include_str!("../../tests/python/own-under-2-b.txt"),
    ),
    (
        "own-under-2-c",
        include_str!("../../tests/python/own-under-2-c.txt"),
    ),
    (
        "own-under-3-a",
        include_str!("../../tests/python/own-under-3-a.txt"),
    ),
    (
        "own-under-3-b",
        include_str!("../../tests/python/own-under-3-b.txt"),
    ),
    ("anywhere", include_str!("../../tests/python/anywhere.txt")),
];

/// Returns the recorded file of the family `family`, read.
fn recording(family: &str) -> Recording {
    let (_, text) = FILES.iter().find(|(name, _)| *name == family).unwrap();
    read(text).unwrap()
}

/// Returns what a statement gives: its file's module name, the files of
/// its certain and of its possible edges, the external packages that it
/// names and the missing imports that it writes, each list parted by
/// spaces.
fn gives(module: &str, certain: &str, possible: &str, external: &str, missing: &str) -> Gives {
    let set = |spelled: &str| -> BTreeSet<String> {
        let words = spelled.split(' ').filter(|word| !word.is_empty());
        words.map(str::to_owned).collect()
    };
    Gives {
        module: (!module.is_empty()).then(|| module.to_owned()),
        certain: set(certain),
        possible: set(possible),
        external: set(external),
        missing: set(missing),
    }
}

/// Returns what the model reads each file asked of `tree` as giving,
/// under the roots given in `order`.
fn modelled(tree: &Tree, order: &[String]) -> BTreeMap<String, Gives> {
    read_as(tree, &tree.given(order))
}

/// Returns what the model reads each file asked of `tree` as giving where
/// no root is given, each of the tree's projects rooted as its
/// description says.
fn modelled_by_projects(tree: &Tree) -> BTreeMap<String, Gives> {
    read_as(tree, &tree.by_projects())
}

/// Returns what the model reads each file asked of `tree` as giving, the
/// tree read as `codebase`: its module name, the targets of its certain
/// edges and of the edges that are possible alone, the external packages
/// that it names and the missing imports that it writes.
fn read_as(tree: &Tree, codebase: &Codebase) -> BTreeMap<String, Gives> {
    let as_read = read_codebase(codebase);
    let gives = |file: &String| {
        let to = |certainty| -> BTreeSet<String> {
            let edges = as_read.edges.iter().filter(|edge| edge.from == *file);
            let sure = edges.filter(|edge| edge.certainty == certainty);
            sure.map(|edge| edge.to.clone()).collect()
        };
        let certain = to(Certainty::Certain);
        let external = as_read.external.iter().filter(|edge| edge.file == *file);
        let missing = as_read.missing.iter().filter(|import| import.file == *file);
        Gives {
            module: module_name(file, codebase),
            possible: to(Certainty::Possible)
                .difference(&certain)
                .cloned()
                .collect(),
            certain,
            external: external.map(|edge| edge.package.clone()).collect(),
            missing: missing.map(|import| import.name.clone()).collect(),
        }
    };
    tree.asked
        .iter()
        .map(|file| (file.clone(), gives(file)))
        .collect()
}
