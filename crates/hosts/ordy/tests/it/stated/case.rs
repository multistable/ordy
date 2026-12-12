// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case of `docs/spec/cases/` as the tests that run its second layer read it: its layers, the history and the tree that the second states, made with `git`, and what the program prints for each of its command lines.
//!
//! The case's two layers are its blocks fenced as `toml layer-1` and
//! `toml layer-2`, each from the line that opens it to the next line that
//! is a fence alone, as the case writes them; `tools/replay` reads them as a
//! parser of Markdown does, and holds the first layer on the model.

use std::path::Path;
use std::process::Output;

use toml::de::{DeTable, DeValue};

use crate::lines::git;
use crate::profile::{placed, ran};

/// What the program printed for a line, by the line's words.
pub(crate) type Printed = Vec<(Vec<String>, Output)>;

/// Returns the text of the block of `case` whose info string is `info`: the lines between the fence that opens it and the next fence.
pub(crate) fn block(case: &str, info: &str) -> String {
    let opening = format!("```{info}");
    case.lines()
        .skip_while(|line| *line != opening)
        .skip(1)
        .take_while(|line| *line != "```")
        .flat_map(|line| [line, "\n"])
        .collect()
}

/// Returns the value at `key` of `table`.
pub(crate) fn at<'a, 't>(table: &'a DeTable<'t>, key: &str) -> Result<&'a DeValue<'t>, String> {
    table
        .iter()
        .find(|(name, _)| name.get_ref() == key)
        .map(|(_, value)| value.get_ref())
        .ok_or_else(|| format!("the case's table lacks `{key}`"))
}

/// Returns the text of `value`.
pub(crate) fn text<'a>(value: &'a DeValue<'_>) -> Result<&'a str, String> {
    value.as_str().ok_or_else(|| format!("no text: {value:?}"))
}

/// Returns the tables of the list `value`.
pub(crate) fn tables<'a, 't>(value: &'a DeValue<'t>) -> Result<Vec<&'a DeTable<'t>>, String> {
    let list = value
        .as_array()
        .ok_or_else(|| format!("no list: {value:?}"))?;
    Ok(list
        .iter()
        .filter_map(|item| item.get_ref().as_table())
        .collect())
}

/// Returns each file of the table `value`, by its path, with its text.
fn files<'a>(value: &'a DeValue<'_>) -> Result<Vec<(&'a str, &'a str)>, String> {
    let table = value
        .as_table()
        .ok_or_else(|| format!("no table: {value:?}"))?;
    table
        .iter()
        .map(|(path, file)| Ok((path.get_ref().as_ref(), text(file.get_ref())?)))
        .collect()
}

/// Makes at `folder`, as the user whose home is `home`, the history that `history` states and the working tree that `tree` gives: one commit of `history.commit`'s files, which `HEAD` and the remote's default branch name, `refs/remotes/<remote>/HEAD` pointing at that branch; then the working tree's files, each as `tree` gives it, recorded in no commit, save that `<commit>` in a file's text is written as the id that `git` gave that commit. Returns whether `git` made each.
pub(crate) fn made(
    (folder, home): (&Path, &Path),
    history: &DeTable<'_>,
    tree: &DeValue<'_>,
) -> Result<Vec<bool>, String> {
    let (remote, branch) = (text(at(history, "remote")?)?, text(at(history, "branch")?)?);
    let ran = |words: &[&str]| git(folder, home, words).map_err(|error| error.to_string());
    let mut made = vec![ran(&["init", "--quiet"])?];
    for (path, file) in files(at(history, "commit")?)? {
        placed(folder, path, file).map_err(|error| error.to_string())?;
    }
    let tracking = format!("refs/remotes/{remote}/{branch}");
    let pointer = format!("refs/remotes/{remote}/HEAD");
    for words in [
        &["add", "--all"][..],
        &["commit", "--quiet", "--no-verify", "-m", "base"],
        &["update-ref", &tracking, "HEAD"],
        &["symbolic-ref", &pointer, &tracking],
    ] {
        made.push(ran(words)?);
    }
    let head = crate::profile::ran("git", &["rev-parse", "HEAD"], folder, &[("HOME", home)]);
    let head = head.map_err(|error| error.to_string())?;
    let id = String::from_utf8_lossy(&head.stdout).trim().to_owned();
    made.push(head.status.success());
    for (path, file) in files(tree)? {
        let file = file.replace("<commit>", &id);
        placed(folder, path, &file).map_err(|error| error.to_string())?;
    }
    Ok(made)
}

/// Returns what the program printed for each command line of the second layer `layer`, by its words, run in `folder` as the user whose home is `home`, with each line whose exit is not the one that the case states.
pub(crate) fn answered(
    (folder, home): (&Path, &Path),
    layer: &DeTable<'_>,
) -> Result<(Vec<String>, Printed), String> {
    let (mut wrong, mut answered) = (Vec::new(), Vec::new());
    for command in tables(at(layer, "commands")?)? {
        let words = at(command, "words")?
            .as_array()
            .ok_or("no list of words")?
            .iter()
            .map(|word| text(word.get_ref()).map(str::to_owned))
            .collect::<Result<Vec<String>, String>>()?;
        let exit = at(command, "exit")?
            .as_integer()
            .map(toml::de::DeInteger::as_str);
        let printed = ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words,
            folder,
            &[("HOME", home)],
        )
        .map_err(|error| error.to_string())?;
        let code = printed.status.code().map(|code| code.to_string());
        if code.as_deref() != exit {
            let line = text(at(command, "line")?)?;
            wrong.push(format!("`{line}` exits {code:?}"));
        }
        answered.push((words, printed));
    }
    Ok((wrong, answered))
}
