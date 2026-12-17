// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fold worked by hand, each time on a tree small enough to work without a program, each answer written as a line of the recorded text says it and being what Python gives such a tree: `allowed.rs` holds which orders are allowed under each of the three things that may be taken as known; `counted.rs` which of them count, and what is folded of a statement that fails; `roots.rs` a project's own order of roots, a root that two projects give, and where there is no fold.

use super::super::{
    Answer, Failing, Folded, Gives, Policy, Question, Recorded, Text, Tree, folded,
};
use super::gives;

/// The error of a statement with a level in a file that ran as a script.
const NO_PACKAGE: &str = "! ImportError \"attempted relative import with no known parent package\"";

/// Returns the words of `spelled`, which a space parts.
fn words(spelled: &str) -> Vec<String> {
    spelled
        .split(' ')
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Returns a tree made by hand with its answers: `roots` in every order
/// and then `last`; each of `projects`, a folder and the roots that it
/// gives; each of `files`, a path and what it holds as the text spells
/// it; and each of `asked`, a file with, for each order that the text
/// spells, one answer as a line of the text says it.
pub(super) fn answered(
    roots: &str,
    last: &str,
    projects: &[(&str, &str)],
    files: &[(&str, &str)],
    asked: &[(&str, &[(&str, &str)])],
) -> Recorded {
    let mut held: Vec<(String, Text)> = files
        .iter()
        .map(|(path, written)| {
            (
                (*path).to_owned(),
                Text::read(written).unwrap_or(Text::Nothing),
            )
        })
        .collect();
    held.sort();
    let tree = Tree {
        name: "by-hand".to_owned(),
        roots: words(roots),
        last: words(last),
        projects: projects
            .iter()
            .map(|(folder, gives)| ((*folder).to_owned(), words(gives)))
            .collect(),
        files: held,
        asked: asked.iter().map(|(file, _)| (*file).to_owned()).collect(),
    };
    let orders = tree.orders();
    let questions = asked.iter().map(|(file, answers)| Question {
        file: (*file).to_owned(),
        answers: answers
            .iter()
            .map(|(order, said)| {
                let order = orders
                    .iter()
                    .find(|one| tree.spelled(one) == *order)
                    .unwrap();
                (order.clone(), Answer::read(said).unwrap())
            })
            .collect(),
    });
    let questions = questions.collect();
    Recorded { tree, questions }
}

/// Returns the fold of `file` under `policy`; none where there is none.
fn fold(recorded: &Recorded, file: &str, policy: &Policy) -> Option<Folded> {
    folded(recorded, file, policy)
}

/// Returns a fold: what it gives, on how many orders the statement
/// fails, and how many orders are allowed and counted.
fn held(gives: Gives, fails: Failing, allowed: usize, counted: usize) -> Folded {
    Folded {
        gives,
        fails,
        allowed,
        counted,
    }
}

pub(super) mod allowed;
pub(super) mod counted;
mod roots;
