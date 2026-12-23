// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of maturin states of its roots (1.28 and 1.30 of `docs/spec/graph.md`).

use ports::{Reading, StatedRoot};

use super::folders::{joined, judging, placed};
use super::keys::{Table, Why, at, misread};
use crate::value::Value;

/// Returns what a project of maturin states (1.28): the folder that its `python-source` names, with the folder of the first part of the module that its `module-name` names under it as the path judged for it, where it names one; nothing where it names no folder. Whether the codebase holds a file there is the graph's to judge (1.32), and is not asked here.
///
/// # Errors
///
/// Where the file is invalid (1.30): a key that holds no text, a module's name with an empty part, or a folder written from the system's root or above the tree's top.
pub(super) fn reading(folder: &str, file: &Table) -> Result<Reading, Why> {
    let source_at = ["tool", "maturin", "python-source"];
    let name_at = ["tool", "maturin", "module-name"];
    let source = match at(file, &source_at)? {
        None => None,
        Some(Value::Text(path)) => Some(placed(folder, path)?),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(misread(&source_at)),
    };
    let package = match at(file, &name_at)? {
        None => None,
        Some(Value::Text(name)) if !name.split('.').any(str::is_empty) => name.split('.').next(),
        Some(Value::Text(_) | Value::List(_) | Value::Table(_) | Value::Other) => {
            return Err(misread(&name_at));
        }
    };
    let Some(root) = source else {
        return Ok(Reading::Nothing);
    };
    let judged = package.map_or_else(|| root.clone(), |first| joined(&root, first));
    Ok(judging(
        StatedRoot::judged_by(&root, &judged).into_iter().collect(),
    ))
}
