// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each key of a declared rule changes of what the program finds, and what a rule of loading and a rule of naming each count.

use std::collections::BTreeSet;

use formats::{Finding, Record, State};

use super::{Room, route};
use crate::checked::recorded;
use crate::profile::placed;

/// Returns the routes of the new breaches that `record` holds of the rule `id`.
fn found<'a>(record: &'a Record, id: &str) -> Vec<Vec<&'a str>> {
    record
        .findings
        .items()
        .iter()
        .filter(|finding| finding.code == id && finding.state == State::New)
        .map(route)
        .collect()
}

/// The repository of [`RULES`]: the domain's file loads the web's page at import, the store's file when a function runs, and names the client for types only; the page loads the client; the store's file loads the domain's; and a test file loads the client.
const TREE: [(&str, &str); 7] = [
    ("shop/__init__.py", ""),
    (
        "shop/domain/order.py",
        "from typing import TYPE_CHECKING\nimport shop.web.page\nif TYPE_CHECKING:\n    import shop.clients.http\n\ndef save():\n    import shop.store.disk\n",
    ),
    ("shop/web/page.py", "import shop.clients.http\n"),
    ("shop/clients/http.py", ""),
    ("shop/store/disk.py", "import shop.domain.order\n"),
    ("tests/test_order.py", "import shop.clients.http\n"),
    ("shop/lone.py", ""),
];

/// Each rule of the one configuration that [`TREE`] is checked under, by its id: the table that declares it, its keys past `id`, and the routes of the breaches that it finds. Each rule follows one that differs from it by one key.
const RULES: [(&str, &str, &str, &[&[&str]]); 17] = [
    (
        "loads",
        "forbid",
        "from = \"shop/domain\"\nto = \"shop/clients/http.py\"",
        &[&[
            "shop/domain/order.py",
            "shop/web/page.py",
            "shop/clients/http.py",
        ]],
    ),
    (
        "from",
        "forbid",
        "from = \"shop/lone.py\"\nto = \"shop/clients/http.py\"",
        &[],
    ),
    (
        "to",
        "forbid",
        "from = \"shop/domain\"\nto = [\"shop/lone.py\", \"//shop/web/page.py\"]",
        &[&["shop/domain/order.py", "shop/web/page.py"]],
    ),
    (
        "avoiding",
        "forbid",
        "from = \"shop/domain\"\nto = \"shop/clients/http.py\"\navoiding = \"shop/web\"",
        &[],
    ),
    (
        "direct",
        "forbid",
        "from = \"shop/domain\"\nto = \"shop/clients/http.py\"\ndirect = true",
        &[&["shop/domain/order.py", "shop/clients/http.py"]],
    ),
    (
        "mentioned",
        "forbid",
        "from = \"shop/domain\"\nto = \"shop/clients/http.py\"\nwhen = \"mentioned\"",
        &[&["shop/domain/order.py", "shop/clients/http.py"]],
    ),
    (
        "later",
        "forbid",
        "from = \"shop/domain\"\nto = \"shop/store\"",
        &[&["shop/domain/order.py", "shop/store/disk.py"]],
    ),
    (
        "at-import",
        "forbid",
        "from = \"shop/domain\"\nto = \"shop/store\"\nwhen = \"at-import\"",
        &[],
    ),
    (
        "sources",
        "forbid",
        "from = \"//\"\nto = \"shop/clients/http.py\"\ndirect = true",
        &[
            &["shop/domain/order.py", "shop/clients/http.py"],
            &["shop/web/page.py", "shop/clients/http.py"],
        ],
    ),
    (
        "tests",
        "forbid",
        "from = \"//\"\nto = \"shop/clients/http.py\"\ndirect = true\ntests = true",
        &[
            &["shop/domain/order.py", "shop/clients/http.py"],
            &["shop/web/page.py", "shop/clients/http.py"],
            &["tests/test_order.py", "shop/clients/http.py"],
        ],
    ),
    (
        "universe",
        "forbid",
        "from = \"//\"\nto = \"shop/clients/http.py\"\ndirect = true\nuniverse = [\"tests\", \"shop/clients\"]",
        &[&["tests/test_order.py", "shop/clients/http.py"]],
    ),
    (
        "every-mechanism",
        "forbid",
        "from = \"tests/test_order.py\"\nto = \"tests/conftest.py\"\ntests = true",
        &[&["tests/test_order.py", "tests/conftest.py"]],
    ),
    (
        "mechanisms",
        "forbid",
        "from = \"tests/test_order.py\"\nto = \"tests/conftest.py\"\ntests = true\nmechanisms = [\"import statement\", \"parent package\"]",
        &[],
    ),
    (
        "members",
        "acyclic",
        "members = [\"shop/domain\", \"shop/store\"]",
        &[&[
            "shop/domain/order.py",
            "shop/store/disk.py",
            "shop/domain/order.py",
        ]],
    ),
    (
        "fewer-members",
        "acyclic",
        "members = [\"shop/domain\", \"shop/web\"]",
        &[],
    ),
    (
        "members-at-import",
        "acyclic",
        "members = [\"shop/domain\", \"shop/store\"]\nwhen = \"at-import\"",
        &[],
    ),
    (
        "said",
        "forbid",
        "from = \"shop/web\"\nto = \"shop/clients\"\nwhy = \"The web asks the domain.\"\nfix = \"Ask the domain.\"",
        &[&["shop/web/page.py", "shop/clients/http.py"]],
    ),
];

/// Each key of a rule changes what the program finds of it, as the page says.
///
/// Scenario: one `ordy.toml` declares each rule of [`RULES`], which differs from one before it by one key, over the repository of [`TREE`], whose change writes each of its imports, and adds an empty `tests/conftest.py`.
///
/// Expected behavior:
/// - each rule finds exactly the routes that stand beside it, each as new;
/// - each rule is told, beside the two default rules, and nothing of them matches nothing;
/// - the breach that only pytest's loading makes has no line, in its hop and in its span, and one that a statement makes has the statement's;
/// - the breach of the last rule holds its why and its fix.
#[test]
fn each_key_of_a_rule_changes_what_the_program_finds_of_it() {
    let room = Room::changed("declared-keys", &TREE).unwrap();
    placed(&room.folder, "tests/conftest.py", "").unwrap();
    let tables = RULES.map(|(id, table, keys, _)| format!("[[{table}]]\nid = \"{id}\"\n{keys}\n"));

    let record = recorded(&room.under(&tables.join("\n")).unwrap()).unwrap();

    for (id, _, _, routes) in RULES {
        assert_eq!(found(&record, id), routes, "{id}");
    }
    let told: BTreeSet<&str> = record
        .rules
        .items()
        .iter()
        .map(|rule| rule.id.as_str())
        .collect();
    let mut ids = BTreeSet::from(["ordy/no-cycle-at-import", "ordy/no-missing-import"]);
    ids.extend(RULES.map(|(id, ..)| id));
    assert_eq!(told, ids);
    assert_eq!(record.declarations, []);
    let of = |id| {
        record
            .findings
            .items()
            .iter()
            .find(|finding| finding.code == id)
    };
    let lines = |finding: &Finding| (finding.span.line, finding.chain[0].line);
    assert_eq!(of("every-mechanism").map(lines), Some((None, None)));
    assert_eq!(of("loads").map(lines), Some((Some(2), Some(2))));
    assert_eq!(
        of("said").map(|finding| (finding.why.as_deref(), finding.fix.as_deref())),
        Some((Some("The web asks the domain."), Some("Ask the domain.")))
    );
}

/// A rule of loading counts what is loaded, and a rule of naming what is mentioned, where neither says `when`; a rule that says it counts up to the point that it says (12.3 of `docs/spec/rules.md`).
///
/// Scenario: `shop/domain/order.py` imports `shop/clients/http.py` under `if TYPE_CHECKING:` alone. Four forbids of the one loading or naming the other: one with no more keys, one with `when = "mentioned"`, one with `direct = true`, and one with `direct = true` and `when = "loaded"`.
///
/// Expected behavior:
/// - the first and the last find nothing;
/// - the second and the third find the breach, over the one import for types only.
#[test]
fn a_rule_of_loading_passes_an_import_for_types_only_and_a_rule_of_naming_finds_it() {
    let room = Room::changed(
        "declared-types",
        &[
            ("shop/__init__.py", ""),
            (
                "shop/domain/order.py",
                "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    import shop.clients.http\n",
            ),
            ("shop/clients/http.py", ""),
        ],
    )
    .unwrap();
    let rules = [
        ("loads", ""),
        ("loads-mentioned", "when = \"mentioned\"\n"),
        ("names", "direct = true\n"),
        ("names-loaded", "direct = true\nwhen = \"loaded\"\n"),
    ];
    let tables = rules.map(|(id, more)| {
        format!("[[forbid]]\nid = \"{id}\"\nfrom = \"shop/domain\"\nto = \"shop/clients\"\n{more}")
    });

    let record = recorded(&room.under(&tables.join("\n")).unwrap()).unwrap();

    let routes = rules.map(|(id, _)| found(&record, id));
    let named = || vec![vec!["shop/domain/order.py", "shop/clients/http.py"]];
    assert_eq!(routes, [Vec::new(), named(), named(), Vec::new()]);
    let words: Vec<formats::HopWord> = record
        .findings
        .items()
        .iter()
        .flat_map(|finding| finding.chain.iter().map(|hop| hop.when))
        .collect();
    assert_eq!(words, [formats::HopWord::ForTypes; 2]);
}
