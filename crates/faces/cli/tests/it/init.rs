// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `init` over a stand-in: what its example and its refusing lines are answered, its goldens in both forms, the file that it writes, and what it offers next.

use std::path::PathBuf;
use std::sync::Arc;

use formats::Outcome;
use ordy_cli::{Form, answer, tree};
use run::judged::Unjudged;
use run::{Because, Draft, Drafted, How, InMemory, Needed, Text, Unmigrated};

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// Returns the words of a command line, each as the system gives it.
fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

/// Returns the draft of a shop: `sales`, which reads `money` and the shop's own `__init__.py` and publishes its folder `api`, and `money`, which publishes its own file; with `texts` to write.
fn drafted(texts: Vec<Text>) -> Draft {
    let unit = |name: &str, reads: Vec<Needed>, publishes: &str| Drafted {
        name: name.to_owned(),
        path: format!("shop/{name}"),
        reads: reads.into_iter().collect(),
        publishes: [publishes.to_owned()].into(),
    };
    let reads = vec![
        Needed::Unit("money".to_owned()),
        Needed::File("shop/__init__.py".to_owned()),
    ];
    Draft {
        file: Some("ordy.toml".to_owned()),
        units: vec![
            unit("sales", reads, "shop/sales/api"),
            unit("money", Vec::new(), "shop/money.py"),
        ],
        texts,
    }
}

/// Returns the configuration that a draft makes, whose text is `text`.
fn made(text: &str) -> Text {
    Text {
        file: "ordy.toml".to_owned(),
        how: How::Created,
        text: text.to_owned(),
    }
}

/// Returns `engine`, answering the drafts that the leaf's example and refusing lines ask: the current folder's, as [`drafted`] gives it, with no file to write, so that no test writes in its own folder; `empty`'s, of no unit; and those refused: `moved` declares a rule; `linked`'s configuration is read through a link; git ignores the one that `blocked`'s draft makes; `doubled` holds two; `miskeyed`'s holds a key that no version knows; and `jumbled`'s is no TOML.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let file = || "ordy.toml".to_owned();
    let refused = [
        (
            "moved",
            Unmigrated::AlreadyDeclared {
                file: file(),
                line: 2,
                key: "forbid".to_owned(),
            },
        ),
        ("linked", Unmigrated::OutputExists { file: file() }),
        (
            "blocked",
            Unmigrated::Unwritten {
                file: file(),
                why:
                    "git ignores it, by line 1 of `.gitignore`, so that no commit carries the rules"
                        .to_owned(),
            },
        ),
        (
            "doubled",
            Unmigrated::Unread(Unjudged::TwoConfigurations {
                folder: "doubled".to_owned(),
            }),
        ),
        (
            "miskeyed",
            Unmigrated::Unread(Unjudged::UnknownKey {
                file: file(),
                line: 1,
                key: "rules".to_owned(),
                nearest: "decline".to_owned(),
            }),
        ),
        (
            "jumbled",
            Unmigrated::Unread(Unjudged::InvalidConfiguration {
                file: file(),
                line: Some(1),
                why: Because::words("invalid table header"),
            }),
        ),
    ];
    let nothing = Draft {
        file: None,
        units: Vec::new(),
        texts: Vec::new(),
    };
    let engine = engine
        .with_draft(".", Ok(drafted(Vec::new())))
        .with_draft("empty", Ok(nothing));
    refused
        .into_iter()
        .fold(engine, |engine, (folder, refusal)| {
            engine.with_draft(folder, Err(refusal))
        })
}

/// Returns a fresh folder `name` under cargo's folder for test files.
///
/// # Errors
///
/// Where the folder cannot be made.
fn room(name: &str) -> std::io::Result<PathBuf> {
    let room = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("init")
        .join(name);
    let _ = std::fs::remove_dir_all(&room);
    std::fs::create_dir_all(&room)?;
    Ok(room)
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/init");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer of the leaf `init` is its golden, in the form of the line and in its rendering.
///
/// Scenario: on the program's tree, four lines are answered as they are and with `--human`: `init` of `empty`, whose draft has no unit; `init` in the current folder, whose draft has two; of `moved`, whose configuration declares a rule; and `describe init`.
///
/// Expected behavior:
/// - the line is the golden under `goldens/init/json/`, and the rendering the golden under `goldens/init/human/`, to the byte;
/// - the exit is `0` for the two results and the description, and `4` for the refusal.
#[test]
fn every_answer_of_the_leaf_init_is_its_golden() {
    let program = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let cases: [(&str, &[&str], u8); 4] = [
        ("empty", &["init", "empty"], 0),
        ("drafted", &["init"], 0),
        ("already-declared", &["init", "moved"], 4),
        ("described", &["describe", "init"], 0),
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

/// An edit that a person saves while a draft is made is kept, and the command says to ask again.
///
/// Scenario: a draft follows an `ordy.toml` that held `[impact]` when it was read, and the file holds a rule besides by the time that the draft is written.
///
/// Expected behavior:
/// - the draft is refused `unwritable_output`, exit `1`, and says that the file changed while the command ran;
/// - the fix says to ask again;
/// - the file holds the edit, and nothing stands beside it.
#[test]
fn an_edit_saved_while_a_draft_is_made_is_kept() {
    let room = room("edited").unwrap();
    let folder = room.to_str().unwrap().to_owned();
    let edit = "[impact]\n\n[[forbid]]\nfrom = \"//a\"\nto = \"//b\"\n";
    std::fs::write(room.join("ordy.toml"), edit).unwrap();
    let follows = Text {
        file: "ordy.toml".to_owned(),
        how: How::Appended {
            held: "[impact]\n".to_owned(),
        },
        text: "[impact]\n\n[[units]]\n".to_owned(),
    };
    let engine = InMemory::new().with_draft(folder.clone(), Ok(drafted(vec![follows])));

    let answered = answer(
        &tree(Arc::new(engine)),
        &words(&["init", &folder]),
        None,
        AT,
    );

    let value = answered.output().value();
    let error = &value["error"];
    let why = error["details"]["why"].as_str().unwrap_or_default();
    let fix = value["fix"].as_str().unwrap_or_default();
    assert_eq!(
        (answered.exit(), &error["reason"]),
        (1, &"unwritable_output".into())
    );
    assert!(
        why.starts_with("ordy.toml: it changed while the command ran"),
        "{why}"
    );
    assert!(fix.contains("ask again"), "{fix}");
    let names = std::fs::read_dir(&room).unwrap();
    assert_eq!(names.count(), 1);
    assert_eq!(
        std::fs::read_to_string(room.join("ordy.toml")).unwrap(),
        edit
    );
}

/// The fix of a file that is not written names no option that a leaf lacks, so that each leaf that gives it is told a step that it can take.
///
/// Scenario: each leaf of the program's tree that lists `unwritable_output` is read, with the options that its fix names.
///
/// Expected behavior:
/// - there are leaves that list it, `init` among them;
/// - each option that the fix names is one of the leaf's template.
#[test]
fn the_fix_of_a_file_not_written_names_no_option_that_a_leaf_lacks() {
    let program = crate::profile::program();
    let fix = formats::Reason::UnwritableOutput.fix();
    let options: Vec<&str> = fix
        .split(|character: char| !character.is_alphanumeric() && character != '-')
        .filter(|word| word.starts_with("--"))
        .collect();

    let leaves: Vec<_> = program
        .commands()
        .iter()
        .map(ordy_cli::Command::leaf)
        .filter(|leaf| leaf.errors.contains(&formats::Reason::UnwritableOutput))
        .collect();

    assert!(leaves.iter().any(|leaf| leaf.path == "init"));
    for leaf in leaves {
        let lacks = options
            .iter()
            .find(|option| !leaf.template.contains(**option));
        assert_eq!(lacks, None, "`{}`: {fix}", leaf.path);
    }
}

/// A draft writes its configuration, and where a file stands that the engine did not see, writes nothing over it.
///
/// Scenario: a draft whose configuration is made is asked of a fresh folder, and then of the same folder again.
///
/// Expected behavior:
/// - the first is a result that names the file, which then holds the draft's text;
/// - the second is refused `output_exists`, and the file holds what it held.
#[test]
fn a_draft_writes_its_configuration_and_never_over_a_file() {
    let room = room("made").unwrap();
    let folder = room.to_str().unwrap().to_owned();
    let engine = |text: &str| {
        let draft = Ok(drafted(vec![made(text)]));
        tree(Arc::new(InMemory::new().with_draft(folder.clone(), draft)))
    };
    let line = words(&["init", &folder]);

    let first = answer(&engine("[[units]]\n"), &line, None, AT);
    let held = std::fs::read_to_string(room.join("ordy.toml")).unwrap();
    let second = answer(&engine("other\n"), &line, None, AT);

    assert_eq!(first.exit(), 0);
    assert_eq!(first.output().value()["result"]["file"], "ordy.toml");
    assert_eq!(held, "[[units]]\n");
    let Outcome::Refusal { refusal, .. } = second.output().outcome() else {
        panic!("{}", second.text());
    };
    assert_eq!(refusal.reason(), "output_exists");
    let kept = std::fs::read_to_string(room.join("ordy.toml")).unwrap();
    assert_eq!(kept, "[[units]]\n");
}

/// After a draft of the current folder that wrote its configuration, the first next action judges it; after any other, none does.
///
/// Scenario: a stand-in answers the draft of the current folder, that of `pkg`, each naming its configuration, and then that of the current folder where it has no unit; the leaf is asked each.
///
/// Expected behavior:
/// - the first offers `ordy check --base HEAD`, and the two others no check;
/// - each then offers the leaf's description and the list of every leaf.
#[test]
fn the_check_after_a_draft_is_of_the_current_folder_alone() {
    let offered = |here: Draft, line: &[&str]| -> Vec<String> {
        let engine = InMemory::new()
            .with_draft(".", Ok(here))
            .with_draft("pkg", Ok(drafted(Vec::new())));
        let answered = answer(&tree(Arc::new(engine)), &words(line), None, AT);
        let next = answered.output().next_actions().iter();
        next.map(|next| next.command.clone()).collect()
    };
    let nothing = Draft {
        file: None,
        units: Vec::new(),
        texts: Vec::new(),
    };

    let here = offered(drafted(Vec::new()), &["init"]);
    let elsewhere = offered(drafted(Vec::new()), &["init", "pkg"]);
    let empty = offered(nothing, &["init"]);

    let after = ["ordy describe init", "ordy describe"];
    assert_eq!(here, [&["ordy check --base HEAD"][..], &after].concat());
    assert_eq!(elsewhere, after);
    assert_eq!(empty, after);
}
