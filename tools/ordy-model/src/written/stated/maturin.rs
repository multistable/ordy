// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of maturin states of its roots (1.28 and 1.30 of `docs/spec/graph.md`).

use super::{Invalid, Reading, StatedRoot, Table, Value, at, joined, judging, placed};

/// Returns what a project of maturin states (1.28): the folder that its `python-source` names, with the folder of the first part of the module that its `module-name` names under it as the path judged for it, where it names one; nothing where it names no folder.
pub(super) fn reading(folder: &str, file: &Table) -> Result<Reading, Invalid> {
    let source = match at(file, &["tool", "maturin", "python-source"])? {
        None => None,
        Some(Value::Text(path)) => Some(placed(folder, path).ok_or(Invalid)?),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(Invalid),
    };
    let package = match at(file, &["tool", "maturin", "module-name"])? {
        None => None,
        Some(Value::Text(name)) => {
            if name.split('.').any(str::is_empty) {
                return Err(Invalid);
            }
            name.split('.').next()
        }
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(Invalid),
    };
    let Some(root) = source else {
        return Ok(Reading::Nothing);
    };
    let judged = match package {
        None => root.clone(),
        Some(first) => joined(&root, first),
    };
    Ok(judging(
        StatedRoot::judged_by(&root, &judged).into_iter().collect(),
    ))
}
