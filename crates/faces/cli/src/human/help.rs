// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a leaf's help: what the leaf does, how to call it, what each part of the call is, its examples and its exits, on a page that a person reads, made from the output alone.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use formats::{Description, Outcome, Output, plain};
use serde_json::Value;

/// How many characters a line of the page holds at most, but for one word that is longer.
const WIDTH: usize = 80;

/// Where the text after the word that opens a line begins.
const LEAD: usize = 7;

/// Returns whether `schema` is given by its name, or is one of several that each are.
fn by_name(schema: &Value) -> bool {
    match schema.get("anyOf").and_then(Value::as_array) {
        Some(several) => several.iter().all(by_name),
        None => schema.get("$ref").is_some(),
    }
}

/// Returns the parts of `template`, each as it is written: a word, and an option with its value.
fn parts(template: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for word in template.split(' ') {
        let value = word.starts_with('<')
            && parts.last().is_some_and(|last| {
                last.trim_start_matches('[').starts_with("--") && !last.contains(['<', ']'])
            });
        match parts.last_mut().filter(|_| value) {
            Some(option) => {
                option.push(' ');
                option.push_str(word);
            }
            None => parts.push(word.to_owned()),
        }
    }
    parts
}

/// Returns the name under which the line's `args` carry `part`, a part of a template with its brackets away: an option's, less its dashes, or a value's; none for a word that is neither.
fn argument(part: &str) -> Option<String> {
    if let Some(option) = part.strip_prefix("--") {
        let name = option.split(' ').next().unwrap_or(option);
        return Some(name.replace('-', "_"));
    }
    let name = part.strip_prefix('<')?.strip_suffix('>')?;
    Some(name.to_owned())
}

/// Writes `words`, one space apart, to `text` after `lead`, each line past the first `margin` characters in.
fn wrap(text: &mut String, lead: &str, words: &[String], margin: usize) {
    let mut line = format!("{lead:<margin$}");
    let mut empty = true;
    for word in words {
        if !empty && line.chars().count() + 1 + word.chars().count() > WIDTH {
            text.push_str(line.trim_end());
            text.push('\n');
            line = " ".repeat(margin);
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        line.push_str(word);
        empty = false;
    }
    text.push_str(line.trim_end());
    text.push('\n');
}

/// Returns the words of `value`, a text, each written plain; none where it is no text.
fn words(value: &Value) -> Option<Vec<String>> {
    Some(
        plain(value.as_str()?)
            .split(' ')
            .map(str::to_owned)
            .collect(),
    )
}

/// Returns the page of `leaf`, whose whole description `whole` asks for.
fn page(leaf: &Value, whole: &str) -> Option<String> {
    let mut page = String::new();
    wrap(&mut page, "", &words(leaf.get("description")?)?, 0);
    let template = parts(&plain(leaf.get("template")?.as_str()?));
    wrap(&mut page, "usage", &template, LEAD);

    let described = leaf.get("parameters")?.get("properties")?;
    let mut called = Vec::new();
    for part in &template {
        let label = part.trim_matches(['[', ']']);
        if let Some(name) = argument(label) {
            called.push((label, words(described.get(&name)?.get("description")?)?));
        }
    }
    let widest = called.iter().map(|(label, _)| label.chars().count()).max();
    let margin = widest.unwrap_or_default() + 4;
    for (label, described) in called {
        wrap(&mut page, &format!("  {label}"), &described, margin);
    }

    page.push_str("examples\n");
    for example in leaf.get("examples")?.as_array()? {
        // A `String` takes every write, so none of these can fail.
        let _ = writeln!(page, "  {}", plain(example.as_str()?));
    }
    let exits: Option<BTreeSet<(u64, &str)>> = leaf
        .get("errors")?
        .as_array()?
        .iter()
        .map(|error| {
            Some((
                error.get("exit_class")?.as_u64()?,
                error.get("code")?.as_str()?,
            ))
        })
        .collect();
    let exits = exits?.into_iter().map(|(class, code)| match code {
        "generic" => format!("{class} failed"),
        code => format!("{class} {}", plain(code).replace('_', " ")),
    });
    let exits = format!(
        "{}; a refusal says what happened and what to do",
        exits.collect::<Vec<_>>().join(", ")
    );
    let exits: Vec<String> = exits.split(' ').map(str::to_owned).collect();
    wrap(&mut page, "exits", &exits, LEAD);
    let more = format!("{whole}, for each refusal and the JSON Schema of the result");
    let more: Vec<String> = more.split(' ').map(str::to_owned).collect();
    wrap(&mut page, "more", &more, LEAD);
    Some(page)
}

/// Returns the rendering of a leaf's help, or nothing for any other output, a leaf described whole among them: that one is laid out field by field, since it is asked for by whoever reads each schema and each refusal.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    let leaf = result.get(Description::LEAF)?;
    if !by_name(leaf.get("result")?) {
        return None;
    }
    page(leaf, &plain(&output.next_actions().first()?.command))
}
