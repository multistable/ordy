// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check asks of a head beside judging it, through one atoms of the head lent to all that ask: each rule held to its unit, each grant weighed, and what of each rule's declaration matches nothing, each as through atoms of its own (1.23, 13.12, 13.13 and 15.5 of `docs/spec/rules.md`).

use graph::{Atoms, BuildError, Builder, Certainty, Graph, Head, Kind, Loads, Means, Snapshot};
use model::declarations as drawn;
use model::laws::{
    Hand, Mix, Random, graph as drawn_graph, nested, rule as drawn_rule, selector as drawn_selector,
};
use ordy_declarations::{Granted, Grants, Within, weighed, within};
use rules::{Declaration, Place, Unmatched, declared};

use super::held::{declaration, selector};

/// The seeds of the test.
const SEEDS: std::ops::Range<u64> = 0..2000;

/// Returns `graph` given to a builder and frozen: its files of their kinds,
/// its edges, its units and its edges into external packages.
fn frozen(graph: &model::Graph) -> Result<Snapshot, BuildError> {
    let mut builder = Builder::default();
    for file in graph.files() {
        let kind = match graph.kind(file) {
            model::graph::Kind::Source => Kind::Source,
            model::graph::Kind::Test => Kind::Test,
        };
        builder.file(file, kind);
    }
    for edge in graph.edges() {
        let certainty = match edge.certainty {
            model::graph::Certainty::Certain => Certainty::Certain,
            model::graph::Certainty::Possible => Certainty::Possible,
        };
        let loads = loads(edge.loads);
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            loads,
            &edge.mechanism,
            None,
        );
    }
    for unit in graph.units() {
        let files: Vec<&str> = unit.files.iter().map(String::as_str).collect();
        builder.unit(&unit.name, &files);
    }
    for edge in graph.externals() {
        let entry = (loads(edge.loads), by(edge.means));
        builder.external_by(&edge.file, &edge.package, entry, None);
    }
    builder.freeze()
}

/// Returns `means` in the engine's words.
const fn by(means: model::graph::Means) -> Means {
    match means {
        model::graph::Means::Statement => Means::Statement,
        model::graph::Means::Declaration => Means::Declaration,
        model::graph::Means::Call => Means::Call,
    }
}

/// Returns `loads` in the engine's words.
const fn loads(loads: model::graph::Loads) -> Loads {
    match loads {
        model::graph::Loads::AtImport => Loads::AtImport,
        model::graph::Loads::Later => Loads::Later,
        model::graph::Loads::ForTypes => Loads::ForTypes,
    }
}

/// Returns one to four rules drawn on `graph`, as a configuration declares
/// them, each given the narrower of two universes of which the wider holds
/// the other, and each beside a rule alike, of its id with `-wide` after
/// it, given the wider; so that two universes share a part, as a named one
/// and its union with another do.
fn drawn_rules(random: &mut Random, graph: &model::Graph) -> Vec<Declaration> {
    let mut rules = Vec::new();
    for number in 0..=random.below(4) {
        let mut rule = drawn_rule(random, graph);
        let (narrow, wide) = nested(random, graph);
        rule.id = format!("rule-{number}");
        rule.universe = narrow;
        let mut wider = rule.clone();
        wider.id = format!("rule-{number}-wide");
        wider.universe = wide;
        for (rule, line) in [(rule, 2 * number), (wider, 2 * number + 1)] {
            rules.extend(declaration(&drawn::Declaration {
                rule,
                mode: drawn::Mode::Report,
                why: None,
                fix: None,
                line: u32::try_from(line + 1).ok(),
                file: None,
            }));
        }
    }
    rules
}

/// Returns each of `rules` as one that speaks for a unit of `graph`, drawn,
/// or for a unit that it lacks where it has none.
fn scoped(random: &mut Random, graph: &model::Graph, rules: &[Declaration]) -> Vec<Within> {
    let names: Vec<&str> = graph
        .units()
        .iter()
        .map(|unit| unit.name.as_str())
        .collect();
    rules
        .iter()
        .map(|rule| Within {
            rule: rule.rule.id.clone(),
            unit: random.pick(&names).copied().unwrap_or("absent").to_owned(),
            given: None,
        })
        .collect()
}

/// Returns a grant of each of `rules`, for a unit of `graph` drawn, from a
/// set drawn to another, each of depth one with no member in hand and
/// written by a text: of `publishes` with a `to` at an odd line, whether
/// it is used weighed, and of `reads` at an even one.
fn grants(random: &mut Random, graph: &model::Graph, rules: &[Declaration]) -> Vec<Granted> {
    let names: Vec<&str> = graph
        .units()
        .iter()
        .map(|unit| unit.name.as_str())
        .collect();
    let mut grants = Vec::new();
    for (rule, line) in rules.iter().zip(1_u32..) {
        let unit = random.pick(&names).copied().unwrap_or("absent").to_owned();
        let from = selector(&drawn_selector(random, graph, 1, Hand::Nothing));
        let to = selector(&drawn_selector(random, graph, 1, Hand::Nothing));
        let (Some(from), Some(to)) = (from, to) else {
            continue;
        };
        let entry = if line.is_multiple_of(2) {
            Grants::Reads(to.to_string())
        } else {
            Grants::PublishesTo(from.to_string())
        };
        grants.push(Granted {
            place: Place {
                file: "ordy.toml".to_owned(),
                line,
            },
            template: None,
            echoed: entry.text().to_owned(),
            entry,
            slot: 0,
            line,
            to_echoed: Some(to.to_string()),
            unit,
            rule: rule.rule.id.clone(),
            from,
            to,
        });
    }
    grants
}

/// Each rule held to its unit, each grant weighed and what of each rule's declaration matches nothing are, through one atoms of the head lent to all three in turn, what each is through atoms of its own.
///
/// Scenario: over the seeds 0 to 1999, a graph of `strategy::graph` is drawn and frozen, with one to four rules of `strategy::rule`, each given the narrower of two universes of `strategy::nested` and beside a rule alike given the wider; each rule speaks for a unit drawn and has a grant drawn. One atoms of the head is lent to the rules held to their units, then to the grants weighed, then to each rule's declaration, as a check asks them; and each is asked again through atoms of its own: the rules held and the grants weighed through one each, and each declaration through one of its own.
///
/// Expected behavior:
/// - the rules held to their units, the grants' findings and what of each declaration matches nothing are, through the lent atoms, what they are through atoms of their own;
/// - at least 200 rules match nothing in their narrower universe while the rule beside them does not in the wider, so that two universes that share a part are told apart;
/// - at least 1,000 rules are held to their units and 500 refused, and the grants have 200 findings at least.
#[test]
fn what_a_check_asks_of_a_head_through_its_lent_atoms_is_what_each_asks_through_its_own() {
    let (mut apart, mut narrowed, mut refused, mut told) = (0, 0, 0, 0);
    for seed in SEEDS {
        let mut random = Random::new(seed);
        let drawn = drawn_graph(&mut random, Mix::Mixed);
        let snapshot = frozen(&drawn).unwrap();
        let head: Graph<'_, Head> = Graph::of(&snapshot);
        let rules = drawn_rules(&mut random, &drawn);
        let scoped = scoped(&mut random, &drawn, &rules);
        let grants = grants(&mut random, &drawn, &rules);
        let lent = Atoms::of(&head);

        let scope = within(&lent, &scoped, &rules);
        let found = weighed(&lent, &grants, &rules);
        let unmatched: Vec<_> = rules.iter().map(|it| declared(&it.rule, &lent)).collect();

        assert_eq!(
            scope,
            within(&Atoms::of(&head), &scoped, &rules),
            "seed {seed}"
        );
        assert_eq!(
            found,
            weighed(&Atoms::of(&head), &grants, &rules),
            "seed {seed}"
        );
        let own = rules.iter().map(|it| declared(&it.rule, &Atoms::of(&head)));
        assert_eq!(unmatched, own.collect::<Vec<_>>(), "seed {seed}");
        let none = |at: usize| {
            unmatched
                .get(at)
                .is_some_and(|it| it.as_ref().is_ok_and(|it| it.contains(&Unmatched::Rule)))
        };
        let beside = |at: usize, wider: &Declaration| {
            let before = at.checked_sub(1).and_then(|at| rules.get(at));
            before.is_some_and(|it| format!("{}-wide", it.rule.id) == wider.rule.id)
        };
        apart += rules
            .iter()
            .enumerate()
            .filter(|(at, it)| beside(*at, it) && none(*at - 1) && !none(*at))
            .count();
        narrowed += scope.narrowed.len();
        refused += scope.refused.len();
        told += found.len();
    }
    assert!(apart >= 200, "{apart}");
    assert!(narrowed >= 1000 && refused >= 500, "{narrowed}, {refused}");
    assert!(told >= 200, "{told}");
}
