// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unresolved calls that a check leaves unchecked: each once, in the files that the subject of a rule judged loads on its view, whatever its verdict, where the rule follows a way that such a call may take (4.7 of `docs/spec/check.md`).

use declarations::{Entry, Table};

use super::super::judged;
use super::super::units::texts;
use super::{asked, declaring, rule, set, text};
use crate::calls::UnresolvedCalls;
use crate::check::Verdict;

/// A tree whose `domain/order.py` imports `shared/loader.py`, which loads
/// a module by a name that a function is given; whose `app/place.py`
/// imports `vendor/client.py` and loads two modules by names that it reads;
/// and whose test and `tools/run.py`, which nothing imports, load one so.
const TREE: [(&str, &str); 11] = [
    ("domain/__init__.py", ""),
    ("domain/order.py", "import shared.loader\n"),
    ("shared/__init__.py", ""),
    ("shared/loader.py", "def load(n):\n    __import__(n)\n"),
    ("app/__init__.py", ""),
    (
        "app/place.py",
        "import vendor.client\n__import__(x)\n__import__(y)\n",
    ),
    ("vendor/__init__.py", ""),
    ("vendor/client.py", "x = 1\n"),
    ("tests/__init__.py", ""),
    ("tests/test_a.py", "import domain.order\n__import__(x)\n"),
    ("tools/run.py", "__import__(x)\n"),
];

/// Returns a forbid declared at `line`, of `from` reaching `to`, with `more`.
fn forbid(
    line: u32,
    (id, from, to): (&str, &str, &str),
    more: Vec<Entry>,
) -> (&'static str, Table) {
    let sets = vec![
        text("id", line + 1, id),
        text("from", line + 2, from),
        text("to", line + 3, to),
    ];
    rule("forbid", line, [sets, more].concat())
}

/// Returns what the check of `tree`, its own base, leaves unchecked under
/// `rules`, with the verdict of each rule, in the order of their ids.
fn unchecked(
    tree: &[(&'static str, &'static str)],
    rules: Vec<(&'static str, Table)>,
) -> (UnresolvedCalls, Vec<Option<Verdict>>) {
    let judged = judged(&asked((tree, tree), declaring(rules))).unwrap();
    let verdicts = judged.rules.iter().map(|rule| rule.verdict).collect();
    (judged.unresolved, verdicts)
}

/// Returns `calls` in `files`.
const fn counted(calls: usize, files: usize) -> UnresolvedCalls {
    UnresolvedCalls { calls, files }
}

/// A kept rule counts each call in the files that its subject loads, unless it judges import statements alone.
///
/// Scenario: on [`TREE`], `domain` may not reach `vendor`, which it does not: following every way; import statements alone; with `direct = true`; import statements and strings; and up to `at-import`. `shared` may not reach `vendor` either, following `discovery` alone, and then `child program` alone. Then the default rules alone.
///
/// Expected behavior:
/// - every way, strings, and `at-import`, though the call stands in a function's body, leave unchecked the 1 call of `shared/loader.py`, which `domain/order.py` loads, and none of `app`, `tools` or the test;
/// - of `shared`, `discovery` alone and `child program` alone leave its own 1 call;
/// - import statements alone, `direct = true` and the default rules leave none.
#[test]
fn a_kept_rule_counts_the_calls_that_its_subject_loads_unless_it_judges_import_statements_alone() {
    let of = |from, more| unchecked(&TREE, vec![forbid(3, ("pure", from, "vendor"), more)]);
    let one = |more| of("domain", more);
    let mechanisms = |ways: &[&str]| vec![texts("mechanisms", 7, ways)];

    assert_eq!(
        one(Vec::new()),
        (counted(1, 1), vec![Some(Verdict::Kept); 3])
    );
    assert_eq!(one(mechanisms(&["import statement"])).0, counted(0, 0));
    assert_eq!(one(vec![set("direct", 7)]).0, counted(0, 0));
    assert_eq!(
        one(mechanisms(&["import statement", "string"])).0,
        counted(1, 1)
    );
    assert_eq!(of("shared", mechanisms(&["discovery"])).0, counted(1, 1));
    assert_eq!(
        of("shared", mechanisms(&["child program"])).0,
        counted(1, 1)
    );
    assert_eq!(one(vec![text("when", 7, "at-import")]).0, counted(1, 1));
    assert_eq!(unchecked(&TREE, Vec::new()).0, counted(0, 0));
}

/// A broken rule counts its calls as a kept one does, each call once: a rule broken by its owed breaches alone passes.
///
/// Scenario: on [`TREE`], `app` may not reach `vendor`, which it does; `domain` may not reach `vendor`, nor `app`, which it does not.
///
/// Expected behavior:
/// - the rule of `app` is broken, and the two of `domain` kept;
/// - the check leaves unchecked the 2 calls of `app/place.py` and the 1 of `shared/loader.py`, once though both rules of `domain` reach it: 3 calls in 2 files.
#[test]
fn a_broken_rule_counts_its_calls_too_each_once() {
    let rules = vec![
        forbid(3, ("app-pure", "app", "vendor"), Vec::new()),
        forbid(7, ("domain-no-app", "domain", "app"), Vec::new()),
        forbid(11, ("domain-pure", "domain", "vendor"), Vec::new()),
    ];

    let (unresolved, verdicts) = unchecked(&TREE, rules);

    let first = [Verdict::Broken, Verdict::Kept, Verdict::Kept].map(Some);
    assert_eq!(verdicts[..3], first);
    assert_eq!(unresolved, counted(3, 2));
}

/// A call where no route of the rule goes on is not counted, one in a test is where the rule judges tests and not where its universe is the source files, and one that a declaration settles counts nowhere.
///
/// Scenario: on [`TREE`], `domain`, then `shared`, may not reach `vendor` avoiding `shared`; `tests` may not reach `vendor`, judging the tests; on [`TREE`] with `domain/test_order.py`, which calls one so, `domain` may not reach `vendor`; and, on [`TREE`] with the call of `shared/loader.py` settled by `# ordy: loads()`, `domain` may not reach `vendor`.
///
/// Expected behavior:
/// - of `domain` avoiding `shared`, and with the call settled, the check leaves none unchecked; of `shared` avoiding itself, a route from which goes on, it leaves its call;
/// - of `tests`, it leaves the call of the test and that of `shared/loader.py`, which the test loads through `domain/order.py`, 2 calls in 2 files;
/// - of `domain` with its test, only the call of `shared/loader.py`.
#[test]
fn a_call_that_no_route_of_the_rule_goes_on_from_or_that_is_settled_is_not_counted() {
    let avoiding = |from| {
        forbid(
            3,
            ("pure", from, "vendor"),
            vec![text("avoiding", 7, "shared")],
        )
    };
    let tests = forbid(3, ("tests-pure", "tests", "vendor"), vec![set("tests", 7)]);
    let mut settled = TREE;
    settled[3].1 = "def load(n):\n    __import__(n)  # ordy: loads()\n";
    let pure = || forbid(3, ("pure", "domain", "vendor"), Vec::new());
    let tested = [&TREE[..], &[("domain/test_order.py", "__import__(x)\n")]].concat();

    assert_eq!(unchecked(&TREE, vec![avoiding("domain")]).0, counted(0, 0));
    assert_eq!(unchecked(&TREE, vec![avoiding("shared")]).0, counted(1, 1));
    assert_eq!(unchecked(&TREE, vec![tests]).0, counted(2, 2));
    assert_eq!(unchecked(&tested, vec![pure()]).0, counted(1, 1));
    assert_eq!(unchecked(&settled, vec![pure()]).0, counted(0, 0));
}
