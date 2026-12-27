// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `profile` declares, and the graph that its words and its option ask of.

use std::sync::Arc;

use ::run::{Asked, InMemory};
use formats::{Effect, Reason};
use serde_json::{Value, json};

use crate::profile::{args, command};

/// The command lines that the leaf states it refuses, each with its reason, in the order stated.
const STATED: [(Reason, &str); 22] = [
    (Reason::MissingOption, "ordy profile --cut app.py"),
    (
        Reason::InvalidSelector,
        "ordy profile --cut app.py --to tag:core",
    ),
    (
        Reason::NamesNothing,
        "ordy profile --cut app.py --to nope.py",
    ),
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

/// The leaf declares its template, its five parameters, its examples, its effect and its refusals.
///
/// Scenario: the leaf `profile` is read as a command over a stand-in that holds nothing.
///
/// Expected behavior:
/// - its path is `profile`, its template `ordy profile [<folder>] [--at <revision>] [--cut <selector> --to <selector>] [--snapshot <file>]`, and its effect `write`, since `--snapshot` writes a file;
/// - its description is the order below;
/// - its examples are `ordy profile`, `ordy profile .`, `ordy profile --at HEAD` and `ordy profile --cut test_app.py --to app.py`, each run where the folder that the program runs in is a repository's top;
/// - its parameters are `folder`, `at`, `cut`, `to` and `snapshot`, each a text of 1 to 129 characters, and it takes no other, and its four options of its own are `--at`, `--snapshot`, `--cut` and `--to`;
/// - its `result` is the committed schema of a profile, `schemas/profile.v2.json`;
/// - it lists `missing_option`, `invalid_selector`, `names_nothing`, `unknown_folder`, `no_repository`, `inside_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree`, `unbuilt_graph`, `unknown_option`, `invalid_setting`, `invalid_word`, `invalid_option_use`, `no_such_revision`, `shallow_history`, `missing_objects`, `invalid_path`, `output_exists` and `unwritable_output`, and states one command line for each, the thirteenth with the word `$'a\\xff'`.
#[test]
fn the_leaf_declares_its_template_its_parameter_its_examples_its_effect_and_its_refusals() {
    let command = command(Arc::new(InMemory::new()));
    let leaf = command.leaf();

    assert_eq!(
        (leaf.path.as_str(), leaf.template.as_str(), leaf.effect),
        (
            "profile",
            "ordy profile [<folder>] [--at <revision>] [--cut <selector> --to <selector>] [--snapshot <file>]",
            Effect::Write
        )
    );
    assert_eq!(
        leaf.description,
        "Count what the graph of a folder's files holds, as they stand or at a revision of its history: its files of each kind, the roots it was read under, what its statements name outside it, its cycles at import, and what was not read whole; with `--cut` and `--to`, a typical change without the imports from the first set to the second; with `--snapshot`, write the graph to a file as well."
    );
    assert_eq!(
        leaf.examples,
        [
            "ordy profile",
            "ordy profile .",
            "ordy profile --at HEAD",
            "ordy profile --cut test_app.py --to app.py"
        ]
    );
    assert_eq!(command.takes(), ["--at", "--snapshot", "--cut", "--to"]);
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
                "cut": {
                    "description": "The files whose imports of the files of `to` a typical change is told without, as a selector; given with `to`.",
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 129
                },
                "to": {
                    "description": "The files whose imports by the files of `cut` a typical change is told without, as a selector; given with `cut`.",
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

/// The words name the folder, `--at` the revision whose files are asked of, and `--cut` and `--to` the cut, each whole as given; one set of a cut alone names the other as missing.
///
/// Scenario: the graph is asked of with no word and no option; with the words `my` and `shop`; with `--at` and the value `HEAD~1`; with the word `shop`, an option of another name, and `--at` and `v 1`; with `--cut a b` and `--to c`; with `--cut a` alone; and with `--to c` alone.
///
/// Expected behavior:
/// - no word and no option ask of the current folder as it stands;
/// - the two words ask of `my shop` as it stands;
/// - `--at HEAD~1` asks of the current folder at `HEAD~1`;
/// - the fourth asks of `shop` at `v 1`, the other option taking no part;
/// - the fifth asks of the current folder with the cut of `a b` to `c`;
/// - `--cut` alone lacks `--to`, and `--to` alone lacks `--cut`.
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
        args::asked(&[], &options(&[("--cut", "a b"), ("--to", "c")])),
        args::asked(&[], &options(&[("--cut", "a")])),
        args::asked(&[], &options(&[("--to", "c")])),
    ];

    assert_eq!(
        asked,
        [
            Ok(Asked::here()),
            Ok(Asked::at("my shop")),
            Ok(Asked::here().at_revision("HEAD~1")),
            Ok(Asked::at("shop").at_revision("v 1")),
            Ok(Asked::here().with_cut("a b", "c")),
            Err("--to"),
            Err("--cut"),
        ]
    );
}
