// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change of the roots that the configuration gives, in a file that git lists and in one that it ignores (2.10 of `docs/spec/impact.md`), and one that turns them around, whose base is a graph under each list (1.1 there).

use super::{held, tests};
use crate::lines::committed;
use crate::profile::{fresh, placed, ran};

/// A change of the roots is no empty change where git lists the configuration that gives them, and owes the test whose edge moved; where git ignores it the change is empty and owes none, since no test reads it.
///
/// Scenario: two repositories hold the package `shop` in `src` and the package `lib` beside `src`, which `tests/test_lib.py` imports. One records an `ordy.toml` that gives the roots `.` and `src`; the other's `.gitignore` names `ordy.toml`, and it holds none. In each an `ordy.toml` is then written that gives `src` alone, under which nothing holds `lib`, and `impact --base HEAD` is asked of the working tree.
///
/// Expected behavior:
/// - of the first, the change is not empty, is `everything` by `unread` at `ordy.toml`, and owes `tests/test_lib.py` as reached;
/// - of the second, it is empty, narrowed, with no ground, and owes no test.
#[test]
fn a_change_of_the_roots_is_empty_only_where_git_ignores_the_configuration() {
    let answered = |name: &str, own: (&str, &str)| {
        let (top, home) = fresh(name).unwrap();
        let files = [
            ("src/shop/__init__.py", ""),
            ("lib/__init__.py", ""),
            ("lib/thing.py", "THING = 1\n"),
            ("tests/test_lib.py", "import lib.thing\n"),
            own,
        ];
        assert!(committed(&top, &home, &files).unwrap());
        let moved = "format_version = 1\nroots = [\"src\"]\n";
        placed(&top, "ordy.toml", moved).unwrap();
        let words = ["impact", "--base", "HEAD"];
        let variables = [("HOME", home.as_path())];
        let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &top, &variables).unwrap();
        let fields = [
            "untouched",
            "decision",
            "grounds.0.by",
            "grounds.0.paths.paths.0",
        ];
        (held(&printed, &fields).unwrap().join(" "), tests(&printed))
    };
    let both = "format_version = 1\nroots = [\".\", \"src\"]\n";

    let listed = answered("impacted-roots-listed", ("ordy.toml", both));
    let ignored = answered("impacted-roots-ignored", (".gitignore", "ordy.toml\n"));

    let by_the_file = "nothing \"everything\" \"unread\" \"ordy.toml\"".to_owned();
    assert_eq!(
        listed,
        (by_the_file, vec!["tests/test_lib.py reached".to_owned()])
    );
    let empty = "true \"narrowed\" nothing nothing".to_owned();
    assert_eq!(ignored, (empty, vec![]));
}

/// A change that turns its roots around owes the test whose import the head's order gives another file: the base is a graph under the head's roots and one under its own, and only the second holds the import that moved.
///
/// Scenario: a repository records an `ordy.toml` that gives the roots `lib`, `src` and `tests`, `lib/x.py`, `src/x.py`, and `tests/test_b.py`, which imports `x`. Its working tree then writes the roots as `src`, `lib` and `tests`, and nothing else; and then does so and edits `lib/x.py` too. `impact --base HEAD` is asked of the working tree each time.
///
/// Expected behavior:
/// - each answer owes `tests/test_b.py` as reached, whose `x` is `src/x.py` at the head and `lib/x.py` under the base's own roots.
#[test]
fn a_change_that_turns_the_roots_around_owes_the_test_whose_import_moved() {
    let roots = |listed: &str| format!("format_version = 1\nroots = {listed}\n");
    let answered = |name: &str, edited: Option<(&str, &str)>| {
        let (top, home) = fresh(name).unwrap();
        let own = roots(r#"["lib", "src", "tests"]"#);
        let files = [
            ("ordy.toml", own.as_str()),
            ("lib/x.py", "X = 1\n"),
            ("src/x.py", "X = 2\n"),
            ("tests/test_b.py", "import x\n"),
        ];
        assert!(committed(&top, &home, &files).unwrap());
        placed(&top, "ordy.toml", &roots(r#"["src", "lib", "tests"]"#)).unwrap();
        if let Some((path, text)) = edited {
            placed(&top, path, text).unwrap();
        }
        let words = ["impact", "--base", "HEAD"];
        let variables = [("HOME", home.as_path())];
        let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &top, &variables).unwrap();
        tests(&printed)
    };

    let turned = answered("impacted-roots-turned", None);
    let edited = answered(
        "impacted-roots-turned-edited",
        Some(("lib/x.py", "X = 3\n")),
    );

    let reached = vec!["tests/test_b.py reached".to_owned()];
    assert_eq!((turned, edited), (reached.clone(), reached));
}
