// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every kind of finding of the declarations about units, written by the program and read back, in the record and as people read it; and a package moved inside a unit with `git mv` (13.1, 13.9, 13.10, 13.12 and 13.13 of `docs/spec/rules.md`, 2.4 and 6.9 of `docs/spec/record.md`).

use formats::Verdict;

use super::Room;
use crate::checked::{asked, recorded};
use crate::lines::{committed, git};
use crate::profile::{fresh, placed};

/// The tree of the configuration of every kind of finding: the units `sales` and `billing` of `shop`, a module of `sales` on no layer, and two packages that two other `[[units]]` name alike.
const TREE: [(&str, &str); 11] = [
    ("shop/__init__.py", ""),
    ("shop/sales/__init__.py", ""),
    ("shop/sales/domain/__init__.py", ""),
    ("shop/sales/api/__init__.py", ""),
    ("shop/sales/extra.py", "x = 1\n"),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/domain/__init__.py", ""),
    ("lib/__init__.py", ""),
    ("lib/tool/__init__.py", ""),
    ("tools/__init__.py", ""),
    ("tools/tool/__init__.py", ""),
];

/// A configuration that makes every kind of finding of units: `shop/*`'s layer `jobs`, level `ghost`, path of `reads` and `except` that name nothing; its children `api` and `extra.py` on no layer; its `api` published to `billing`, which never names it and whose level may not load it; `billing`'s `reads` of `sales`, which its level forbids; two units named `tool`; and an acyclic rule whose units nest.
const CONFIGURATION: &str = "\
[[units]]
match = \"shop/*\"
layers = [\"domain\", \"jobs\"]
levels = [\"sales\", \"ghost\", \"billing\"]
reads = [\"../nowhere\", \"../sales\"]
publishes = [{ path = \"api\", to = [\"../billing\"] }]
exhaustive = { except = [\"stray.py\"] }

[[units]]
match = \"lib/*\"
open = true

[[units]]
match = \"tools/*\"
open = true

[[acyclic]]
id = \"nested\"
members = \"unit:sales union unit:sales/domain\"
";

/// Every kind of finding of the declarations about units is written in a record that the program's own reader takes, each about a rule by its id or about a `[[units]]` by its match from the top, and is rendered for people.
///
/// Scenario: a repository of `TREE` declares `CONFIGURATION`, its rules fewer than twenty, so that the record names every one; the check is asked as a record, and again with `--human`.
///
/// Expected behavior:
/// - the record is read back, its findings of the declarations of the six words, `unused` of the rule `sales/publishes`, `overridden` of `billing/reads` and of `sales/publishes`, whose `api` `billing` may not load, being below `sales`, `units_nest` of `nested`, and the others of the match `//shop/*`, `//lib/*` or `//tools/*`;
/// - each name is in its canonical form, a path from the top with `//` or a unit;
/// - the human rendering names each word, with its fix, and is no dump of the record.
#[test]
fn every_kind_of_units_finding_is_read_back_and_rendered() {
    let room = Room::changed("declared-findings", &TREE).unwrap();

    let printed = room.under(CONFIGURATION).unwrap();
    let human = asked(
        &room.folder,
        &room.home,
        &["check", "--base", "HEAD", "--human"],
    )
    .unwrap();

    let record = recorded(&printed).unwrap();
    assert!(record.rules.items().len() < 20, "{:?}", record.rules);
    let mut found: Vec<(&str, &str, Option<&str>)> = record
        .declarations
        .iter()
        .map(|found| {
            (
                found.says.as_str(),
                found.code.as_str(),
                found.name.as_deref(),
            )
        })
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            ("matches_nothing", "//shop/*", Some("//shop/*/jobs")),
            ("matches_nothing", "//shop/*", Some("//shop/*/stray.py")),
            ("matches_nothing", "//shop/*", Some("//shop/nowhere")),
            ("matches_nothing", "//shop/*", Some("unit:ghost")),
            ("not_exhaustive", "//shop/*", Some("//shop/sales/api")),
            ("not_exhaustive", "//shop/*", Some("//shop/sales/extra.py")),
            ("overridden", "billing/reads", Some("//shop/sales")),
            ("overridden", "sales/publishes", Some("//shop/*/api")),
            ("same_name", "//lib/*", Some("unit:tool")),
            ("same_name", "//tools/*", Some("unit:tool")),
            ("units_nest", "nested", Some("unit:sales/domain")),
            ("unused", "sales/publishes", Some("//shop/*/api")),
        ]
    );
    let rendered = String::from_utf8_lossy(&human.stdout);
    for word in [
        "matches_nothing at ordy.toml",
        "not_exhaustive at ordy.toml",
        "same_name at ordy.toml",
        "units_nest at ordy.toml",
        "unused at ordy.toml",
        "overridden at ordy.toml",
    ] {
        assert!(rendered.contains(word), "{word}: {rendered}");
    }
    assert!(!rendered.contains("format_version"), "{rendered}");
}

/// A package moved inside a unit with `git mv`, its `__init__.py` empty, keeps its unit's breach owed: git pairs the base's empty `__init__.py` with no file of the head, and it is placed in its unit by its path.
///
/// Scenario: `shop/sales`, a namespace package, holds the package `sub`, whose `__init__.py` is empty, and `z.py`, which imports `shop.billing.y`; `shop/billing/y.py` imports `shop.sales.sub`, so that the units `sales` and `billing` load each other through `sub`'s `__init__.py` alone. The change moves `sub` to `inner` with `git mv`, and `y.py` imports `shop.sales.inner`. The units of `shop/*` are open, and the acyclic rule `apart` holds `sales` and `billing`.
///
/// Expected behavior:
/// - `apart` is broken by the pair `billing` and `sales`, owed and not new, and the check exits `0`.
#[test]
fn a_package_moved_inside_a_unit_with_an_empty_init_keeps_its_unit_s_breach_owed() {
    let (folder, home) = fresh("declared-moved").unwrap();
    let configuration = "[[units]]\nmatch = \"shop/*\"\nopen = true\n\n[[acyclic]]\nid = \"apart\"\nmembers = \"unit:sales union unit:billing\"\n";
    let base = [
        ("ordy.toml", configuration),
        ("shop/__init__.py", ""),
        ("shop/sales/sub/__init__.py", ""),
        ("shop/sales/z.py", "import shop.billing.y\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/y.py", "import shop.sales.sub\n"),
    ];
    assert!(committed(&folder, &home, &base).unwrap());
    assert!(
        git(
            &folder,
            &home,
            &["mv", "shop/sales/sub", "shop/sales/inner"]
        )
        .unwrap()
    );
    placed(&folder, "shop/billing/y.py", "import shop.sales.inner\n").unwrap();

    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();

    let record = recorded(&printed).unwrap();
    let apart = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "apart")
        .map(|rule| {
            (
                rule.verdict,
                rule.counts.map_or_default(|counts| counts.new),
            )
        });
    let owed: Vec<Vec<String>> = record
        .owed
        .iter()
        .flat_map(formats::Shown::items)
        .filter(|found| found.code == "apart")
        .map(|found| found.fingerprint.clone())
        .collect();
    assert_eq!(apart.map(|(verdict, _)| verdict), Some(Verdict::Broken));
    assert_eq!(owed, [vec!["billing".to_owned(), "sales".to_owned()]]);
    assert!(
        record
            .findings
            .items()
            .iter()
            .all(|found| found.code != "apart")
    );
    assert_eq!(printed.status.code(), Some(0));
}

/// What the findings of an exhaustive unit say to write is what the table takes: a module named in `exhaustive.except` as `layers` names it, with no `.py`, so that writing what the fix says leaves no finding; and the declared `why.exhaustive` and `fix.exhaustive` are written in the record and rendered for people.
///
/// Scenario: `shop/*`, open and exhaustive, has the layer `domain`, and `shop/sales/extra.py` is on no layer. First its `except` holds `extra.py`, and its `why.exhaustive` a sentence; then `except` holds `extra`, as the fix says; last, with no `except`, it says both `why.exhaustive` and `fix.exhaustive`.
///
/// Expected behavior:
/// - first, `matches_nothing` of `//shop/*/extra.py`, whose fix names a module without `.py`, and `not_exhaustive` of `//shop/sales/extra.py`, whose message ends with the declared why and whose fix says to name `extra` in `exhaustive.except`; `--human` renders both fixes and the why;
/// - then no finding of the declarations, and the check exits `0`;
/// - last, `not_exhaustive`'s fix is the declared one, in the record and as people read it.
#[test]
fn what_an_exhaustive_unit_s_findings_say_to_write_is_what_the_table_takes() {
    let tree = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/domain/__init__.py", ""),
        ("shop/sales/extra.py", "x = 1\n"),
    ];
    let room = Room::changed("declared-exhaustive", &tree).unwrap();
    let configuration = |exhaustive: &str, words: &str| {
        format!(
            "[[units]]\nmatch = \"shop/*\"\nlayers = [\"domain\"]\nopen = true\nexhaustive = {exhaustive}\n{words}"
        )
    };
    let why = "why.exhaustive = \"Every module has its layer.\"\n";
    let both = "why.exhaustive = \"Every module has its layer.\"\nfix.exhaustive = \"Move it under domain.\"\n";
    let human = |configuration: &str| {
        placed(&room.folder, "ordy.toml", configuration).unwrap();
        let printed = asked(
            &room.folder,
            &room.home,
            &["check", "--base", "HEAD", "--human"],
        )
        .unwrap();
        String::from_utf8_lossy(&printed.stdout).into_owned()
    };

    let with_py = configuration("{ except = [\"extra.py\"] }", why);
    let first = recorded(&room.under(&with_py).unwrap()).unwrap();
    let first_human = human(&with_py);
    let as_said = room
        .under(&configuration("{ except = [\"extra\"] }", why))
        .unwrap();
    let declared = configuration("true", both);
    let last = recorded(&room.under(&declared).unwrap()).unwrap();
    let last_human = human(&declared);

    let told: Vec<(&str, Option<&str>, &str, &str)> = first
        .declarations
        .iter()
        .map(|found| {
            let name = found.name.as_deref();
            (
                found.says.as_str(),
                name,
                found.message.as_str(),
                found.fix.as_str(),
            )
        })
        .collect();
    let spelled = "Put it on a layer, or name `extra` in the unit's `exhaustive.except`, as `layers` names it.";
    let no_child = "Name a child as `layers` names it, a folder by its name and a module without `.py`, or write `exhaustive = true` in place of its table, since none of its texts names a child.";
    assert_eq!(
        told,
        [
            (
                "matches_nothing",
                Some("//shop/*/extra.py"),
                "`//shop/*/extra.py`, of the `exhaustive.except` of `//shop/*`, names no child of a unit.",
                no_child
            ),
            (
                "not_exhaustive",
                Some("//shop/sales/extra.py"),
                "`//shop/sales/extra.py`, declared exhaustive by `//shop/*`, is on no layer or level. Every module has its layer.",
                spelled
            ),
        ]
    );
    for words in [spelled, no_child, "Every module has its layer."] {
        assert!(first_human.contains(words), "{words}: {first_human}");
    }
    assert_eq!(recorded(&as_said).unwrap().declarations, []);
    assert_eq!(as_said.status.code(), Some(0));
    let fixes: Vec<&str> = last
        .declarations
        .iter()
        .map(|found| found.fix.as_str())
        .collect();
    assert_eq!(fixes, ["Move it under domain."]);
    assert!(
        last_human.contains("fix: Move it under domain."),
        "{last_human}"
    );
}

/// Units that share a name give each of their rules once, judged on no graph, and `same_name` says why: the record carries each rule's id once, the program's own reader takes it, and it is rendered for people.
///
/// Scenario: `shop/sales` and `lib/sales` each hold `web` and `domain`. One configuration matches both, `["shop/*", "lib/*"]`, in one `[[units]]` that reads `..`; another matches each in an open `[[units]]` of its own, with the layers `web` over `domain`.
///
/// Expected behavior:
/// - each record is read back, and names each rule once: `sales/publishes` and `sales/reads` of the first, `sales/layers/domain` of the second, each not judged;
/// - each tells `same_name` of `unit:sales`;
/// - each `--human` rendering names `same_name`, and is no dump of the record.
#[test]
fn units_that_share_a_name_give_each_rule_once() {
    let tree = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/web/__init__.py", ""),
        ("shop/sales/domain/__init__.py", ""),
        ("lib/__init__.py", ""),
        ("lib/sales/__init__.py", ""),
        ("lib/sales/web/__init__.py", ""),
        ("lib/sales/domain/__init__.py", ""),
    ];
    let room = Room::changed("declared-same-name", &tree).unwrap();
    let one = "[[units]]\nmatch = [\"shop/*\", \"lib/*\"]\nreads = [\"..\"]\n";
    let two = "[[units]]\nmatch = \"shop/*\"\nopen = true\nlayers = [\"web\", \"domain\"]\n\n[[units]]\nmatch = \"lib/*\"\nopen = true\nlayers = [\"web\", \"domain\"]\n";
    let judged = |configuration: &str| {
        let record = recorded(&room.under(configuration).unwrap()).unwrap();
        let human = asked(
            &room.folder,
            &room.home,
            &["check", "--base", "HEAD", "--human"],
        )
        .unwrap();
        (record, String::from_utf8_lossy(&human.stdout).into_owned())
    };

    let (first, first_human) = judged(one);
    let (second, second_human) = judged(two);

    let sales = |record: &formats::Record| -> Vec<(String, Verdict)> {
        let rules = record.rules.items().iter();
        let rules = rules.filter(|rule| rule.id.starts_with("sales/"));
        rules.map(|rule| (rule.id.clone(), rule.verdict)).collect()
    };
    let same_name = |record: &formats::Record| -> Vec<Option<String>> {
        let found = record.declarations.iter();
        let found = found.filter(|found| found.says == "same_name");
        found.map(|found| found.name.clone()).collect()
    };
    assert_eq!(
        sales(&first),
        [
            ("sales/publishes".to_owned(), Verdict::NotJudged),
            ("sales/reads".to_owned(), Verdict::NotJudged),
        ]
    );
    assert_eq!(
        sales(&second),
        [("sales/layers/domain".to_owned(), Verdict::NotJudged)]
    );
    assert!(
        same_name(&first)
            .iter()
            .all(|name| name.as_deref() == Some("unit:sales"))
    );
    assert!(!same_name(&first).is_empty() && !same_name(&second).is_empty());
    for rendered in [&first_human, &second_human] {
        assert!(rendered.contains("same_name at ordy.toml"), "{rendered}");
        assert!(!rendered.contains("format_version"), "{rendered}");
    }
}
