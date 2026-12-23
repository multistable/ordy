// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `profile` declares, and the graph that its words and its option ask of.

use std::sync::Arc;

use ::run::{Asked, InMemory};
use formats::{Effect, Reason};
use serde_json::{Value, json};

use crate::profile::{args, command};

/// The command lines that the leaf states it refuses, each with its reason, in the order stated.
const STATED: [(Reason, &str); 19] = [
    (Reason::UnknownFolder, "ordy profile nope"),
    (Reason::NoRepository, "ordy profile /tmp"),
    (Reason::InsideRepository, "ordy profile shop/billing"),
    (Reason::BareRepository, "ordy profile shop.git"),
    (Reason::UnreadableFolder, "ordy profile locked"),
    (Reason::NotATree, "ordy profile torn"),
    (Reason::TwoConfigurations, "ordy profile twofold"),
    (Reason::InvalidConfiguration, "ordy profile garbled"),
    (Reason::UnbuiltGraph, "ordy profile odd"),
    (Reason::UnknownOption, "ordy profile --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy profile"),
    (Reason::InvalidWord, "ordy profile $'a\\xff'"),
    (Reason::InvalidOptionUse, "ordy profile --at"),
    (Reason::NoSuchRevision, "ordy profile --at nope"),
    (Reason::ShallowHistory, "ordy profile cut --at HEAD~1"),
    (Reason::MissingObjects, "ordy profile thin --at HEAD"),
    (Reason::InvalidPath, "ordy profile hand --at HEAD"),
    (Reason::OutputExists, "ordy profile --snapshot ."),
    (
        Reason::UnwritableOutput,
        "ordy profile --snapshot nope/graph",
    ),
];

/// The leaf declares its template, its three parameters, its examples, its effect and its refusals.
///
/// Scenario: the leaf `profile` is read as a command over a stand-in that holds nothing.
///
/// Expected behavior:
/// - its path is `profile`, its template `ordy profile [<folder>] [--at <revision>] [--snapshot <file>]`, and its effect `write`, since `--snapshot` writes a file;
/// - its description is the order below;
/// - its examples are `ordy profile`, `ordy profile .` and `ordy profile --at HEAD`, each run where the folder that the program runs in is a repository's top;
/// - its parameters are `folder`, `at` and `snapshot`, each a text of 1 to 129 characters, and it takes no other, and its two options of its own are `--at` and `--snapshot`;
/// - its `result` is the committed schema of a profile, `schemas/profile.v1.json`;
/// - it lists `unknown_folder`, `no_repository`, `inside_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree`, `unbuilt_graph`, `unknown_option`, `invalid_setting`, `invalid_word`, `invalid_option_use`, `no_such_revision`, `shallow_history`, `missing_objects`, `invalid_path`, `output_exists` and `unwritable_output`, and states one command line for each, the tenth with the word `$'a\\xff'`.
#[test]
fn the_leaf_declares_its_template_its_parameter_its_examples_its_effect_and_its_refusals() {
    let command = command(Arc::new(InMemory::new()));
    let leaf = command.leaf();

    assert_eq!(
        (leaf.path.as_str(), leaf.template.as_str(), leaf.effect),
        (
            "profile",
            "ordy profile [<folder>] [--at <revision>] [--snapshot <file>]",
            Effect::Write
        )
    );
    assert_eq!(
        leaf.description,
        "Count what the graph of a folder's files holds, as they stand or at a revision of its history: its files of each kind, the roots it was read under, what its statements name outside it, its cycles at import, and what was not read whole; with `--snapshot`, write the graph to a file as well."
    );
    assert_eq!(
        leaf.examples,
        ["ordy profile", "ordy profile .", "ordy profile --at HEAD"]
    );
    assert_eq!(command.takes(), ["--at", "--snapshot"]);
    assert_eq!(
        Value::Object(leaf.parameters.clone()),
        json!({
            "type": "object",
            "properties": {
                "folder": {
                    "description": "The folder whose files are read; the current folder when none is given.",
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 129
                },
                "at": {
                    "description": "The revision whose files are read, from the repository's history with no checkout, as git names it; the files as they stand when none is given.",
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 129
                },
                "snapshot": {
                    "description": "The file that the graph's snapshot is written to, made where none stands; no file is written when none is given.",
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 129
                }
            },
            "additionalProperties": false
        })
    );
    let committed: Value = serde_json::from_str(formats::PROFILE_SCHEMA).unwrap();
    assert_eq!(Value::Object(leaf.result.clone()), committed);
    let reasons: Vec<Reason> = STATED.iter().map(|(reason, _)| *reason).collect();
    assert_eq!(leaf.errors, reasons);
    assert_eq!(command.refusing_lines(), STATED);
}

/// The words name the folder and `--at` the revision whose files are asked of, each whole as given.
///
/// Scenario: the graph is asked of with no word and no option; with the words `my` and `shop`; with `--at` and the value `HEAD~1`; and with the word `shop`, an option of another name, and `--at` and `v 1`.
///
/// Expected behavior:
/// - no word and no option ask of the current folder as it stands;
/// - the two words ask of `my shop` as it stands;
/// - `--at HEAD~1` asks of the current folder at `HEAD~1`;
/// - the last asks of `shop` at `v 1`, the other option taking no part.
#[test]
fn the_words_name_the_folder_and_at_names_the_revision_each_whole() {
    let words =
        |words: &[&str]| -> Vec<String> { words.iter().map(|word| (*word).to_owned()).collect() };
    let options = |options: &[(&str, &str)]| -> Vec<(String, String)> {
        options
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    };

    let asked = [
        args::asked(&[], &[]),
        args::asked(&words(&["my", "shop"]), &[]),
        args::asked(&[], &options(&[("--at", "HEAD~1")])),
        args::asked(
            &words(&["shop"]),
            &options(&[("--when", "x"), ("--at", "v 1")]),
        ),
    ];

    assert_eq!(
        asked,
        [
            Asked::here(),
            Asked::at("my shop"),
            Asked::here().at_revision("HEAD~1"),
            Asked::at("shop").at_revision("v 1"),
        ]
    );
}
