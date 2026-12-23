// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's query of a repository that `git` made: the set that one selector names, each member as sure as the reach that wrote the selector says, and the selectors that it refuses.

use super::{LOADED, asked, field, listed, reason};
use crate::profile::{fresh, placed, ran};

/// One selector gives each member one certainty, whichever leaf lists it, and a query refuses a selector that holds units, inside `files(...)` too, and one that holds missing names.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds `LOADED`, where `app.py` names `shop.plugins.a` in a string that it imports by `importlib`, and `main.py`, which imports `shop.plugins.a`. The program is asked `reach main.py --exclude 'reach(app.py)'`, then `query` of the selector that the reach printed, then `query 'files(units(app.py))'` and `query missing:`.
///
/// Expected behavior:
/// - the repository is made, and the reach and the query are answered with the same `selector`, `when` and members;
/// - each lists `main.py` certain and `shop/plugins/a.py` possible, though `main.py` imports it surely, since `reach(app.py)` may hold it;
/// - `query 'files(units(app.py))'` is refused `holds_units`, and `query missing:` `holds_missing`, each exiting `6`.
#[test]
fn one_selector_gives_each_member_one_certainty_whichever_leaf_lists_it() {
    let (top, home) = fresh("questions-queried").unwrap();
    for (path, text) in LOADED {
        placed(&top, path, text).unwrap();
    }
    placed(&top, "main.py", "import shop.plugins.a\n").unwrap();
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let (reach, _) = asked(
        &["reach", "main.py", "--exclude", "reach(app.py)"],
        &top,
        &home,
    )
    .unwrap();
    let reach = reach.unwrap();
    let written = field(&reach, "selector").unwrap_or_default();
    let selector: String = serde_json::from_str(&written).unwrap_or_default();
    let (query, _) = asked(&["query", &selector], &top, &home).unwrap();
    let query = query.unwrap();
    let (units, units_exit) = asked(&["query", "files(units(app.py))"], &top, &home).unwrap();
    let (missing, missing_exit) = asked(&["query", "missing:"], &top, &home).unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    assert_eq!(selector, "reach(//main.py) except reach(//app.py)");
    for key in ["selector", "when", "files", "packages"] {
        assert_eq!(field(&query, key), field(&reach, key), "{key}");
    }
    let files = listed(&reach, "files", "path");
    assert!(files.contains(&"main.py certain".to_owned()), "{files:?}");
    assert!(
        files.contains(&"shop/plugins/a.py possible".to_owned()),
        "{files:?}"
    );
    assert_eq!(
        (units.ok().as_ref().and_then(reason), units_exit),
        (Some("holds_units".to_owned()), Some(6))
    );
    assert_eq!(
        (missing.ok().as_ref().and_then(reason), missing_exit),
        (Some("holds_missing".to_owned()), Some(6))
    );
}
