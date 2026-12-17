// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded text: one file of `tests/python/`, as it is written from what was recorded and as its lines say. `reader.rs` reads it back.

use std::fmt::Write as _;

use super::tree::Tree;

/// The lines that open every recorded file, save the name of the
/// interpreter, which stands where `{interpreter}` does.
pub(super) const OPENING: &str = "\
# SPDX-License-Identifier: MIT OR Apache-2.0
# What CPython itself loads for one import statement of one file of a small
# tree, on one order of the tree's roots: recorded from real runs, never typed.
# Recorded by {interpreter}, isolated (`-I -S -B`), with:
#     cargo run -p ordy-model --example record -- <python>
# `tree` opens a tree. `roots` names its roots, each a folder from the top (`.`
# is the top): every order of those before the bar is recorded, and those after
# it stand last on every order. `project` names a folder and the roots that it
# gives, in its own order, which Python does not read. Then the tree's files:
# `<path>: <what it holds>` for a file of one statement, where `path <place>`
# is an assignment to `__path__`, `binds <name>` an assignment to a name and
# `defines <name>` a function, each written in Python as `src/recorded/tree.rs`
# says, and two of them with `; ` between for a file that holds the first and
# under it the second; `empty:` and the paths of the empty files; and
# `ask <path>: <statement>` for a file whose one statement is asked.
# Under each `ask`, one line for each answer: the orders that give it, the
# roots of each joined by `>`, or `*` for every order of the tree; `=`; in
# brackets the name by which that path gives the file, as which it ran, or `-`
# where the path gives it by no name and it ran as a script; the file that
# Python then holds for each prefix of the name that the statement asks for, in
# the name's order, `-` for a package with no file, and last the module that a
# `from` statement imports, where Python holds one; and after `!` the error
# that the statement raised, as Python names it: `ModuleNotFoundError` and its
# `name`, `ImportError` with its `name` and its `name_from`, or `ImportError`
# and its message.
# To check one answer by hand: make the tree's files, start the interpreter as
# `python -I -S -B` in an empty folder, put the roots first on `sys.path` in
# their order, import the module named in the brackets, and read `sys.modules`.
";

/// The error that a statement raised, as Python names it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fails {
    /// `ModuleNotFoundError`, with the dotted name that Python did not
    /// find, its `name`.
    NoModule(String),
    /// `ImportError` of a name that a module does not give.
    NoName {
        /// The module that was asked for the name, the error's `name`.
        from: String,
        /// The name that it does not give, the error's `name_from`.
        name: String,
    },
    /// `ImportError` that carries no name, with its message.
    Refused(String),
}

/// What Python said of one statement on one order, run as one module.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Answer {
    /// The name by which the path gives the file, as which it ran; none
    /// where the path gives it by no name, and it ran as a script.
    pub module: Option<String>,
    /// What Python holds for each prefix of the name asked for, in the
    /// name's order, up to the first that it lacks: a file, or none for a
    /// package with no file; and last the module that a `from` statement
    /// imports, where Python holds one.
    pub loaded: Vec<Option<String>>,
    /// The error that the statement raised, where it raised one.
    pub fails: Option<Fails>,
}

/// One file's statement, with Python's answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// The file whose statement is asked.
    pub file: String,
    /// Each answer with its order, one of [`Tree::orders`], in the orders'
    /// order and then by the module's name: one for each name by which
    /// that order's path gives the file.
    pub answers: Vec<(Vec<String>, Answer)>,
}

/// One tree with Python's answers to its questions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    /// The tree.
    pub tree: Tree,
    /// Its questions, in the order of [`Tree::asked`].
    pub questions: Vec<Question>,
}

/// One recorded file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// The interpreter that answered, by its own name and version.
    pub interpreter: String,
    /// Each tree, in the file's order.
    pub trees: Vec<Recorded>,
}

/// Why a text is no recorded file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    /// The line that is at fault, counted from 1; the line after the last
    /// where the text ends too soon.
    pub line: usize,
    /// What is at fault there.
    pub what: String,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.what)
    }
}

impl Recording {
    /// Returns how many answers the recording holds.
    #[must_use]
    pub fn answers(&self) -> usize {
        let questions = self.trees.iter().flat_map(|recorded| &recorded.questions);
        questions.map(|question| question.answers.len()).sum()
    }
}

/// Returns `answer` as one line says it, after the `=`.
fn said(answer: &Answer) -> String {
    let mut line = format!("[{}]", answer.module.as_deref().unwrap_or("-"));
    for loaded in &answer.loaded {
        line.push(' ');
        line.push_str(loaded.as_deref().unwrap_or("-"));
    }
    match &answer.fails {
        None => {}
        Some(Fails::NoModule(name)) => {
            let _ = write!(line, " ! ModuleNotFoundError {name}");
        }
        Some(Fails::NoName { from, name }) => {
            let _ = write!(line, " ! ImportError {from} {name}");
        }
        Some(Fails::Refused(message)) => {
            let _ = write!(line, " ! ImportError \"{message}\"");
        }
    }
    line
}

/// Writes the answers of `question` into `text`: one line for each
/// answer, with the orders that give it, in the order of the first of
/// them, or `*` where every order of `tree` gives it.
fn answers(text: &mut String, tree: &Tree, question: &Question) {
    let orders = tree.orders();
    let mut lines: Vec<(&Answer, Vec<&Vec<String>>)> = Vec::new();
    for (order, answer) in &question.answers {
        match lines.iter_mut().find(|(said, _)| *said == answer) {
            Some((_, giving)) => giving.push(order),
            None => lines.push((answer, vec![order])),
        }
    }
    for (answer, giving) in lines {
        let every =
            giving.len() == orders.len() && giving.iter().zip(&orders).all(|(a, b)| *a == b);
        let spelled: Vec<String> = giving.iter().map(|order| tree.spelled(order)).collect();
        let which = if every {
            "*".to_owned()
        } else {
            spelled.join(" ")
        };
        let _ = writeln!(text, "  {which} = {}", said(answer));
    }
}

/// Writes `recorded` into `text`: the tree as its lines describe it, and
/// each question with its answers.
fn tree(text: &mut String, recorded: &Recorded) {
    let tree = &recorded.tree;
    let _ = writeln!(text, "tree {}", tree.name);
    let bar = if tree.last.is_empty() { "" } else { " | " };
    let _ = writeln!(
        text,
        "roots {}{bar}{}",
        tree.roots.join(" "),
        tree.last.join(" ")
    );
    for (folder, gives) in &tree.projects {
        let _ = writeln!(text, "project {folder}: {}", gives.join(" "));
    }
    let mut empty = Vec::new();
    for (path, holds) in &tree.files {
        match holds.written() {
            None => empty.push(path.as_str()),
            Some(_) if tree.asked.contains(path) => {}
            Some(written) => {
                let _ = writeln!(text, "{path}: {written}");
            }
        }
    }
    if !empty.is_empty() {
        let _ = writeln!(text, "empty: {}", empty.join(" "));
    }
    for question in &recorded.questions {
        let written = tree
            .text(&question.file)
            .and_then(super::tree::Text::written);
        let _ = writeln!(
            text,
            "ask {}: {}",
            question.file,
            written.unwrap_or_default()
        );
        answers(text, tree, question);
    }
}

/// Returns the text of `recording`: its opening lines, each tree, and a
/// last line that counts the trees and the answers, so that a text cut
/// short is no recorded file.
#[must_use]
pub fn written(recording: &Recording) -> String {
    let mut text = OPENING.replace("{interpreter}", &recording.interpreter);
    for recorded in &recording.trees {
        tree(&mut text, recorded);
    }
    let _ = writeln!(
        text,
        "end {} trees, {} answers",
        recording.trees.len(),
        recording.answers()
    );
    text
}
