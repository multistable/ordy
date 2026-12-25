// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check and a migration say over a file that was not read whole (5.5 of `docs/spec/compat.md`).

use std::path::Path;

use serde_json::{Value, json};

use crate::lines::git;
use crate::profile::{Made, fresh, ran};

/// Two contracts of the package `app`: the cache never imports the database, which `app/cache.py` breaks; and the same with that import ignored, which is kept, and with a forbidden module that is not there, which a check warns of.
const CONTRACTS: &str = "[importlinter]\nroot_package = app\n\n[importlinter:contract:down]\nname = Down\ntype = forbidden\nsource_modules = app.cache\nforbidden_modules = app.db\n\n[importlinter:contract:owed]\nname = Owed\ntype = forbidden\nsource_modules = app.cache\nforbidden_modules =\n    app.db\n    app.gone\nignore_imports = app.cache -> app.db\n";

/// The files of the package `app`, whose cache imports its database.
const APP: [(&str, &[u8]); 3] = [
    ("app/__init__.py", b""),
    ("app/cache.py", b"import app.db\n"),
    ("app/db.py", b""),
];

/// Returns what the program answers in `folder` to each of `lines`, for the user whose home is `home`: its exit and its line.
fn answers(folder: &Path, home: &Path, lines: &[&str]) -> std::io::Result<Vec<(i32, Value)>> {
    let answer = |line: &&str| {
        let words: Vec<&str> = line.split(' ').collect();
        let printed = ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words,
            folder,
            &[("HOME", home)],
        )?;
        let line = serde_json::from_slice(&printed.stdout)?;
        Ok((printed.status.code().unwrap_or(-1), line))
    };
    lines.iter().map(answer).collect()
}

/// Returns what the program answers to each of `lines` in a new repository, named `name`, that holds `files`; and the folder, removed once what is returned with it is dropped.
fn asked(name: &str, files: &[&[(&str, &[u8])]], lines: &[&str]) -> (Vec<(i32, Value)>, Made) {
    let (folder, home) = fresh(name).unwrap();
    for (path, bytes) in files.concat() {
        let file = folder.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
    assert!(git(&folder, &home, &["init", "-q"]).unwrap());
    let answered = answers(&folder, &home, lines).unwrap();
    (answered, Made(vec![folder, home]))
}

/// Returns the exit of a check's answer, how many contracts it says are kept, broken and not judged, and each contract's verdict, its reason, how many pairs it has, how many imports it ignores and how many warnings it gives.
fn verdicts((exit, line): &(i32, Value)) -> Value {
    let result = &line["result"];
    let contracts = result["contracts"].as_array().cloned().unwrap_or_default();
    let contracts = contracts.iter().map(|contract| {
        let many = |list: &str| contract[list].as_array().map(Vec::len);
        let (pairs, warnings) = (many("pairs"), many("warnings"));
        json!([
            contract["verdict"],
            contract["why"],
            pairs,
            contract["ignored"],
            warnings
        ])
    });
    let counts = ["kept", "broken", "not_judged"].map(|count| &result[count]);
    json!([exit, counts, contracts.collect::<Vec<_>>()])
}

/// A check judges no contract while a file that import-linter reads of the root package is not read whole, and says which file and why; a file that import-linter does not read changes nothing.
///
/// Scenario: a repository holds the package `app`, whose cache imports its database, and two contracts, one that the import breaks and one that ignores it and names a module that is not there. `app/late.py` is then a file with a syntax error, one that declares `latin-1`, one that is not UTF-8, and one whose function holds a sum that nests past the cap; then `app/early.py` nests past the cap too, beside the syntax error; then the only such files stand where import-linter reads none: beside the package, in a folder of it with no `__init__.py`, and in a file whose name has two dots.
///
/// Expected behavior:
/// - each of the first five checks exits `1` with both contracts not judged, none kept and none broken, no pair, no ignored import and no warning, and the file and its cause as the reason of each;
/// - where two files were not read whole, the reason counts them and names the first by path;
/// - the last exits `1` with the one contract broken and the other kept, with its warning.
#[test]
fn a_file_of_the_root_package_that_is_not_read_whole_leaves_no_contract_judged() {
    let contracts: (&str, &[u8]) = (".importlinter", CONTRACTS.as_bytes());
    let deep = format!("def f():\n    return 1{}\n", " + 1".repeat(5_000));
    let late: [(&str, &[u8]); 4] = [
        ("app/late.py", b"def f(:\n"),
        ("app/late.py", b"# coding: latin-1\nname = '\xe9'\n"),
        ("app/late.py", b"name = '\xe9'\n"),
        ("app/late.py", deep.as_bytes()),
    ];
    let early: (&str, &[u8]) = ("app/early.py", deep.as_bytes());
    let away: [(&str, &[u8]); 3] = [
        ("tests/bad.py", b"def f(:\n"),
        ("app/plain/bad.py", b"def f(:\n"),
        ("app/a.b.py", b"def f(:\n"),
    ];
    let trees = [
        &late[..1],
        &late[1..2],
        &late[2..3],
        &late[3..],
        &[late[0], early],
        &away,
    ];

    let found = trees.iter().enumerate().map(|(at, besides)| {
        let name = format!("compatible-unread-{at}");
        let (answers, _made) = asked(&name, &[&APP, &[contracts], besides], &["check --compat"]);
        verdicts(&answers[0])
    });
    let found: Vec<Value> = found.collect();

    let unjudged = [
        "Syntax error in app/late.py, line 1: def f(:",
        "ordy could not read app/late.py: it declares the encoding latin-1, and ordy reads UTF-8 alone.",
        "ordy could not read app/late.py: it is not UTF-8 at its byte 8, counted from 0.",
        "ordy could not read app/late.py whole: the statement at its line 1 nests deeper than ordy reads.",
        "2 files were not read whole, the first: ordy could not read app/early.py whole: the statement at its line 1 nests deeper than ordy reads.",
    ];
    for (found, why) in found.iter().zip(unjudged) {
        let contract = json!(["not_judged", why, 0, 0, 0]);
        assert_eq!(*found, json!([1, [0, 0, 2], [contract, contract]]));
    }
    let judged = json!([["broken", null, 1, 0, 0], ["kept", null, 0, 1, 1]]);
    assert_eq!(found[5], json!([1, [1, 1, 0], judged]));
}

/// A migration writes nothing from a graph that may lack an import of a root package.
///
/// Scenario: the same package, with the same contracts, holds a syntax error in `app/late.py`, and one in `tests/bad.py`, which import-linter does not read; a migration is asked for, and again once `app/late.py` is mended.
///
/// Expected behavior:
/// - the first is refused `unread_file` and exits `6`, naming `app/late.py` and its syntax error, and leaves no `ordy.toml`;
/// - the second exits `0` and writes it.
#[test]
fn a_migration_refuses_a_file_of_the_root_package_that_is_not_read_whole() {
    let files: [(&str, &[u8]); 3] = [
        ("app/late.py", b"def f(:\n"),
        ("tests/bad.py", b"def f(:\n"),
        (".importlinter", CONTRACTS.as_bytes()),
    ];

    let (refused, made) = asked(
        "compatible-unread-move",
        &[&APP, &files],
        &["rules migrate"],
    );
    let (exit, line) = &refused[0];
    let (folder, home) = (&made.0[0], &made.0[1]);
    let left = folder.join("ordy.toml").exists();
    std::fs::write(folder.join("app/late.py"), "").unwrap();
    let mended = answers(folder, home, &["rules migrate"]).unwrap();

    let why = "Syntax error in app/late.py, line 1: def f(:";
    assert_eq!(
        (*exit, &line["error"]["reason"]),
        (6, &json!("unread_file"))
    );
    assert_eq!(
        line["error"]["details"],
        json!({"file": "app/late.py", "why": why})
    );
    assert!(!left);
    assert_eq!(mended[0].0, 0, "{mended:?}");
    assert!(folder.join("ordy.toml").exists());
}
