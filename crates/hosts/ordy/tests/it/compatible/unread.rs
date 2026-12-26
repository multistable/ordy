// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check, a migration and a freezing say over a file that was not read whole, and over a root package that one folder finds (2.7 and 5.5 of `docs/spec/compat.md`).

use serde_json::{Value, json};

use crate::lines::git;
use crate::profile::{Made, fresh, ran};

/// Two contracts of the package `app`: the cache never imports the database, which `app/cache.py` breaks; and the same with that import ignored, which is kept, and with a forbidden module that is not there, which a check warns of.
const CONTRACTS: &str = "[importlinter]\nroot_package = app\n\n[importlinter:contract:down]\nname = Down\ntype = forbidden\nsource_modules = app.cache\nforbidden_modules = app.db\n\n[importlinter:contract:owed]\nname = Owed\ntype = forbidden\nsource_modules = app.cache\nforbidden_modules =\n    app.db\n    app.gone\nignore_imports = app.cache -> app.db\n";

/// The rule of the first of them, in ordy's own words.
const RULE: &str = "[[forbid]]\nid = \"down\"\nfrom = \"//app/cache.py\"\nto = \"//app/db.py\"\nwhy = \"The cache stands alone.\"\n";

/// The files of the package `app`, whose cache imports its database, and its contracts.
const APP: [(&str, &[u8]); 4] = [
    ("app/__init__.py", b""),
    ("app/cache.py", b"import app.db\n"),
    ("app/db.py", b""),
    (".importlinter", CONTRACTS.as_bytes()),
];

/// Returns a new repository, named `name`, that holds `files`, and the home of its user: both removed once it is dropped.
pub(super) fn placed(name: &str, files: &[&[(&str, &[u8])]]) -> std::io::Result<Made> {
    let (folder, home) = fresh(name)?;
    for (path, bytes) in files.concat() {
        let file = folder.join(path);
        if let Some(above) = file.parent() {
            std::fs::create_dir_all(above)?;
        }
        std::fs::write(file, bytes)?;
    }
    assert!(git(&folder, &home, &["init", "-q"])?);
    Ok(Made(vec![folder, home]))
}

/// Returns the exit and the line that the program answers to `line` in the repository `made`.
pub(super) fn said(made: &Made, line: &str) -> std::io::Result<(i32, Value)> {
    let [folder, home] = made.0.as_slice() else {
        return Err(std::io::Error::other("no repository and home"));
    };
    let words: Vec<&str> = line.split(' ').collect();
    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &words,
        folder,
        &[("HOME", home)],
    )?;
    let answered = serde_json::from_slice(&printed.stdout)?;
    Ok((printed.status.code().unwrap_or(-1), answered))
}

/// Returns the exit of a check's answer, how many contracts it says are kept, broken and not judged, and each contract's verdict, its reason, how many pairs it has, how many imports it ignores and how many warnings it gives.
fn verdicts(exit: i32, line: &Value) -> Value {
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
/// Scenario: a repository holds the package `app`, whose cache imports its database, and two contracts, one that the import breaks and one that ignores it and names a module that is not there. `app/late.py` is then a file with a syntax error, one that declares `latin-1`, one that is not UTF-8, and one whose function holds a sum that nests past the cap, above a syntax error; then `app/early.py` nests past the cap, beside the syntax error; then the only such files stand where import-linter reads none: beside the package, in a folder of it with no `__init__.py`, and in a file whose name has two dots; and `app/old.py` declares `latin-1` and holds ASCII alone.
///
/// Expected behavior:
/// - each of the first five checks exits `1` with both contracts not judged, none kept and none broken, no pair, no ignored import and no warning, and the file and its cause as the reason of each;
/// - where two files were not read whole, the reason counts them and names the first by path, and where one was refused and passes the cap too, it is one;
/// - the last exits `1` with the one contract broken and the other kept, with its warning.
#[test]
fn a_file_of_the_root_package_that_is_not_read_whole_leaves_no_contract_judged() {
    let deep = format!("def f():\n    return 1{}\n", " + 1".repeat(5_000));
    let both = format!("{deep}x = = 1\n");
    let late: [(&str, &[u8]); 4] = [
        ("app/late.py", b"def f(:\n"),
        ("app/late.py", b"# coding: latin-1\nname = '\xe9'\n"),
        ("app/late.py", b"name = '\xe9'\n"),
        ("app/late.py", both.as_bytes()),
    ];
    let early: (&str, &[u8]) = ("app/early.py", deep.as_bytes());
    let away: [(&str, &[u8]); 4] = [
        ("tests/bad.py", b"def f(:\n"),
        ("app/plain/bad.py", b"def f(:\n"),
        ("app/a.b.py", b"def f(:\n"),
        ("app/old.py", b"# coding: latin-1\nname = 'e'\n"),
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
        let made = placed(&name, &[&APP, besides]).unwrap();
        let (exit, line) = said(&made, "check --compat").unwrap();
        verdicts(exit, &line)
    });
    let found: Vec<Value> = found.collect();

    let unjudged = [
        "Syntax error in app/late.py, line 1: def f(:",
        "ordy could not read app/late.py: it declares the encoding latin-1, and ordy reads UTF-8 alone.",
        "ordy could not read app/late.py: it is not UTF-8 at its byte 8, counted from 0.",
        "Syntax error in app/late.py, line 3: x = = 1",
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
/// Scenario: the same package, with the same contracts, holds a syntax error in `app/late.py`, and a migration is asked for.
///
/// Expected behavior:
/// - it is refused `unread_file` and exits `6`, naming `app/late.py` and its syntax error, and leaves no `ordy.toml`.
#[test]
fn a_migration_refuses_a_file_of_the_root_package_that_is_not_read_whole() {
    let bad: (&str, &[u8]) = ("app/late.py", b"def f(:\n");

    let made = placed("compatible-unread-move", &[&APP, &[bad]]).unwrap();
    let (exit, line) = said(&made, "rules migrate").unwrap();

    let why = "Syntax error in app/late.py, line 1: def f(:";
    let refused = json!({"file": "app/late.py", "why": why});
    let error = &line["error"];
    assert_eq!((exit, &error["reason"]), (6, &json!("unread_file")));
    assert_eq!(error["details"], refused);
    assert!(!made.0[0].join("ordy.toml").exists());
}

/// A freezing writes nothing from a graph that may lack an import of a root package.
///
/// Scenario: the same package, beside a rule on it, holds a syntax error in `app/late.py`, and one in `tests/bad.py`; a freezing is asked for, and again once `app/late.py` is mended.
///
/// Expected behavior:
/// - the first is refused `unread_file` and exits `6`, naming `app/late.py` and its syntax error, and leaves no `flat.ini`;
/// - the second exits `0` and makes it.
#[test]
fn a_freezing_refuses_a_file_of_a_root_package_that_is_not_read_whole() {
    let files: [(&str, &[u8]); 3] = [
        ("app/late.py", b"def f(:\n"),
        ("tests/bad.py", b"def f(:\n"),
        ("ordy.toml", RULE.as_bytes()),
    ];
    let made = placed("compatible-unread-freeze", &[&APP, &files]).unwrap();
    let flat = made.0[0].join("flat.ini");

    let (exit, line) = said(&made, "rules freeze --out flat.ini").unwrap();
    let left = flat.exists();
    std::fs::write(made.0[0].join("app/late.py"), "").unwrap();
    let mended = said(&made, "rules freeze --out flat.ini").unwrap();

    let why = "Syntax error in app/late.py, line 1: def f(:";
    let error = &line["error"];
    assert_eq!((exit, &error["reason"]), (6, &json!("unread_file")));
    assert_eq!(error["details"], json!({"file": "app/late.py", "why": why}));
    assert!(!left);
    assert_eq!(mended.0, 0, "{mended:?}");
    assert!(flat.exists());
}

/// A root package that no root finds is found once the line that the refusal's fix gives is written, by a check and by a migration, and the files that the roots before found stay found.
///
/// Scenario: a repository holds a project at its top, with the module `tools/run.py` that imports `tools.kit`, and the package `app` in `backend/src`, with the two contracts at its top, and another `app` in `old`. A check is asked for; `old` is removed, it is asked for again, and the text between the first two backquotes of its fix is written as `ordy.toml`; the package moves to `backend/src/new`, and the two are done again; then the check, whether `tools/run.py` loads `tools/kit.py`, and the migration are asked for.
///
/// Expected behavior:
/// - the first fix asks for `roots` and names none;
/// - the second check is refused `invalid_contract_file` in import-linter's words, its fix naming the line `roots = [".", "backend/src"]`, and the third one's fix `roots = [".", "backend/src", "backend/src/new"]` in place of that line;
/// - then the check judges both contracts, `tools/run.py` loads `tools/kit.py`, and the migration writes.
#[test]
fn a_package_that_no_root_finds_is_found_once_the_line_of_the_fix_is_written() {
    let files: [(&str, &[u8]); 9] = [
        ("pyproject.toml", b"[project]\nname = \"shop\"\n"),
        (".importlinter", CONTRACTS.as_bytes()),
        ("tools/run.py", b"import tools.kit\n"),
        ("tools/kit.py", b""),
        ("backend/src/other.py", b""),
        ("backend/src/app/__init__.py", b""),
        ("backend/src/app/cache.py", b"import app.db\n"),
        ("backend/src/app/db.py", b""),
        ("old/app/__init__.py", b""),
    ];
    let made = placed("compatible-found", &[&files]).unwrap();
    let top = &made.0[0];
    let written = || {
        let (exit, line) = said(&made, "check --compat")?;
        let fix = line["fix"].as_str().unwrap_or_default().to_owned();
        let roots = fix.split('`').nth(1).unwrap_or_default().to_owned();
        std::fs::write(top.join("ordy.toml"), format!("{roots}\n"))?;
        let why = line["error"]["details"]["why"].clone();
        std::io::Result::Ok(((exit, why), roots, fix))
    };

    let (_, unsure) = said(&made, "check --compat").unwrap();
    std::fs::remove_dir_all(top.join("old")).unwrap();
    let (refused, first, _) = written().unwrap();
    std::fs::create_dir(top.join("backend/src/new")).unwrap();
    std::fs::rename(top.join("backend/src/app"), top.join("backend/src/new/app")).unwrap();
    let (_, second, in_place) = written().unwrap();
    let (judging, judged) = said(&made, "check --compat").unwrap();
    let tools = said(&made, "why tools/run.py --to tools/kit.py").unwrap();
    let moved = said(&made, "rules migrate").unwrap();

    let asked = unsure["fix"].as_str().unwrap_or_default();
    assert!(
        asked.starts_with("Write in `roots`, at the head"),
        "{asked}"
    );
    let why = "Could not find package 'app' in your Python path.";
    assert_eq!(refused, (6, json!(why)));
    assert_eq!(first, "roots = [\".\", \"backend/src\"]");
    assert_eq!(
        second,
        "roots = [\".\", \"backend/src\", \"backend/src/new\"]"
    );
    assert!(in_place.contains("in place of the `roots`"), "{in_place}");
    let both = json!([["broken", null, 1, 0, 0], ["kept", null, 0, 1, 1]]);
    assert_eq!(verdicts(judging, &judged), json!([1, [1, 1, 0], both]));
    assert_eq!(tools.0, 0, "{tools:?}");
    assert_eq!(moved.0, 0, "{moved:?}");
}
