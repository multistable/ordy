// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the recorded text: each line as `text.rs` writes it, and a text whose opening lines or whose last line are gone is no recorded file.

use super::text::{Answer, Fails, Fault, OPENING, Question, Recorded, Recording};
use super::tree::{Text, Tree};

/// The word that stands for the interpreter in the opening lines.
const INTERPRETER: &str = "{interpreter}";

/// Returns the interpreter that the opening lines of `lines` name, having
/// taken those lines; a fault where a line is not the opening's.
fn opening<'text>(lines: &mut impl Iterator<Item = (usize, &'text str)>) -> Result<String, Fault> {
    let mut interpreter = None;
    for (at, expected) in OPENING.lines().enumerate() {
        let number = at.saturating_add(1);
        let line = lines.next().map_or("", |(_, line)| line);
        let named = expected
            .split_once(INTERPRETER)
            .and_then(|(before, after)| {
                let name = line.strip_prefix(before)?.strip_suffix(after)?;
                (!name.is_empty()).then(|| name.to_owned())
            });
        if named.is_none() && line != expected {
            let what = format!("the opening has `{expected}` here");
            return Err(Fault { line: number, what });
        }
        interpreter = interpreter.or(named);
    }
    interpreter.ok_or_else(|| Fault {
        line: 1,
        what: "the opening names no interpreter".to_owned(),
    })
}

/// Returns the error that `written` names after the `!` of an answer.
fn fails(written: &str) -> Option<Fails> {
    if let Some(name) = written.strip_prefix("ModuleNotFoundError ") {
        return Some(Fails::NoModule(name.to_owned()));
    }
    let said = written.strip_prefix("ImportError ")?;
    if let Some(message) = said
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        return Some(Fails::Refused(message.to_owned()));
    }
    let (from, name) = said.split_once(' ')?;
    Some(Fails::NoName {
        from: from.to_owned(),
        name: name.to_owned(),
    })
}

impl Answer {
    /// Returns the answer that `written` says, as it stands after the `=`
    /// of its line; none where it says none.
    #[must_use]
    pub fn read(written: &str) -> Option<Self> {
        let (said, raised) = match written.split_once(" ! ") {
            Some((said, raised)) => (said, Some(fails(raised)?)),
            None => (written, None),
        };
        let mut words = said.split(' ');
        let module = words.next()?.strip_prefix('[')?.strip_suffix(']')?;
        let loaded = words.map(|word| (word != "-").then(|| word.to_owned()));
        Some(Self {
            module: (module != "-").then(|| module.to_owned()),
            loaded: loaded.collect(),
            fails: raised,
        })
    }
}

/// A recorded file as it is read, line by line.
#[derive(Default)]
struct Read {
    /// The trees read whole.
    trees: Vec<Recorded>,
    /// The tree whose lines are being read.
    tree: Option<Recorded>,
    /// What the last line counts, once it is read: trees and answers.
    counted: Option<(usize, usize)>,
}

impl Read {
    /// Closes the tree whose lines are read: its files stand in the order
    /// of their paths, and each question's answers in the orders' order.
    fn close(&mut self) {
        let Some(mut recorded) = self.tree.take() else {
            return;
        };
        recorded.tree.files.sort();
        let orders = recorded.tree.orders();
        for question in &mut recorded.questions {
            question.answers.sort_by_key(|(order, answer)| {
                let place = orders.iter().position(|one| one == order);
                (place, answer.module.clone())
            });
        }
        self.trees.push(recorded);
    }

    /// Reads the line of a tree's description, `words` after its first
    /// word `word`, into the tree that is open.
    fn described(&mut self, word: &str, words: &str) -> Result<(), String> {
        let open = self.tree.as_mut().ok_or("no tree is open here")?;
        let tree = &mut open.tree;
        let listed = |words: &str| -> Vec<String> {
            let words = words.split(' ').filter(|word| !word.is_empty());
            words.map(str::to_owned).collect()
        };
        match word {
            "roots" => {
                let (ordered, last) = words.split_once(" | ").unwrap_or((words, ""));
                tree.roots = listed(ordered);
                tree.last = listed(last);
            }
            "project" => {
                let (folder, gives) = words.split_once(": ").ok_or("a project gives roots")?;
                tree.projects.push((folder.to_owned(), listed(gives)));
            }
            "empty:" => {
                let empty = listed(words).into_iter().map(|path| (path, Text::Nothing));
                tree.files.extend(empty);
            }
            "ask" => {
                let (path, written) = words.split_once(": ").ok_or("a file asks a statement")?;
                let text = Text::read(written).filter(|text| matches!(text, Text::Import(_)));
                let text = text.ok_or_else(|| format!("`{written}` is no import statement"))?;
                tree.files.push((path.to_owned(), text));
                tree.asked.push(path.to_owned());
                open.questions.push(Question {
                    file: path.to_owned(),
                    answers: Vec::new(),
                });
            }
            path => {
                let path = path
                    .strip_suffix(':')
                    .ok_or("this line opens with no word of the text")?;
                let text = Text::read(words)
                    .ok_or_else(|| format!("`{words}` is nothing that a file holds"))?;
                tree.files.push((path.to_owned(), text));
            }
        }
        Ok(())
    }

    /// Reads the line of one answer, `line` without its two spaces, into
    /// the question that is open: for each order that it names, or for
    /// every order of the tree.
    fn answered(&mut self, line: &str) -> Result<(), String> {
        let open = self.tree.as_mut().ok_or("no tree is open here")?;
        let orders = open.tree.orders();
        let (which, said) = line
            .split_once(" = ")
            .ok_or("an answer has orders, `=` and what Python said")?;
        let said = Answer::read(said).ok_or_else(|| format!("`{said}` is no answer"))?;
        let giving: Vec<Vec<String>> = if which == "*" {
            orders
        } else {
            let spelled = which.split(' ');
            let found = spelled.map(|spelled| {
                let order = orders
                    .iter()
                    .find(|order| open.tree.spelled(order) == spelled);
                order
                    .cloned()
                    .ok_or_else(|| format!("`{spelled}` is no order of the tree's roots"))
            });
            found.collect::<Result<_, _>>()?
        };
        let question = open
            .questions
            .last_mut()
            .ok_or("no question is open here")?;
        for order in giving {
            question.answers.push((order, said.clone()));
        }
        Ok(())
    }

    /// Reads one line after the opening.
    fn line(&mut self, line: &str) -> Result<(), String> {
        if self.counted.is_some() {
            return Err("a line stands after the last".to_owned());
        }
        if let Some(said) = line.strip_prefix("  ") {
            return self.answered(said);
        }
        let (word, words) = line.split_once(' ').ok_or("this line holds one word")?;
        match word {
            "tree" => {
                self.close();
                let tree = Tree {
                    name: words.to_owned(),
                    roots: Vec::new(),
                    last: Vec::new(),
                    projects: Vec::new(),
                    files: Vec::new(),
                    asked: Vec::new(),
                };
                let questions = Vec::new();
                self.tree = Some(Recorded { tree, questions });
            }
            "end" => {
                self.close();
                let counts = words
                    .strip_suffix(" answers")
                    .and_then(|counts| counts.split_once(" trees, "));
                let counts = counts.and_then(|(trees, answers)| {
                    Some((trees.parse().ok()?, answers.parse().ok()?))
                });
                self.counted = Some(counts.ok_or("the last line counts trees and answers")?);
            }
            _ => self.described(word, words)?,
        }
        Ok(())
    }
}

/// Returns the recorded file that `text` is, or the first fault that
/// makes it none: an opening line that is not the opening's, a line that
/// the text does not write, an order that is none of its tree's, and a
/// text that does not end with the line that counts its trees and its
/// answers, or whose counts are not what it holds.
///
/// # Errors
///
/// Returns the first [`Fault`] of the text.
pub fn read(text: &str) -> Result<Recording, Fault> {
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(at, line)| (at.saturating_add(1), line));
    let interpreter = opening(&mut lines)?;
    let mut read = Read::default();
    let mut last = OPENING.lines().count();
    for (number, line) in lines {
        read.line(line)
            .map_err(|what| Fault { line: number, what })?;
        last = number;
    }
    let recording = Recording {
        interpreter,
        trees: read.trees,
    };
    let after = last.saturating_add(1);
    match read.counted {
        None => Err(Fault {
            line: after,
            what: "the text is cut short: its last line counts its trees and its answers"
                .to_owned(),
        }),
        Some(counted) if counted != (recording.trees.len(), recording.answers()) => Err(Fault {
            line: last,
            what: format!(
                "the text holds {} trees and {} answers, and its last line counts otherwise",
                recording.trees.len(),
                recording.answers()
            ),
        }),
        Some(_) => Ok(recording),
    }
}
