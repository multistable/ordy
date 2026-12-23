// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change of the roots that the configuration gives, in a file that git lists and in one that it ignores (2.10 of `docs/spec/impact.md`).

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
