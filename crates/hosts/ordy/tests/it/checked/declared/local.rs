// SPDX-License-Identifier: MIT OR Apache-2.0
//! Local files written into a record by the program and read back by its own reader: the files read, each with its unit, rules and grants, and the findings of the declarations that stand in them (section 15 of `docs/spec/rules.md`, 2.4 and 6.9 of `docs/spec/record.md`).

use formats::Verdict;

use super::Room;
use crate::checked::recorded;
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

/// A record that names local files is read back by the program's own reader: each local file with its unit, its rules and its grants, and the findings that stand in a local file, of its unit's rule or of its folder, at their lines.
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
                local.unit.as_deref(),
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
                Some("billing"),
                vec!["billing/names-no-kernel".to_owned()],
                2
            ),
            ("shop/ordy.toml", None, Vec::new(), 1),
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
