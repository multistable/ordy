// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of the census: each reads the leaves from a tree and returns what it found, one sentence a finding.

use std::collections::BTreeSet;
use std::ffi::OsStr;

use formats::{DEPTH, OUTPUT_SCHEMA, Outcome, Reason};
use ordy_cli::{Answered, OUTPUT, Tree, answer};
use serde_json::{Map, Value};

use crate::spelt::{stated, unquoted};

/// The version of the program in the census: a stand-in, since the host gives the real one.
pub(super) const AT: &str = "1.2.3";

/// Returns the answer of `tree` to `line`, for a program at [`AT`], or `None` when the line is not one that [`stated`] reads.
pub(super) fn run(tree: &Tree, line: &str) -> Option<Answered> {
    let (words, setting) = stated(line)?;
    Some(answer(tree, &words, setting.as_deref().map(OsStr::new), AT))
}

/// Returns whether `instance` meets `schema`, a JSON Schema.
fn meets(schema: &Map<String, Value>, instance: &Value) -> bool {
    jsonschema::validator_for(&Value::Object(schema.clone()))
        .is_ok_and(|validator| validator.is_valid(instance))
}

/// Returns whether the line of `answered` meets the committed schema of an output.
pub(super) fn meets_the_output_schema(answered: &Answered) -> bool {
    serde_json::from_str::<Value>(OUTPUT_SCHEMA).is_ok_and(|schema| {
        jsonschema::validator_for(&schema)
            .is_ok_and(|validator| validator.is_valid(&answered.output().value()))
    })
}

/// Finds each leaf of `tree` whose path, description, template, examples or schemas are not in the form the page gives, and each path that two leaves share.
pub(crate) fn declarations(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    let mut paths: Vec<&str> = Vec::new();
    for command in tree.commands() {
        let leaf = command.leaf();
        let path = leaf.path.as_str();
        let spelt = path.split(' ').all(|word| {
            word.starts_with(|first: char| first.is_ascii_lowercase())
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        });
        if !spelt {
            found.push(format!(
                "`{path}`: the path is not lower-case words, one space apart."
            ));
        }
        if !leaf.description.ends_with('.') {
            found.push(format!("`{path}`: the description is not a sentence."));
        }
        let call = format!("ordy {path}");
        if !leaf.template.starts_with(&call) {
            found.push(format!(
                "`{path}`: the template does not begin with `{call}`."
            ));
        }
        if leaf.examples.is_empty() {
            found.push(format!("`{path}`: the leaf gives no example."));
        }
        for example in &leaf.examples {
            if example != &call && !example.starts_with(&format!("{call} ")) {
                found.push(format!(
                    "`{path}`: the example `{example}` does not call the leaf."
                ));
            }
        }
        for (part, schema) in [("parameters", &leaf.parameters), ("result", &leaf.result)] {
            if jsonschema::validator_for(&Value::Object(schema.clone())).is_err() {
                found.push(format!("`{path}`: `{part}` is no JSON Schema."));
            }
        }
        if paths.contains(&path) {
            found.push(format!("`{path}`: two leaves share the path."));
        }
        paths.push(path);
    }
    found
}

/// Finds each example of a leaf of `tree` that is refused, that says another command, or whose result, arguments or line do not meet their schema.
pub(crate) fn results(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    for command in tree.commands() {
        let leaf = command.leaf();
        for example in &leaf.examples {
            let Some(answered) = run(tree, example) else {
                found.push(format!(
                    "`{example}`: the example is not a line of the program."
                ));
                continue;
            };
            let Outcome::Result { args, result } = answered.output().outcome() else {
                found.push(format!("`{example}`: the example is refused."));
                continue;
            };
            if answered.output().command() != format!("ordy {}", leaf.path) {
                found.push(format!(
                    "`{example}`: the example is not answered under the leaf's own command."
                ));
            }
            if !meets(&leaf.result, result) {
                found.push(format!(
                    "`{example}`: the result does not meet the leaf's `result`."
                ));
            }
            if !meets(&leaf.parameters, &Value::Object(args.clone())) {
                found.push(format!(
                    "`{example}`: the arguments do not meet the leaf's `parameters`."
                ));
            }
            if !meets_the_output_schema(&answered) {
                found.push(format!(
                    "`{example}`: the line does not meet the schema of an output."
                ));
            }
        }
    }
    found
}

/// Finds each leaf of `tree` that lists a reason for which it states no line, or states a line for a reason it does not list, and each stated line that is not refused as stated.
pub(crate) fn refusals(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    for command in tree.commands() {
        let leaf = command.leaf();
        let path = leaf.path.as_str();
        let met: Vec<&str> = command
            .refusing_lines()
            .iter()
            .map(|(reason, _)| *reason)
            .chain(command.met_here().iter().copied())
            .map(Reason::name)
            .collect();
        let listed: BTreeSet<&str> = leaf.errors.iter().map(|reason| reason.name()).collect();
        let lines_met: BTreeSet<&str> = met.iter().copied().collect();
        if listed != lines_met || listed.len() != leaf.errors.len() || lines_met.len() != met.len()
        {
            found.push(format!(
                "`{path}`: the reasons it lists are not, each once, the reasons of the lines it states and those that the current folder meets."
            ));
        }
        for (reason, line) in command.refusing_lines() {
            let name = reason.name();
            let Some(answered) = run(tree, line) else {
                found.push(format!("`{line}`: the line is not a line of the program."));
                continue;
            };
            let Outcome::Refusal { args, refusal } = answered.output().outcome() else {
                found.push(format!(
                    "`{line}`: the line is not refused, and `{path}` states `{name}`."
                ));
                continue;
            };
            if answered.output().command() != format!("ordy {path}") {
                found.push(format!("`{line}`: the line does not call `{path}`."));
            }
            let keys: Vec<&str> = refusal.details().keys().map(String::as_str).collect();
            let declared: Vec<&str> = reason.details().iter().map(|(key, _)| *key).collect();
            let as_stated = refusal.known() == Some(*reason)
                && refusal.code() == reason.code()
                && keys == declared;
            if !as_stated {
                found.push(format!(
                    "`{line}`: the line is not refused `{name}` with its code and its keys."
                ));
            }
            let args: Map<String, Value> = args.clone().unwrap_or_default();
            if !meets(&leaf.parameters, &Value::Object(args)) || !meets_the_output_schema(&answered)
            {
                found.push(format!(
                    "`{line}`: the arguments or the line do not meet their schema."
                ));
            }
        }
    }
    found
}

/// Returns every line that the leaves of `tree` state, examples and refused lines alike, with a line that names no leaf, the bare program, and each leaf's description and `--help`.
fn every_stated_line(tree: &Tree) -> Vec<String> {
    let mut lines = vec!["ordy nope".to_owned(), "ordy".to_owned()];
    for command in tree.commands() {
        let leaf = command.leaf();
        lines.extend(leaf.examples.iter().cloned());
        lines.extend(
            command
                .refusing_lines()
                .iter()
                .map(|(_, line)| (*line).to_owned()),
        );
        lines.push(format!("ordy describe {}", leaf.path));
        lines.push(format!("ordy {} --help", leaf.path));
    }
    lines
}

/// Finds each next action of an answer of `tree` that does not run as it is written, and each answer that carries none, but for a line that sets the variable, whose refusal carries none.
pub(crate) fn next_actions(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    for line in every_stated_line(tree) {
        let Some(answered) = run(tree, &line) else {
            continue;
        };
        let next_actions = answered.output().next_actions();
        if next_actions.is_empty() && !line.starts_with(OUTPUT) {
            found.push(format!("`{line}`: the answer carries no next action."));
        }
        for next in next_actions {
            let written = next.command.as_str();
            let runs = !unquoted(written).contains(['<', '='])
                && run(tree, written).is_some_and(|followed| {
                    matches!(followed.output().outcome(), Outcome::Result { .. })
                });
            if !runs {
                found.push(format!(
                    "`{written}`, a next action of `{line}`, does not run as it is written."
                ));
            }
        }
    }
    found
}

/// Finds each leaf of `tree` that does not list the reason which a line to it meets, for the two lines that can be given to every leaf: one with an option that no command takes, and one under a setting that is not understood.
pub(crate) fn met(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    for command in tree.commands() {
        let leaf = command.leaf();
        let path = leaf.path.as_str();
        let lines = [
            format!("ordy {path} --nope"),
            format!("{OUTPUT}=loud ordy {path}"),
            format!("ordy {path} $'a\\xff'"),
        ];
        for line in lines {
            let met = run(tree, &line).and_then(|answered| match answered.output().outcome() {
                Outcome::Refusal { refusal, .. } => refusal.known(),
                Outcome::Result { .. } => None,
            });
            if !met.is_some_and(|reason| leaf.errors.contains(&reason)) {
                let name = met.map_or("no reason", Reason::name);
                found.push(format!(
                    "`{path}`: the line `{line}` meets `{name}`, which the leaf does not list."
                ));
            }
        }
    }
    found
}

/// Finds each answer of `tree` whose line nests deeper than the format goes.
pub(crate) fn depths(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    for line in every_stated_line(tree) {
        let Some(answered) = run(tree, &line) else {
            continue;
        };
        let depth = answered.output().depth();
        if depth > DEPTH {
            found.push(format!(
                "`{line}`: the answer nests {depth} levels, and a line holds {DEPTH}."
            ));
        }
    }
    found
}
