// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answer to one command line: what to write, where, and the status to exit with.

use std::ffi::OsStr;

use formats::{ExitClass, Outcome, Output, PROGRAM, Refusal};
use serde_json::{Map, Value, json};

use crate::answer::form::{EXPECTED, asked};
use crate::line::{Asks, Line, Read, echo, named_path, read, texts, written};
use crate::{Asking, DESCRIBE, Form, HUMAN, OUTPUT, Tree, describe, render};

/// The stream that an answer is written to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    /// Standard output: the one line, always, and the rendering of a result.
    Output,
    /// Standard error: the rendering of a refusal.
    Error,
}

/// The answer to a command line: the one output, the form that the caller asked for, and each note for standard error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    output: Output,
    form: Form,
    failed: Option<ExitClass>,
    notes: Vec<String>,
}

impl Answered {
    /// Returns the one output.
    #[must_use]
    pub const fn output(&self) -> &Output {
        &self.output
    }

    /// Returns the form that the caller asked for.
    #[must_use]
    pub const fn form(&self) -> Form {
        self.form
    }

    /// Returns each note for standard error, one line each with no line feed, which no output holds and no exit follows (1.4 of `docs/spec/output.md`): none, but where the leaf wrote one, as `impact` does of a recording of a deprecated version.
    #[must_use]
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Returns the text to write: the one line and its line feed, or the rendering for a person.
    #[must_use]
    pub fn text(&self) -> String {
        match self.form {
            Form::Json => format!("{}\n", self.output.line()),
            Form::Human => render(&self.output),
        }
    }

    /// Returns the stream to write the text to: standard output, but for the rendering of a refusal, which goes to standard error.
    #[must_use]
    pub const fn stream(&self) -> Stream {
        match (self.form, self.output.outcome()) {
            (Form::Human, Outcome::Refusal { .. }) => Stream::Error,
            (Form::Json, Outcome::Result { .. } | Outcome::Refusal { .. })
            | (Form::Human, Outcome::Result { .. }) => Stream::Output,
        }
    }

    /// Returns the status to exit with: the number of the output's exit class, or of the class that the leaf's result says it exits with where what it checks failed, as `check`'s does where a held rule has a new breach, or a contract is not kept.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match self.failed {
            Some(class) => class.number(),
            None => self.output.exit_class().number(),
        }
    }
}

/// Returns the program's version as an output: `version`, under the program's name alone, with no argument, and the list of the tree as the one command that may follow.
fn versioned(version: &str) -> Output {
    let outcome = Outcome::Result {
        args: Map::new(),
        result: json!({ "version": version }),
    };
    Output::new(PROGRAM.to_owned(), outcome, vec![Tree::listing()])
}

/// Returns the answer to a command line that calls a leaf, under `setting`, for the program at `version`: its arguments are those that its words give, and each of its own options, under the option's name less its `--`, carried as an output carries a caller's text, a switch as `true`.
fn called(tree: &Tree, line: &Line<'_>, setting: Option<&str>, version: &str) -> Answered {
    let described = line.asks == Asks::Help;
    let (path, args) = if described {
        let mut args = Map::new();
        if line.named {
            let named = line.command.leaf().path.clone();
            args.insert("name".to_owned(), Value::from(named));
        }
        (DESCRIBE, args)
    } else {
        let mut args = line.command.resolve(&line.words);
        for (name, value) in &line.options {
            // An option's key is its name without its dashes, each dash inside it written `_`, as `--exit-zero` is `exit_zero`.
            let key = name.trim_start_matches('-').replace('-', "_");
            let value = if line.command.switches().contains(&name.as_str()) {
                Value::Bool(true)
            } else {
                Value::from(echo(value))
            };
            args.insert(key, value);
        }
        (line.command.leaf().path.as_str(), args)
    };
    let command = format!("{PROGRAM} {path}");
    let form = |set: Option<Form>| {
        if line.human {
            Form::Human
        } else {
            set.unwrap_or(Form::Json)
        }
    };
    match asked(setting) {
        Err(value) => {
            let refusal = Refusal::invalid_setting(OUTPUT, &echo(value), EXPECTED);
            let outcome = Outcome::Refusal {
                args: Some(args),
                refusal,
            };
            Answered {
                output: Output::new(command, outcome, Vec::new()),
                form: form(None),
                failed: None,
                notes: Vec::new(),
            }
        }
        Ok(set) if line.asks == Asks::Version => Answered {
            output: versioned(version),
            form: form(set),
            failed: None,
            notes: Vec::new(),
        },
        Ok(set) => {
            let ((outcome, next_actions), notes) = if described {
                (describe::help(tree, args), Vec::new())
            } else if let Some(refusal) = line.misused.clone() {
                let path = line.command.leaf().path.as_str();
                let outcome = Outcome::Refusal {
                    args: Some(args),
                    refusal,
                };
                let next = vec![Tree::describing(path), Tree::listing()];
                ((outcome, next), Vec::new())
            } else {
                let asking = Asking {
                    tree,
                    version,
                    words: &line.words,
                    options: &line.options,
                };
                line.command.run(asking, args)
            };
            let failed = line.command.fails(&outcome);
            Answered {
                output: Output::new(command, outcome, next_actions),
                form: form(set),
                failed,
                notes,
            }
        }
    }
}

/// Returns the answer to `words`, whose word at `place` is the first that is not text: the refusal `invalid_word`, under the program's name and the path of the leaf that the words before it name, or the name alone where they name none, with no argument, and the list of the tree as the one command that may follow; in the rendering for a person where a word that is text asks for it, and else in the form that `setting` asks for.
fn untold<W: AsRef<OsStr>>(
    tree: &Tree,
    words: &[W],
    place: usize,
    setting: Option<&str>,
) -> Answered {
    let before = words
        .get(..place.saturating_sub(1))
        .and_then(|before| texts(before).ok())
        .unwrap_or_default();
    let command = named_path(tree, &before)
        .map_or_else(|| PROGRAM.to_owned(), |path| format!("{PROGRAM} {path}"));
    let human = words.iter().any(|word| word.as_ref() == HUMAN);
    let form = if human {
        Form::Human
    } else {
        asked(setting).ok().flatten().unwrap_or(Form::Json)
    };
    let outcome = Outcome::Refusal {
        args: None,
        refusal: Refusal::invalid_word(&place.to_string()),
    };
    Answered {
        output: Output::new(command, outcome, vec![Tree::listing()]),
        form,
        failed: None,
        notes: Vec::new(),
    }
}

/// Answers `words`, the command line after the program's name, on `tree`, under `setting`, the value of the variable [`OUTPUT`] when it is set, for the program at `version`.
///
/// The answer is always an output: a command line that is refused is answered with
/// its refusal. Nothing is read from the process and nothing is written.
/// The words and the setting are taken as the process hands them, and no
/// byte of them is replaced: a command line with a word that is not text is
/// refused `invalid_word` before any leaf reads a word, and a setting
/// that the variable does not take is refused `invalid_setting`, written
/// with each byte that is no UTF-8 as `\x` and two hexadecimal digits and
/// each backslash as two.
/// `version` is the program's, which its host gives: a command line that asks for
/// the version is answered with it, and no leaf runs.
///
/// # Examples
///
/// ```
/// let tree = ordy_cli::tree(std::sync::Arc::new(run::InMemory::new()));
/// let answered = ordy_cli::answer(&tree, &["--human"], None, "1.2.3");
/// assert_eq!(answered.form(), ordy_cli::Form::Human);
/// assert_eq!(answered.exit(), 0);
/// ```
#[must_use]
pub fn answer<W: AsRef<OsStr>>(
    tree: &Tree,
    words: &[W],
    setting: Option<&OsStr>,
    version: &str,
) -> Answered {
    let setting = setting.map(written);
    let setting = setting.as_deref();
    let words = match texts(words) {
        Ok(words) => words,
        Err(place) => return untold(tree, words, place, setting),
    };
    match read(tree, &words) {
        Read::Call(line) => called(tree, &line, setting, version),
        Read::Refused {
            command,
            refusal,
            next_actions,
            human,
        } => {
            let form = if human {
                Form::Human
            } else {
                asked(setting).ok().flatten().unwrap_or(Form::Json)
            };
            let outcome = Outcome::Refusal {
                args: None,
                refusal,
            };
            Answered {
                output: Output::new(command, outcome, next_actions),
                form,
                failed: None,
                notes: Vec::new(),
            }
        }
    }
}
