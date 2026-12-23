// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check reads of a change, each rule's breaches counted and a breach built only where it is asked for, held equal to the whole comparison of the head with each graph of its base, which lists and builds every breach and which the laws hold to the reference model (section 7 of `docs/spec/rules.md`, 7.13 for several graphs).

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::ops::Range;

use graph::{Alignment, Base, Certainty, Graph, Head, Hop, Unbound};
use model::laws::{self, Case, Mix, Outcome, Random, check};
use ordy_rules::{
    Breach, Built, Changes, Form, Handle, Identity, Judgment, Rule, Split, Standing, State,
    compare, defaults, judge_all,
};

use crate::components::{acyclic, tangled};
use crate::engine::{frozen, rule};
use crate::joined::joined;

mod imports;
mod made;
mod straight;

use made::made;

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
    /// The new breaches that stand for the others.
    leads: Vec<Caused>,
    /// The identities of the new breaches that a straight hop alone makes
    /// new, of the rule or of its rule by imports (7.17).
    straight: Vec<Identity>,
    /// The identities of the new breaches that the rule by imports makes
    /// new (7.17).
    imports: Vec<Identity>,
}

/// What one graph of the base says of a breach: its state, its state by
/// its identity alone, its cause, and its straight hops that the graph does
/// not hold.
type Against = (State, State, Vec<Hop<Head>>, Vec<Hop<Head>>);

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
/// graph of the base owes it by its identity, but new where it has a
/// straight hop that no graph of the base holds, the first such its cause
/// and its proof that hop alone (7.17, 4.2 of `docs/spec/record.md`), or
/// else where the same comparison of its rule by imports calls its breach
/// of that identity and certainty new, which gives it its proof and its
/// cause; the cause of another new one is each hop that is in its cause
/// against every one, and a paid one is certain where some graph holds it
/// as certain (7.13).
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
                of.push((
                    stated.state,
                    stated.by_identity,
                    stated.cause,
                    stated.straight,
                ));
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
    let (mut new, mut owed, mut straight) = (Vec::new(), Vec::new(), Vec::new());
    let mut imports = Vec::new();
    let by_imports: OnceCell<Option<Whole>> = OnceCell::new();
    for breach in breaches {
        let against = states.remove(&breach.identity).unwrap_or_default();
        if against
            .iter()
            .any(|(_, by_identity, ..)| *by_identity == State::Owed)
        {
            let asked = (rule, head, aligned);
            match made(breach, &against, asked, &by_imports) {
                Some((caused, by_hop, by_imports)) => {
                    new.push(caused);
                    straight.extend(by_hop.then(|| breach.identity.clone()));
                    imports.extend(by_imports.then(|| breach.identity.clone()));
                }
                None => owed.push((breach.clone(), Vec::new())),
            }
            continue;
        }
        let mut causes = against.into_iter().map(|(_, _, cause, _)| cause);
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
        accepted: Split::default(),
    };
    let mut paid: Vec<Identity> = paid.into_keys().collect();
    paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
    let leads = leading(&new, rule, |breach| joined(head, aligned, rule, breach));
    Ok(Whole {
        standing,
        new,
        owed,
        paid,
        leads,
        straight,
        imports,
    })
}

/// Returns how many hops the proof of `breach` holds.
fn length(breach: &Breach<Head>) -> usize {
    match &breach.proof {
        ordy_rules::Proof::Chain(chain) => chain.hops.len(),
        ordy_rules::Proof::Hop(_) => 1,
        ordy_rules::Proof::Cycle { there, back } => {
            there.chains().chain(back.chains()).map(<[_]>::len).sum()
        }
    }
}

/// Returns the breaches of `new`, of `rule`, that stand for the others, as the page
/// of `Changes::leads` says: of an acyclic rule, each that `joined` says an
/// import that the change adds joins, between its two members; of a forbid,
/// taken the certain before the possible, then the shorter proof before the
/// longer, each whose cause holds a hop that the cause of none taken before
/// it holds; or, where none is, the first; the certain ones before the
/// possible.
fn leading(new: &[Caused], rule: &Rule, joined: impl Fn(&Breach<Head>) -> bool) -> Vec<Caused> {
    let acyclic = matches!(&rule.form, Form::Acyclic { .. });
    let mut ordered: Vec<_> = new.iter().collect();
    ordered.sort_by_key(|(breach, _)| breach.certainty);
    let mut taken: Vec<&Caused> = Vec::new();
    if !acyclic {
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
            if acyclic {
                joined(&caused.0)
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
    (at, _): (usize, &Rule),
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
    let owed = changes.built(&changes.owed(at, every));
    if owed.iter().any(|built| built.straight || built.imports) {
        return Some("an owed breach is said to be made new".to_owned());
    }
    let owed = pairs(owed);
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
    let built = changes.built(leads);
    let said = |built: &Built| {
        let identity = &built.breach.identity;
        built.straight == whole.straight.contains(identity)
            && built.imports == whole.imports.contains(identity)
    };
    if !built.iter().all(said) {
        return Some(
            "a lead is said to be made new by a straight hop or by imports where it is not, or not where it is"
                .to_owned(),
        );
    }
    let built = pairs(built);
    (built != whole.leads || !new).then(|| format!("the leads {built:?} are not {:?}", whole.leads))
}

/// Returns `drawn`, a forbid or an acyclic rule, as `off`, judged on no
/// graph: its set to avoid holding `self` too (1.33); none of a bound.
fn on_no_graph(drawn: &model::rules::Rule) -> Option<model::rules::Rule> {
    let mut off = drawn.clone();
    match &mut off.form {
        model::rules::Form::Forbid { avoiding, .. }
        | model::rules::Form::Acyclic { avoiding, .. } => {
            let held = avoiding.take();
            *avoiding = Some(held.map_or(model::Selector::Member, |held| {
                model::Selector::union(held, model::Selector::Member)
            }));
        }
        model::rules::Form::Bound { .. } => return None,
    }
    "off".clone_into(&mut off.id);
    Some(off)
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
        let off = on_no_graph(&drawn);
        rules.extend(off.iter().chain([&drawn, &cycles]).filter_map(rule));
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
/// Scenario: over the seeds 0 to 149, and in each of the nine tests below over the next 150, so 1,500 in all, a base is drawn by `laws::graph`, or, once in three, by `tangled`, with large components; once in two it has a second graph, changed from the first; the head is changed from the first, and once in two its files moved. The rules are one that `laws::rule` draws and the engine judges, before it the same judged on no graph, its set to avoid holding `self` too, where it is no bound, an acyclic rule of `acyclic` and the two default rules, judged together.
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
