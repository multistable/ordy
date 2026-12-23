// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule judged with a cut, against 1.35 and 1.36 of `docs/spec/rules.md`.

use std::collections::BTreeSet;

use crate::graph::Certainty::Certain;
use crate::graph::{EVERY, External, Followed, Graph, Loads, Means};
use crate::rules::{Cut, Forbids, Form, Identity, Rule, Universe, Verdict, judge, judge_without};
use crate::selector::{Node, Selector};

use super::given::{graph, of_files};

/// Returns the graph of the files `a`, `b` and `c`: `a` loads `b` and `c`,
/// `b` loads `c` and `c` loads `a`, certainly; and `b` names the package
/// `httpx`.
fn written() -> Graph {
    graph(
        &["a", "b", "c"],
        &[
            ("a", "b", Certain),
            ("a", "c", Certain),
            ("b", "c", Certain),
            ("c", "a", Certain),
        ],
        &[],
    )
    .with_externals(vec![External {
        file: "b".to_owned(),
        package: "httpx".to_owned(),
        loads: Loads::AtImport,
        means: Means::Statement,
    }])
    .unwrap()
}

/// Returns the rule `pure` of `form`, following every edge.
fn rule(form: Form) -> Rule {
    Rule {
        id: "pure".to_owned(),
        form,
        followed: Followed::up_to(EVERY.up_to),
        universe: Universe::Sources,
    }
}

/// Returns the forbid of the files `subject` to `to`, saying `forbids`.
fn forbid(subject: &[&str], to: Selector, forbids: Forbids) -> Rule {
    rule(Form::Forbid {
        subject: of_files(subject),
        to,
        forbids,
        avoiding: None,
        granted: Vec::new(),
    })
}

/// Returns the cut of the edges between the pairs of files `files` and
/// into the pairs of a file and a package `packages`.
fn cut(files: &[(&str, &str)], packages: &[(&str, &str)]) -> Cut {
    let pairs = |pairs: &[(&str, &str)]| -> BTreeSet<(String, String)> {
        pairs
            .iter()
            .map(|(from, to)| ((*from).to_owned(), (*to).to_owned()))
            .collect()
    };
    Cut {
        files: pairs(files),
        packages: pairs(packages),
        missing: BTreeSet::new(),
    }
}

/// A rule judged with a cut follows no edge of it, between two files or into a package, by a route or by a name.
///
/// Scenario: on the graph written by hand, `a` is forbidden to reach `c` with the edge from `a` to `c` cut, and then with it and the edge from `b` to `c`; to reach `ext:httpx` and to name `c`, each with its one edge cut; and the files `a` and `c` are acyclic with the edge from `c` to `a` cut.
///
/// Expected behavior:
/// - with one edge cut, `a` still reaches `c` through `b`, and the forbid is broken; with both, it is kept;
/// - the forbid of the package, the forbid that names `c` and the acyclic rule are each kept, and each is broken without its cut.
#[test]
fn a_rule_judged_with_a_cut_follows_none_of_its_edges() {
    let graph = written();
    let to_c = forbid(&["a"], Selector::paths(&["c"]), Forbids::Reaching);
    let httpx = forbid(&["a"], Selector::external("httpx"), Forbids::Reaching);
    let naming = forbid(&["a"], Selector::paths(&["c"]), Forbids::Naming);
    let acyclic = rule(Form::Acyclic {
        subject: of_files(&["a", "c"]),
        avoiding: None,
    });
    let cut_judged = |rule: &Rule, cut: &Cut| judge_without(rule, &graph, cut).unwrap().verdict;
    let uncut = |rule: &Rule| judge(rule, &graph).unwrap().verdict;

    let one = cut_judged(&to_c, &cut(&[("a", "c")], &[]));
    let both = cut_judged(&to_c, &cut(&[("a", "c"), ("b", "c")], &[]));
    let alone = [
        cut_judged(&httpx, &cut(&[], &[("b", "httpx")])),
        cut_judged(&naming, &cut(&[("a", "c")], &[])),
        cut_judged(&acyclic, &cut(&[("c", "a")], &[])),
    ];
    let without = [uncut(&httpx), uncut(&naming), uncut(&acyclic)];

    assert_eq!([one, both], [Verdict::Broken, Verdict::Kept]);
    assert_eq!(alone, [Verdict::Kept; 3]);
    assert_eq!(without, [Verdict::Broken; 3]);
}

/// A cut leaves a rule's sets as they are: a reach in the second set still follows the cut edge, and only the rule's routes do not.
///
/// Scenario: on the graph written by hand, `b` is forbidden to reach the reach of `c`, which holds `c`, `a`, `b` and `httpx`, with the edge from `c` to `a` cut.
///
/// Expected behavior:
/// - the forbid is broken by `b` with `b` itself, with `c` and with `httpx`, and not with `a`, which the second set holds by the cut edge and no route of the rule reaches.
#[test]
fn a_cut_leaves_the_rule_s_sets_as_they_are() {
    let graph = written();
    let rule = forbid(
        &["b"],
        Selector::reach(Selector::paths(&["c"])),
        Forbids::Reaching,
    );

    let judged = judge_without(&rule, &graph, &cut(&[("c", "a")], &[])).unwrap();

    let reached: Vec<Node> = judged
        .breaches
        .into_iter()
        .filter_map(|breach| match breach.identity {
            Identity::Forbid { reached, .. } => Some(reached),
            Identity::Acyclic { .. } | Identity::Bound { .. } => None,
        })
        .collect();
    assert_eq!(
        reached,
        vec![
            Node::File("b".to_owned()),
            Node::File("c".to_owned()),
            Node::External("httpx".to_owned()),
        ]
    );
}
