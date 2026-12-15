// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check reads of a change, each rule's breaches counted and a breach built only where it is asked for, held equal to the whole comparison of the head with each graph of its base, which lists and builds every breach and which the laws hold to the reference model (section 7 of `docs/spec/rules.md`, 7.13 for several graphs).

use std::collections::BTreeMap;
use std::ops::Range;

use graph::{Alignment, Base, Certainty, Graph, Head, Hop, Unbound};
use model::laws::{self, Case, Mix, Outcome, Random, check};
use ordy_rules::{
    Breach, Built, Changes, Form, Grain, Handle, Identity, Judgment, Rule, Split, Standing, State,
    compare, defaults, judge_all,
};

use crate::components::{acyclic, tangled};
use crate::engine::{frozen, rule};

/// A breach of the head with its cause.
type Caused = (Breach<Head>, Vec<Hop<Head>>);

/// What the whole comparison of one rule says: its standing, each new
/// breach and each owed one with its cause, and the identity of each paid
/// one, each in the order of their fingerprints.
pub(crate) struct Whole {
    /// The standing.
    standing: Standing,
    /// The new breaches.
    pub(crate) new: Vec<Caused>,
    /// The owed breaches.
    pub(crate) owed: Vec<Caused>,
    /// The paid breaches.
    pub(crate) paid: Vec<Identity>,
}

/// What one graph of the base says of a breach: its state, and its cause.
type Against = (State, Vec<Hop<Head>>);

/// Returns how many of `breaches` are of each certainty.
fn counted(breaches: impl Iterator<Item = Certainty>) -> Split {
    let mut counted = Split::default();
    for certainty in breaches {
        match certainty {
            Certainty::Certain => counted.certain += 1,
            Certainty::Possible => counted.possible += 1,
        }
    }
    counted
}

/// Returns what comparing `head` with the base of each of `aligned`, every
/// breach listed and built, says of `rule`: a breach is owed where some
/// graph of the base owes it, the cause of a new one is each hop that is
/// in its cause against every one, and a paid one is certain where some
/// graph holds it as certain (7.13).
pub(crate) fn whole(
    head: &Graph<'_, Head>,
    aligned: &[Alignment<'_, '_>],
    rule: &Rule,
) -> Result<Whole, Unbound> {
    let asked = std::slice::from_ref(rule);
    let on_head = judge_all(head, asked);
    let on_bases: Vec<Vec<Result<Judgment<Base>, Unbound>>> = aligned
        .iter()
        .map(|aligned| judge_all(&aligned.base(), asked))
        .collect();
    let mut states: BTreeMap<Identity, Vec<Against>> = BTreeMap::new();
    let mut paid: BTreeMap<Identity, Certainty> = BTreeMap::new();
    for (aligned, on_base) in aligned.iter().zip(&on_bases) {
        for compared in compare(aligned, asked, on_base, &on_head) {
            let compared = compared?;
            for stated in compared.head {
                let of = states.entry(stated.breach.identity.clone()).or_default();
                of.push((stated.state, stated.cause));
            }
            for breach in compared.paid {
                let entry = paid.entry(breach.identity.clone());
                let certainty = entry.or_insert(breach.certainty);
                *certainty = (*certainty).min(breach.certainty);
            }
        }
    }
    let [Ok(judgment)] = on_head.as_slice() else {
        return Err(Unbound);
    };
    let mut breaches: Vec<&Breach<Head>> = judgment.breaches.iter().collect();
    breaches.sort_by_key(|breach| breach.identity.fingerprint());
    let (mut new, mut owed) = (Vec::new(), Vec::new());
    for breach in breaches {
        let against = states.remove(&breach.identity).unwrap_or_default();
        if against.iter().any(|(state, _)| *state == State::Owed) {
            owed.push((breach.clone(), Vec::new()));
            continue;
        }
        let mut causes = against.into_iter().map(|(_, cause)| cause);
        let first = causes.next().unwrap_or_default();
        let others: Vec<Vec<Hop<Head>>> = causes.collect();
        let in_each = |hop: &Hop<Head>| others.iter().all(|cause| cause.contains(hop));
        new.push((breach.clone(), first.into_iter().filter(in_each).collect()));
    }
    let standing = Standing {
        verdict: judgment.verdict,
        new: counted(new.iter().map(|(breach, _)| breach.certainty)),
        owed: counted(owed.iter().map(|(breach, _)| breach.certainty)),
        paid: counted(paid.values().copied()),
    };
    let mut paid: Vec<Identity> = paid.into_keys().collect();
    paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
    Ok(Whole {
        standing,
        new,
        owed,
        paid,
    })
}

/// Returns how many hops the proof of `breach` holds.
fn length(breach: &Breach<Head>) -> usize {
    match &breach.proof {
        ordy_rules::Proof::Chain(chain) => chain.hops.len(),
        ordy_rules::Proof::Hop(_) => 1,
        ordy_rules::Proof::Cycle { there, back } => there.hops.len() + back.hops.len(),
    }
}

/// Returns the breaches of `new`, of `rule`, that stand for the others, as the page
/// of `Changes::leads` says: of an acyclic rule of files with no set to
/// avoid, each one route of whose proof is
/// one import of its cause; of any other, taken the certain before the
/// possible, then the shorter proof before the longer, each whose cause
/// holds a hop that the cause of none taken before it holds; or, where none
/// is, the first; the certain ones before the possible.
fn leading(new: &[Caused], rule: &Rule) -> Vec<Caused> {
    let tangled = matches!(
        &rule.form,
        Form::Acyclic { subject, avoiding: None } if subject.grain == Grain::Files
    );
    let direct = |(breach, cause): &&Caused| {
        let alone = |hops: &[Hop<Head>]| matches!(hops, [hop] if cause.contains(hop));
        match &breach.proof {
            ordy_rules::Proof::Chain(chain) => alone(&chain.hops),
            ordy_rules::Proof::Hop(hop) => cause.contains(hop),
            ordy_rules::Proof::Cycle { there, back } => alone(&there.hops) || alone(&back.hops),
        }
    };
    let mut ordered: Vec<_> = new.iter().collect();
    ordered.sort_by_key(|(breach, _)| breach.certainty);
    let mut taken: Vec<&Caused> = Vec::new();
    if !tangled {
        let mut shortest = ordered.clone();
        shortest.sort_by_key(|(breach, _)| (breach.certainty, length(breach)));
        let mut held: Vec<Hop<Head>> = Vec::new();
        for caused in shortest {
            if caused.1.iter().any(|hop| !held.contains(hop)) {
                held.extend(caused.1.iter().copied());
                taken.push(caused);
            }
        }
    }
    let leads: Vec<_> = ordered
        .iter()
        .copied()
        .filter(|caused| {
            if tangled {
                direct(caused)
            } else {
                taken.contains(caused)
            }
        })
        .cloned()
        .collect();
    if leads.is_empty() {
        ordered.first().copied().cloned().into_iter().collect()
    } else {
        leads
    }
}

/// Returns each of `built` as its breach and its cause.
fn pairs(built: Vec<Built>) -> Vec<Caused> {
    let pairs = built.into_iter().map(|built| (built.breach, built.cause));
    pairs.collect()
}

/// Returns what differs between `changes` at the place `at`, of `rule`, and
/// `whole`; none where they say the same.
pub(crate) fn differs(
    changes: &Changes<'_>,
    (at, rule): (usize, &Rule),
    whole: &Whole,
) -> Option<String> {
    let every = usize::MAX;
    if changes.standing(at) != Some(whole.standing) {
        return Some(format!(
            "the standing {:?} is not {:?}",
            changes.standing(at),
            whole.standing
        ));
    }
    let owed = pairs(changes.built(&changes.owed(at, every)));
    if owed != whole.owed {
        return Some(format!("owed {owed:?} is not {:?}", whole.owed));
    }
    let paid = changes.paid(at, every);
    if paid != whole.paid {
        return Some(format!("paid {paid:?} is not {:?}", whole.paid));
    }
    let two = pairs(changes.built(&changes.owed(at, 2)));
    let first = changes.paid(at, 1);
    if !two.iter().eq(whole.owed.iter().take(2)) || !first.iter().eq(whole.paid.iter().take(1)) {
        return Some("the first owed ones, or the first paid one, are others".to_owned());
    }
    let leads = changes.leads(at);
    let new = leads.iter().all(|lead: &Handle| lead.state == State::New);
    let (built, leading) = (pairs(changes.built(leads)), leading(&whole.new, rule));
    (built != leading || !new).then(|| format!("the leads {built:?} are not {leading:?}"))
}

/// Returns the outcome of the property that what is counted and built of each change drawn from `seeds` is what the whole comparison lists, as [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`] states. The 1,500 seeds run in ten tests of 150, so that each takes a second or two.
fn holds_over(seeds: Range<u64>) -> Outcome {
    check(seeds, |random: &mut Random| {
        let base = if random.one_in(3) {
            tangled(random).map_err(|malformed| format!("{malformed:?}"))?
        } else {
            laws::graph(random, Mix::Mixed)
        };
        let mut bases = vec![base.clone()];
        if random.one_in(2) {
            bases.push(laws::changed(random, &base));
        }
        let head = laws::changed(random, &base);
        let drawn = laws::rule(random, &head);
        let cycles = acyclic(random, &head);
        let (head, moves) = if random.one_in(2) {
            laws::moved(random, &head)
        } else {
            (head, model::rules::Moves::default())
        };
        let mut rules: Vec<Rule> = defaults().into_iter().map(|default| default.rule).collect();
        rules.extend([&drawn, &cycles].into_iter().filter_map(rule));
        let frozen_bases: Vec<_> = bases.iter().map(frozen).collect();
        let frozen_head = frozen(&head);
        let head: Graph<'_, Head> = Graph::of(&frozen_head);
        let aligned: Vec<Alignment<'_, '_>> = frozen_bases
            .iter()
            .map(|base| Alignment::of(Graph::of(base), head).moved(moves.each()))
            .collect();

        let changes = Changes::of(&head, &aligned, &rules);

        let (mut met, mut could_fail) = (false, false);
        for (at, rule) in rules.iter().enumerate() {
            let Ok(whole) = whole(&head, &aligned, rule) else {
                if changes.standing(at).is_some() {
                    return Err(format!("{rule:?} is judged"));
                }
                continue;
            };
            if let Some(differs) = differs(&changes, (at, rule), &whole) {
                return Err(format!("{differs}: {rule:?} on {bases:?}, {moves:?}"));
            }
            let breaches = whole.new.len() + whole.owed.len() + whole.paid.len();
            met |= breaches > 0;
            could_fail |= breaches > 1;
        }
        Ok(Case { met, could_fail })
    })
}

/// Each rule's breaches counted are those that the whole comparison lists, and each breach built of them is the one that it builds, with its proof and its cause, against one graph of the base and against two, across moves and not.
///
/// Scenario: over the seeds 0 to 149, and in each of the nine tests below over the next 150, so 1,500 in all, a base is drawn by `laws::graph`, or, once in three, by `tangled`, with large components; once in two it has a second graph, changed from the first; the head is changed from the first, and once in two its files moved. The rules are one that `laws::rule` draws and the engine judges, an acyclic rule of `acyclic` and the two default rules, judged together.
///
/// Expected behavior:
/// - a rule is judged on no graph exactly where the whole comparison judges it on none;
/// - each rule's standing, its owed breaches in their order, the first two of them alone, its paid ones, the first of them alone, and the new ones that stand for the others are those of the whole comparison;
/// - the property holds on enough cases able to fail, those whose rules have two breaches or more.
#[test]
fn what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists() {
    let outcome = holds_over(0..150);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 150 to 299.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_150() {
    let outcome = holds_over(150..300);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 300 to 449.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_300() {
    let outcome = holds_over(300..450);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 450 to 599.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_450() {
    let outcome = holds_over(450..600);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 600 to 749.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_600() {
    let outcome = holds_over(600..750);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 750 to 899.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_750() {
    let outcome = holds_over(750..900);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 900 to 1049.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_900() {
    let outcome = holds_over(900..1050);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 1050 to 1199.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_1050() {
    let outcome = holds_over(1050..1200);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 1200 to 1349.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_1200() {
    let outcome = holds_over(1200..1350);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a change is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_change_is_what_the_whole_comparison_lists`], over the seeds 1350 to 1499.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_is_what_the_whole_comparison_lists_on_the_seeds_from_1350() {
    let outcome = holds_over(1350..1500);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
