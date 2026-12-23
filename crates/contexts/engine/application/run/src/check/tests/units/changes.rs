// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check finds that its change did to what the base's rule files declare: each rule change, which refuses nothing; a default that a first configuration declines; an exception and a local file's grant listed where what they loosen stood on the base's own paths; a base that does not read, said and never refusing; a unit that the change moves, paired with the base's by its files; and two merge bases, of which a rule change is listed where either gives it (3.11, 3.12 of `docs/spec/check.md`).

use declarations::{Altered, Entry, Table, Value};
use ports::{MemoryProjects, MemoryRevisions};

use super::super::declared::{declaring, rule, text};
use super::super::{commit, engine, history, judged};
use super::asides::{checked_apart, exception, top};
use super::standing::{RULE, domain, forbid};
use crate::check::{Judged, RuleChanges};

/// The base: `a.py` names nothing of `infra`.
const BASE: [(&str, &str); 1] = [("shop/domain/a.py", "x = 1\n")];

/// The head: `a.py` names `x.py`, a new breach of the forbid.
const HEAD: [(&str, &str); 1] = [("shop/domain/a.py", "import shop.infra.x\n")];

/// Returns the forbid of these tests in the mode `mode`, at line 3.
fn moded(mode: &str) -> Table {
    let (_, mut table) = forbid();
    table.entries.push(text("mode", 3, mode));
    table
}

/// Returns each rule change that `judged` lists, as what it says, its code, its key, its file and its line; or `unread`.
fn listed(judged: &Judged) -> Vec<(&'static str, String, Option<String>, String, u32)> {
    let RuleChanges::Listed(changes) = &judged.rule_changes else {
        return vec![("unread", String::new(), None, String::new(), 0)];
    };
    let said = changes.iter().map(|change| {
        let says = match change.altered {
            Altered::Removed => "removed",
            Altered::Changed(_) => "changed",
            Altered::Declined => "declined",
            Altered::Added(_) => "added",
        };
        let key = change.key().map(str::to_owned);
        let place = (change.place.file.clone(), change.place.line);
        (says, change.code.clone(), key, place.0, place.1)
    });
    said.collect()
}

/// A change that lowers a held rule to `report` lists it, at the head's line of `mode`, and the check refuses as the rule's mode on the head says, the change listed or not.
///
/// Scenario: the root declares the forbid `domain-no-infra`, held on the base and `mode = "report"` at line 3 on the head; the head's `a.py` names `infra/x.py`, a new breach.
///
/// Expected behavior:
/// - one rule change: `changed`, `domain-no-infra`, its key `mode`, at `ordy.toml`'s line 3;
/// - the new breach is counted, and the check does not refuse.
#[test]
fn a_change_that_lowers_a_rule_lists_it_and_refuses_as_the_head_s_mode_says() {
    let judged = checked_apart(
        (&domain(&BASE), &domain(&HEAD)),
        (
            Some(declaring(vec![forbid()])),
            declaring(vec![("forbid", moded("report"))]),
        ),
        (&[], &[]),
    );

    assert_eq!(
        listed(&judged),
        [(
            "changed",
            RULE.to_owned(),
            Some("mode".to_owned()),
            "ordy.toml".to_owned(),
            3
        )]
    );
    let rule = judged.rules.iter().find(|rule| rule.id == RULE).unwrap();
    assert_eq!(rule.new.certain, 1);
    assert!(!judged.refuses);
}

/// A base with no configuration holds the default rules: a first configuration that declines one lists it, and a rule that it adds is none.
///
/// Scenario: the base holds no rule file; the head's `ordy.toml` declines `ordy/no-missing-import` at line 1 and declares the forbid `domain-no-infra`.
///
/// Expected behavior:
/// - one rule change: `declined`, `ordy/no-missing-import`, at `ordy.toml`'s line 1.
#[test]
fn a_first_configuration_lists_a_default_that_it_declines_and_no_rule_that_it_adds() {
    let mut root = declaring(vec![forbid()]);
    root.entries.push(Entry {
        key: "decline".to_owned(),
        line: 1,
        value: Value::List(vec![(1, Value::Text("ordy/no-missing-import".to_owned()))]),
    });
    let own = "# the head's rules\n";
    let projects = MemoryProjects::new().with_document(own.as_bytes(), &[], Ok(Some(root)));
    let head = [domain(&HEAD), vec![("ordy.toml", own)]].concat();

    let judged = judged(&engine(&head, history(&domain(&BASE), &head), projects)).unwrap();

    assert_eq!(
        listed(&judged),
        [(
            "declined",
            "ordy/no-missing-import".to_owned(),
            None,
            "ordy.toml".to_owned(),
            1
        )]
    );
}

/// An exception and a local file's grant that a change adds are listed where what they loosen stood on the base's own paths: of a unit that the change makes, none.
///
/// Scenario: the root declares the forbid and the units of `shop/*` on both; the head adds `shop/sales/b.py`, so the unit `sales`, an exception of `domain/reads` at line 20 and one of `sales/reads` at line 25, and the local files `shop/domain/ordy.toml` and `shop/sales/ordy.toml`, each reading `../kernel` at line 1.
///
/// Expected behavior:
/// - `added` of the exception of `domain/reads`, at `ordy.toml`'s line 20;
/// - `added` of `reads` at `shop/domain/ordy.toml`'s line 1, coded `//shop/domain`;
/// - nothing of `sales`.
#[test]
fn an_addition_is_listed_where_what_it_loosens_stood_on_the_base_s_paths() {
    let units = || rule("units", 10, vec![text("match", 11, "shop/*")]);
    let base = declaring(vec![forbid(), units()]);
    let from = ("shop/domain/a.py", "shop/infra");
    let root = declaring(vec![
        forbid(),
        units(),
        ("exceptions", exception(20, "domain/reads", from)),
        ("exceptions", exception(25, "sales/reads", from)),
    ]);
    let reads = top(vec![text("reads", 1, "../kernel")]);
    let locals = [
        ("shop/domain/ordy.toml", "# domain\n", reads.clone()),
        ("shop/sales/ordy.toml", "# sales\n", reads),
    ];
    let head = [domain(&HEAD), vec![("shop/sales/b.py", "y = 1\n")]].concat();

    let judged = checked_apart((&domain(&BASE), &head), (Some(base), root), (&[], &locals));

    let added = |code: &str, key: &str, (file, line): (&str, u32)| {
        let (code, key, file) = (code.to_owned(), Some(key.to_owned()), file.to_owned());
        ("added", code, key, file, line)
    };
    assert_eq!(
        listed(&judged),
        [
            added("domain/reads", "exceptions", ("ordy.toml", 20)),
            added("//shop/domain", "reads", ("shop/domain/ordy.toml", 1)),
        ]
    );
}

/// A local file's grant beside a unit that the change moves is listed: the unit stood where the unit that its files are paired with, across the move, stands on the base.
///
/// Scenario: the root declares the units of `shop/*` on both; the base holds `shop/domain/a.py`; the head moves it, its bytes the same, to `shop/core/a.py`, and adds `shop/core/ordy.toml`, which reads `../infra` at line 1.
///
/// Expected behavior:
/// - one rule change: `added` of `reads` at `shop/core/ordy.toml`'s line 1, coded `//shop/core`.
#[test]
fn a_grant_beside_a_unit_that_the_change_moves_is_listed() {
    let root = || declaring(vec![rule("units", 10, vec![text("match", 11, "shop/*")])]);
    let tree = |unit: &'static str| {
        vec![
            ("shop/__init__.py", ""),
            ("shop/infra/__init__.py", ""),
            ("shop/infra/x.py", "x = 1\n"),
            (unit, "import shop.infra.x\n"),
        ]
    };
    let reads = top(vec![text("reads", 1, "../infra")]);
    let locals = [("shop/core/ordy.toml", "# core\n", reads)];

    let judged = checked_apart(
        (&tree("shop/domain/a.py"), &tree("shop/core/a.py")),
        (Some(root()), root()),
        (&[], &locals),
    );

    assert_eq!(
        listed(&judged),
        [(
            "added",
            "//shop/core".to_owned(),
            Some("reads".to_owned()),
            "shop/core/ordy.toml".to_owned(),
            1
        )]
    );
}

/// A unit moved beside a new unit made at its old path holds none of the base's files, since the new unit keeps them at their paths and a copy is no move: it stood nowhere, and what its local file adds is not listed. Where the new unit keeps none of them, the moved unit holds them and stood, and its local file's grants are listed.
///
/// Scenario: the root declares the units of `shop/*` on both; the base holds `shop/domain` with `__init__.py`, `api.py` and `core.py`, and the local file `shop/domain/ordy.toml`, which reads `//lib/x.py`; the head moves the folder to `shop/core`, whose local file reads `//lib/x.py` and `//lib/y.py` at line 1, and makes a new `shop/domain` holding the same three files; then the same, the new `shop/domain` holding `__init__.py` alone.
///
/// Expected behavior:
/// - no rule change;
/// - where the new unit holds `__init__.py` alone: `added` of `reads`, coded `//shop/core`, at `shop/core/ordy.toml`'s line 1, once for each of its two texts.
#[test]
fn a_unit_moved_beside_a_new_unit_at_its_old_path_stood_nowhere() {
    let root = || declaring(vec![rule("units", 10, vec![text("match", 11, "shop/*")])]);
    let lib = [
        ("shop/__init__.py", ""),
        ("lib/x.py", "x = 1\n"),
        ("lib/y.py", "y = 1\n"),
    ];
    let unit = |folder: [&'static str; 3]| {
        let bytes = ["", "a = 1\n", "c = 1\n"];
        folder.into_iter().zip(bytes).collect::<Vec<_>>()
    };
    let domain = unit([
        "shop/domain/__init__.py",
        "shop/domain/api.py",
        "shop/domain/core.py",
    ]);
    let core = unit([
        "shop/core/__init__.py",
        "shop/core/api.py",
        "shop/core/core.py",
    ]);
    let reads = |texts: &[&str]| {
        let items = texts
            .iter()
            .map(|each| (1, Value::Text((*each).to_owned())));
        top(vec![Entry {
            key: "reads".to_owned(),
            line: 1,
            value: Value::List(items.collect()),
        }])
    };
    let base_locals = [(
        "shop/domain/ordy.toml",
        "# domain\n",
        reads(&["//lib/x.py"]),
    )];
    let locals = [(
        "shop/core/ordy.toml",
        "# core\n",
        reads(&["//lib/x.py", "//lib/y.py"]),
    )];
    let base = [lib.as_slice(), &domain].concat();
    let checked = |kept: &[(&'static str, &'static str)]| {
        let head = [lib.as_slice(), &core, kept].concat();
        let judged = checked_apart(
            (&base, &head),
            (Some(root()), root()),
            (&base_locals, &locals),
        );
        listed(&judged)
    };
    let added = (
        "added",
        "//shop/core".to_owned(),
        Some("reads".to_owned()),
        "shop/core/ordy.toml".to_owned(),
        1,
    );

    assert_eq!(checked(&domain), []);
    assert_eq!(checked(&domain[..1]), [added.clone(), added]);
}

/// A base whose rule files do not read lists no rule change and says so, and refuses nothing of the check.
///
/// Scenario: the base's root declares the forbid held, and an exception of it that holds `mark`, which this version refuses; the head's lowers the forbid to `report`.
///
/// Expected behavior:
/// - the rule changes are `unread`;
/// - the check is judged, and does not refuse.
#[test]
fn a_base_whose_rule_files_do_not_read_lists_none_and_says_so() {
    let mut marked = exception(10, RULE, ("shop/domain/a.py", "shop/infra/x.py"));
    marked.entries.push(text("mark", 11, "debt"));
    let base = declaring(vec![forbid(), ("exceptions", marked)]);

    let judged = checked_apart(
        (&domain(&BASE), &domain(&HEAD)),
        (Some(base), declaring(vec![("forbid", moded("report"))])),
        (&[], &[]),
    );

    assert_eq!(judged.rule_changes, RuleChanges::Unread);
    assert!(!judged.refuses);
}

/// With two merge bases, a rule change is listed where either gives it, so that a rule that one side of a criss-cross declares is not lost to the other.
///
/// Scenario: a criss-cross whose merge bases are `c2` and `c3`: `c2`'s root declares the forbid held alone, `c3`'s the forbid held and the forbid `spare`; the head's lowers the forbid to `report` and declares no `spare`.
///
/// Expected behavior:
/// - `removed` of `spare`, at `c3`'s line 10, though the first tree, `c2`, does not declare it;
/// - `changed` of the forbid's `mode`, at line 3.
#[test]
fn with_two_merge_bases_a_rule_change_is_listed_where_either_gives_it() {
    let (first, second, own) = ("# c2\n", "# c3\n", "# head\n");
    let (_, spare) = forbid();
    let spare = Table {
        line: 10,
        entries: spare
            .entries
            .into_iter()
            .map(|entry| match entry.key.as_str() {
                "id" => text("id", 11, "spare"),
                _ => entry,
            })
            .collect(),
    };
    let projects = MemoryProjects::new()
        .with_document(first.as_bytes(), &[], Ok(Some(declaring(vec![forbid()]))))
        .with_document(
            second.as_bytes(),
            &[],
            Ok(Some(declaring(vec![forbid(), ("forbid", spare)]))),
        )
        .with_document(
            own.as_bytes(),
            &[],
            Ok(Some(declaring(vec![("forbid", moded("report"))]))),
        );
    let files = |own| [domain(&BASE), vec![("ordy.toml", own)]].concat();
    let head = [domain(&HEAD), vec![("ordy.toml", own)]].concat();
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &domain(&BASE)))
        .with_parents("c2", commit("c2", &files(first)), &["c1"])
        .with_parents("c3", commit("c3", &files(second)), &["c1"])
        .with_parents("c4", commit("c4", &head), &["c2", "c3"])
        .with_parents("c5", commit("c5", &head), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");

    let judged = judged(&engine(&head, history, projects)).unwrap();

    assert_eq!(judged.base.commits, ["c2", "c3"]);
    let file = "ordy.toml".to_owned();
    assert_eq!(
        listed(&judged),
        [
            ("removed", "spare".to_owned(), None, file.clone(), 10),
            ("changed", RULE.to_owned(), Some("mode".to_owned()), file, 3),
        ]
    );
}
