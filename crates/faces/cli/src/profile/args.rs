// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the words of `profile` become its arguments, and the graph that it asks of.

use ::run::Asked;
use serde_json::{Map, Value};

use crate::line::echo;

/// The option that names the revision whose files are read.
pub(crate) const AT: &str = "--at";

/// The option that names the file that the graph's snapshot is written to.
pub(crate) const SNAPSHOT: &str = "--snapshot";

/// The options that name a cut's two sets: the files whose imports it takes, and the files they import.
pub(crate) const CUT: [&str; 2] = ["--cut", "--to"];

/// Returns the folder that `words` name, the words joined by one space, or nothing when there is no word.
fn folder(words: &[String]) -> Option<String> {
    (!words.is_empty()).then(|| words.join(" "))
}

/// Returns the arguments that `words` give: `folder`, carried as an output carries a caller's text, or nothing when there is no word.
pub(crate) fn resolve(words: &[String]) -> Map<String, Value> {
    let mut args = Map::new();
    if let Some(folder) = folder(words) {
        args.insert("folder".to_owned(), Value::from(echo(&folder)));
    }
    args
}

/// Returns the file that `--snapshot` names, whole, where it is given.
pub(crate) fn snapshot(options: &[(String, String)]) -> Option<&str> {
    options
        .iter()
        .find(|(name, _)| name == SNAPSHOT)
        .map(|(_, value)| value.as_str())
}

/// Returns the graph that `words` and `options` ask of: the one of the folder that the words name, whole, or of the current folder when there is no word; of the files at the revision that `--at` names, whole, where it is given, and else of the files as they stand; with the cut of the two sets that `--cut` and `--to` name, each whole, where both are given. Where one is given alone, the option of the other.
pub(crate) fn asked(words: &[String], options: &[(String, String)]) -> Result<Asked, &'static str> {
    let asked = folder(words).map_or_else(Asked::here, Asked::at);
    let revision = options
        .iter()
        .find(|(name, _)| name == AT)
        .map(|(_, value)| value.clone());
    let asked = match revision {
        Some(name) => asked.at_revision(name),
        None => asked,
    };
    let [from, to] = CUT.map(|name| options.iter().find(|(option, _)| option == name));
    match (from, to) {
        (Some((_, from)), Some((_, to))) => Ok(asked.with_cut(from, to)),
        (None, None) => Ok(asked),
        (_, None) => Err(CUT[1]),
        (None, _) => Err(CUT[0]),
    }
}
