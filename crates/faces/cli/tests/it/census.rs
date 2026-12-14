// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census: every leaf of the program's tree, held to what its description declares.
//!
//! Each check reads the leaves from a tree and returns what it found, one
//! sentence a finding, so that the same check runs on the program's tree,
//! where it must find nothing, and on a tree with a leaf made wrong, where
//! it must find that leaf (`planted.rs`). The program's tree is
//! `ordy_cli::tree()`, the one list, so a leaf that is added is held from
//! the change that adds it.

use std::collections::BTreeSet;
use std::ffi::OsStr;

use formats::{DEPTH, OUTPUT_SCHEMA, Outcome, Reason};
use ordy_cli::{Answered, OUTPUT, Tree, answer};
use serde_json::{Map, Value};

use crate::spelt::{stated, unquoted};

/// The version of the program in the census: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns the answer of `tree` to `line`, for a program at [`AT`], or `None` when the line is not one that [`stated`] reads.
fn run(tree: &Tree, line: &str) -> Option<Answered> {
    let (words, setting) = stated(line)?;
    Some(answer(tree, &words, setting.as_deref().map(OsStr::new), AT))
}

/// Returns whether `instance` meets `schema`, a JSON Schema.
fn meets(schema: &Map<String, Value>, instance: &Value) -> bool {
    jsonschema::validator_for(&Value::Object(schema.clone()))
        .is_ok_and(|validator| validator.is_valid(instance))
}

/// Returns whether the line of `answered` meets the committed schema of an output.
fn meets_the_output_schema(answered: &Answered) -> bool {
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

/// Every leaf declares a path, a description, a template and an example, each in the form the page gives.
///
/// Scenario: the declarations of each leaf of the program's tree are checked.
///
/// Expected behavior:
/// - nothing is found: each path is lower-case words one space apart, each description a sentence, each template and example begins with the program's name and the path, each leaf has an example and two JSON Schemas, and no two leaves share a path;
/// - the tree's paths are `describe`, `profile`, `why`, `reach`, `dependents`, `impact` and `check`.
#[test]
fn every_leaf_declares_a_path_a_description_a_template_and_an_example() {
    let tree = crate::profile::program();

    assert_eq!(declarations(&tree), Vec::<String>::new());
    let paths: Vec<&str> = tree
        .commands()
        .iter()
        .map(|command| command.leaf().path.as_str())
        .collect();
    assert_eq!(
        paths,
        [
            "describe",
            "profile",
            "why",
            "reach",
            "dependents",
            "impact",
            "check"
        ]
    );
}

/// Every leaf's real result meets the schema that its description gives, and its real arguments the schema of its parameters.
///
/// Scenario: each example of each leaf of the program's tree is run as it is written.
///
/// Expected behavior:
/// - nothing is found: each example is answered with a result, under the leaf's own command;
/// - the result is valid against the leaf's `result`, the arguments against its `parameters`, and the whole line against the committed schema of an output.
#[test]
fn every_leaf_s_real_result_meets_the_schema_that_its_description_gives() {
    assert_eq!(results(&crate::profile::program()), Vec::<String>::new());
}

/// Every reason that a leaf lists is provoked by a line that the leaf states, and a leaf lists every reason that it states.
///
/// Scenario: each line that each leaf of the program's tree states will be refused is run as it is written.
///
/// Expected behavior:
/// - nothing is found: the reasons that a leaf lists in `errors` are exactly, each once, the reasons of the lines it states and those that the current folder alone meets;
/// - each line calls the leaf's own path and is refused with the reason stated for it, that reason's code and exactly its declared keys;
/// - the arguments, when the refusal has some, meet the leaf's `parameters`, and the line the committed schema of an output.
#[test]
fn every_reason_that_a_leaf_lists_is_provoked_by_a_line_that_the_leaf_states() {
    assert_eq!(refusals(&crate::profile::program()), Vec::<String>::new());
}

/// Every next action runs as it is written.
///
/// Scenario: every line that a leaf of the program's tree states, a line that names no leaf, the bare program, and each leaf's description and `--help` are run, and each next action of each answer is run in turn.
///
/// Expected behavior:
/// - nothing is found: each next action is a line of the program that sets no variable and holds no placeholder, and it is answered with a result;
/// - every answer carries at least one, but for that of a line which sets the variable.
#[test]
fn every_next_action_runs_as_it_is_written() {
    assert_eq!(
        next_actions(&crate::profile::program()),
        Vec::<String>::new()
    );
}

/// Every reason that a line to a leaf can meet is listed by the leaf.
///
/// Scenario: for each leaf of the program's tree, its path is called with an option that no command takes, then under a setting that is not understood, then with a word whose bytes, `a` and `0xff`, are no text.
///
/// Expected behavior:
/// - nothing is found: every leaf lists in `errors` the reason that each of the three lines meets, `unknown_option`, `invalid_setting` and `invalid_word`.
#[test]
fn every_reason_that_a_line_to_a_leaf_can_meet_is_listed_by_the_leaf() {
    assert_eq!(met(&crate::profile::program()), Vec::<String>::new());
}

/// No line that the program prints nests deeper than the format goes.
///
/// Scenario: every line that a leaf of the program's tree states, a line that names no leaf, the bare program, and each leaf's description and `--help` are answered.
///
/// Expected behavior:
/// - nothing is found: each answer nests at most 64 levels;
/// - the deepest, the description of `describe`, nests 12.
#[test]
fn no_line_that_the_program_prints_nests_deeper_than_the_format_goes() {
    let tree = crate::profile::program();

    assert_eq!(depths(&tree), Vec::<String>::new());
    assert_eq!(DEPTH, 64);
    let described = run(&tree, "ordy describe describe").unwrap();
    assert_eq!(described.output().depth(), 12);
}

/// `<path> --help` returns what `describe <path>` returns, for every leaf.
///
/// Scenario: for each leaf of the program's tree, its path with `--help` and `describe` with its path are answered.
///
/// Expected behavior:
/// - the two answers are the same, to the byte;
/// - the result is the leaf's own description, under `leaf`, with the leaf's path.
#[test]
fn a_path_with_help_returns_what_describe_returns_for_every_leaf() {
    let tree = crate::profile::program();

    for command in tree.commands() {
        let path = command.leaf().path.as_str();
        let helped = run(&tree, &format!("ordy {path} --help")).unwrap();
        let described = run(&tree, &format!("ordy describe {path}")).unwrap();

        assert_eq!(helped.text(), described.text(), "{path}");
        assert_eq!(described.output().value()["result"]["leaf"]["path"], path);
    }
}

/// Returns the command line of `leaf`, given a folder and each of `options` as the marker `zq` and 200 characters U+0085.
fn escaped(leaf: &str, options: &[&str]) -> Vec<String> {
    let text = format!("zq{}", "\u{85}".repeat(200));
    let mut words = vec![leaf.to_owned(), text.clone()];
    for option in options {
        words.extend([(*option).to_owned(), text.clone()]);
    }
    words
}

/// A refusal's line holds at most 4,096 bytes whatever the caller gives, and no next action carries a word of the caller's.
///
/// Scenario: lines made to be long are answered: a first word of 200,000 characters, a name of 200,000 characters, a name of 5,000 words, a name of 300 delete characters, an option of 200,000 characters, a setting of 200,000 characters, and `why` and `impact` each given every option that they take as 200 characters U+0085, which the line writes as escapes of six bytes, and more than 4,096 bytes of them. Each word of the caller's holds the marker `zq`.
///
/// Expected behavior:
/// - each is answered with a refusal whose line, with its line feed, holds at most 4,096 bytes;
/// - the line holds one line feed, its last byte, meets the committed schema of an output, and nests no deeper than 64 levels;
/// - no next action holds the marker.
#[test]
fn a_refusal_s_line_holds_at_most_4096_bytes_whatever_the_caller_gives() {
    let tree = crate::profile::program();
    let long = "zq".repeat(100_000);
    let describe = || "describe".to_owned();
    let hostile: Vec<(Vec<String>, Option<&str>)> = vec![
        (vec![long.clone()], None),
        (vec![describe(), long.clone()], None),
        (
            std::iter::once(describe())
                .chain(vec!["zq".to_owned(); 5_000])
                .collect(),
            None,
        ),
        (
            vec![describe(), format!("zq{}", "\u{7f}".repeat(300))],
            None,
        ),
        (vec![describe(), format!("--{long}")], None),
        (vec![describe()], Some(long.as_str())),
        (
            escaped(
                "why",
                &[
                    "--to",
                    "--when",
                    "--avoiding",
                    "--only",
                    "--exclude",
                    "--at",
                ],
            ),
            None,
        ),
        (
            escaped("impact", &["--base", "--at", "--test", "--out"]),
            None,
        ),
    ];

    for (words, setting) in hostile {
        let answered = answer(&tree, &words, setting.map(OsStr::new), AT);
        let text = answered.text();

        assert!(matches!(
            answered.output().outcome(),
            Outcome::Refusal { .. }
        ));
        assert!(text.len() <= 4_096, "{} bytes", text.len());
        assert_eq!(text.find('\n'), Some(text.len() - 1));
        assert!(meets_the_output_schema(&answered));
        assert!(answered.output().depth() <= DEPTH);
        for next in answered.output().next_actions() {
            assert!(!next.command.contains("zq"), "{}", next.command);
        }
    }
}

/// A word that holds a character which ends a line for some reader is carried in a line that still meets the schema.
///
/// Scenario: a word that holds a line feed, one a carriage return, one a line separator and one a paragraph separator are each given as the first word of a line, as the name that `describe` is asked about, as an option and as the setting.
///
/// Expected behavior:
/// - each line is a refusal that meets the committed schema of an output, its `command` too, which carries the word when no leaf answered;
/// - the text holds one line feed, its last byte, and none of the four characters raw before it.
#[test]
fn a_word_that_holds_a_line_ending_is_carried_in_a_line_that_meets_the_schema() {
    let tree = crate::profile::program();
    let describe = || "describe".to_owned();

    for ending in ['\n', '\r', '\u{2028}', '\u{2029}'] {
        let word = format!("a{ending}b");
        let lines: Vec<(Vec<String>, Option<&str>)> = vec![
            (vec![word.clone()], None),
            (vec![describe(), word.clone()], None),
            (vec![describe(), format!("--{word}")], None),
            (vec![describe()], Some(word.as_str())),
        ];
        for (words, setting) in lines {
            let answered = answer(&tree, &words, setting.map(OsStr::new), AT);
            let text = answered.text();

            assert!(matches!(
                answered.output().outcome(),
                Outcome::Refusal { .. }
            ));
            assert!(
                meets_the_output_schema(&answered),
                "U+{:04X}: {text}",
                u32::from(ending)
            );
            assert_eq!(
                text.find(['\n', '\r', '\u{2028}', '\u{2029}']),
                Some(text.len() - 1)
            );
        }
    }
}
