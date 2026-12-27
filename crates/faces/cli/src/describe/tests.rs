// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `describe`: what it declares, and what it returns for no name, for a leaf's path and for any other name.

use formats::{Effect, NextAction, Outcome, Reason};
use serde_json::{Map, Value, json};

use crate::Tree;
use crate::describe::{args, command, run};

/// Returns the program's tree over an engine in memory that holds no folder.
fn program() -> crate::Tree {
    crate::tree(std::sync::Arc::new(::run::InMemory::new()))
}

/// Returns the arguments of a `describe` that is asked about `name`.
fn asked(name: &str) -> Map<String, Value> {
    let mut args = Map::new();
    args.insert("name".to_owned(), json!(name));
    args
}

/// The leaf declares its template, its one parameter, its examples, its effect and its four refusals.
///
/// Scenario: the leaf `describe` is read as the tree holds it.
///
/// Expected behavior:
/// - its path is `describe`, its template `ordy describe [<name>]`, and its effect `read`;
/// - its description is the order `Describe the command tree or one command of it.`;
/// - its examples are `ordy describe` and `ordy describe describe`;
/// - its one parameter is `name`, a text of 1 to 129 characters, and it takes no other;
/// - its `result` is the committed schema of a description, `schemas/description.v1.json`;
/// - it lists `unknown_name`, `unknown_option`, `invalid_setting` and `invalid_word`, and states one command line for each, the last with the word `$'a\\xff'`.
#[test]
fn the_leaf_declares_its_template_its_parameter_its_examples_its_effect_and_its_refusals() {
    let command = command();
    let leaf = command.leaf();

    assert_eq!(
        (leaf.path.as_str(), leaf.template.as_str(), leaf.effect),
        ("describe", "ordy describe [<name>]", Effect::Read)
    );
    assert_eq!(
        leaf.description,
        "Describe the command tree or one command of it."
    );
    assert_eq!(leaf.examples, ["ordy describe", "ordy describe describe"]);
    assert_eq!(
        Value::Object(leaf.parameters.clone()),
        json!({
            "type": "object",
            "properties": {
                "name": {
                    "description": "The path of a leaf of the tree; its words may be given apart.",
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 129
                }
            },
            "additionalProperties": false
        })
    );
    let committed: Value = serde_json::from_str(formats::DESCRIPTION_SCHEMA).unwrap();
    assert_eq!(Value::Object(leaf.result.clone()), committed);
    assert_eq!(
        leaf.errors,
        [
            Reason::UnknownName,
            Reason::UnknownOption,
            Reason::InvalidSetting,
            Reason::InvalidWord
        ]
    );
    assert_eq!(
        command.refusing_lines(),
        [
            (Reason::UnknownName, "ordy describe nope"),
            (Reason::UnknownOption, "ordy describe --nope"),
            (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy describe"),
            (Reason::InvalidWord, "ordy describe $'a\\xff'"),
        ]
    );
}

/// The words of a path may be given apart, and a long name is carried cut.
///
/// Scenario: the leaf's own words are resolved: none, the two words `graph` and `reach`, and one word of 200 characters.
///
/// Expected behavior:
/// - no word gives no argument;
/// - two words give `name` as the words joined by one space;
/// - the long word gives `name` as its first 128 characters and `…`.
#[test]
fn the_words_of_a_path_may_be_given_apart_and_a_long_name_is_carried_cut() {
    let words =
        |given: &[&str]| -> Vec<String> { given.iter().map(|word| (*word).to_owned()).collect() };

    assert_eq!(args::resolve(&[]), Map::new());
    assert_eq!(
        args::resolve(&words(&["graph", "reach"])),
        asked("graph reach")
    );
    assert_eq!(
        args::resolve(&["a".repeat(200)]),
        asked(&format!("{}…", "a".repeat(128)))
    );
}

/// With no name, `describe` returns the tree, and the next actions describe each leaf.
///
/// Scenario: `describe` runs on the program's tree with no argument.
///
/// Expected behavior:
/// - the result is the tree: its eleven leaves, `check`, `impact`, `init`, `why`, `reach`, `dependents`, `query`, `profile`, `rules migrate`, `rules freeze` and `describe`, each with its description, and the three options that every command takes, `--human`, `--help` and `--version`;
/// - the arguments are returned as they were given: none;
/// - the next actions describe each leaf, in the tree's order.
#[test]
fn with_no_name_describe_returns_the_tree_and_the_next_actions_describe_each_leaf() {
    let (outcome, next_actions) = run(&program(), Map::new());

    assert_eq!(
        outcome,
        Outcome::Result {
            args: Map::new(),
            result: json!({
                "tree": {
                    "leaves": [
                        { "path": "check", "description": "Check a change against the default rules and the declared ones, on the graph of its head and of its base, and exit 4 where a held rule has a new certain breach; or, with `--compat`, check import-linter's contracts as import-linter judges them. The default rules, `ordy/no-cycle-at-import` and `ordy/no-missing-import`, hold beside the rules that the repository declares, and where it declares none; `decline` in the configuration turns one off." },
                        { "path": "impact", "description": "Decide which tests a change owes, each with the chain that says why, which files pull the most tests, and which changed files no test reaches: narrowed to those tests where nothing changed, or where a fresh recording of a run explains every path that the change touches, else every test, with each ground; and write the decision and the tests to run where `--out` asks." },
                        { "path": "init", "description": "Write the first rules of a repository that declares nothing: a unit for each folder and module of the first level of its package tree that holds two or more, each closed, with `reads` and `publishes` as wide as its import statements need today, so that their rules are kept, and a new import statement by which a source file of one names a file of another that the one does not read, or that the other does not publish, is a new breach. No file is written over, and nothing is written where a configuration declares something." },
                        { "path": "why", "description": "Prove whether one set of files can load another: the shortest chain of imports from the first set to the second, certain where certain edges make it, each hop with its hop word, its mechanism and its line where its edge keeps one; or no chain, where none joins them." },
                        { "path": "reach", "description": "List what a set of files can load, each file and external package certain where the lenient reading of the answer's selector names it too and possible otherwise, with how many unresolved calls in those files could load more." },
                        { "path": "dependents", "description": "List what can load a set of files or external packages, each file certain where the lenient reading of the answer's selector names it too and possible otherwise, with how many unresolved calls in other files could load it too." },
                        { "path": "query", "description": "List every file and external package that a selector names, each certain where the selector's lenient reading names it too and possible otherwise, so that a set can be seen before a rule or a question is given it." },
                        {
                            "path": "profile",
                            "description": "Count what the graph of a folder's files holds, as they stand or at a revision of its history: its files of each kind, the roots it was read under, what its statements name outside it, its cycles at import, and what was not read whole; with `--cut` and `--to`, a typical change without the imports from the first set to the second; with `--snapshot`, write the graph to a file as well."
                        },
                        { "path": "rules migrate", "description": "Write import-linter's contracts as ordy's rules, each as the rules that keep its verdict, in the configuration at the top where it declares nothing and in a local file beside the folders that a rule judges, with each ignored import as an exception or an accept; and say what was not written as it stood, all of it in the file that `--out` names. No file is written over, and nothing is written where a configuration declares something." },
                        { "path": "rules freeze", "description": "Write the declared rules as import-linter's contracts, one flat file in its INI form, at the path that `--out` names: on what `ordy rules migrate` writes, the contracts that it read; on other rules, each that has a flat form, written as a contract; and say each rule left out, widened or narrowed, with why. Some differences are not said, and import-linter may refuse the file, so check it with `lint-imports`. The program's default rules, `decline` and `[impact]` are not frozen. No file is written over." },
                        {
                            "path": "describe",
                            "description": "Describe the command tree or one command of it."
                        },
                    ],
                    "options": [
                        {
                            "name": "--human",
                            "description": "Print the rendering for a person in place of the one line."
                        },
                        {
                            "name": "--help",
                            "description": "Describe the command that the command line names, and do not run it."
                        },
                        {
                            "name": "--version",
                            "description": "Give the program's version, and run no command."
                        }
                    ]
                }
            }),
        }
    );
    let leaves = [
        "check",
        "impact",
        "init",
        "why",
        "reach",
        "dependents",
        "query",
        "profile",
        "rules migrate",
        "rules freeze",
        "describe",
    ];
    let described: Vec<NextAction> = leaves
        .iter()
        .map(|path| {
            let describe =
                format!("Describe `{path}`: its template, its parameters and its refusals.");
            NextAction::new(format!("ordy describe {path}"), describe)
        })
        .collect();
    assert_eq!(next_actions, described);
}

/// With the path of a leaf, `describe` returns that leaf, and the next action lists the tree.
///
/// Scenario: `describe` runs on the program's tree, asked about `describe`.
///
/// Expected behavior:
/// - the result is one object whose one key is `leaf`, and it holds the leaf's own path, template, examples and effect;
/// - its `errors` are the four refusals, each with the registry's code and exit class: `not_found` and `3`, then `usage` and `2` three times;
/// - the arguments are returned as they were given, and the one next action lists the tree.
#[test]
fn with_the_path_of_a_leaf_describe_returns_that_leaf_and_the_next_action_lists_the_tree() {
    let (outcome, next_actions) = run(&program(), asked("describe"));

    let Outcome::Result { args, result } = outcome else {
        panic!("a leaf's path is answered with a result");
    };
    assert_eq!(args, asked("describe"));
    let leaf = &result["leaf"];
    assert_eq!(result.as_object().unwrap().len(), 1);
    assert_eq!(leaf["path"], "describe");
    assert_eq!(leaf["template"], "ordy describe [<name>]");
    assert_eq!(
        leaf["examples"],
        json!(["ordy describe", "ordy describe describe"])
    );
    assert_eq!(leaf["effect"], "read");
    let errors: Vec<(&str, &str, u64)> = leaf["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| {
            (
                error["reason"].as_str().unwrap(),
                error["code"].as_str().unwrap(),
                error["exit_class"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        errors,
        [
            ("unknown_name", "not_found", 3),
            ("unknown_option", "usage", 2),
            ("invalid_setting", "usage", 2),
            ("invalid_word", "usage", 2),
        ]
    );
    assert_eq!(next_actions, [Tree::listing()]);
}

/// A name that is the path of no leaf is refused `unknown_name`, and the next actions give the nearest leaf and the list.
///
/// Scenario: `describe` runs on the program's tree, asked about `nope`.
///
/// Expected behavior:
/// - the outcome is a refusal whose reason is `unknown_name`, with the name in its details, and the arguments as they were given;
/// - the next actions describe `init` and `why`, equally near, in the tree's order, then `check`, the next nearest, and then list the tree.
#[test]
fn a_name_that_is_the_path_of_no_leaf_is_refused_unknown_name_with_the_nearest_leaf_next() {
    let (outcome, next_actions) = run(&program(), asked("nope"));

    let Outcome::Refusal { args, refusal } = outcome else {
        panic!("a name that no leaf has is answered with a refusal");
    };
    assert_eq!(args, Some(asked("nope")));
    assert_eq!(refusal.known(), Some(Reason::UnknownName));
    assert_eq!(
        Value::Object(refusal.details().clone()),
        json!({ "name": "nope" })
    );
    assert_eq!(
        next_actions,
        [
            NextAction::new(
                "ordy describe init",
                "Describe `init`, the leaf nearest to what was asked."
            ),
            NextAction::new(
                "ordy describe why",
                "Describe `why`, the leaf nearest to what was asked."
            ),
            NextAction::new(
                "ordy describe check",
                "Describe `check`, the leaf nearest to what was asked."
            ),
            NextAction::new(
                "ordy describe",
                "List every leaf of the tree, and the options that every command takes."
            ),
        ]
    );
}
