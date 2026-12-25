// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `rules freeze` over a stand-in: what its example and its refusing lines are answered, its goldens in both forms, the flat file that it makes in a folder of its own and never over one, and its next actions.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ordy_cli::{Answered, Form, answer, tree};
use run::compat::{Listed, Listing};
use run::judged::{Place, Unjudged};
use run::{Because, Frozen, How, InMemory, Text, Unfrozen};

use crate::check::{AT, words};

/// The flat file that the leaf's example names.
const FLAT: &str = "flat.ini";

/// Returns the rule `id` of `ordy.toml`, declared at `line`, listed as `listing` for the reason `why`.
fn listed(id: &str, line: u32, listing: Listing, why: &str) -> Listed {
    Listed {
        place: Place {
            file: "ordy.toml".to_owned(),
            line,
        },
        listing,
        id: id.to_owned(),
        why: why.to_owned(),
    }
}

/// Returns a freezing of the current folder's rules into `file`: two contracts, one rule left out, one widened and one narrowed, making each of `texts`.
fn frozen(file: &str, texts: Vec<Text>) -> Frozen {
    Frozen {
        file: file.to_owned(),
        contracts: 2,
        listed: vec![
            listed(
                "closed",
                2,
                Listing::LeftOut,
                "Its unit grants what it reads, which no contract writes.",
            ),
            listed(
                "apart",
                9,
                Listing::Widened,
                "import-linter judges the test files of the root packages too.",
            ),
            listed(
                "apart",
                9,
                Listing::Narrowed,
                "import-linter follows import statements alone.",
            ),
        ],
        texts,
    }
}

/// Returns the file `file` that a freezing makes, with `text`.
fn made(file: &str, text: &str) -> Text {
    Text {
        file: file.to_owned(),
        how: How::Created,
        text: text.to_owned(),
    }
}

/// Returns `engine`, answering the freezings that the leaf's example and refusing lines ask: the current folder's rules freeze into `flat.ini` as [`frozen`] gives them, with no file to make; `app.py` stands; `app.py/flat.ini` is made beneath a file that does not stand here; `shop` declares nothing, and so does the current folder asked for `none.ini`; `moved` declares no rule that a contract says; `unfrozen` holds a file that the grammar refuses; `doubled` holds two configurations, `miskeyed`'s holds a key that no version knows, and `jumbled`'s is no TOML.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let refused = [
        (
            "doubled",
            Unfrozen::Unread(Unjudged::TwoConfigurations {
                folder: "doubled".to_owned(),
            }),
        ),
        (
            "miskeyed",
            Unfrozen::Unread(Unjudged::UnknownKey {
                file: "ordy.toml".to_owned(),
                line: 1,
                key: "rules".to_owned(),
                nearest: "decline".to_owned(),
            }),
        ),
        (
            "jumbled",
            Unfrozen::Unread(Unjudged::InvalidConfiguration {
                file: "ordy.toml".to_owned(),
                line: Some(1),
                why: Because::words("invalid table header"),
            }),
        ),
        (
            "shop",
            Unfrozen::NoConfiguration {
                folder: "shop".to_owned(),
            },
        ),
        (
            "unfrozen",
            Unfrozen::UnreadFile {
                file: "lib/bad.py".to_owned(),
                why: "Syntax error in lib/bad.py, line 1: def (".to_owned(),
            },
        ),
        (
            "moved",
            Unfrozen::NothingToFreeze {
                folder: "moved".to_owned(),
                listed: frozen(FLAT, Vec::new()).listed,
            },
        ),
    ];
    let beneath = "app.py/flat.ini";
    let engine = engine
        .with_freezing(".", FLAT, Ok(frozen(FLAT, Vec::new())))
        .with_freezing(
            ".",
            "app.py",
            Err(Unfrozen::OutputExists {
                file: "app.py".to_owned(),
            }),
        )
        .with_freezing(
            ".",
            beneath,
            Ok(frozen(beneath, vec![made(beneath, "[importlinter]\n")])),
        )
        .with_freezing(
            ".",
            "none.ini",
            Err(Unfrozen::NoConfiguration {
                folder: ".".to_owned(),
            }),
        );
    refused
        .into_iter()
        .fold(engine, |engine, (folder, refusal)| {
            engine.with_freezing(folder, FLAT, Err(refusal))
        })
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/freeze");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer of the leaf `rules freeze` is its golden, in the form of the line and in its rendering, and a result exits `0` whatever it listed.
///
/// Scenario: on the program's tree, five lines are answered as they are and with `--human`: `rules freeze --out flat.ini`, whose freezing lists a rule of each part; of `shop`, which declares nothing; of `moved`, each of whose rules is left out; with `--out app.py`, which stands; and `describe rules freeze`.
///
/// Expected behavior:
/// - the line is the golden under `goldens/freeze/json/`, and the rendering the golden under `goldens/freeze/human/`, to the byte;
/// - the exit is `0` for the result and the description, `3` for `no_configuration` and `nothing_to_freeze`, and `4` for `output_exists`.
#[test]
fn every_answer_of_the_leaf_freeze_is_its_golden_and_a_result_exits_zero() {
    let program = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let cases: [(&str, &[&str], u8); 5] = [
        ("frozen", &["rules", "freeze", "--out", FLAT], 0),
        (
            "no-configuration",
            &["rules", "freeze", "shop", "--out", FLAT],
            3,
        ),
        (
            "nothing-to-freeze",
            &["rules", "freeze", "moved", "--out", FLAT],
            3,
        ),
        ("output-exists", &["rules", "freeze", "--out", "app.py"], 4),
        ("described", &["describe", "rules", "freeze"], 0),
    ];
    let mut differ = Vec::new();

    for (case, line, exit) in cases {
        for form in [Form::Json, Form::Human] {
            let mut line = words(line);
            if form == Form::Human {
                line.push("--human".to_owned());
            }
            let answered = answer(&program, &line, None, AT);
            assert_eq!(answered.exit(), exit, "{case}");
            let path = golden(case, form);
            if overwrite {
                std::fs::write(&path, answered.text()).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref()
                != Some(answered.text().as_str())
            {
                differ.push(path.display().to_string());
            }
        }
    }

    assert!(
        differ.is_empty(),
        "These goldens differ from what the leaf answers: {differ:#?}. Read the change, then run with `GOLDENS=overwrite` to write them again."
    );
}

/// Returns a fresh folder `name` under cargo's folder for test files, with each of `files`.
///
/// # Errors
///
/// Where the folder or a file cannot be made.
fn room(name: &str, files: &[(&str, &str)]) -> std::io::Result<PathBuf> {
    let room = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("freeze-out")
        .join(name);
    let _ = std::fs::remove_dir_all(&room);
    std::fs::create_dir_all(&room)?;
    for (file, text) in files {
        std::fs::write(room.join(file), text)?;
    }
    Ok(room)
}

/// Returns what the leaf answers of `folder`, asked to make `out`, whose freezing makes it with `text`.
fn wrote(folder: &Path, out: &str, text: &str) -> Answered {
    let asked = folder.display().to_string();
    let answered = frozen(out, vec![made(out, text)]);
    let engine = InMemory::new().with_freezing(asked.clone(), out, Ok(answered));
    answer(
        &tree(Arc::new(engine)),
        &words(&["rules", "freeze", &asked, "--out", out]),
        None,
        AT,
    )
}

/// A freezing makes its flat file whole, and never writes over one or leaves one in part.
///
/// Scenario: a folder is frozen into `flat.ini`; then a folder where `flat.ini` stands, holding `mine`; then into `none/flat.ini`, beneath a folder that does not stand.
///
/// Expected behavior:
/// - the first is a result naming `flat.ini`, and the file holds the whole text;
/// - the second is refused `output_exists`, exit `4`, naming `flat.ini`, which still holds `mine`;
/// - the third is refused `unwritable_output`, exit `1`, and leaves no file.
#[test]
fn a_freezing_makes_its_flat_file_whole_and_never_over_one() {
    let text = "[importlinter]\nroot_packages =\n    shop\n";
    let fresh = room("made", &[]).unwrap();
    let stood = room("stood", &[(FLAT, "mine\n")]).unwrap();
    let nowhere = room("nowhere", &[]).unwrap();

    let answered = [
        wrote(&fresh, FLAT, text),
        wrote(&stood, FLAT, text),
        wrote(&nowhere, "none/flat.ini", text),
    ];

    let told = answered.each_ref().map(|answered| {
        let value = answered.output().value();
        let reason = value["error"]["reason"].as_str().unwrap_or_default();
        (
            answered.exit(),
            reason.to_owned(),
            value["result"]["file"].clone(),
        )
    });
    assert_eq!(
        told,
        [
            (0, String::new(), serde_json::json!(FLAT)),
            (4, "output_exists".to_owned(), serde_json::Value::Null),
            (1, "unwritable_output".to_owned(), serde_json::Value::Null),
        ]
    );
    assert_eq!(std::fs::read_to_string(fresh.join(FLAT)).unwrap(), text);
    assert_eq!(std::fs::read_to_string(stood.join(FLAT)).unwrap(), "mine\n");
    assert_eq!(std::fs::read_dir(&nowhere).unwrap().count(), 0);
}

/// A line with no `--out`, or one that names a TOML file, is refused before the engine is asked.
///
/// Scenario: an engine that knows no folder is asked `rules freeze`, and `rules freeze --out ordy.toml`.
///
/// Expected behavior:
/// - the first is refused `missing_option`, naming `--out`, exit `2`;
/// - the second is refused `invalid_option_use`, naming `--out` with the why `format`, exit `2`; neither is the engine's `unknown_folder`.
#[test]
fn a_line_with_no_out_or_a_toml_out_is_refused_before_the_engine_is_asked() {
    let tree = tree(Arc::new(InMemory::new()));

    let answered = [
        &["rules", "freeze"][..],
        &["rules", "freeze", "--out", "ordy.toml"],
    ]
    .map(|line| answer(&tree, &words(line), None, AT));

    let told = answered.each_ref().map(|answered| {
        let value = answered.output().value();
        (
            answered.exit(),
            value["error"]["reason"].clone(),
            value["error"]["details"].clone(),
        )
    });
    assert_eq!(
        told,
        [
            (
                2,
                serde_json::json!("missing_option"),
                serde_json::json!({ "option": "--out" })
            ),
            (
                2,
                serde_json::json!("invalid_option_use"),
                serde_json::json!({ "option": "--out", "why": "format" })
            ),
        ]
    );
}

/// A line whose `--out` names a file outside the repository is refused before the engine is asked, and one that names a file inside it from the root of the file system is asked by its path from the top.
///
/// Scenario: a folder is frozen into `../flat.ini`, which climbs above its top; into `a/../../flat.ini`, which does too; into `flat.ini` of the folder above it, named from the root of the file system; and into its own `flat.ini`, named so.
///
/// Expected behavior:
/// - the first three are refused `invalid_option_use`, naming `--out` with the why `outside`, exit `2`, and no file is made above the folder;
/// - the fourth is a result naming `flat.ini`, which the folder holds.
#[test]
fn an_out_outside_the_repository_is_refused_and_one_inside_is_read_from_the_top() {
    let text = "[importlinter]\nroot_packages =\n    shop\n";
    let folder = room("inside", &[]).unwrap();
    let asked = folder.display().to_string();
    let above = folder.parent().unwrap().join(FLAT);
    let _ = std::fs::remove_file(&above);
    let engine = InMemory::new().with_freezing(
        asked.clone(),
        FLAT,
        Ok(frozen(FLAT, vec![made(FLAT, text)])),
    );
    let tree = tree(Arc::new(engine));
    let outs = [
        "../flat.ini".to_owned(),
        "a/../../flat.ini".to_owned(),
        above.display().to_string(),
        folder.join(FLAT).display().to_string(),
    ];

    let told = outs.each_ref().map(|out| {
        let answered = answer(
            &tree,
            &words(&["rules", "freeze", &asked, "--out", out]),
            None,
            AT,
        );
        let value = answered.output().value();
        (
            answered.exit(),
            value["error"]["details"].clone(),
            value["result"]["file"].clone(),
        )
    });

    let outside = (
        2,
        serde_json::json!({ "option": "--out", "why": "outside" }),
        serde_json::Value::Null,
    );
    let made_here = (0, serde_json::Value::Null, serde_json::json!(FLAT));
    assert_eq!(told, [outside.clone(), outside.clone(), outside, made_here]);
    assert!(!above.exists());
    assert_eq!(std::fs::read_to_string(folder.join(FLAT)).unwrap(), text);
}

/// After `no_configuration` of the current folder the next actions draft its first rules and write its contracts as rules; after one of another folder, none does.
///
/// Scenario: a stand-in refuses the freezing of the current folder into `none.ini`, and of `shop` into `flat.ini`, each as declaring nothing.
///
/// Expected behavior:
/// - the first offers `ordy init` and `ordy rules migrate`, the second neither; each then the leaf's description and the list of every leaf.
#[test]
fn the_next_actions_after_no_configuration_are_of_the_current_folder_alone() {
    let tree = crate::profile::program();
    let offered = |line: &[&str]| -> Vec<String> {
        let answered = answer(&tree, &words(line), None, AT);
        let next = answered.output().next_actions();
        next.iter().map(|next| next.command.clone()).collect()
    };

    let here = offered(&["rules", "freeze", "--out", "none.ini"]);
    let elsewhere = offered(&["rules", "freeze", "shop", "--out", FLAT]);

    let after = ["ordy describe rules freeze", "ordy describe"];
    assert_eq!(
        here,
        [&["ordy init", "ordy rules migrate"][..], &after].concat()
    );
    assert_eq!(elsewhere, after);
}
