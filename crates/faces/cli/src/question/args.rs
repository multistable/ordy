// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the words and the options of a question's leaf become its arguments, and the question that they ask.

use ::run::{Asked, Question};
use serde_json::{Map, Value};

use crate::line::echo;

use super::leaf::AT;

/// Returns the set that `words` write, joined by one space, or nothing where there is no word.
fn joined(words: &[String]) -> Option<String> {
    (!words.is_empty()).then(|| words.join(" "))
}

/// Returns the arguments that `words` give under `key`, carried as an output carries a caller's text.
fn under(key: &str, words: &[String]) -> Map<String, Value> {
    let mut args = Map::new();
    if let Some(set) = joined(words) {
        args.insert(key.to_owned(), Value::from(echo(&set)));
    }
    args
}

/// Returns the arguments that `words` give to `why` and `reach`: `from`.
pub(crate) fn from(words: &[String]) -> Map<String, Value> {
    under("from", words)
}

/// Returns the arguments that `words` give to `dependents`: `to`.
pub(crate) fn to(words: &[String]) -> Map<String, Value> {
    under("to", words)
}

/// Returns the arguments that `words` give to `query`: `selector`.
pub(crate) fn selector(words: &[String]) -> Map<String, Value> {
    under("selector", words)
}

/// Returns the value of `option` among `options`, whole, where it is given.
fn valued(options: &[(String, String)], option: &str) -> Option<String> {
    options
        .iter()
        .find(|(name, _)| name == option)
        .map(|(_, value)| value.clone())
}

/// Returns the graph that `options` ask of: that of the repository that holds the current folder, of the files at the revision that `--at` names, whole, where it is given, and else of the files as they stand.
pub(crate) fn asked(options: &[(String, String)]) -> Asked {
    match valued(options, AT) {
        Some(name) => Asked::here().at_revision(name),
        None => Asked::here(),
    }
}

/// Returns the question that `words` and `options` ask, each whole as it was given; none where there is no word.
pub(crate) fn question(words: &[String], options: &[(String, String)]) -> Option<Question> {
    Some(Question {
        asked: joined(words)?,
        to: valued(options, "--to"),
        when: valued(options, "--when"),
        avoiding: valued(options, "--avoiding"),
        only: valued(options, "--only"),
        exclude: valued(options, "--exclude"),
    })
}
