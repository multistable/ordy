// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census: every leaf of the program's tree, held to what its description declares.
//!
//! Each check of `census/found.rs` reads the leaves from a tree and returns
//! what it found, one sentence a finding, so that the same check runs on the
//! program's tree, where it must find nothing, and on a tree with a leaf
//! made wrong, where it must find that leaf (`planted.rs`). The program's
//! tree is `ordy_cli::tree()`, the one list, so a leaf that is added is held
//! from the change that adds it.

use std::ffi::OsStr;
use std::path::Path;

use formats::{DEPTH, Outcome};
use ordy_cli::answer;
use serde_json::{Value, json};

use self::found::{AT, meets_the_output_schema, run};
pub(crate) use self::found::{declarations, depths, met, next_actions, refusals, results};

mod found;

/// Every leaf declares a path, a description, a template and an example, each in the form the page gives.
///
/// Scenario: the declarations of each leaf of the program's tree are checked.
///
/// Expected behavior:
/// - nothing is found: each path is lower-case words one space apart, each description a sentence, each template and example begins with the program's name and the path, each leaf has an example and two JSON Schemas, and no two leaves share a path;
/// - the tree's paths are `describe`, `profile`, `why`, `reach`, `dependents`, `query`, `impact`, `check`, `init`, `rules migrate` and `rules freeze`.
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
            "query",
            "impact",
            "check",
            "init",
            "rules migrate",
            "rules freeze"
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

/// `<path> --help` returns what `describe <path>` returns, with the schema of the leaf's result by its name, for every leaf.
///
/// Scenario: for each leaf of the program's tree, its path with `--help` and `describe` with its path are answered.
///
/// Expected behavior:
/// - the result of the second is the leaf's own description, under `leaf`, with the leaf's path;
/// - the first's is the same, but for the leaf's `result`, which holds references alone: the `$id` of each schema that the second holds whole, in their order, each the name of a committed schema;
/// - the first's next actions are the second line, and then the list of the tree.
#[test]
fn a_path_with_help_returns_the_leaf_with_its_result_by_name_for_every_leaf() {
    let tree = crate::profile::program();
    let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../formats/schemas");

    for command in tree.commands() {
        let path = command.leaf().path.as_str();
        let line = format!("ordy describe {path}");
        let helped = run(&tree, &format!("ordy {path} --help")).unwrap();
        let described = run(&tree, &line).unwrap();

        let mut whole = described.output().value()["result"].clone();
        assert_eq!(whole["leaf"]["path"], path);
        let mut named = helped.output().value()["result"].clone();
        let references = named["leaf"]["result"].take();
        let schemas = whole["leaf"]["result"].take();
        assert_eq!(named, whole, "{path}");
        let each = |of: &Value| {
            of.get("anyOf").map_or_else(
                || vec![of.clone()],
                |several| several.as_array().unwrap().clone(),
            )
        };
        let ids: Vec<Value> = each(&schemas)
            .iter()
            .map(|schema| json!({ "$ref": schema["$id"] }))
            .collect();
        assert_eq!(each(&references), ids, "{path}");
        for id in ids {
            let file = format!("{}.json", id["$ref"].as_str().unwrap());
            assert!(committed.join(&file).is_file(), "{path}: {file}");
        }
        let next: Vec<&str> = helped
            .output()
            .next_actions()
            .iter()
            .map(|next| next.command.as_str())
            .collect();
        assert_eq!(next, [line.as_str(), "ordy describe"]);
    }
}

/// Returns the words of `line`, a leaf and its options, each followed by the marker `zq` and 200 characters U+0085.
fn escaped(line: &str) -> Vec<String> {
    let text = format!("zq{}", "\u{85}".repeat(200));
    line.split(' ')
        .flat_map(|word| [word.to_owned(), text.clone()])
        .collect()
}

/// A refusal's line holds at most 4,096 bytes whatever the caller gives, and no next action carries a word of the caller's.
///
/// Scenario: lines made to be long are answered: a first word of 200,000 characters, a name of 200,000 characters, a name of 5,000 words, a name of 300 delete characters, an option of 200,000 characters, a setting of 200,000 characters, and `why` given a folder and five options, and `impact` a folder and four, each as 200 characters U+0085, which the line writes as escapes of six bytes, more than 4,096 bytes of them. Each word of the caller's holds the marker `zq`.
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
        (escaped("why --to --when --avoiding --only --exclude"), None),
        (escaped("impact --base --at --test --out"), None),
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
