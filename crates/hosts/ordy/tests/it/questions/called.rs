// SPDX-License-Identifier: MIT OR Apache-2.0
//! The libraries that a repository's calls and declarations load by their names, over a repository that `git init` made: the reach of a file holds each, certain or possible, a chain into one says by what, and the profile counts the import statements alone.

use super::{asked, field, listed};
use crate::profile::{fresh, placed, profiled, ran};

/// The files, each with its text: a module that imports one library, loads a second by a call and a third by a call that it declares; and a package whose file extends its path by a call of a module of the standard library.
const FILES: [(&str, &str); 2] = [
    (
        "app.py",
        "import importlib\nimport shop\nimport attrs\n\nhttpx = importlib.import_module(\"httpx\")\nreader = importlib.import_module(NAME)  # ordy: loads(yaml)\n",
    ),
    (
        "shop/__init__.py",
        "__path__ = __import__(\"pkgutil\").extend_path(__path__, __name__)\n",
    ),
];

/// The reach of a file holds each library that a call loads by its name, possible, beside those that a statement or a declaration names, certain, and counts the certain ones apart; and the profile counts the packages that import statements name, and no other.
///
/// Scenario: in a folder of its own, `git init` makes a repository of `FILES`. The program is asked `reach app.py`, `why app.py --to ext:pkgutil`, and `profile`.
///
/// Expected behavior:
/// - the reach holds five packages, three of them certain: `attrs`, `importlib` and `yaml`; `httpx` and `pkgutil` are possible;
/// - the chain into `pkgutil` is possible: `app.py` line 2 imports `shop/__init__.py`, whose line 1 loads `pkgutil` by `string`;
/// - the profile counts two statements that name an external package, one of the standard library, and lists `attrs` and `importlib`, of one statement each, and neither `httpx`, `pkgutil` nor `yaml`.
#[test]
fn a_reach_tells_a_possible_library_from_a_certain_one_and_a_profile_counts_statements() {
    let (top, home) = fresh("questions-libraries").unwrap();
    for (path, text) in FILES {
        placed(&top, path, text).unwrap();
    }
    let user = [("HOME", home.as_path())];
    let made = ran("git", &["init", "--quiet"], &top, &user).unwrap();

    let (reach, _) = asked(&["reach", "app.py"], &top, &home).unwrap();
    let (chain, _) = asked(&["why", "app.py", "--to", "ext:pkgutil"], &top, &home).unwrap();
    let printed = ran(env!("CARGO_BIN_EXE_ordy"), &["profile"], &top, &user).unwrap();

    assert!(made.status.success());
    let (reach, chain) = (reach.unwrap(), chain.unwrap());
    assert_eq!(
        listed(&reach, "packages", "name"),
        [
            "attrs certain",
            "httpx possible",
            "importlib certain",
            "pkgutil possible",
            "yaml certain",
        ]
    );
    let packages = field(&reach, "packages").unwrap();
    assert!(packages.contains(r#""total":5,"certain":3,"#), "{packages}");
    assert_eq!(
        field(&chain, "witness").as_deref(),
        Some(
            r#"{"certainty":"possible","weakest":"at import","start":"app.py","end":"ext:pkgutil","hops":[{"file":"app.py","line":2,"imports":"shop/__init__.py","edge":"certain","when":"at import","mechanism":"import statement"},{"file":"shop/__init__.py","line":1,"imports":"ext:pkgutil","edge":"possible","when":"at import","mechanism":"string"}]}"#
        )
    );
    let external = profiled(&printed).unwrap().imports.external;
    let counted: Vec<(&str, u64)> = external
        .packages
        .items()
        .iter()
        .map(|package| (package.name.as_str(), package.statements))
        .collect();
    assert_eq!(counted, [("attrs", 1), ("importlib", 1)]);
    assert_eq!(external.statements, 2);
    assert_eq!(external.standard_library.statements, 1);
}
