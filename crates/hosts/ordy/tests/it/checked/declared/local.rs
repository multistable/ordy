// SPDX-License-Identifier: MIT OR Apache-2.0
//! Local files written into a record by the program and read back by its own reader: the files read, each with its units, rules and grants, the findings of the declarations that stand in them, and the rule that an `overridden` relates; and a file in the folder of two units, read back and rendered for people (section 15 of `docs/spec/rules.md`, 2.4 and 6.9 of `docs/spec/record.md`).

use formats::Verdict;

use super::Room;
use crate::checked::{asked, recorded};
use crate::profile::placed;

/// The shop's units `sales` and `billing`, `billing` importing `sales`, and
/// `shop/kernel.py`, which no match names.
const TREE: [(&str, &str); 6] = [
    ("shop/__init__.py", ""),
    ("shop/kernel.py", "x = 1\n"),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/order.py", "x = 1\n"),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/ledger.py", "import shop.sales.order\n"),
];

/// The root: the closed units of `shop/*`, `sales` over `billing`.
const ROOT: &str = "\
[[units]]
match = \"shop/*\"
levels = [\"sales\", \"billing\"]
";

/// A root of the open units of `shop/*`, which make no rule.
const OPEN: &str = "\
[[units]]
match = \"shop/*\"
open = true
";

/// `billing`'s local file: a `reads` past the map, a text of `publishes`
/// of another unit, and a rule of its own.
const BILLING: &str = "\
reads = [\"../sales\"]
publishes = [\"../sales/order.py\"]

[[forbid]]
id = \"names-no-kernel\"
from = \".\"
to = \"../kernel.py\"
direct = true
";

/// A finding of the declarations: what it says, its code, its file and
/// line, and what it is about.
type Told<'r> = (&'r str, &'r str, (&'r str, u64), Option<&'r str>);

/// Returns the findings of the declarations of `record`, each as [`Told`]
/// writes one.
fn told(record: &formats::Record) -> Vec<Told<'_>> {
    record
        .declarations
        .iter()
        .map(|found| {
            let place = (found.declared.file.as_str(), found.declared.line);
            (
                found.says.as_str(),
                found.code.as_str(),
                place,
                found.name.as_deref(),
            )
        })
        .collect()
}

/// A record that names local files is read back by the program's own reader: each local file with its units, its rules and its grants, and the findings that stand in a local file, of its unit's rule or of its folder, at their lines.
///
/// Scenario: a repository of `TREE` declares `ROOT`, and `shop/billing/ordy.toml` holds `BILLING`; `shop/ordy.toml` stands in `shop`, which no match names; the check is asked as a record.
///
/// Expected behavior:
/// - the record is read back, and names the local files `shop/billing/ordy.toml`, of `billing`, with its rule `billing/names-no-kernel` and two grants, and `shop/ordy.toml`, of no unit;
/// - its findings of the declarations are `not_a_unit` of `//shop` at `shop/ordy.toml` line 1, `outside` of `//shop/billing` at the local file's line 2, naming `//shop/sales/order.py`, and `overridden` of `billing/reads` at its line 1, which a reader takes though the rule is declared in the root;
/// - `billing/names-no-kernel` is declared at the local file's line 4 and kept, and `billing/levels` is broken.
#[test]
fn local_files_and_their_findings_are_written_and_read_back() {
    let room = Room::changed("declared-local", &TREE).unwrap();
    placed(&room.folder, "shop/billing/ordy.toml", BILLING).unwrap();
    placed(&room.folder, "shop/ordy.toml", "reads = [\"kernel.py\"]\n").unwrap();

    let printed = room.under(ROOT).unwrap();

    let record = recorded(&printed).unwrap();
    let local: Vec<_> = record
        .local_files
        .iter()
        .map(|local| {
            (
                local.file.as_str(),
                local.units.clone(),
                local.rules.clone(),
                local.grants,
            )
        })
        .collect();
    assert_eq!(
        local,
        [
            (
                "shop/billing/ordy.toml",
                vec!["billing".to_owned()],
                vec!["billing/names-no-kernel".to_owned()],
                2
            ),
            ("shop/ordy.toml", Vec::new(), Vec::new(), 1),
        ]
    );
    let mut found = told(&record);
    found.sort();
    assert_eq!(
        found,
        [
            (
                "not_a_unit",
                "//shop",
                ("shop/ordy.toml", 1),
                Some("//shop")
            ),
            (
                "outside",
                "//shop/billing",
                ("shop/billing/ordy.toml", 2),
                Some("//shop/sales/order.py")
            ),
            (
                "overridden",
                "billing/reads",
                ("shop/billing/ordy.toml", 1),
                Some("//shop/sales")
            ),
        ]
    );
    let rule = |id: &str| {
        record
            .rules
            .items()
            .iter()
            .find(|rule| rule.id == id)
            .cloned()
    };
    let kernel = rule("billing/names-no-kernel").unwrap();
    let declared = kernel.declared.map(|place| (place.file, place.line));
    assert_eq!(declared, Some(("shop/billing/ordy.toml".to_owned(), 4)));
    assert_eq!(kernel.verdict, Verdict::Kept);
    assert_eq!(
        rule("billing/levels").map(|rule| rule.verdict),
        Some(Verdict::Broken)
    );
}

/// The shop's context `billing`, whose layer `domain` a second `[[units]]` names too, so that two units stand at its folder, and the client that its domain names.
const TWO_UNITS: [(&str, &str); 6] = [
    ("shop/__init__.py", ""),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/domain/__init__.py", ""),
    ("shop/billing/domain/rates.py", "from clients import http\n"),
    ("clients/__init__.py", ""),
    ("clients/http.py", "x = 1\n"),
];

/// The root of `TWO_UNITS`: `shop/*` with the layer `domain`, and the closed unit `shop/billing/domain` of a second `[[units]]`, whose domain the root forbids to name the client.
const TWO_ROOT: &str = "\
[[units]]
match = \"shop/*\"
layers = [\"domain\"]
open = true

[[units]]
match = \"shop/billing/domain\"
publishes = [\".\"]

[[forbid]]
id = \"domain-names-no-client\"
from = \"shop/billing/domain\"
to = \"//clients\"
direct = true
";

/// A local file in the folder of two units declares of each, and the record that names it with both is read back by the program's own reader and rendered for people, its finding of the second unit's grant at the local file's line with the rule that overrides it.
///
/// Scenario: a repository of `TWO_UNITS` declares `TWO_ROOT`, so that `billing/domain`, the layer, and `domain`, the match's unit, stand at `shop/billing/domain`; `shop/billing/domain/ordy.toml` reads `//clients`. The check is asked as a record, and again with `--human`.
///
/// Expected behavior:
/// - the record is read back, its local file of the units `billing/domain` and `domain`, with one grant;
/// - its one finding of the declarations is `overridden` of `domain/reads`, at the local file's line 1, relating `domain-names-no-client` at the root's line 10;
/// - the human rendering names the finding and the rule that it relates, and is no dump of the record.
#[test]
fn a_local_file_of_two_units_is_read_back_and_rendered() {
    let room = Room::changed("declared-two-units", &TWO_UNITS).unwrap();
    placed(
        &room.folder,
        "shop/billing/domain/ordy.toml",
        "reads = [\"//clients\"]\n",
    )
    .unwrap();

    let printed = room.under(TWO_ROOT).unwrap();
    let human = asked(
        &room.folder,
        &room.home,
        &["check", "--base", "HEAD", "--human"],
    )
    .unwrap();

    let record = recorded(&printed).unwrap();
    let local: Vec<_> = record
        .local_files
        .iter()
        .map(|local| (local.file.as_str(), local.units.clone(), local.grants))
        .collect();
    let units = vec!["billing/domain".to_owned(), "domain".to_owned()];
    assert_eq!(local, [("shop/billing/domain/ordy.toml", units, 1)]);
    let found = told(&record);
    assert_eq!(
        found,
        [(
            "overridden",
            "domain/reads",
            ("shop/billing/domain/ordy.toml", 1),
            Some("//clients")
        )]
    );
    assert_eq!(
        related(&record),
        [("domain-names-no-client", "ordy.toml", 10)]
    );
    let rendered = String::from_utf8_lossy(&human.stdout);
    assert!(
        rendered.contains("overridden at shop/billing/domain/ordy.toml:1"),
        "{rendered}"
    );
    assert!(
        rendered.contains("related: domain-names-no-client at ordy.toml:10"),
        "{rendered}"
    );
    assert!(!rendered.contains("format_version"), "{rendered}");
}

/// Returns the reason of the refusal in `printed`, and the file that it names.
fn refused(printed: &std::process::Output) -> (String, String) {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let Ok(output) = formats::Output::read(&line) else {
        return (line, String::new());
    };
    let formats::Outcome::Refusal { refusal, .. } = output.outcome() else {
        return (line, String::new());
    };
    let file = refusal.details().get("file").and_then(|file| file.as_str());
    (
        refusal.reason().to_owned(),
        file.unwrap_or_default().to_owned(),
    )
}

/// The root's faults refuse the check before any local file's: a policy of `impact` that the root states wrongly is refused at the root, though a local file holds a key that no table holds; with the root mended, the local file's key is refused at its own file.
///
/// Scenario: a repository of `TREE` whose `shop/billing/ordy.toml` holds `foo = 1`; its root `ordy.toml` states `[impact]` with `suite = 5`, then `ROOT`.
///
/// Expected behavior:
/// - the first is refused `invalid_configuration` at `ordy.toml`;
/// - the second `unknown_key` at `shop/billing/ordy.toml`.
#[test]
fn the_root_s_faults_refuse_before_a_local_file_s() {
    let room = Room::changed("declared-root-first", &TREE).unwrap();
    placed(&room.folder, "shop/billing/ordy.toml", "foo = 1\n").unwrap();

    let at_root = room.under("[impact]\nsuite = 5\n").unwrap();
    let at_local = room.under(ROOT).unwrap();

    let of_the_root = ("invalid_configuration".to_owned(), "ordy.toml".to_owned());
    assert_eq!(refused(&at_root), of_the_root);
    let of_the_file = (
        "unknown_key".to_owned(),
        "shop/billing/ordy.toml".to_owned(),
    );
    assert_eq!(refused(&at_local), of_the_file);
}

/// No file in an environment is a local file: an `ordy.toml` or a `[tool.ordy]` under a folder that holds `pyvenv.cfg` is not read and is told nothing, as the codebase's reading reads no file there (1.80 of `docs/spec/graph.md`, section 8 of `docs/spec/documents.md`).
///
/// Scenario: a repository of `TREE` declares `OPEN`, which makes no rule, and its working tree gains `.venv/pyvenv.cfg`, which no rule ignores; then, one after another, `.venv/lib/python3.12/site-packages/dep/ordy.toml`, which reads `..`; `.venv/src/vcsdep/pyproject.toml`, which holds a `[tool.ordy]`; and `.venv/src/vcsdep/ordy.toml`, which holds a `[[units]]`; the check is asked after each; last, `.venv/pyvenv.cfg` is taken out.
///
/// Expected behavior:
/// - each of the three checks exits `0`, with no finding of the declarations and no local file;
/// - with `.venv` no environment, the check is refused `invalid_configuration` at `.venv/src/vcsdep/ordy.toml`.
#[test]
fn no_file_in_an_environment_is_a_local_file() {
    let room = Room::changed("declared-environment", &TREE).unwrap();
    placed(&room.folder, ".venv/pyvenv.cfg", "home = /usr/bin\n").unwrap();
    let each = [
        (
            ".venv/lib/python3.12/site-packages/dep/ordy.toml",
            "reads = [\"..\"]\n",
        ),
        (".venv/src/vcsdep/pyproject.toml", "[tool.ordy]\n"),
        (".venv/src/vcsdep/ordy.toml", "[[units]]\nmatch = \"*\"\n"),
    ];

    for (path, text) in each {
        placed(&room.folder, path, text).unwrap();
        let printed = room.under(OPEN).unwrap();
        assert_eq!(printed.status.code(), Some(0), "{path}");
        let record = recorded(&printed).unwrap();
        assert_eq!(told(&record), [], "{path}");
        assert!(record.local_files.is_empty(), "{path}");
    }
    std::fs::remove_file(room.folder.join(".venv/pyvenv.cfg")).unwrap();
    let printed = room.under(OPEN).unwrap();

    let local = (
        "invalid_configuration".to_owned(),
        ".venv/src/vcsdep/ordy.toml".to_owned(),
    );
    assert_eq!(refused(&printed), local);
}

/// A local rule that reports and has no end in its unit is `outside`, which refuses the change whatever the rule's mode, and stands at its rule's line, where a reader takes it alone (5.1 of `docs/spec/check.md`, 15.5 of `docs/spec/rules.md`, 6.9 of `docs/spec/record.md`).
///
/// Scenario: a repository of `TREE` declares `OPEN`, which makes no rule, and `shop/billing/ordy.toml` declares, at its line 1, a forbid in the mode `report` from `//shop/sales` to `//shop/kernel.py`, with no end in `billing`; the check is asked as a record, and the record read back with that finding moved to line 4 of the local file, the rule's `to`.
///
/// Expected behavior:
/// - the check exits `4`, its record refusing, with the finding `outside` of `billing/sales-names-no-kernel` at the local file's line 1;
/// - the record with the finding at line 4 is refused for 6.9, naming the rule.
#[test]
fn a_reporting_rule_outside_its_unit_refuses_and_stands_at_its_line() {
    let room = Room::changed("declared-outside-report", &TREE).unwrap();
    let reporting = "\
[[forbid]]
id = \"sales-names-no-kernel\"
mode = \"report\"
from = \"//shop/sales\"
to = \"//shop/kernel.py\"
";
    placed(&room.folder, "shop/billing/ordy.toml", reporting).unwrap();

    let printed = room.under(OPEN).unwrap();

    assert_eq!(printed.status.code(), Some(4));
    let record = recorded(&printed).unwrap();
    assert!(record.refuses);
    let at = ("shop/billing/ordy.toml", 1);
    let outside = ("outside", "billing/sales-names-no-kernel", at, None);
    assert!(told(&record).contains(&outside), "{:?}", told(&record));
    let mut moved = record.clone();
    for found in &mut moved.declarations {
        if found.says == "outside" {
            found.declared.line = 4;
        }
    }
    let refused = formats::Record::read(&moved.value().to_string());
    let unheld = formats::RecordError::Unheld {
        statement: "6.9",
        name: "billing/sales-names-no-kernel".to_owned(),
    };
    assert_eq!(refused, Err(unheld));
}

/// Returns the related places of the findings of `record`'s declarations, each as its code, its file and its line.
fn related(record: &formats::Record) -> Vec<(&str, &str, u64)> {
    record
        .declarations
        .iter()
        .flat_map(|found| &found.related)
        .map(|related| {
            let place = &related.declared;
            (related.code.as_str(), place.file.as_str(), place.line)
        })
        .collect()
}

/// An `overridden` names the first rule that overrides its grant by its id, whatever the order in which the root declares them (13.13 and 12.10 of `docs/spec/rules.md`).
///
/// Scenario: a repository of `TWO_UNITS` whose `shop/billing/domain/ordy.toml` reads `//clients` declares the units of `TWO_ROOT` and two forbids of the domain's naming the client, each overriding the grant: `zz-names-no-client` at line 10 and `aa-names-no-client` at line 16; then the two the other way round.
///
/// Expected behavior:
/// - the finding relates `aa-names-no-client` each time, at line 16 and then at line 10.
#[test]
fn an_overridden_names_the_first_overriding_rule_by_its_id() {
    let room = Room::changed("declared-overridden-by-id", &TWO_UNITS).unwrap();
    let local = "shop/billing/domain/ordy.toml";
    placed(&room.folder, local, "reads = [\"//clients\"]\n").unwrap();
    let units = TWO_ROOT.split("[[forbid]]").next().unwrap_or_default();
    let forbid = |id: &str| {
        format!(
            "[[forbid]]\nid = \"{id}\"\nfrom = \"shop/billing/domain\"\nto = \"//clients\"\ndirect = true\n"
        )
    };
    let declaring =
        |first: &str, second: &str| format!("{units}{}\n{}", forbid(first), forbid(second));

    let zz_first = room
        .under(&declaring("zz-names-no-client", "aa-names-no-client"))
        .unwrap();
    let aa_first = room
        .under(&declaring("aa-names-no-client", "zz-names-no-client"))
        .unwrap();

    let zz_first = recorded(&zz_first).unwrap();
    assert_eq!(
        related(&zz_first),
        [("aa-names-no-client", "ordy.toml", 16)]
    );
    let aa_first = recorded(&aa_first).unwrap();
    assert_eq!(
        related(&aa_first),
        [("aa-names-no-client", "ordy.toml", 10)]
    );
}
