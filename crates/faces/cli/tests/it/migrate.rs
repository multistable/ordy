// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `rules migrate` over a stand-in: what its example and its refusing lines are answered, its goldens in both forms, and the files that it writes, follows and takes away in a folder of its own.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ordy_cli::{Answered, Form, answer, tree};
use run::compat::{Cause, Ignores, Left, Migrated as Contract, Migration, State};
use run::judged::Unjudged;
use run::{Because, How, InMemory, Migrated, Text, Unchecked, Unmigrated};

use crate::check::{AT, words};

/// Returns the migration of the current folder's contracts: one contract migrated, one not, and one ignored import that matches nothing, with no file to write.
fn migrated() -> Migrated {
    let contract = |id: &str, kind: &str, state: State, rules: Vec<String>| Contract {
        id: id.to_owned(),
        kind: kind.to_owned(),
        state,
        rules,
        files: Vec::new(),
        units: Vec::new(),
    };
    Migrated {
        file: ".importlinter".to_owned(),
        migration: Migration {
            files: Vec::new(),
            contracts: vec![
                contract(
                    "alone",
                    "independence",
                    State::Migrated,
                    vec!["alone".to_owned()],
                ),
                contract(
                    "mine",
                    "lib.Custom",
                    State::NotMigrated(
                        "its type, `lib.Custom`, is no type of import-linter's own".to_owned(),
                    ),
                    Vec::new(),
                ),
            ],
            left: vec![Left {
                cause: Cause::MatchesNoImport,
                contract: "alone".to_owned(),
                what: "lib.x -> lib.y".to_owned(),
                module: None,
                line: Some(9),
            }],
            ignores: Ignores {
                total: 1,
                dropped: 1,
                ..Ignores::default()
            },
            universe: "//lib".to_owned(),
            when: "mentioned".to_owned(),
        },
        texts: Vec::new(),
    }
}

/// Returns `engine`, answering the migrations that the leaf's example and refusing lines ask: the current folder's contracts migrate as [`migrated`] gives them; `app.py`, named, does not read as a contract file; `shop` holds none; `moved` declares a rule; `unparsed` holds a file that the grammar refuses; `stood` holds a local file where one is made; git ignores the file that `blocked`'s migration makes; `doubled` holds two configurations; `miskeyed`'s holds a key that no version knows; and `jumbled`'s is no TOML.
pub(crate) fn planted(engine: InMemory) -> InMemory {
    let refused = [
        (
            "moved",
            Unmigrated::AlreadyDeclared {
                file: "ordy.toml".to_owned(),
                line: 2,
                key: "forbid".to_owned(),
            },
        ),
        (
            "unparsed",
            Unmigrated::Unchecked(Unchecked::UnreadFile {
                file: "lib/bad.py".to_owned(),
                why: "Syntax error in lib/bad.py, line 1: def (".to_owned(),
            }),
        ),
        (
            "stood",
            Unmigrated::OutputExists {
                file: "lib/ordy.toml".to_owned(),
            },
        ),
        (
            "blocked",
            Unmigrated::Unwritten {
                file: "ordy.toml".to_owned(),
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
                file: "ordy.toml".to_owned(),
                line: 1,
                key: "rules".to_owned(),
                nearest: "decline".to_owned(),
            }),
        ),
        (
            "jumbled",
            Unmigrated::Unread(Unjudged::InvalidConfiguration {
                file: "ordy.toml".to_owned(),
                line: Some(1),
                why: Because::words("invalid table header"),
            }),
        ),
        (
            "shop",
            Unmigrated::Unchecked(Unchecked::NoFile {
                folder: "shop".to_owned(),
                file: "setup.cfg .importlinter pyproject.toml".to_owned(),
            }),
        ),
    ];
    let engine = engine
        .with_judged(".", (None, Some("HEAD")), Ok(crate::check::owing()))
        .with_migration(".", None, Ok(migrated()))
        .with_migration(
            ".",
            Some("app.py"),
            Err(Unmigrated::Unchecked(Unchecked::Unread {
                file: "app.py".to_owned(),
                why: "File contains no section headers.".to_owned(),
            })),
        );
    refused
        .into_iter()
        .fold(engine, |engine, (folder, refusal)| {
            engine.with_migration(folder, None, Err(refusal))
        })
}

/// Returns the golden of `case` in `form`: the line, or the rendering.
fn golden(case: &str, form: Form) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/it/goldens/migrate");
    match form {
        Form::Json => folder.join("json").join(format!("{case}.json")),
        Form::Human => folder.join("human").join(format!("{case}.txt")),
    }
}

/// Every answer of the leaf `rules migrate` is its golden, in the form of the line and in its rendering, and a result exits `0` whatever was left.
///
/// Scenario: on the program's tree, four lines are answered as they are and with `--human`: `rules migrate`, whose contracts are one migrated and one not; of `moved`, whose configuration declares a unit; of `stood`, whose local file stands; and `describe rules migrate`.
///
/// Expected behavior:
/// - the line is the golden under `goldens/migrate/json/`, and the rendering the golden under `goldens/migrate/human/`, to the byte;
/// - the exit is `0` for the result and the description, and `4` for each refusal.
#[test]
fn every_answer_of_the_leaf_migrate_is_its_golden_and_a_result_exits_zero() {
    let program = crate::profile::program();
    let overwrite = std::env::var("GOLDENS").is_ok_and(|value| value == "overwrite");
    let cases: [(&str, &[&str], u8); 4] = [
        ("migrated", &["rules", "migrate"], 0),
        ("already-declared", &["rules", "migrate", "moved"], 4),
        ("output-exists", &["rules", "migrate", "stood"], 4),
        ("described", &["describe", "rules", "migrate"], 0),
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

/// Returns a fresh folder `name` under cargo's folder for test files, with each of `files`, and the folder `lib`.
///
/// # Errors
///
/// Where the folder or a file cannot be made.
fn room(name: &str, files: &[(&str, &str)]) -> std::io::Result<PathBuf> {
    let room = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("migrate-out")
        .join(name);
    let _ = std::fs::remove_dir_all(&room);
    std::fs::create_dir_all(room.join("lib"))?;
    for (file, text) in files {
        std::fs::write(room.join(file), text)?;
    }
    Ok(room)
}

/// A text that a migration writes: its file, what that held, where it follows it, and its whole text.
type Written<'a> = (&'a str, Option<&'a str>, &'a str);

/// Returns what the leaf answers of `folder`, whose migration writes each of `texts`.
fn wrote(folder: &Path, texts: &[Written<'_>]) -> Answered {
    wrote_whole(folder, texts, None)
}

/// Returns what the leaf answers of `folder`, whose migration writes each of `texts`, asked to write its whole result in `out`, where one is given, and then leaving sixty things.
fn wrote_whole(folder: &Path, texts: &[Written<'_>], out: Option<&Path>) -> Answered {
    let texts = texts.iter().map(|(file, held, text)| Text {
        file: (*file).to_owned(),
        how: held.map_or(How::Created, |held| How::Appended {
            held: held.to_owned(),
        }),
        text: (*text).to_owned(),
    });
    let asked = folder.display().to_string();
    let mut answered = Migrated {
        texts: texts.collect(),
        ..migrated()
    };
    if out.is_some() {
        let one = answered.migration.left.first().cloned();
        answered.migration.left = one.into_iter().cycle().take(60).collect();
    }
    let engine = InMemory::new().with_migration(asked.clone(), None, Ok(answered));
    let out = out.map(|out| out.display().to_string());
    let option = out.iter().flat_map(|out| ["--out", out.as_str()]);
    let line: Vec<&str> = ["rules", "migrate", &asked]
        .into_iter()
        .chain(option)
        .collect();
    answer(&tree(Arc::new(engine)), &words(&line), None, AT)
}

/// Returns each file of `folder`, by its name, with its text, in order.
///
/// # Errors
///
/// Where the folder or a file cannot be read.
fn held(folder: &Path) -> std::io::Result<Vec<(String, String)>> {
    let mut held = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        if entry.path().is_file() {
            let name = entry.file_name().to_string_lossy().into_owned();
            held.push((name, std::fs::read_to_string(entry.path())?));
        }
    }
    held.sort();
    Ok(held)
}

/// Returns each of `files` as [`held`] gives it.
fn files(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let files = files.iter();
    files
        .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
        .collect()
}

/// A migration makes each file that does not stand and writes the configuration that it follows in its place, with that file's permissions, and leaves nothing beside them.
///
/// Scenario: a folder holds a `pyproject.toml` that its owner alone may read; its migration follows it and makes `lib/ordy.toml`.
///
/// Expected behavior:
/// - the answer is a result, and each file holds its whole text;
/// - the `pyproject.toml` keeps its permissions, and no other file stands beside either.
#[test]
fn a_migration_writes_its_files_whole_and_keeps_the_permissions_of_the_one_it_follows() {
    let folder = room("written", &[("pyproject.toml", "[project]\n")]).unwrap();
    let followed = folder.join("pyproject.toml");
    let mut kept = std::fs::metadata(&followed).unwrap().permissions();
    owned_alone(&mut kept);
    std::fs::set_permissions(&followed, kept).unwrap();
    let kept = std::fs::metadata(&followed).unwrap().permissions();

    let answered = wrote(
        &folder,
        &[
            (
                "pyproject.toml",
                Some("[project]\n"),
                "[project]\n\n[tool]\n",
            ),
            ("lib/ordy.toml", None, "a = 1\n"),
        ],
    );

    assert_eq!(answered.exit(), 0, "{}", answered.text());
    assert_eq!(
        held(&folder).unwrap(),
        files(&[("pyproject.toml", "[project]\n\n[tool]\n")])
    );
    assert_eq!(
        held(&folder.join("lib")).unwrap(),
        files(&[("ordy.toml", "a = 1\n")])
    );
    assert_eq!(std::fs::metadata(&followed).unwrap().permissions(), kept);
}

/// Sets `permissions` to those of a file that its owner alone reads and writes, where the system keeps such.
fn owned_alone(permissions: &mut std::fs::Permissions) {
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(permissions, 0o600);
    #[cfg(not(unix))]
    let _ = permissions;
}

/// Where a file cannot be written, the migration is refused and what it wrote before is undone: a file made is taken away, and the configuration followed is written back.
///
/// Scenario: a folder holds an `ordy.toml`, which the migration follows, and a file `lib/ordy.toml` that the tree's listing left out, where the migration makes one; a second holds the same `ordy.toml` and a folder at `lib/ordy.toml`; a third a folder at `lib/ordy.toml` and no `ordy.toml`, which the migration makes; and a fourth an `ordy.toml` and a file `.ordy.toml.partial`, where the text is first written.
///
/// Expected behavior:
/// - the first is refused `output_exists`, exit `4`, naming `lib/ordy.toml`, which holds what it held;
/// - the others are refused `unwritable_output`, exit `1`;
/// - each `ordy.toml` that stood holds what it held, the one made is gone, and the file `.ordy.toml.partial` stays.
#[test]
fn a_file_that_cannot_be_written_undoes_what_was_written_before_it() {
    let before = ("ordy.toml", "[impact]\n");
    let followed = ("ordy.toml", Some("[impact]\n"), "[impact]\n\na = 1\n");
    let local = ("lib/ordy.toml", None, "b = 1\n");
    let stands = room("stands", &[before, ("lib/ordy.toml", "mine = 1\n")]).unwrap();
    let blocked = room("blocked", &[before]).unwrap();
    let made = room("made", &[]).unwrap();
    let partial = room("partial", &[before, (".ordy.toml.partial", "mine\n")]).unwrap();
    for folder in [&blocked, &made] {
        std::fs::create_dir_all(folder.join("lib/ordy.toml")).unwrap();
    }

    let answered = [
        wrote(&stands, &[followed, local]),
        wrote(&blocked, &[followed, local]),
        wrote(&made, &[("ordy.toml", None, "a = 1\n"), local]),
        wrote(&partial, &[followed, local]),
    ];

    let told = answered.iter().map(|answered| {
        let value = answered.output().value();
        let reason = value["error"]["reason"].as_str().unwrap_or_default();
        (answered.exit(), reason.to_owned())
    });
    let unwritable = (1, "unwritable_output".to_owned());
    assert_eq!(
        told.collect::<Vec<_>>(),
        [
            (4, "output_exists".to_owned()),
            unwritable.clone(),
            unwritable.clone(),
            unwritable
        ]
    );
    assert_eq!(held(&stands).unwrap(), files(&[before]));
    assert_eq!(
        held(&stands.join("lib")).unwrap(),
        files(&[("ordy.toml", "mine = 1\n")])
    );
    assert_eq!(held(&blocked).unwrap(), files(&[before]));
    assert_eq!(held(&made).unwrap(), files(&[]));
    assert_eq!(
        held(&partial).unwrap(),
        files(&[(".ordy.toml.partial", "mine\n"), before])
    );
}

/// What the migration followed is put back by the means that wrote it, so that a file that its owner may not write holds again what it held.
///
/// Scenario: a folder holds an `ordy.toml` that nobody may write, which the migration follows, and a folder at `lib/ordy.toml`, where it makes a file.
///
/// Expected behavior:
/// - the migration is refused `unwritable_output`, naming `lib/ordy.toml` and no other file;
/// - `ordy.toml` holds what it held, with its permissions, and nothing stands beside it.
#[test]
fn what_was_followed_is_put_back_where_nobody_may_write_it() {
    let folder = room("sealed", &[("ordy.toml", "[impact]\n")]).unwrap();
    std::fs::create_dir_all(folder.join("lib/ordy.toml")).unwrap();
    let followed = folder.join("ordy.toml");
    let mut sealed = std::fs::metadata(&followed).unwrap().permissions();
    sealed.set_readonly(true);
    std::fs::set_permissions(&followed, sealed.clone()).unwrap();

    let answered = wrote(
        &folder,
        &[
            ("ordy.toml", Some("[impact]\n"), "[impact]\n\na = 1\n"),
            ("lib/ordy.toml", None, "b = 1\n"),
        ],
    );

    let value = answered.output().value();
    assert_eq!(value["error"]["reason"], "unwritable_output");
    let text = answered.text();
    assert!(
        text.contains("lib/ordy.toml: ") && !text.contains("could not be put back"),
        "{text}"
    );
    assert_eq!(
        held(&folder).unwrap(),
        files(&[("ordy.toml", "[impact]\n")])
    );
    assert_eq!(std::fs::metadata(&followed).unwrap().permissions(), sealed);
}

/// With `--out` the whole result is written to the file that it names, each list with every item, and taken away with the rest where a step after it fails.
///
/// Scenario: a migration that left sixty ignored imports, more than an answer holds, with `--out whole.json` in its folder; then the same again, where `whole.json` stands; then with `--out` beneath a folder that does not stand; and then, in a folder where a folder stands at `lib/ordy.toml`, with `--out whole.json`.
///
/// Expected behavior:
/// - the first is a result that lists fewer than sixty of its sixty things left, and `whole.json` holds one line of the same version of the format that lists all sixty, with the same counts by cause;
/// - the second is refused `output_exists`, exit `4`, the third and the fourth `unwritable_output`, exit `1`, and neither of the last two leaves a file.
#[test]
fn the_whole_result_is_written_where_out_names_a_file() {
    let local = ("lib/ordy.toml", None, "a = 1\n");
    let folder = room("whole", &[]).unwrap();
    let blocked = room("whole-blocked", &[]).unwrap();
    std::fs::create_dir_all(blocked.join("lib/ordy.toml")).unwrap();
    let out = folder.join("whole.json");

    let first = wrote_whole(&folder, &[local], Some(&out));
    let whole = std::fs::read_to_string(&out).unwrap();
    std::fs::remove_file(folder.join("lib/ordy.toml")).unwrap();
    let again = wrote_whole(&folder, &[local], Some(&out));
    let nowhere = wrote_whole(&folder, &[local], Some(&folder.join("none/whole.json")));
    let undone = wrote_whole(&blocked, &[local], Some(&blocked.join("whole.json")));

    assert_eq!(first.exit(), 0, "{}", first.text());
    assert_eq!(whole.lines().count(), 1);
    let whole: serde_json::Value = serde_json::from_str(&whole).unwrap();
    let answered = first.output().value()["result"].clone();
    let counted = |value: &serde_json::Value| {
        let left = &value["left"];
        (left["count"].as_u64(), left["total"].as_u64())
    };
    assert_eq!(counted(&whole), (Some(60), Some(60)));
    let (listed, total) = counted(&answered);
    assert!(listed < Some(60) && total == Some(60), "{listed:?}");
    for key in ["format_version", "causes", "ignores", "file"] {
        assert_eq!(whole[key], answered[key], "{key}");
    }
    let told = [&again, &nowhere, &undone].map(|answered| {
        let value = answered.output().value();
        let reason = value["error"]["reason"].as_str().unwrap_or_default();
        (answered.exit(), reason.to_owned())
    });
    assert_eq!(
        told,
        [
            (4, "output_exists"),
            (1, "unwritable_output"),
            (1, "unwritable_output")
        ]
        .map(|(exit, reason)| (exit, reason.to_owned()))
    );
    assert_eq!(held(&folder.join("lib")).unwrap(), files(&[]));
    assert_eq!(held(&blocked).unwrap(), files(&[]));
}

/// The next actions after a migration judge what was written and, with no `--config`, the contracts where they stand; after one of another folder, neither.
///
/// Scenario: a stand-in answers the migration of the current folder, of `pkg`, and of the current folder with the file `flat.ini`, each writing no file; the leaf is asked each.
///
/// Expected behavior:
/// - the first offers `ordy check --base HEAD` and `ordy check --compat`, the second neither, and the third the first alone; each then the leaf's description and the list of every leaf.
#[test]
fn the_next_actions_of_a_migration_are_of_the_current_folder_alone() {
    let engine = InMemory::new()
        .with_migration(".", None, Ok(migrated()))
        .with_migration("pkg", None, Ok(migrated()))
        .with_migration(".", Some("flat.ini"), Ok(migrated()));
    let tree = tree(Arc::new(engine));
    let offered = |line: &[&str]| -> Vec<String> {
        let answered = answer(&tree, &words(line), None, AT);
        let next = answered.output().next_actions();
        next.iter().map(|next| next.command.clone()).collect()
    };

    let here = offered(&["rules", "migrate"]);
    let elsewhere = offered(&["rules", "migrate", "pkg"]);
    let named = offered(&["rules", "migrate", "--config", "flat.ini"]);

    let after = ["ordy describe rules migrate", "ordy describe"];
    assert_eq!(
        here,
        [
            &["ordy check --base HEAD", "ordy check --compat"][..],
            &after
        ]
        .concat()
    );
    assert_eq!(elsewhere, after);
    assert_eq!(named, [&["ordy check --base HEAD"][..], &after].concat());
}
