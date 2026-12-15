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

/// The fix of a `match` of one path that names nothing.
const MATCH_FIX: &str = "Name a folder, a package by its folder, or a module without `.py`, from the top, with `*` for any part, or take the `[[units]]` out, since no path of its `match` names a folder or a module.";

/// The fix of a layer that names nothing, alone on its level.
const LAYERS_FIX: &str = "Name a folder or a module inside the unit as `layers` names it, a package by its folder and a module without `.py`, or take its level out of `layers`, since no unit holds any layer of that level.";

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

    let fix = MATCH_FIX;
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

    let fix = LAYERS_FIX;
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

    let fix = "Name a unit of the match by its name, a module's without `.py`, or take its level out of `levels`, since no name of that level is a unit of the match.";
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

/// A match or a layer that names a package by its `__init__.py` is told to name the package by its folder, and that is read.
///
/// Scenario: a `[[units]]`, open, matches `shop/sales/__init__.py`; then `shop/sales`; then `shop/sales`, open, has the layer `web/__init__.py` over `domain`; then `web` over `domain`.
///
/// Expected behavior:
/// - the first and the third are `matches_nothing`, of `//shop/sales/__init__.py` and `//shop/sales/web/__init__.py`, whose fixes name a package by its folder;
/// - the second and the fourth give no finding, and the check exits `0`.
#[test]
fn a_package_is_told_to_be_named_by_its_folder() {
    let room = Room::changed("spelled-package", &TREE).unwrap();
    let matched = |matched: &str| format!("[[units]]\nmatch = \"{matched}\"\nopen = true\n");
    let layered = |upper: &str| {
        format!(
            "[[units]]\nmatch = \"shop/sales\"\nopen = true\nlayers = [\"{upper}\", \"domain\"]\n"
        )
    };

    let by_file = told(&room, &matched("shop/sales/__init__.py")).unwrap();
    let by_folder = told(&room, &matched("shop/sales")).unwrap();
    let layer_by_file = told(&room, &layered("web/__init__.py")).unwrap();
    let layer_by_folder = told(&room, &layered("web")).unwrap();

    let nothing = |name: &str, fix: &str| {
        vec![(
            "matches_nothing".to_owned(),
            Some(name.to_owned()),
            fix.to_owned(),
        )]
    };
    assert_eq!(by_file.0, nothing("//shop/sales/__init__.py", MATCH_FIX));
    assert_eq!(by_folder, (Vec::new(), Some(0)));
    assert_eq!(
        layer_by_file.0,
        nothing("//shop/sales/web/__init__.py", LAYERS_FIX)
    );
    assert_eq!(layer_by_folder, (Vec::new(), Some(0)));
}

/// A `to` that names a module by its path is told to name a folder or a unit, and `unit:` and the module's unit is read.
///
/// Scenario: the units of `shop/*` read `..`, and `sales` publishes `domain.py` to `../util`, where `shop/util.py`, which imports it, is a module; then to `unit:util`, as the fix says.
///
/// Expected behavior:
/// - the first is `matches_nothing` of `//shop/util`, whose fix names a folder or `unit:` and a unit's name, never a file;
/// - the second gives no finding, and the check exits `0`.
#[test]
fn a_to_is_told_to_name_a_folder_or_a_unit() {
    let tree = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/domain.py", "x = 1\n"),
        ("shop/util.py", "import shop.sales.domain\n"),
    ];
    let room = Room::changed("spelled-to", &tree).unwrap();
    let published = |to: &str| {
        format!(
            "[[units]]\nmatch = \"shop/*\"\nreads = [\"..\"]\npublishes = [{{ path = \"domain.py\", to = [\"{to}\"] }}]\n"
        )
    };

    let wrong = told(&room, &published("../util")).unwrap();
    let right = told(&room, &published("unit:util")).unwrap();

    let fix = "Name a folder, or `unit:` and a unit's name, never a file, or take its entry out of `publishes`, since no text of its `to` names a unit or a folder, and `publishes` too where that leaves it empty.";
    let nothing = wrong
        .0
        .iter()
        .filter(|(says, ..)| says == "matches_nothing");
    assert_eq!(
        nothing.cloned().collect::<Vec<_>>(),
        [(
            "matches_nothing".to_owned(),
            Some("//shop/util".to_owned()),
            fix.to_owned()
        )]
    );
    assert_eq!(right, (Vec::new(), Some(0)));
}

/// A text of a multi-line `reads` or `publishes` that is overridden is told at its own line.
///
/// Scenario: `shop/*` stands on the levels `sales` over `billing`; its `reads` holds `..` and `../sales`, at lines 5 and 6, and its `publishes` holds `api`, at line 9; a declared rule, `no-api`, forbids every file outside `sales`, `shop/__init__.py` and `billing`'s, to reach `shop/sales/api`, in `report`.
///
/// Expected behavior:
/// - `billing/reads`'s `//shop/sales`, overridden by `billing/levels`, stands at line 6, and `sales/publishes`'s `//shop/*/api`, overridden by `no-api`, at line 9.
#[test]
fn a_reads_or_publishes_text_is_told_at_its_line() {
    let tree = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/billing/__init__.py", ""),
    ];
    let room = Room::changed("spelled-lines", &tree).unwrap();
    let configuration = "[[units]]\nmatch = \"shop/*\"\nlevels = [\"sales\", \"billing\"]\nreads = [\n  \"..\",\n  \"../sales\",\n]\npublishes = [\n  \"api\",\n]\n\n[[forbid]]\nid = \"no-api\"\nfrom = \"shop/__init__.py union shop/billing\"\nto = \"shop/sales/api\"\nmode = \"report\"\n";

    let record = recorded(&room.under(configuration).unwrap()).unwrap();

    let overridden: Vec<(&str, &str, u64)> = record
        .declarations
        .iter()
        .filter(|found| found.says == "overridden")
        .map(|found| {
            let name = found.name.as_deref().unwrap_or_default();
            (found.code.as_str(), name, found.declared.line)
        })
        .collect();
    assert_eq!(
        overridden,
        [
            ("billing/reads", "//shop/sales", 6),
            ("sales/publishes", "//shop/*/api", 9),
        ]
    );
}

/// What a finding of a `match` or a `to` says to take out leaves the key with a text, so that following it is read: a path of a `match` of two, or a text of a `to` of two, is taken out of its key, and the one text of either takes its table or its entry out.
///
/// Scenario: open units of `shop/*`; first `match` holds `shop/util.py` and `shop/sales`; then `shop/sales` alone, as its fix says; then `match` holds `shop/util.py` alone, and the configuration is left with no `[[units]]`, as its fix says. Then `shop/*` publishes `domain.py` to `../util` and `../sales`, and then to `../sales`; and to `../util` alone, and then publishes nothing.
///
/// Expected behavior:
/// - a path of two and a text of two are told to be taken out of their key, and one alone to take out its table or its entry, and `publishes` where that leaves it empty;
/// - each configuration that follows a fix gives no finding, and the check exits `0`.
#[test]
fn taking_out_what_a_fix_says_leaves_a_configuration_that_is_read() {
    let room = Room::changed("spelled-taken", &TREE).unwrap();
    let matched = |paths: &str| format!("[[units]]\nmatch = [{paths}]\nopen = true\n");
    let published = |to: &str| {
        format!(
            "[[units]]\nmatch = \"shop/*\"\nopen = true\npublishes = [{{ path = \"domain.py\", to = [{to}] }}]\n"
        )
    };
    let fix = |told: &Told| {
        told.0
            .first()
            .map_or_else(String::new, |(_, _, fix)| fix.clone())
    };

    let of_two = told(&room, &matched("\"shop/util.py\", \"shop/sales\"")).unwrap();
    let one_left = told(&room, &matched("\"shop/sales\"")).unwrap();
    let alone = told(&room, &matched("\"shop/util.py\"")).unwrap();
    let none_left = told(&room, "").unwrap();
    let to_of_two = told(&room, &published("\"../util\", \"../sales\"")).unwrap();
    let to_left = told(&room, &published("\"../sales\"")).unwrap();
    let to_alone = told(&room, &published("\"../util\"")).unwrap();
    let entry_out = told(&room, "[[units]]\nmatch = \"shop/*\"\nopen = true\n").unwrap();

    assert!(
        fix(&of_two).ends_with("or take it out of `match`."),
        "{of_two:?}"
    );
    assert_eq!(fix(&alone), MATCH_FIX);
    assert!(
        fix(&to_of_two).ends_with("or take it out of the `to`."),
        "{to_of_two:?}"
    );
    assert!(
        fix(&to_alone).ends_with("and `publishes` too where that leaves it empty."),
        "{to_alone:?}"
    );
    for followed in [one_left, none_left, to_left, entry_out] {
        assert_eq!(followed, (Vec::new(), Some(0)));
    }
}

/// Where every text of a key names nothing, the fix says to take out the key, or the table or the entry that must hold it, so that following it never leaves a key that holds nothing, and the configuration is read.
///
/// Scenario: seven configurations over the tree of `TREE`, each with a key every text of which names nothing: `layers`, `levels`, `exhaustive.except`, `reads`, `publishes`, a `match` of two paths and a `to` of two texts; then each with what the fix says taken out.
///
/// Expected behavior:
/// - each fix says to take out its key, the `[[units]]` for a `match`, or the entry for a `to`, or, for `exhaustive.except`, which its table must hold, to write `exhaustive = true`;
/// - each configuration that follows it gives no finding, and the check exits `0`.
#[test]
fn where_every_text_of_a_key_names_nothing_the_fix_takes_the_key_out() {
    let room = Room::changed("spelled-keys", &TREE).unwrap();
    let sales = "[[units]]\nmatch = \"shop/sales\"\n";
    let shop = "[[units]]\nmatch = \"shop/*\"\nopen = true\n";
    let cases: [(String, &str, String); 7] = [
        (
            format!("{sales}open = true\nlayers = [\"ghost\"]\n"),
            "or take `layers` out, since no unit holds any of its layers.",
            format!("{sales}open = true\n"),
        ),
        (
            format!("{shop}levels = [\"ghost\"]\n"),
            "or take `levels` out, since none of its names is a unit of the match.",
            shop.to_owned(),
        ),
        (
            format!(
                "{sales}open = true\nlayers = [\"web\", \"domain\"]\nexhaustive = {{ except = [\"ghost\"] }}\n"
            ),
            "or write `exhaustive = true` in place of its table, since none of its texts names a child.",
            format!("{sales}open = true\nlayers = [\"web\", \"domain\"]\nexhaustive = true\n"),
        ),
        (
            format!("{sales}reads = [\"../nowhere\"]\n"),
            "or take `reads` out, since none of its texts names a file.",
            sales.to_owned(),
        ),
        (
            format!("{sales}publishes = [\"nowhere\"]\n"),
            "or take `publishes` out, since none of its texts names a file.",
            sales.to_owned(),
        ),
        (
            "[[units]]\nmatch = [\"shop/ghost\", \"shop/nowhere\"]\nopen = true\n".to_owned(),
            "or take the `[[units]]` out, since no path of its `match` names a folder or a module.",
            String::new(),
        ),
        (
            format!(
                "{shop}publishes = [{{ path = \"domain.py\", to = [\"../ghost\", \"../nowhere\"] }}]\n"
            ),
            "and `publishes` too where that leaves it empty.",
            shop.to_owned(),
        ),
    ];

    let told: Vec<(Told, Told)> = cases
        .iter()
        .map(|(wrong, _, followed)| (told(&room, wrong).unwrap(), told(&room, followed).unwrap()))
        .collect();

    for ((wrong, followed), (_, out, _)) in told.iter().zip(&cases) {
        assert!(!wrong.0.is_empty(), "{wrong:?}");
        assert!(
            wrong.0.iter().all(|(_, _, fix)| fix.ends_with(out)),
            "{out}: {wrong:?}"
        );
        assert_eq!(*followed, (Vec::new(), Some(0)), "{out}");
    }
}
