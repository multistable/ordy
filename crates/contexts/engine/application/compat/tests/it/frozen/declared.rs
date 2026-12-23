// SPDX-License-Identifier: MIT OR Apache-2.0
//! Declarations written by hand, frozen: what has a flat form is written as the contract that keeps it, read back by compat's own reader, and the rest is listed, each by its rule's id and how.

use declarations::{Entry, Table, Value, read};
use graph::{Builder, Certainty, Graph, Head, Kind, Loads, Means, Snapshot};
use ordy_compat::{Frozen, Given, Listing, freeze, migrate_modules, normalized};

use crate::cases::{Listed, built};

/// Returns a text.
pub(super) fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns a list of texts.
pub(super) fn texts(texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|item| (1, text(item))).collect())
}

/// Returns the table at `line` that holds `entries`, each at that line.
pub(super) fn table(line: u32, entries: &[(&str, Value)]) -> Table {
    Table {
        line,
        entries: entries
            .iter()
            .map(|(key, value)| Entry {
                key: (*key).to_owned(),
                line,
                value: value.clone(),
            })
            .collect(),
    }
}

/// Returns the configuration that declares `tables`, each in the array that its name gives, and `more`, each a key of the top.
pub(super) fn document(tables: &[(&str, Table)], more: &[(&str, Value)]) -> Table {
    let mut entries: Vec<Entry> = Vec::new();
    for (name, table) in tables {
        let item = (table.line, Value::Table(table.clone()));
        match entries.iter_mut().find(|entry| entry.key == *name) {
            Some(Entry {
                value: Value::List(items),
                ..
            }) => items.push(item),
            Some(_) | None => entries.push(Entry {
                key: (*name).to_owned(),
                line: table.line,
                value: Value::List(vec![item]),
            }),
        }
    }
    for (key, value) in more {
        entries.push(Entry {
            key: (*key).to_owned(),
            line: 1,
            value: value.clone(),
        });
    }
    Table { line: 1, entries }
}

/// Returns the graph of the source files `files`, each with the module name that it bears, none where it is empty, the folder above it a package whether or not a file is its own, and of `imports`, each an import statement from a file to a file, or to the external package that `ext:` names, or a call of a file that loads the external package that `call:` names, frozen.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that a test draws and that does not build fails the test, as an assertion does"
)]
pub(super) fn tree(files: &[(&str, &str)], imports: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    for (path, module) in files {
        builder.file(path, Kind::Source);
        if !module.is_empty() {
            builder.module(path, module);
        }
        if let Some((folder, _)) = module.rsplit_once('.') {
            builder.package(folder);
        }
    }
    for (from, to) in imports {
        match to.split_once(':') {
            Some(("call", package)) => {
                builder.external_by(from, package, (Loads::AtImport, Means::Call), None);
            }
            Some((_, package)) => builder.external(from, package, Loads::AtImport, None),
            None => builder.edge(
                from,
                to,
                Certainty::Certain,
                Loads::AtImport,
                "import statement",
                None,
            ),
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// The files of a shop of three modules.
const SHOP: [(&str, &str); 4] = [
    ("shop/__init__.py", "shop"),
    ("shop/a.py", "shop.a"),
    ("shop/b.py", "shop.b"),
    ("shop/c.py", "shop.c"),
];

/// The files of a shop of two packages.
const PACKAGES: [(&str, &str); 5] = [
    ("shop/__init__.py", "shop"),
    ("shop/x/__init__.py", "shop.x"),
    ("shop/x/m.py", "shop.x.m"),
    ("shop/y/__init__.py", "shop.y"),
    ("shop/y/n.py", "shop.y.n"),
];

/// Returns `document` frozen on the graph of `files`.
#[expect(
    clippy::unwrap_used,
    reason = "a configuration that a test writes and that does not read fails the test, as an assertion does"
)]
fn frozen(files: &[(&str, &str)], document: &Table) -> Frozen {
    let snapshot = tree(files, &[]);
    let declarations = read(document, "ordy.toml").unwrap();
    freeze(&Graph::<Head>::of(&snapshot), &declarations)
}

/// Returns each rule that `frozen` lists, by its id and how, once for each why, in order.
pub(super) fn listed(frozen: &Frozen) -> Vec<(String, &'static str)> {
    let mut listed: Vec<(String, &'static str)> = frozen
        .listed
        .iter()
        .map(|listed| (listed.id.clone(), listed.listing.word()))
        .collect();
    listed.sort_unstable();
    listed
}

/// Returns the type and the id of each contract of `frozen`'s file, as compat's reader reads it back.
#[expect(
    clippy::unwrap_used,
    reason = "a frozen file that compat does not read back fails the test, as an assertion does"
)]
pub(super) fn contracts(frozen: &Frozen) -> Vec<(String, String)> {
    let normal = normalized(&Given::Ini(frozen.text.clone())).unwrap();
    normal
        .contracts
        .iter()
        .map(|contract| (contract.kind.clone(), contract.id.clone()))
        .collect()
}

/// Returns the forbid `id` at `line`, from `from` to `to`, with `more` keys.
pub(super) fn forbid_of(
    id: &str,
    line: u32,
    (from, to): (&str, &str),
    more: &[(&str, Value)],
) -> (&'static str, Table) {
    let mut entries = vec![("id", text(id)), ("from", text(from)), ("to", text(to))];
    entries.extend(more.iter().cloned());
    ("forbid", table(line, &entries))
}

/// A rule that judges otherwise than a contract is written and listed widened or narrowed, and one that has no flat form, or that follows the imports to a point that the file's other contracts do not, is left out.
///
/// Scenario: on a shop, four forbids from `shop/a.py` to `shop/b.py`: `plain`, with migrate's universe, mechanisms and `possible`, up to `mentioned`; `sources`, up to `mentioned` with no other key; `reported`, whose `mode` is `report`, as its possible breaches are; and `typed`, up to `loaded`, as migrate writes it.
///
/// Expected behavior:
/// - the file holds `plain` and `sources`, each `forbidden`, and compat reads it back;
/// - `sources` is listed widened twice, for the source files alone and for its possible breaches that it only reports, and narrowed once, for the mechanisms that it follows;
/// - `reported` and `typed` are left out.
#[test]
fn a_rule_that_judges_otherwise_than_a_contract_is_written_and_listed() {
    let held = [
        ("universe", text("shop")),
        ("mechanisms", texts(&["import statement"])),
        ("possible", text("hold")),
    ];
    let when = |point: &str| ("when", text(point));
    let ends = ("shop/a.py", "shop/b.py");
    let plain = [held.as_slice(), &[when("mentioned")]].concat();
    let reported = [&held[..2], &[when("mentioned"), ("mode", text("report"))]].concat();
    let typed = [held.as_slice(), &[when("loaded")]].concat();
    let document = document(
        &[
            forbid_of("plain", 1, ends, &plain),
            forbid_of("sources", 2, ends, &[when("mentioned")]),
            forbid_of("reported", 3, ends, &reported),
            forbid_of("typed", 4, ends, &typed),
        ],
        &[],
    );

    let frozen = frozen(&SHOP, &document);

    let forbidden = |id: &str| ("forbidden".to_owned(), id.to_owned());
    assert_eq!(
        contracts(&frozen),
        [forbidden("plain"), forbidden("sources")]
    );
    let at = |id: &str, how| (id.to_owned(), how);
    assert_eq!(
        listed(&frozen),
        [
            at("reported", "left_out"),
            at("sources", "narrowed"),
            at("sources", "widened"),
            at("sources", "widened"),
            at("typed", "left_out"),
        ]
    );
}

/// An exception and an accept are written as ignored imports of their rule's contract, each under the comment that a migration reads back, and an accept is listed widened.
///
/// Scenario: on a shop where `a` imports `c` and `c` imports `b`, the forbid `apart` from `shop/a.py` to `shop/b.py`, as migrate writes it, with its `why` and its `fix`, an exception from `shop/a.py` to `shop/c.py` and an accept from `shop/c.py` to `shop/b.py`, owed by `billing`.
///
/// Expected behavior:
/// - the file holds the contract under its `why`, named by its id, with its `fix` as its guidance;
/// - it holds `shop.a -> shop.c` under `# design: <why>`, and `shop.c -> shop.b` under `# debt (owner: billing): <why>`, and compat reads it back;
/// - the accept is listed widened, by its rule's id, and nothing else is listed.
#[test]
fn an_exception_and_an_accept_are_written_under_the_comments_that_a_migration_reads() {
    let held = [
        ("universe", text("shop")),
        ("mechanisms", texts(&["import statement"])),
        ("possible", text("hold")),
        ("when", text("mentioned")),
        ("why", text("They stay apart.")),
        ("fix", text("Move it.")),
    ];
    let aside = |line, (from, to): (&str, &str), more: &[(&str, Value)]| {
        let mut entries = vec![
            ("rule", text("apart")),
            ("from", text(from)),
            ("to", text(to)),
        ];
        entries.extend(more.iter().cloned());
        table(line, &entries)
    };
    let document = document(
        &[
            forbid_of("apart", 1, ("shop/a.py", "shop/b.py"), &held),
            (
                "exceptions",
                aside(
                    2,
                    ("shop/a.py", "shop/c.py"),
                    &[("why", text("By design."))],
                ),
            ),
            (
                "accept",
                aside(
                    3,
                    ("shop/c.py", "shop/b.py"),
                    &[("why", text("Owed.")), ("owner", text("billing"))],
                ),
            ),
        ],
        &[],
    );

    let imports = [("shop/a.py", "shop/c.py"), ("shop/c.py", "shop/b.py")];
    let snapshot = tree(&SHOP, &imports);
    let frozen = freeze(
        &Graph::<Head>::of(&snapshot),
        &read(&document, "ordy.toml").unwrap(),
    );

    for written in [
        "# They stay apart.\n[importlinter:contract:apart]\nname = apart\n",
        "broken_contract_guidance = Move it.\n",
        "    # design: By design.\n    shop.a -> shop.c\n",
        "    # debt (owner: billing): Owed.\n    shop.c -> shop.b\n",
    ] {
        assert!(
            frozen.text.contains(written),
            "{written:?} in {}",
            frozen.text
        );
    }
    assert_eq!(contracts(&frozen).len(), 1);
    assert_eq!(listed(&frozen), [("apart".to_owned(), "widened")]);
}

/// A match of one folder's children with levels is written as a `layers` contract of that folder, a template's rules as each unit's own contract, and a closed unit is left out.
///
/// Scenario: on a shop of the packages `x` and `y`, a `[[units]]` of `shop/*`, open, with the levels `x` above `y`; and then a closed `[[units]]` of `shop/*` whose template gives each unit a forbid, `no-http`, from its folder to `ext:requests`, beside a forbid of the top whose id is `x-no-http` too.
///
/// Expected behavior:
/// - the first file holds one `layers` contract, `shop-levels`, and lists nothing as left out;
/// - the second holds a `forbidden` contract for each unit, `y-no-http` and the second `x-no-http` as `x-no-http-2`, sets `include_external_packages`, and lists the closed units left out.
#[test]
fn a_match_s_levels_and_a_template_s_rules_are_written_as_contracts() {
    let levels = document(
        &[(
            "units",
            table(
                1,
                &[
                    ("match", text("shop/*")),
                    ("open", Value::Boolean(true)),
                    ("levels", texts(&["x", "y"])),
                ],
            ),
        )],
        &[],
    );
    let forbid = table(
        2,
        &[
            ("id", text("no-http")),
            ("from", text(".")),
            ("to", text("ext:requests")),
        ],
    );
    let template = table(
        2,
        &[("forbid", Value::List(vec![(2, Value::Table(forbid))]))],
    );
    let top = [("universe", text("shop"))];
    let templated = document(
        &[
            (
                "units",
                table(1, &[("match", text("shop/*")), ("template", text("edge"))]),
            ),
            forbid_of("x-no-http", 3, ("shop/x", "shop/y"), &top),
        ],
        &[(
            "templates",
            Value::Table(table(2, &[("edge", Value::Table(template))])),
        )],
    );

    let levelled = frozen(&PACKAGES, &levels);
    let instances = frozen(&PACKAGES, &templated);

    assert_eq!(
        contracts(&levelled),
        [("layers".to_owned(), "shop-levels".to_owned())]
    );
    assert!(
        !listed(&levelled)
            .iter()
            .any(|(_, how)| *how == Listing::LeftOut.word()),
        "{:?}",
        levelled.listed
    );
    let forbidden = |id: &str| ("forbidden".to_owned(), id.to_owned());
    let mut ids = contracts(&instances);
    ids.sort();
    assert_eq!(
        ids,
        [
            forbidden("x-no-http"),
            forbidden("x-no-http-2"),
            forbidden("y-no-http")
        ]
    );
    assert!(
        instances
            .text
            .contains("include_external_packages = True\n"),
        "{}",
        instances.text
    );
    assert!(
        listed(&instances)
            .iter()
            .any(|(_, how)| *how == Listing::LeftOut.word()),
        "{:?}",
        instances.listed
    );
}

/// Returns the graph of the modules `modules`, each a file, the packages above them made.
fn modular(modules: &[&str]) -> Snapshot {
    built(&Listed {
        modules: modules.iter().map(|module| (*module).to_owned()).collect(),
        ..Listed::default()
    })
}

/// Returns the contract file of the root package `shop` that holds the contract `id`, named by it, of the options `options`.
fn file(id: &str, options: &str) -> String {
    format!(
        "[importlinter]\nroot_package = shop\n\n[importlinter:contract:{id}]\nname = {id}\n{options}"
    )
}

/// A `protected` contract whose protected modules are a pattern, and whose allowed importers hold that pattern, and an exhaustive `layers` contract with a layer below a folder that it ignores, each migrated and frozen back, read in its normal form as it was.
///
/// Scenario: on a shop of `shop.a.api`, `shop.b.api` and `shop.cli`, the contract `apis`, which protects `shop.*.api` and allows `shop.*.api` and `shop.cli`; and on a shop of `shop.top`, `shop.mid.edge` and `shop.low`, the contract `rows`, of the layers `top`, `mid.edge` and `low` in the container `shop`, exhaustive, which ignores `mid`.
///
/// Expected behavior:
/// - each round trip finds no difference that the migration does not list, and each contract reads the same.
#[test]
fn a_pattern_that_its_own_contract_allows_and_a_folder_above_a_layer_freeze_back_to_themselves() {
    let apis = file(
        "apis",
        "type = protected\nprotected_modules =\n    shop.*.api\nallowed_importers =\n    shop.*.api\n    shop.cli\n",
    );
    let rows = file(
        "rows",
        "type = layers\ncontainers =\n    shop\nlayers =\n    top\n    mid.edge\n    low\nexhaustive = True\nexhaustive_ignores =\n    mid\n",
    );

    for (modules, text) in [
        (&["shop.a.api", "shop.b.api", "shop.cli"][..], &apis),
        (&["shop.top", "shop.mid.edge", "shop.low"][..], &rows),
    ] {
        let snapshot = modular(modules);
        let (unlisted, listed) = super::round_trip(&Graph::<Head>::of(&snapshot), text, "declared");
        assert!(unlisted.is_empty(), "{}", unlisted.join("\n"));
        assert_eq!(listed.get("same"), Some(&1), "{listed:?}");
    }
}

/// A layer that a unit lacks is frozen as optional, since a unit that lacks a layer has none, and import-linter judges no contract whose container lacks a layer that is not optional.
///
/// Scenario: on a shop of the packages `shop.x`, of `api` and `domain`, and `shop.y`, of `domain`, the contract `inner`, of the layers `api`, optional, and `domain`, in the containers `shop.*`, migrated and frozen.
///
/// Expected behavior:
/// - the frozen file writes `api`, which `shop.y` lacks, as optional, and `domain`, which each container holds, as not.
#[test]
fn a_layer_that_a_unit_lacks_is_frozen_as_optional() {
    let text = file(
        "inner",
        "type = layers\ncontainers =\n    shop.*\nlayers =\n    (api)\n    domain\n",
    );
    let snapshot = modular(&[
        "shop",
        "shop.x",
        "shop.x.api",
        "shop.x.domain",
        "shop.y",
        "shop.y.domain",
    ]);
    let graph = Graph::<Head>::of(&snapshot);

    let migration = migrate_modules(&graph, &Given::Ini(text));
    let frozen = migration.map(|migration| freeze(&graph, &super::declared(&migration)));

    let written = frozen.map_or_else(|why| format!("{why:?}"), |frozen| frozen.text);
    assert!(
        written.contains("layers =\n    (api)\n    domain\n"),
        "{written}"
    );
}
