// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs compared by hand: what the head pays, each new breach's cause read on the base through the alignment of graphs of other files and, for a forbid with `direct = true`, on the edges by which a file names another within the rule's point, and a breach of an external package that a namespace package renames (7.6, 7.8 and 7.10 of `docs/spec/rules.md`).

use graph::{
    Alignment, Base, Builder, Certainty, Followed, Graph, Head, Hop, Kind, Loads, Point, Selector,
    Snapshot,
};

use super::{State, compare};
use crate::judge::judge_all;
use crate::rule::{Forbids, Form, Grain, Rule, Subject, Universe};

/// The label of an import statement.
const STATEMENT: &str = "import statement";

/// Returns a graph of the source files `paths`, with the edges `edges`, each
/// from a path to a path with its certainty, at import by an import
/// statement, and the edges into external packages `entering`, each from a
/// path into a package at import, the first part of a dotted name a
/// package with no file of the codebase.
fn frozen(
    paths: &[&str],
    edges: &[(&str, &str, Certainty)],
    entering: &[(&str, &str)],
) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty) in edges {
        builder.edge(from, to, *certainty, Loads::AtImport, STATEMENT, None);
    }
    for (from, package) in entering {
        if let Some((namespace, _)) = package.split_once('.') {
            builder.package(namespace);
        }
        builder.external(from, package, Loads::AtImport, None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns a forbid named `id`, of the files that `from` names to what
/// `to` names, following every edge.
fn forbid(id: &str, from: &str, to: &str) -> Rule {
    Rule {
        id: id.to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::read(from, "").unwrap(),
                grain: Grain::Files,
            },
            to: Selector::read(to, "").unwrap(),
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::Mentioned),
        universe: Universe::Sources,
    }
}

/// For each breach of a head, what it reaches, its certainty, its state and
/// its cause; and for each paid breach, what it reaches and its certainty.
type Told = (
    Vec<(String, Certainty, State, Vec<String>)>,
    Vec<(String, Certainty)>,
);

/// Returns, for each breach of the head under the one rule of `rules`
/// compared, what it reaches, its certainty, its state and its cause by the
/// paths and names of each hop; and for each paid breach, what it reaches
/// and its certainty: the base `old` and the head `new`, judged and
/// compared.
fn told(old: &Snapshot, new: &Snapshot, rules: &[Rule]) -> Told {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let (on_base, on_head) = (judge_all(&base, rules), judge_all(&head, rules));
    let compared = compare(&Alignment::of(base, head), rules, &on_base, &on_head);
    let one = compared.into_iter().next().unwrap().unwrap();
    let hop = |hop: &Hop<Head>| {
        let to = match hop {
            Hop::File(edge) => head.path(edge.to),
            Hop::External(edge) => head.external_name(edge.package),
            Hop::Missing(missing) => head.written(*missing),
        };
        format!(
            "{} > {}",
            head.path(hop.from()).unwrap(),
            to.unwrap_or_default()
        )
    };
    (
        one.head
            .iter()
            .map(|stated| {
                (
                    stated.breach.identity.fingerprint()[1].to_owned(),
                    stated.breach.certainty,
                    stated.state,
                    stated.cause.iter().map(hop).collect(),
                )
            })
            .collect(),
        one.paid
            .iter()
            .map(|breach| {
                (
                    breach.identity.fingerprint()[1].to_owned(),
                    breach.certainty,
                )
            })
            .collect(),
    )
}

/// A base's breach is paid where the head has none of its identity on the same reading, and a breach certain on the base and possible on the head is paid as certain and owed as possible.
///
/// Scenario: a forbid of `web/page.py` to `store/db.py`, `store/rows.py` and `store/cache.py`. The base has certain edges from the page to `web/hub.py` and from the hub to `store/db.py` and `store/rows.py`, and a possible edge from the hub to `store/cache.py`. The head drops the hub's edge to `store/db.py`, makes its edge to `store/rows.py` possible, and drops its edge to `store/cache.py`.
///
/// Expected behavior:
/// - the head's one breach, of `store/rows.py`, is possible and owed, with no cause;
/// - the base's breaches of `store/db.py` and `store/rows.py` are paid as certain, and that of `store/cache.py` as possible, in the order of the base's judgment.
#[test]
fn a_base_s_breach_is_paid_where_the_head_has_none_of_its_identity_on_the_same_reading() {
    let paths = [
        "store/cache.py",
        "store/db.py",
        "store/rows.py",
        "web/hub.py",
        "web/page.py",
    ];
    let old = frozen(
        &paths,
        &[
            ("web/page.py", "web/hub.py", Certainty::Certain),
            ("web/hub.py", "store/db.py", Certainty::Certain),
            ("web/hub.py", "store/rows.py", Certainty::Certain),
            ("web/hub.py", "store/cache.py", Certainty::Possible),
        ],
        &[],
    );
    let new = frozen(
        &paths,
        &[
            ("web/page.py", "web/hub.py", Certainty::Certain),
            ("web/hub.py", "store/rows.py", Certainty::Possible),
        ],
        &[],
    );
    let rules = [forbid(
        "pages-load-no-store",
        "//web/page.py",
        "//store/db.py union //store/rows.py union //store/cache.py",
    )];

    let (stated, paid) = told(&old, &new, &rules);

    assert_eq!(
        stated,
        [(
            "store/rows.py".to_owned(),
            Certainty::Possible,
            State::Owed,
            Vec::new()
        )]
    );
    assert_eq!(
        paid,
        [
            ("store/cache.py".to_owned(), Certainty::Possible),
            ("store/db.py".to_owned(), Certainty::Certain),
            ("store/rows.py".to_owned(), Certainty::Certain),
        ]
    );
}

/// The cause of a new breach is each hop of its proof that the base does not hold on the reading that found it, read through the alignment of two graphs of other files.
///
/// Scenario: a forbid of `web/page.py` to `store/db.py`. The base has a certain edge from the page to `web/hub.py` and a possible one from the hub to `web/util.py`, and no file `web/new.py`. The head adds `web/new.py`, makes the hub's edge to `web/util.py` certain, and adds certain edges from `web/util.py` to `web/new.py` and from it to `store/db.py`; the base, at places other than the head's, aligns with it by path.
///
/// Expected behavior:
/// - the head's one breach is certain and new;
/// - its cause is the hub's edge to `web/util.py`, possible alone on the base, then the two edges through `web/new.py`, in the chain's order; the page's edge to the hub, which the base holds, is not in it.
#[test]
fn the_cause_of_a_new_breach_is_each_hop_that_the_base_does_not_hold_through_the_alignment() {
    let old = frozen(
        &["store/db.py", "web/hub.py", "web/page.py", "web/util.py"],
        &[
            ("web/page.py", "web/hub.py", Certainty::Certain),
            ("web/hub.py", "web/util.py", Certainty::Possible),
        ],
        &[],
    );
    let new = frozen(
        &[
            "store/db.py",
            "web/hub.py",
            "web/new.py",
            "web/page.py",
            "web/util.py",
        ],
        &[
            ("web/page.py", "web/hub.py", Certainty::Certain),
            ("web/hub.py", "web/util.py", Certainty::Certain),
            ("web/util.py", "web/new.py", Certainty::Certain),
            ("web/new.py", "store/db.py", Certainty::Certain),
        ],
        &[],
    );
    let rules = [forbid(
        "pages-load-no-store",
        "//web/page.py",
        "//store/db.py",
    )];

    let (stated, paid) = told(&old, &new, &rules);

    assert_eq!(
        stated,
        [(
            "store/db.py".to_owned(),
            Certainty::Certain,
            State::New,
            vec![
                "web/hub.py > web/util.py".to_owned(),
                "web/util.py > web/new.py".to_owned(),
                "web/new.py > store/db.py".to_owned(),
            ]
        )]
    );
    assert_eq!(paid, []);
}

/// A breach of an external package keeps its identity where the head names the package by a longer name, its codebase having gained a namespace package; a breach of a package that the base did not reach is new, its cause the edge into it.
///
/// Scenario: a forbid of `app.py` to `ext:google` and `ext:httpx`. The base's `app.py` names `google`; the head's names `google.cloud`, as a head whose codebase holds a namespace package `google`, and `httpx`.
///
/// Expected behavior:
/// - the head's breach of `google.cloud` is owed, with no cause, the base's breach of `google` not paid;
/// - its breach of `httpx` is new, its cause the edge from `app.py` into `httpx`.
#[test]
fn a_breach_of_a_package_that_a_namespace_package_renames_keeps_its_identity() {
    let old = frozen(&["app.py"], &[], &[("app.py", "google")]);
    let new = frozen(
        &["app.py"],
        &[],
        &[("app.py", "google.cloud"), ("app.py", "httpx")],
    );
    let rules = [forbid(
        "app-stays-local",
        "//app.py",
        "ext:google union ext:httpx",
    )];

    let (stated, paid) = told(&old, &new, &rules);

    assert_eq!(
        stated,
        [
            (
                "google.cloud".to_owned(),
                Certainty::Certain,
                State::Owed,
                Vec::new()
            ),
            (
                "httpx".to_owned(),
                Certainty::Certain,
                State::New,
                vec!["app.py > httpx".to_owned()]
            ),
        ]
    );
    assert_eq!(paid, []);
}

/// A forbid with `direct = true` holds a hop on the base only by an edge by which the first file names the second up to its point, so an edge known by its parent package holds none.
///
/// Scenario: a forbid with `direct = true` of `m.py` to `r.py`, following every edge. The base's certain edge `m.py` to `r.py` is known by a parent package; the head's is known by an import statement.
///
/// Expected behavior:
/// - the head's one breach, of `r.py`, is certain and new, and the base pays nothing;
/// - its cause is `m.py` to `r.py`: the base's edge, which the rule follows but by which `m.py` names nothing, does not hold it.
#[test]
fn a_hop_of_a_direct_forbid_is_held_only_by_an_edge_by_which_the_file_names_the_other() {
    let by = |mechanism: &str| {
        let mut builder = Builder::default();
        builder.file("m.py", Kind::Source);
        builder.file("r.py", Kind::Source);
        builder.edge(
            "m.py",
            "r.py",
            Certainty::Certain,
            Loads::AtImport,
            mechanism,
            None,
        );
        Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
    };
    let (old, new) = (by("parent package"), by(STATEMENT));
    let mut rule = forbid("models-name-no-registry", "//m.py", "//r.py");
    if let Form::Forbid { forbids, .. } = &mut rule.form {
        *forbids = Forbids::Naming;
    }

    let (stated, paid) = told(&old, &new, &[rule]);

    assert_eq!(
        stated,
        [(
            "r.py".to_owned(),
            Certainty::Certain,
            State::New,
            vec!["m.py > r.py".to_owned()]
        )]
    );
    assert_eq!(paid, []);
}

/// A forbid with `direct = true` holds a hop on the base only by an edge by which the first file names the second within the rule's point, so a naming edge past the point holds none, and neither does an edge at import known by a parent package (tree G).
///
/// Scenario: a forbid with `direct = true` of `m.py` to `r.py`, following the edges at import. The base has two certain edges from `m.py` to `r.py`: one known by an import statement whose target loads later, past the rule's point, and one at import known by a parent package. The head's certain edge from `m.py` to `r.py` is known by an import statement at import.
///
/// Expected behavior:
/// - the base has no breach, and the head's one breach, of `r.py`, is certain and new, the base paying nothing;
/// - its cause is `m.py` to `r.py`: neither base edge holds it, the one past the point and the one by which `m.py` names nothing.
#[test]
fn a_hop_of_a_direct_forbid_is_held_only_by_a_naming_edge_within_the_rule_s_point() {
    let mut builder = Builder::default();
    builder.file("m.py", Kind::Source);
    builder.file("r.py", Kind::Source);
    let mut edge = |loads: Loads, mechanism: &str| {
        builder.edge("m.py", "r.py", Certainty::Certain, loads, mechanism, None);
    };
    edge(Loads::Later, STATEMENT);
    edge(Loads::AtImport, "parent package");
    let old = Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap();
    let new = frozen(
        &["m.py", "r.py"],
        &[("m.py", "r.py", Certainty::Certain)],
        &[],
    );
    let mut rule = forbid("models-name-no-registry", "//m.py", "//r.py");
    rule.followed = Followed::up_to(Point::AtImport);
    if let Form::Forbid { forbids, .. } = &mut rule.form {
        *forbids = Forbids::Naming;
    }

    let (stated, paid) = told(&old, &new, &[rule]);

    assert_eq!(
        stated,
        [(
            "r.py".to_owned(),
            Certainty::Certain,
            State::New,
            vec!["m.py > r.py".to_owned()]
        )]
    );
    assert_eq!(paid, []);
}
