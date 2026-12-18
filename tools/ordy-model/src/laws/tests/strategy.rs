// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategies give the cases the laws exist for, in the shares that their docs state, counted by sign and never by shape; `judged.rs` holds the rules that a law draws, and `moving.rs` what a move of a head's files carries.

use std::ops::Range;

use crate::graph::{Certainty, Graph, IMPORT_STATEMENT, Loads};
use crate::laws::{Mix, Random, graph, rule};
use crate::rules::{Forbids, Form, Grain, Rule, Side, Sign, Universe};
use crate::selector::Selector;

use super::plants::rule_with_the_member_at_a_positive_place;

mod judged;
mod moving;

/// The seed ranges that the tests of the laws run over.
const RANGES: [Range<u64>; 3] = [0..300, 0..1000, 0..2000];

/// Returns whether `selector`, standing at `sign`, names `self` or
/// `siblings(self)` at a negative place after every flip.
fn names_a_member_at_a_negative_place(selector: &Selector, sign: Sign) -> bool {
    match selector {
        Selector::Member | Selector::Siblings => sign == Sign::Negative,
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_) => false,
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            names_a_member_at_a_negative_place(one, sign)
                || names_a_member_at_a_negative_place(other, sign)
        }
        Selector::Difference(one, other) => {
            names_a_member_at_a_negative_place(one, sign)
                || names_a_member_at_a_negative_place(other, sign.flipped())
        }
        Selector::Reach(set, _)
        | Selector::Dependents(set, _)
        | Selector::Imports(set, _)
        | Selector::Importers(set, _)
        | Selector::Units(set)
        | Selector::Files(set) => names_a_member_at_a_negative_place(set, sign),
    }
}

/// Returns whether `selector` reads the graph anywhere.
fn reads_the_graph(selector: &Selector) -> bool {
    match selector {
        Selector::Member
        | Selector::Siblings
        | Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_) => false,
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => reads_the_graph(one) || reads_the_graph(other),
        Selector::Units(set) | Selector::Files(set) => reads_the_graph(set),
        Selector::Reach(..)
        | Selector::Dependents(..)
        | Selector::Imports(..)
        | Selector::Importers(..) => true,
    }
}

/// The form of a rule that names the member in hand at a negative place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placed {
    /// A forbid, in its second set.
    Forbid,
    /// A bound's upper side, in its count.
    Upper,
    /// A bound's lower side, in its count.
    Lower,
}

/// Returns the form of `rule` where it names the member in hand at a
/// negative place, of a subject at the grain of units that reads the graph:
/// where 4.7 of the rules page decides the answer; `None` elsewhere.
fn at_a_negative_place(rule: &Rule) -> Option<Placed> {
    let of_units = |subject: &crate::rules::Subject| {
        subject.grain == Grain::Units && reads_the_graph(&subject.set)
    };
    match &rule.form {
        Form::Forbid { subject, to, .. } => (of_units(subject)
            && names_a_member_at_a_negative_place(to, Sign::Positive))
        .then_some(Placed::Forbid),
        Form::Bound {
            subject: Some(subject),
            count,
            side: Side::Upper,
            ..
        } => (of_units(subject) && names_a_member_at_a_negative_place(count, Sign::Positive))
            .then_some(Placed::Upper),
        Form::Bound {
            subject: Some(subject),
            count,
            side: Side::Lower,
            ..
        } => (of_units(subject) && names_a_member_at_a_negative_place(count, Sign::Negative))
            .then_some(Placed::Lower),
        Form::Bound { subject: None, .. } | Form::Acyclic { .. } => None,
    }
}

/// What a strategy drew over a range of seeds.
#[derive(Clone, Copy, Debug, Default)]
struct Drawn {
    /// The rules drawn.
    rules: u64,
    /// The rules that name the member at a negative place.
    negative: u64,
    /// Of those, the forbids, the upper sides and the lower sides.
    by_form: [u64; 3],
    /// The subjects of the other rules.
    subjects: u64,
    /// The subjects of the other rules that reach or dependents reads whole.
    whole: u64,
    /// The edges drawn.
    edges: u64,
    /// The edges that are possible.
    possible: u64,
}

/// Returns what `drawn` gives over `seeds`, each rule on a graph of
/// `strategy::graph` with certain and possible edges.
fn counted(drawn: fn(&mut Random, &Graph) -> Rule, seeds: Range<u64>) -> Drawn {
    let mut count = Drawn::default();
    for seed in seeds {
        let mut random = Random::new(seed);
        let given = graph(&mut random, Mix::Mixed);
        let rule = drawn(&mut random, &given);
        count.rules += 1;
        if let Some(placed) = at_a_negative_place(&rule) {
            count.negative += 1;
            let at = match placed {
                Placed::Forbid => 0,
                Placed::Upper => 1,
                Placed::Lower => 2,
            };
            if let Some(form) = count.by_form.get_mut(at) {
                *form += 1;
            }
        } else if let Form::Forbid { subject, .. }
        | Form::Acyclic { subject, .. }
        | Form::Bound {
            subject: Some(subject),
            ..
        } = &rule.form
        {
            count.subjects += 1;
            count.whole += u64::from(matches!(
                subject.set,
                Selector::Reach(..) | Selector::Dependents(..)
            ));
        }
        count.possible += u64::try_from(
            given
                .edges()
                .iter()
                .filter(|edge| edge.certainty == Certainty::Possible)
                .count(),
        )
        .unwrap();
        count.edges += u64::try_from(given.edges().len()).unwrap();
    }
    count
}

/// The strategies put the member at a negative place, counted by its sign after every flip and in each of three forms, subjects that read the graph and possible edges in their stated shares at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph with certain and possible edges and a rule are drawn from `strategy::graph` and `strategy::rule`; a rule counts where it names `self` or `siblings(self)` at a negative place, after the flips of its differences and of a lower side, of a subject at the grain of units that reads the graph.
///
/// Expected behavior:
/// - at each range, between one in four and two in five rules name the member at a negative place, the once in three of `strategy::rule`;
/// - at each range, at least one rule in twenty names it in a forbid's second set, at least one in an upper side's count, and at least one in a lower side's, each about one in nine by `strategy::at_a_negative_place`;
/// - at each range, of the other rules' subjects, between 55 and 70 in a hundred are read whole by reach or dependents: once in two by `strategy::subject`, and otherwise where the selector drawn is a reach or dependents itself, two in nine;
/// - at each range, between 45 and 55 in a hundred edges are possible, the once in two of `Mix::Mixed`.
#[test]
fn the_strategies_put_the_member_at_a_negative_place_and_possible_edges_in_their_stated_shares() {
    let shares = RANGES.map(|seeds| counted(rule, seeds));

    for (seeds, drawn) in RANGES.iter().zip(shares) {
        assert!(
            (drawn.rules / 4..=drawn.rules * 2 / 5).contains(&drawn.negative),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            drawn.by_form.iter().all(|form| *form >= drawn.rules / 20),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.subjects * 55 / 100..=drawn.subjects * 70 / 100).contains(&drawn.whole),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.edges * 45 / 100..=drawn.edges * 55 / 100).contains(&drawn.possible),
            "{seeds:?}: {drawn:?}"
        );
    }
}

/// A strategy whose member stands at a positive place where its shape says negative is seen: the share counted by sign falls short.
///
/// Scenario: over the seeds 0 to 1999, rules are drawn from the planted strategy that turns each rule with the member at a negative place into a lower side whose count is a set less the name, where the name stands at a positive place.
///
/// Expected behavior:
/// - fewer than one in four rules name the member at a negative place.
#[test]
fn a_member_at_a_positive_place_in_a_negative_shape_falls_short_of_the_share() {
    let drawn = counted(rule_with_the_member_at_a_positive_place, 0..2000);

    assert!(drawn.negative < drawn.rules / 4, "{drawn:?}");
}

/// What the strategies drew of a file's kind, of what files name and of what a rule judges, over a range of seeds.
#[derive(Clone, Copy, Debug, Default)]
struct Judged {
    /// The files drawn.
    files: u64,
    /// The test files.
    tests: u64,
    /// The edges drawn.
    edges: u64,
    /// The edges by an import statement, which files name.
    named: u64,
    /// The rules drawn.
    rules: u64,
    /// The rules that judge the tests too.
    with_tests: u64,
    /// The rules that name their universe.
    naming: u64,
    /// The forbids drawn.
    forbids: u64,
    /// The forbids with `direct = true`.
    direct: u64,
}

/// Returns what `strategy::graph` and `strategy::rule` draw over `seeds`.
fn judged(seeds: Range<u64>) -> Judged {
    let mut count = Judged::default();
    let wide = |number: usize| u64::try_from(number).unwrap();
    for seed in seeds {
        let mut random = Random::new(seed);
        let given = graph(&mut random, Mix::Mixed);
        let drawn = rule(&mut random, &given);
        count.files += wide(given.files().len());
        count.tests += wide(given.tests().len());
        count.edges += wide(given.edges().len());
        count.named += wide(
            given
                .edges()
                .iter()
                .filter(|edge| edge.mechanism == IMPORT_STATEMENT)
                .count(),
        );
        count.rules += 1;
        count.with_tests += u64::from(drawn.universe == Universe::WithTests);
        count.naming += u64::from(matches!(drawn.universe, Universe::Named(_)));
        if let Form::Forbid { forbids, .. } = drawn.form {
            count.forbids += 1;
            count.direct += u64::from(forbids == Forbids::Naming);
        }
    }
    count
}

/// The strategies draw test files, edges that files name, rules that judge the tests too, rules that name their universe and forbids with `direct = true` in their stated shares at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph with certain and possible edges and a rule are drawn from `strategy::graph` and `strategy::rule`, and their files, test files, edges, edges by an import statement, rules that judge the tests too, rules that name their universe, forbids and forbids with `direct = true` are counted.
///
/// Expected behavior:
/// - at each range, between 20 and 30 in a hundred files are test files, the once in four of `strategy::graph`;
/// - at each range, between 45 and 55 in a hundred edges are by an import statement, the once in two of `strategy::edge`;
/// - at each range, between one in four and two in five rules judge the tests too, the three in nine of `strategy::universe`;
/// - at each range, between 15 and 30 in a hundred rules name their universe, its two in nine;
/// - at each range, between one in five and one in two forbids say `direct = true`, the once in three of `strategy::rule` over the hundred or so forbids of the smallest range.
#[test]
fn the_strategies_draw_test_files_named_edges_universes_and_direct_forbids_in_their_shares() {
    let shares = RANGES.map(judged);

    for (seeds, drawn) in RANGES.iter().zip(shares) {
        assert!(
            (drawn.files * 20 / 100..=drawn.files * 30 / 100).contains(&drawn.tests),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.edges * 45 / 100..=drawn.edges * 55 / 100).contains(&drawn.named),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.rules / 4..=drawn.rules * 2 / 5).contains(&drawn.with_tests),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.rules * 15 / 100..=drawn.rules * 30 / 100).contains(&drawn.naming),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.forbids / 5..=drawn.forbids / 2).contains(&drawn.direct),
            "{seeds:?}: {drawn:?}"
        );
    }
}

/// The edges drawn, and those of them of each hop word.
#[derive(Clone, Copy, Debug, Default)]
struct Words {
    /// The edges drawn.
    edges: u64,
    /// Those that load at import.
    at_import: u64,
    /// Those that load later.
    later: u64,
    /// Those for types only.
    for_types: u64,
}

/// Returns the hop words that `strategy::graph` draws over `seeds`: those
/// of all its edges, then those of its edges by an import statement alone.
fn hop_words(seeds: Range<u64>) -> [Words; 2] {
    let mut count = [Words::default(); 2];
    for seed in seeds {
        let given = graph(&mut Random::new(seed), Mix::Mixed);
        for edge in given.edges() {
            let named = usize::from(edge.mechanism == IMPORT_STATEMENT);
            for words in count.iter_mut().take(1 + named) {
                words.edges += 1;
                match edge.loads {
                    Loads::AtImport => words.at_import += 1,
                    Loads::Later => words.later += 1,
                    Loads::ForTypes => words.for_types += 1,
                }
            }
        }
    }
    count
}

/// The strategies draw each of the three hop words in its stated share, of all the edges and of the edges by an import statement alike, at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph with certain and possible edges is drawn from `strategy::graph`, and its edges are counted by their hop word, at import, later and for types only: all of them, and then those by an import statement alone, which files name.
///
/// Expected behavior:
/// - at each range, of all the edges and of the edges by an import statement, between 45 and 55 in a hundred load at import, the once in two of `strategy::edge`;
/// - at each range, of both, between 20 and 30 in a hundred load later, its once in four;
/// - at each range, of both, between 20 and 30 in a hundred are for types only, its once in four.
#[test]
fn the_strategies_draw_each_hop_word_in_its_share_of_all_edges_and_of_those_by_an_import_statement()
{
    let shares = RANGES.map(hop_words);

    for (seeds, drawn) in RANGES.iter().zip(shares) {
        for words in drawn {
            assert!(
                (words.edges * 45 / 100..=words.edges * 55 / 100).contains(&words.at_import),
                "{seeds:?}: {words:?}"
            );
            assert!(
                (words.edges * 20 / 100..=words.edges * 30 / 100).contains(&words.later),
                "{seeds:?}: {words:?}"
            );
            assert!(
                (words.edges * 20 / 100..=words.edges * 30 / 100).contains(&words.for_types),
                "{seeds:?}: {words:?}"
            );
        }
    }
}

/// Returns, of `selector`, how many operators it holds, how many of them
/// are imports or importers, how many atoms, how many of them are kinds,
/// and how many of its imports and importers are given a point.
fn parts(selector: &Selector) -> [u64; 5] {
    let add = |one: [u64; 5], other: [u64; 5]| [0, 1, 2, 3, 4].map(|at| one[at] + other[at]);
    match selector {
        Selector::Kind(_) => [0, 0, 1, 1, 0],
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => [0, 0, 1, 0, 0],
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => add(add(parts(one), parts(other)), [1, 0, 0, 0, 0]),
        Selector::Reach(set, _)
        | Selector::Dependents(set, _)
        | Selector::Units(set)
        | Selector::Files(set) => add(parts(set), [1, 0, 0, 0, 0]),
        Selector::Imports(set, own) | Selector::Importers(set, own) => {
            add(parts(set), [1, 1, 0, 0, u64::from(own.is_some())])
        }
    }
}

/// The selectors draw imports and importers, and the kind atoms, in their stated shares at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph of `strategy::graph` and a selector of `strategy::selector` of depth 2, with no member in hand, are drawn, and the selector's operators and atoms are counted, with the imports and importers among the first, those of them given a point, and the kinds among the second.
///
/// Expected behavior:
/// - at each range, between 18 and 32 in a hundred operators are imports or importers, two of the eight choices of `strategy::selector`;
/// - at each range, between 14 and 26 in a hundred atoms are kinds, one of the five atoms drawn with no member in hand;
/// - at each range, between one in ten and two in five imports and importers are given a point, the once in four of `strategy::selector`.
#[test]
fn the_selectors_draw_imports_importers_and_kinds_in_their_shares() {
    let shares = RANGES.map(|seeds| {
        let mut count = [0; 5];
        for seed in seeds {
            let mut random = Random::new(seed);
            let given = graph(&mut random, Mix::Mixed);
            let drawn = crate::laws::selector(&mut random, &given, 2, crate::laws::Hand::Nothing);
            count = [0, 1, 2, 3, 4].map(|at| count[at] + parts(&drawn)[at]);
        }
        count
    });

    for (seeds, [operators, names, atoms, kinds, pointed]) in RANGES.iter().zip(shares) {
        assert!(
            (names / 10..=names * 2 / 5).contains(&pointed),
            "{seeds:?}: {names} imports or importers, {pointed} given a point"
        );
        assert!(
            (operators * 18 / 100..=operators * 32 / 100).contains(&names),
            "{seeds:?}: {operators} operators, {names} imports or importers"
        );
        assert!(
            (atoms * 14 / 100..=atoms * 26 / 100).contains(&kinds),
            "{seeds:?}: {atoms} atoms, {kinds} kinds"
        );
    }
}

/// The rewired graph changes the edges of test files alone, dropping and adding them in their stated shares.
///
/// Scenario: over the seeds 0 to 1999, a graph of `strategy::graph` and the graph that `strategy::rewired` makes of it, given its test files, are drawn; their edges that touch no test file are compared, and the edges that touch one are counted: those of the graph, those of them kept, the pairs of distinct files of which one is a test file, and the edges added.
///
/// Expected behavior:
/// - the edges that touch no test file are the same on the two graphs, in the order given;
/// - between 40 and 60 in a hundred edges that touch a test file are kept, the once in two of `strategy::rewired`;
/// - between 25 and 42 in a hundred pairs that touch a test file gain an edge, its once in three.
#[test]
fn the_rewired_graph_changes_the_edges_of_test_files_alone_in_their_shares() {
    let (mut untouched, mut touching, mut kept, mut pairs, mut added) = (true, 0_usize, 0, 0, 0);
    for seed in 0..2000 {
        let mut random = Random::new(seed);
        let given = graph(&mut random, Mix::Mixed);
        let tests = given.tests().iter().cloned().collect();
        let rewired = crate::laws::rewired(&mut random, &given, &tests);
        let test = |file: &str| given.tests().iter().any(|other| other == file);
        let touches = |edge: &&crate::graph::Edge| test(&edge.from) || test(&edge.to);
        let away = |graph: &Graph| {
            graph
                .edges()
                .iter()
                .filter(|edge| !touches(edge))
                .cloned()
                .collect::<Vec<_>>()
        };
        untouched &= away(&given) == away(&rewired);
        let before = given.edges().iter().filter(touches).count();
        let after = rewired.edges().iter().filter(touches).count();
        let still = given
            .edges()
            .iter()
            .filter(touches)
            .filter(|edge| rewired.edges().contains(edge))
            .count();
        touching += before;
        kept += still;
        added += after - still;
        pairs += given
            .files()
            .iter()
            .flat_map(|from| given.files().iter().map(move |to| (from, to)))
            .filter(|(from, to)| from != to && (test(from) || test(to)))
            .count();
    }

    assert!(untouched);
    assert!(
        (touching * 40 / 100..=touching * 60 / 100).contains(&kept),
        "{kept} of {touching}"
    );
    assert!(
        (pairs * 25 / 100..=pairs * 42 / 100).contains(&added),
        "{added} of {pairs}"
    );
}
