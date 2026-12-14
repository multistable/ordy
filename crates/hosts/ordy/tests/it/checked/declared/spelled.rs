// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the findings of the declarations about a `[[units]]` say to write is what each key takes: a pattern of `match`, `layers` or `levels` that names nothing is told the spelling of its key, and writing it leaves no finding; and a finding about an entry of `publishes` stands at the entry's own line and names its `to` (13.9, 13.12 of `docs/spec/rules.md`, 2.4 and 6.9 of `docs/spec/record.md`).

use super::Room;
use crate::checked::recorded;
use crate::profile::placed;

/// The tree of these tests: the package `shop/sales`, with the folder `web` and the module `domain.py`, and the module `shop/util.py`.
const TREE: [(&str, &str); 5] = [
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/web/__init__.py", ""),
    ("shop/sales/domain.py", "x = 1\n"),
    ("shop/util.py", "x = 1\n"),
];

/// The findings of the declarations, each its word, its name and its fix, and the check's exit.
type Told = (Vec<(String, Option<String>, String)>, Option<i32>);

/// Returns what `room` gives under `configuration`, as [`Told`] holds it.
///
/// # Errors
///
/// Where the program cannot be run, or prints no record.
fn told(room: &Room, configuration: &str) -> Result<Told, String> {
    let printed = room
        .under(configuration)
        .map_err(|error| error.to_string())?;
    let record = recorded(&printed)?;
    let found = record.declarations.iter();
    let found = found.map(|found| (found.says.clone(), found.name.clone(), found.fix.clone()));
    Ok((found.collect(), printed.status.code()))
}

/// A match that names a module by its file is told to name it without `.py`, and that match is read.
///
/// Scenario: a `[[units]]`, open, matches `shop/util.py`; then `shop/util`, as the fix says.
///
/// Expected behavior:
/// - the first is `matches_nothing` of `//shop/util.py`, whose fix names a module without `.py`;
/// - the second gives no finding, and the check exits `0`.
#[test]
fn a_match_is_told_to_name_a_module_without_its_file_ending() {
    let room = Room::changed("spelled-match", &TREE).unwrap();
    let units = |matched: &str| format!("[[units]]\nmatch = \"{matched}\"\nopen = true\n");

    let wrong = told(&room, &units("shop/util.py")).unwrap();
    let right = told(&room, &units("shop/util")).unwrap();

    let fix = "Name a folder, or a module without `.py`, from the top, with `*` for any part, or take it out of `match`.";
    assert_eq!(
        wrong.0,
        [(
            "matches_nothing".to_owned(),
            Some("//shop/util.py".to_owned()),
            fix.to_owned()
        )]
    );
    assert_eq!(right, (Vec::new(), Some(0)));
}

/// A layer that names a module by its file is told to name it as `layers` does, without `.py`, and that layer is read.
///
/// Scenario: `shop/sales`, open, has the layers `web` over `domain.py`; then `web` over `domain`, as the fix says.
///
/// Expected behavior:
/// - the first is `matches_nothing` of `//shop/sales/domain.py`, whose fix names a module without `.py`;
/// - the second gives no finding, and the check exits `0`.
#[test]
fn a_layer_is_told_to_name_a_module_without_its_file_ending() {
    let room = Room::changed("spelled-layers", &TREE).unwrap();
    let units = |lower: &str| {
        format!("[[units]]\nmatch = \"shop/sales\"\nopen = true\nlayers = [\"web\", \"{lower}\"]\n")
    };

    let wrong = told(&room, &units("domain.py")).unwrap();
    let right = told(&room, &units("domain")).unwrap();

    let fix = "Name a folder or a module inside the unit as `layers` names it, a module without `.py`, or take it out of `layers`.";
    assert_eq!(
        wrong.0,
        [(
            "matches_nothing".to_owned(),
            Some("//shop/sales/domain.py".to_owned()),
            fix.to_owned()
        )]
    );
    assert_eq!(right, (Vec::new(), Some(0)));
}

/// A level that names a unit by its module's file is told to name the unit, and that level is read.
///
/// Scenario: `shop/*`, open, stands on the levels `sales` over `util.py`; then `sales` over `util`, as the fix says.
///
/// Expected behavior:
/// - the first is `matches_nothing` of `unit:util.py`, whose fix names a unit by its name, a module's without `.py`;
/// - the second gives no finding, and the check exits `0`.
#[test]
fn a_level_is_told_to_name_a_unit_by_its_name() {
    let room = Room::changed("spelled-levels", &TREE).unwrap();
    let units = |lower: &str| {
        format!("[[units]]\nmatch = \"shop/*\"\nopen = true\nlevels = [\"sales\", \"{lower}\"]\n")
    };

    let wrong = told(&room, &units("util.py")).unwrap();
    let right = told(&room, &units("util")).unwrap();

    let fix = "Name a unit of the match by its name, a module's without `.py`, or take it out of `levels`.";
    assert_eq!(
        wrong.0,
        [(
            "matches_nothing".to_owned(),
            Some("unit:util.py".to_owned()),
            fix.to_owned()
        )]
    );
    assert_eq!(right, (Vec::new(), Some(0)));
}

/// A finding about an entry of `publishes` stands at the entry's own line and names its `to`, so that two entries of one path are told apart.
///
/// Scenario: the closed units of `shop/*`, `a`, `b` and `x`, read `..`; `x` publishes its `api` to `../a`, at line 5, and to `../b`, at line 6. First `a/use.py` imports `x/api`; then it imports nothing.
///
/// Expected behavior:
/// - the first gives one finding, `unused` of `x/publishes` at line 6, whose message names `//shop/b`, and the record is read back;
/// - the second gives two, at lines 5 and 6, naming `//shop/a` and `//shop/b`.
#[test]
fn a_finding_about_an_entry_stands_at_its_line_and_names_its_to() {
    let tree = [
        ("shop/__init__.py", ""),
        ("shop/a/__init__.py", ""),
        ("shop/a/use.py", "import shop.x.api\n"),
        ("shop/b/__init__.py", ""),
        ("shop/x/__init__.py", ""),
        ("shop/x/api/__init__.py", ""),
    ];
    let room = Room::changed("spelled-entries", &tree).unwrap();
    let configuration = "[[units]]\nmatch = \"shop/*\"\nreads = [\"..\"]\npublishes = [\n  { path = \"api\", to = [\"../a\"] },\n  { path = \"api\", to = [\"../b\"] },\n]\n";
    let unused = |room: &Room| -> Vec<(String, u64, bool, bool)> {
        let record = recorded(&room.under(configuration).unwrap()).unwrap();
        let found = record.declarations.iter();
        let found = found.filter(|found| found.says == "unused");
        found
            .map(|found| {
                let named = |to: &str| found.message.contains(&format!("`{to}`"));
                (
                    found.code.clone(),
                    found.declared.line,
                    named("//shop/a"),
                    named("//shop/b"),
                )
            })
            .collect()
    };

    let used = unused(&room);
    placed(&room.folder, "shop/a/use.py", "x = 1\n").unwrap();
    let neither = unused(&room);

    assert_eq!(used, [("x/publishes".to_owned(), 6, false, true)]);
    assert_eq!(
        neither,
        [
            ("x/publishes".to_owned(), 5, true, false),
            ("x/publishes".to_owned(), 6, false, true),
        ]
    );
}
