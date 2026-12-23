// SPDX-License-Identifier: MIT OR Apache-2.0
//! The renderer: which rendering an output takes, and each field of the line where none is its own.

use formats::{Output, plain};
use serde_json::Value;

use crate::human::fields::put;
use crate::human::{check, compatible, help, impact, profile, question, refused};

/// Returns the rendering of `output` for a person: each field of the line under its own name, in the line's order, nested fields indented, and every character that the line escapes written as its escape; or, for a refusal, what happened and what to do, for the tree, the page that lists the commands, for a leaf's help, the page that says how to call it, for a result that reads as a profile, the few lines that say what it counts, for the answer of a question, its chain or its members, and for a check, its findings, or import-linter's report.
///
/// It is made from the output alone, and its layout is no promise.
///
/// # Examples
///
/// ```
/// let tree = ordy_cli::tree(std::sync::Arc::new(run::InMemory::new()));
/// let answered = ordy_cli::answer(&tree, &["nope".to_owned()], None, "1.2.3");
/// let rendering = ordy_cli::render(answered.output());
/// assert!(rendering.starts_with("refused: "));
/// ```
#[must_use]
pub fn render(output: &Output) -> String {
    let rendering = refused::rendering(output)
        .or_else(|| help::rendering(output))
        .or_else(|| profile::rendering(output))
        .or_else(|| question::rendering(output))
        .or_else(|| check::rendering(output))
        .or_else(|| impact::rendering(output))
        .or_else(|| compatible::rendering(output));
    if let Some(rendering) = rendering {
        return rendering;
    }
    let mut text = String::new();
    if let Value::Object(fields) = output.value() {
        for (key, field) in &fields {
            put(&mut text, &format!("{}:", plain(key)), field, 0);
        }
    }
    text
}
