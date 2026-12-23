// SPDX-License-Identifier: MIT OR Apache-2.0
//! The units that a configuration declares, judged by a check: their structural rules on the head and on the base, whose units are carried there by the pairing of their files, and a declared rule whose members are units that nest (section 13 of `docs/spec/rules.md`, 4.2 of `docs/spec/graph.md`); in `cycles.rs`, an acyclic rule of units whose cycle passes a unit, and one that avoids a set beside an exception; in `straight.rs`, an import straight into a layer above that the base reached already, new; in `imports.rs`, a route of imports between two modules that the base joined only through their package's `__init__.py`, new; and, in `templated.rs`, the rules that templates give, and two rules of one id of units of other names (section 14 there).

use declarations::{Emptied, Entry, Of, Table, Value};
use ports::MemoryProjects;

use super::declared::{OWN, asked, declaring, rule, set, text};
use super::{engine, history, judged};

use crate::check::nesting::members_read;
use crate::check::{Verdict, Wrong};

mod accepting;
mod apart;
mod asides;
mod changes;
mod cycles;
mod debt;
mod ends;
mod imports;
mod limits;
mod local;
mod matching;
mod scope;
mod standing;
mod straight;
mod templated;

/// Returns the entry of `key` at `line` with the texts `texts`, in order.
pub(super) fn texts(key: &str, line: u32, texts: &[&str]) -> Entry {
    let items = texts
        .iter()
        .map(|text| (line, Value::Text((*text).to_owned())))
        .collect();
    Entry {
        key: key.to_owned(),
        line,
        value: Value::List(items),
    }
}

/// The units of `shop/*`, each with the layers `api` over `domain`.
pub(super) fn layered(line: u32) -> (&'static str, Table) {
    let entries = vec![
        text("match", line + 1, "shop/*"),
        texts("layers", line + 2, &["api", "domain"]),
        set("open", line + 3),
    ];
    rule("units", line, entries)
}

/// A unit's layer that loads one above it breaks the rule of its layers, new on the head where the base holds no such import, and owed where the base holds it already, since the base's units are the head's carried by the pairing of files.
///
/// Scenario: `shop/sales` has the layers `api` and `domain`; on one head `domain/order.py` comes to import `api/routes.py`, and on another the base imported it already.
///
/// Expected behavior:
/// - the rule `sales/layers/domain` is broken on the first, by two new breaches: `api/routes.py` and its package's `__init__.py`, which the import loads;
/// - on the second the two are owed and none is new: the rule is broken all the same, on the head.
#[test]
fn a_layer_that_loads_one_above_breaks_its_rule_new_or_owed_as_the_base_holds_it() {
    let clean: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/sales/api/routes.py", "x = 1\n"),
        ("shop/sales/domain/__init__.py", ""),
    ];
    let order = (
        "shop/sales/domain/order.py",
        "import shop.sales.api.routes\n",
    );
    let quiet = ("shop/sales/domain/order.py", "x = 1\n");
    let with = |file| [clean.as_slice(), &[file]].concat();
    let document = || declaring(vec![layered(3)]);

    let new = judged(&asked((&with(quiet), &with(order)), document())).unwrap();
    let owed = judged(&asked((&with(order), &with(order)), document())).unwrap();

    let of = |judged: &crate::check::Judged| {
        let rule = judged
            .rules
            .iter()
            .find(|rule| rule.id == "sales/layers/domain");
        rule.map(|rule| (rule.verdict, rule.new.certain, rule.owed.certain))
    };
    assert_eq!(of(&new), Some((Some(Verdict::Broken), 2, 0)));
    assert_eq!(of(&owed), Some((Some(Verdict::Broken), 0, 2)));
}

/// A declared rule whose members are units, two of which nest, is judged on no graph and is a finding of the declarations, `units_nest`, which names the two; a rule whose units do not nest is judged.
///
/// Scenario: `shop/*` and `shop/sales/*` are units, open; one acyclic rule's members are `unit:sales union unit:domain`, of which the first holds the second, and another's `unit:sales union unit:billing`.
///
/// Expected behavior:
/// - the first is not judged, with no verdict, and the findings of the declarations hold one, at its line, `sales` holding `domain`;
/// - the second is judged and kept.
#[test]
fn a_rule_whose_member_units_nest_is_judged_on_no_graph_and_told() {
    let files: [(&str, &str); 6] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/domain/__init__.py", ""),
        ("shop/sales/domain/order.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let units = |line, glob| {
        rule(
            "units",
            line,
            vec![text("match", line, glob), set("open", line)],
        )
    };
    let acyclic = |line, id, members| {
        rule(
            "acyclic",
            line,
            vec![text("id", line, id), text("members", line, members)],
        )
    };
    let document = declaring(vec![
        units(1, "shop/*"),
        units(3, "shop/sales/*"),
        acyclic(5, "nested", "unit:sales union unit:domain"),
        acyclic(8, "apart", "unit:sales union unit:billing"),
    ]);

    let judged = judged(&asked((&files, &files), document)).unwrap();

    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let nest = Wrong::UnitsNest("sales".to_owned(), "domain".to_owned());
    assert_eq!(found, [("nested", 5, &nest)]);
    let verdicts: Vec<(&str, Option<Verdict>)> = judged
        .rules
        .iter()
        .filter(|rule| rule.id == "nested" || rule.id == "apart")
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(verdicts, [("apart", Some(Verdict::Kept)), ("nested", None)]);
}

/// A rule whose members are many units, none of which nest, finds whether the unit above each is a member by halves: the members that it reads grow with the members times their halvings, and not with their square.
///
/// Scenario: `shop/*` and `shop/sales/*` are units, open; `sales` holds the 64 packages `p00` to `p63`, and an acyclic rule's members are `unit:p*`, the 64, each beneath `sales`, which is not one of them.
///
/// Expected behavior:
/// - the rule is judged and kept;
/// - the members read, each time that one is collected or compared, are 512 at most: the 64 collected once, and 7 at most compared for each of the 64 asked whether `sales` is a member; comparing each with every member would read 4,160, and collecting the members again for each would read more;
/// - a member is counted as collected where `members` of `check/nesting.rs` collects it, and nowhere else: a change that read the rule's set again by another call would pass this test, however often it read it.
#[test]
fn a_rule_of_many_member_units_finds_whether_a_unit_above_is_a_member_by_halves() {
    let packages: Vec<String> = (0..64)
        .map(|at| format!("shop/sales/p{at:02}/__init__.py"))
        .collect();
    let mut files: Vec<(&str, &str)> = vec![
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("ordy.toml", OWN),
    ];
    files.extend(packages.iter().map(|path| (path.as_str(), "")));
    let units = |line, glob| {
        rule(
            "units",
            line,
            vec![text("match", line, glob), set("open", line)],
        )
    };
    let document = declaring(vec![
        units(1, "shop/*"),
        units(3, "shop/sales/*"),
        rule(
            "acyclic",
            5,
            vec![text("id", 5, "many"), text("members", 5, "unit:p*")],
        ),
    ]);
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(document)));
    let _ = members_read();

    let judged = judged(&engine(&files, history(&files, &files), projects)).unwrap();

    let many = judged.rules.iter().find(|rule| rule.id == "many");
    assert_eq!(many.map(|rule| rule.verdict), Some(Some(Verdict::Kept)));
    assert!(members_read() <= 64 + 64 * 7);
}

/// A level's name that names no unit of its match matches nothing and refuses the check, and every other rule is judged all the same.
///
/// Scenario: `shop/*`, open, has the levels `sales`, `ghost` and `billing`, of which no unit is `ghost`; an acyclic rule beside it declares `unit:sales union unit:billing`.
///
/// Expected behavior:
/// - the findings of the declarations hold one, `unit:ghost` matching nothing, alone on its level, about the table `//shop/*`, at the line of the `[[units]]`, and the check refuses;
/// - `billing/levels`, `sales/levels`'s level being the top, and the acyclic rule are judged and kept.
#[test]
fn a_level_that_names_no_unit_refuses_and_every_other_rule_is_judged() {
    let files: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/order.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["sales", "ghost", "billing"]),
            set("open", 4),
        ],
    );
    let acyclic = rule(
        "acyclic",
        6,
        vec![
            text("id", 7, "apart"),
            text("members", 8, "unit:sales union unit:billing"),
        ],
    );

    let judged = judged(&asked((&files, &files), declaring(vec![units, acyclic]))).unwrap();

    let found: Vec<(&str, u32, &Wrong)> = judged
        .declarations
        .iter()
        .map(|found| (found.code.as_str(), found.place.line, &found.what))
        .collect();
    let ghost = Wrong::NoUnit(Of::Level, Emptied::Level, "unit:ghost".to_owned());
    assert_eq!(found, [("//shop/*", 1, &ghost)]);
    assert!(judged.refuses);
    let verdicts: Vec<(&str, Option<Verdict>)> = judged
        .rules
        .iter()
        .filter(|rule| ["apart", "billing/levels"].contains(&rule.id.as_str()))
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("apart", Some(Verdict::Kept)),
            ("billing/levels", Some(Verdict::Kept))
        ]
    );
}

/// A base's file is carried into the head's units by its pair where it has one, and placed by its path where the head has no file paired with it, as units are declared by paths.
///
/// Scenario: `shop/*` stands on the levels `billing` over `sales`, open; on the base, `shop/sales/old.py` imports `shop.billing.ledger`, a breach of `sales/levels`. One head deletes `old.py`; another moves it, its bytes the same, to `shop/billing/old.py`.
///
/// Expected behavior:
/// - where it is deleted, the base's breach of `sales/levels` by `shop/sales/old.py` is paid, the file being placed in `sales` by its path;
/// - where it is moved, nothing is paid: the file is carried into `billing` by its pair, where it breaks no rule.
#[test]
fn a_base_file_is_carried_by_its_pair_and_placed_by_its_path_where_it_has_none() {
    let base: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/old.py", "import shop.billing.ledger\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let deleted = [base[0], base[1], base[3], base[4]];
    let moved = [
        base[0],
        base[1],
        ("shop/billing/old.py", base[2].1),
        base[3],
        base[4],
    ];
    let units = || {
        let entries = vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["billing", "sales"]),
            set("open", 4),
        ];
        declaring(vec![rule("units", 1, entries)])
    };

    let paid = |head: &[(&'static str, &'static str)]| -> Vec<(String, [String; 2])> {
        let judged = judged(&asked((&base, head), units())).unwrap();
        let paid = judged.paid.iter();
        paid.map(|paid| (paid.code.clone(), paid.fingerprint.clone()))
            .collect()
    };

    let reached = ["shop/sales/old.py", "shop/billing/__init__.py"].map(str::to_owned);
    let ledger = ["shop/sales/old.py", "shop/billing/ledger.py"].map(str::to_owned);
    assert_eq!(
        paid(&deleted),
        [
            ("sales/levels".to_owned(), reached),
            ("sales/levels".to_owned(), ledger)
        ]
    );
    assert_eq!(paid(&moved), []);
}

/// The head's declarations make the base's units, whatever the base's own configuration declares, so a change of the configuration alone makes no breach of a unit new.
///
/// Scenario: `shop/sales/order.py` imports `shop.billing.ledger` on the base and on the head, whose files are the same but for `ordy.toml`: the base's declares nothing, and the head's that `shop/*` stands on the levels `billing` over `sales`, open.
///
/// Expected behavior:
/// - `sales/levels` is broken by two breaches, the module and its package's `__init__.py`, both owed and none new.
#[test]
fn a_base_stands_in_the_units_of_the_head_whatever_its_own_configuration_declares() {
    let files: [(&str, &str); 5] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/order.py", "import shop.billing.ledger\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
    ];
    let before = "# no rule yet\n";
    let base = [files.as_slice(), &[("ordy.toml", before)]].concat();
    let head = [files.as_slice(), &[("ordy.toml", OWN)]].concat();
    let units = rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("levels", 3, &["billing", "sales"]),
            set("open", 4),
        ],
    );
    let projects = MemoryProjects::new()
        .with_document(before.as_bytes(), &[], Ok(Some(declaring(Vec::new()))))
        .with_document(OWN.as_bytes(), &[], Ok(Some(declaring(vec![units]))));

    let judged = judged(&engine(&head, history(&base, &head), projects)).unwrap();

    let levels = judged.rules.iter().find(|rule| rule.id == "sales/levels");
    let counts = levels.map(|rule| (rule.verdict, rule.new.certain, rule.owed.certain));
    assert_eq!(counts, Some((Some(Verdict::Broken), 0, 2)));
}

/// A finding that a unit is not exhaustive carries its declaration's own `why.exhaustive` and `fix.exhaustive`.
///
/// Scenario: `shop/*` is exhaustive with the layer `domain`, open, and says `why.exhaustive` and `fix.exhaustive`; `shop/sales/extra.py` is on no layer.
///
/// Expected behavior:
/// - the one finding of the declarations is `//shop/sales/extra.py`, not exhaustive, with the declared why and fix.
#[test]
fn a_unit_that_is_not_exhaustive_is_told_with_its_declared_words() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/domain/__init__.py", ""),
        ("shop/sales/extra.py", "x = 1\n"),
    ];
    let words = |key: &str, line, said: &str| Entry {
        key: key.to_owned(),
        line,
        value: Value::Table(Table {
            line,
            entries: vec![text("exhaustive", line, said)],
        }),
    };
    let entries = vec![
        text("match", 2, "shop/*"),
        texts("layers", 3, &["domain"]),
        set("exhaustive", 4),
        set("open", 5),
        words("why", 6, "Every module has its layer."),
        words("fix", 7, "Move it into a layer."),
    ];

    let judged = judged(&asked(
        (&files, &files),
        declaring(vec![rule("units", 1, entries)]),
    ))
    .unwrap();

    let found: Vec<&Wrong> = judged
        .declarations
        .iter()
        .map(|found| &found.what)
        .collect();
    let extra = Wrong::NotExhaustive {
        child: "//shop/sales/extra.py".to_owned(),
        why: Some("Every module has its layer.".to_owned()),
        fix: Some("Move it into a layer.".to_owned()),
    };
    assert_eq!(found, [&extra]);
}

/// Of the chains of one length between two units, a breach of an acyclic rule of units is proved by the first in the order of its route's paths, whatever file of the other unit it reaches.
///
/// Scenario: the open units `a` and `b` of `shop/*`, namespace packages: `a/a1.py` imports `b/b2.py`, `a/a2.py` imports `b/b1.py`, and `b/b1.py` imports `a/a1.py`; the acyclic rule `apart` holds the two.
///
/// Expected behavior:
/// - `apart` is broken by the pair, whose chain there is `a/a1.py` to `b/b2.py`, the first of the two chains of one hop, then back from `b/b1.py` to `a/a1.py`.
#[test]
fn a_units_cycle_is_proved_by_the_first_chain_of_its_length() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/a/a1.py", "import shop.b.b2\n"),
        ("shop/a/a2.py", "import shop.b.b1\n"),
        ("shop/b/b1.py", "import shop.a.a1\n"),
        ("shop/b/b2.py", "x = 1\n"),
    ];
    let units = rule("units", 1, vec![text("match", 2, "shop/*"), set("open", 3)]);
    let apart = rule(
        "acyclic",
        5,
        vec![
            text("id", 6, "apart"),
            text("members", 7, "unit:a union unit:b"),
        ],
    );

    let judged = judged(&asked((&[], &files), declaring(vec![units, apart]))).unwrap();

    let chains: Vec<Vec<(&str, &str)>> = judged
        .new
        .iter()
        .filter(|finding| finding.code == "apart")
        .map(|finding| {
            let hops = finding.chain.iter();
            hops.map(|hop| (hop.file.as_str(), hop.imports.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(
        chains,
        [vec![
            ("shop/a/a1.py", "shop/b/b2.py"),
            ("shop/b/b1.py", "shop/a/a1.py")
        ]]
    );
}

/// Of the rules of units that share a name, which are judged on no graph, the one kept does not depend on the order of the `[[units]]`: the first by its mode, words and place.
///
/// Scenario: `shop/sales` and `lib/sales` are each matched by a `[[units]]` of its own, `shop/*` in `mode = "report"` and `lib/*` holding as rules do; the two are read in one order, then in the other.
///
/// Expected behavior:
/// - `sales/reads` is carried once each way, not judged, of the same mode both ways.
#[test]
fn the_kept_rule_of_units_of_one_name_does_not_depend_on_their_order() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("lib/__init__.py", ""),
        ("lib/sales/__init__.py", ""),
    ];
    let shop = |line| {
        let entries = vec![
            text("match", line + 1, "shop/*"),
            text("mode", line + 2, "report"),
        ];
        rule("units", line, entries)
    };
    let lib = |line| rule("units", line, vec![text("match", line + 1, "lib/*")]);
    let kept = |document| -> Vec<(String, Option<Verdict>, rules::Mode)> {
        let judged = judged(&asked((&files, &files), document)).unwrap();
        let rules = judged.rules.iter().filter(|rule| rule.id == "sales/reads");
        rules
            .map(|rule| (rule.id.clone(), rule.verdict, rule.mode))
            .collect()
    };

    let one_way = kept(declaring(vec![shop(1), lib(5)]));
    let other_way = kept(declaring(vec![lib(1), shop(5)]));

    assert_eq!(one_way.len(), 1, "{one_way:?}");
    assert_eq!(one_way, other_way);
}
