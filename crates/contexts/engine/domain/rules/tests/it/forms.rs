// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forbids that one form gives many members, as a template gives each of its units a rule of its own, judged together: each counted and built as the whole comparison lists it, and what they cost, one closure of their view, split at the set that they avoid where one of them may be broken, for all of them, a pattern that their sets share matched once, and a chain built only where a breach is named or new, the new ones' chains from one search for each member; `arms.rs`, forbids judged as a rule set judged alone judges them, where a closure would cost more; `costs.rs`, what many new breaches cost, and forbids that each avoid a set of their own (1.32 and 7.14 of `docs/spec/rules.md`, 4.6 of `docs/spec/check.md`).

use std::ops::Range;

use graph::{Alignment, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Snapshot};
use model::laws::{self, Case, Hand, Mix, Outcome, Random, check};
use model::rules::{Forbids, Form, Rule as Drawn};
use ordy_rules::{Changes, Identity, Member, Proof, Rule, defaults};

use crate::changes::{differs, whole};

mod arms;
mod costs;
use crate::components::tangled;
use crate::engine::{frozen, rule};

/// Returns two to six forbids on reaching of one form drawn on `graph`:
/// one second set, set to avoid twice in three, point and universe, and a
/// subject of each its own, as a template gives each unit, `u0/form` on;
/// before them, once in two, one of the form judged on no graph, its set
/// to avoid holding `self`, `off/form`; and, beside them, a rule that
/// `laws::rule` draws.
fn forms(random: &mut Random, graph: &model::Graph) -> Vec<Drawn> {
    let to = laws::selector(random, graph, 2, Hand::Member);
    let avoiding = (!random.one_in(3)).then(|| laws::selector(random, graph, 1, Hand::Nothing));
    let followed = laws::followed(random);
    let universe = laws::universe(random, graph);
    let off = random.one_in(2).then(|| Drawn {
        id: "off/form".to_owned(),
        form: Form::Forbid {
            subject: laws::subject(random, graph),
            to: to.clone(),
            forbids: Forbids::Reaching,
            avoiding: Some(model::Selector::Member),
            granted: Vec::new(),
        },
        followed: followed.clone(),
        universe: universe.clone(),
    });
    let mut drawn: Vec<Drawn> = off.into_iter().collect();
    drawn.extend((0..2 + random.below(5)).map(|at| Drawn {
        id: format!("u{at}/form"),
        form: Form::Forbid {
            subject: laws::subject(random, graph),
            to: to.clone(),
            forbids: Forbids::Reaching,
            avoiding: avoiding.clone(),
            granted: Vec::new(),
        },
        followed: followed.clone(),
        universe: universe.clone(),
    }));
    drawn.push(laws::rule(random, graph));
    drawn
}

/// Returns the outcome of the property that each forbid of one form,
/// judged with the others, is counted and built as the whole comparison
/// lists it alone, over `seeds`, as
/// [`the_forbids_of_one_form_judged_together_are_each_what_the_whole_comparison_lists`]
/// states.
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
        let drawn = forms(random, &head);
        let (head, moves) = if random.one_in(2) {
            laws::moved(random, &head)
        } else {
            (head, model::rules::Moves::default())
        };
        let mut rules: Vec<Rule> = defaults().into_iter().map(|default| default.rule).collect();
        rules.extend(drawn.iter().filter_map(rule));
        let frozen_bases: Vec<_> = bases.iter().map(frozen).collect();
        let frozen_head = frozen(&head);
        let head: Graph<'_, Head> = Graph::of(&frozen_head);
        let aligned: Vec<Alignment<'_, '_>> = frozen_bases
            .iter()
            .map(|base| Alignment::of(Graph::of(base), head).moved(moves.each()))
            .collect();

        let changes = Changes::of(&head, &aligned, &rules);

        let mut met = 0;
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
            met += usize::from(rule.id.ends_with("/form") && breaches > 0);
        }
        Ok(Case {
            met: met > 0,
            could_fail: met > 1,
        })
    })
}

/// The forbids that one form gives many members, judged together on one closure of their view, are each counted and built as the whole comparison lists each alone.
///
/// Scenario: over the seeds 0 to 99, and in the test below over the next 100, a base drawn by `laws::graph`, or once in three by `tangled`; once in two a second graph of it, changed from the first; a head changed from the first, its files moved once in two. The rules are two to six forbids on reaching of one form, one second set, set to avoid twice in three, point and universe, each with a subject of its own, as a template gives each of its units; before them once in two one of the form judged on no graph, its set to avoid holding `self`; a rule that `laws::rule` draws; and the two default rules, all judged together.
///
/// Expected behavior:
/// - a rule is judged on no graph exactly where the whole comparison judges it on none;
/// - each rule's standing, its owed breaches and the first two of them, its paid ones and the first of them, and the new ones that stand for the others, each built with its proof and its cause, are those of the whole comparison of that rule alone;
/// - the property holds on enough cases able to fail, those where two forbids of the form have a breach or more.
#[test]
fn the_forbids_of_one_form_judged_together_are_each_what_the_whole_comparison_lists() {
    let outcome = holds_over(0..100);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// The forbids of one form judged together are each what the whole comparison lists, on the next 100 seeds.
///
/// Scenario: as in [`the_forbids_of_one_form_judged_together_are_each_what_the_whole_comparison_lists`], over the seeds 100 to 199.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn the_forbids_of_one_form_judged_together_are_each_what_the_whole_comparison_lists_from_100() {
    let outcome = holds_over(100..200);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// How many units the graphs of the costs draw.
const UNITS: usize = 3_000;

/// How many files `t/` holds in [`fanned`].
const TARGETS: usize = 20;

/// Returns a graph of `hub.py`, `helper.py`, `lone.py`, which loads
/// nothing and which nothing loads, the [`TARGETS`] files of `t/`, each of
/// which `hub.py` loads at import, and [`UNITS`] units,
/// `u0000` on, each of one file that loads `hub.py` and `helper.py`, which
/// loads `hub.py` too.
fn fanned() -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    let statement = "import statement";
    let edge = |builder: &mut Builder, from: &str, to: &str| {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            statement,
            None,
        );
    };
    builder.file("hub.py", Kind::Source);
    builder.file("helper.py", Kind::Source);
    builder.file("lone.py", Kind::Source);
    edge(&mut builder, "helper.py", "hub.py");
    for at in 0..TARGETS {
        let target = format!("t/t{at:03}.py");
        builder.file(&target, Kind::Source);
        edge(&mut builder, "hub.py", &target);
    }
    for at in 0..UNITS {
        let (name, file) = (format!("u{at:04}"), format!("u{at:04}.py"));
        builder.file(&file, Kind::Source);
        builder.unit(&name, &[&file]);
        edge(&mut builder, &file, "hub.py");
        edge(&mut builder, &file, "helper.py");
    }
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// Returns the forbid `<unit>/<id>` of the file of each of the [`UNITS`]
/// units to `to`, avoiding `avoiding` where it is given, following the
/// edges at import, judged file by file, as a template gives each unit:
/// `{unit}` in `to` stands for the unit's name, and `{next}` in `avoiding`
/// for the next unit's.
fn given(
    id: &str,
    to: &str,
    (forbids, avoiding): (ordy_rules::Forbids, Option<&str>),
) -> Result<Vec<Rule>, Box<dyn std::error::Error>> {
    (0..UNITS)
        .map(|at| {
            let read = |text: &str| graph::Selector::read(text, "");
            Ok(Rule {
                id: format!("u{at:04}/{id}"),
                form: ordy_rules::Form::Forbid {
                    subject: ordy_rules::Subject {
                        set: read(&format!("unit:u{at:04}"))?.files(),
                        grain: ordy_rules::Grain::Files,
                    },
                    to: read(&to.replace("{unit}", &format!("u{at:04}")))?,
                    forbids,
                    avoiding: avoiding
                        .map(|text| {
                            read(&text.replace("{next}", &format!("u{:04}", (at + 1) % UNITS)))
                        })
                        .transpose()?,
                    granted: Vec::new(),
                },
                followed: Followed::up_to(Point::AtImport),
                universe: ordy_rules::Universe::Sources,
            })
        })
        .collect()
}

/// The forbids that one form gives many units, with a set to avoid, are counted from one closure of their view split at the set, and of their many breaches only those asked for are built: none is listed with its chain, so that their cost follows the graph and their breaches' names, and not a search for each.
///
/// Scenario: `hub.py`, which loads the 20 files of `t/`; `helper.py`, which loads `hub.py`; and 3,000 units of one file each, which loads `hub.py` and `helper.py`. Each unit has a forbid to `t/` avoiding `helper.py`, 3,000 rules and 60,000 breaches, judged with the head as its own base. A check that judged each forbid alone, walking back from `t/` for each and listing every breach with its chain, would take some ten times as long, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - each rule owes 20 certain breaches, and none is new or paid;
/// - the first owed breach of `u0000/no-t`, built, is `u0000.py` reaching `t/t000.py`, proved by its chain through `hub.py`, and not through `helper.py`, which it avoids.
#[test]
fn the_forbids_of_one_form_are_counted_from_one_closure_and_only_their_named_breaches_built()
-> Result<(), Box<dyn std::error::Error>> {
    let snapshot = fanned()?;
    let head: Graph<'_, Head> = Graph::of(&snapshot);
    let aligned = [Alignment::of(Graph::of(&snapshot), head)];
    let reaching = ordy_rules::Forbids::Reaching;
    let rules = given("no-t", "//t", (reaching, Some("//helper.py")))?;

    let changes = Changes::of(&head, &aligned, &rules);

    for at in 0..UNITS {
        let standing = changes.standing(at).ok_or("the rule is judged")?;
        assert_eq!(
            (
                standing.owed.certain,
                standing.new.total(),
                standing.paid.total()
            ),
            (TARGETS, 0, 0)
        );
    }
    let first = changes.built(&changes.owed(0, 1));
    let [built] = first.as_slice() else {
        return Err("one owed breach is built".into());
    };
    let Proof::Chain(chain) = &built.breach.proof else {
        return Err("a forbid's breach is proved by a chain".into());
    };
    let hops: Vec<(&str, &str)> = chain
        .hops
        .iter()
        .filter_map(|hop| {
            let to = match hop.to()? {
                graph::Node::File(file) => head.path(file)?,
                graph::Node::External(_) => return None,
            };
            Some((head.path(hop.from())?, to))
        })
        .collect();
    assert_eq!(
        built.breach.identity,
        Identity::Forbid {
            rule: "u0000/no-t".to_owned(),
            member: Member::File("u0000.py".to_owned()),
            reached: ordy_rules::Forbidden::File("t/t000.py".to_owned()),
        }
    );
    assert_eq!(hops, [("u0000.py", "hub.py"), ("hub.py", "t/t000.py")]);
    Ok(())
}

/// The forbids that avoid sets of their own and whose members reach nothing of their second sets are kept from one closure of their view, and split it at none of their sets.
///
/// Scenario: the graph of the test above, with `lone.py`, which nothing loads. Each of the 3,000 units has a forbid to `lone.py` that avoids the next unit's file, 3,000 sets to avoid, judged with the head as its own base. A check that split the view at each set would take a closure of it for each forbid on each graph, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - each rule is kept, with no breach new, owed or paid.
#[test]
fn the_forbids_that_reach_nothing_split_their_view_at_none_of_their_sets()
-> Result<(), Box<dyn std::error::Error>> {
    let snapshot = fanned()?;
    let head: Graph<'_, Head> = Graph::of(&snapshot);
    let aligned = [Alignment::of(Graph::of(&snapshot), head)];
    let reaching = ordy_rules::Forbids::Reaching;
    let rules = given("no-lone", "//lone.py", (reaching, Some("//{next}.py")))?;

    let changes = Changes::of(&head, &aligned, &rules);

    for at in 0..UNITS {
        let standing = changes.standing(at).ok_or("the rule is judged")?;
        let counted = (
            standing.new.total(),
            standing.owed.total(),
            standing.paid.total(),
        );
        assert_eq!(
            (standing.verdict, counted),
            (ordy_rules::Verdict::Kept, (0, 0, 0))
        );
    }
    Ok(())
}

/// Returns a graph of [`UNITS`] units, `u0000` on, each a folder of
/// `__init__.py`, `const.py` and `api.py`, whose `api.py` loads its next
/// unit's `const.py`, and, of one unit in ten, its next unit's `api.py`.
fn sibling() -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    let names: Vec<String> = (0..UNITS).map(|at| format!("u{at:04}")).collect();
    for name in &names {
        let files = ["__init__.py", "const.py", "api.py"].map(|file| format!("{name}/{file}"));
        for file in &files {
            builder.file(file, Kind::Source);
        }
        let held: Vec<&str> = files.iter().map(String::as_str).collect();
        builder.unit(name, &held);
    }
    for (at, name) in names.iter().enumerate() {
        let next = names.get((at + 1) % UNITS).ok_or("a next unit")?;
        let api = format!("{name}/api.py");
        let statement = "import statement";
        let mut edge = |to: String| {
            builder.edge(
                &api,
                &to,
                Certainty::Certain,
                Loads::AtImport,
                statement,
                None,
            );
        };
        edge(format!("{next}/const.py"));
        if at % 10 == 0 {
            edge(format!("{next}/api.py"));
        }
    }
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// A glob that the second sets of many forbids share, as each unit of a template reads `../*/const.py` alike, is matched once on each graph, and each forbid's set takes it less its own unit.
///
/// Scenario: 3,000 units of three files each, `__init__.py`, `const.py` and `api.py`, each `api.py` loading its next unit's `const.py`, and one in ten its next unit's `api.py`. Each unit has a forbid with `direct = true` from its files to every source file outside it but the `const.py` and the `__init__.py` of every unit, judged with the head as its own base. A check that matched the two globs for each forbid would match each of the 9,000 paths 6,000 times on each graph, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - the forbid of each tenth unit owes one certain breach, its `api.py` naming the next unit's `api.py`, and every other forbid is kept.
#[test]
fn a_glob_that_the_second_sets_of_many_forbids_share_is_matched_once()
-> Result<(), Box<dyn std::error::Error>> {
    let snapshot = sibling()?;
    let head: Graph<'_, Head> = Graph::of(&snapshot);
    let aligned = [Alignment::of(Graph::of(&snapshot), head)];
    let naming = ordy_rules::Forbids::Naming;
    let to = "kind:source except unit:{unit} except //*/const.py except //*/__init__.py";
    let rules = given("reads", to, (naming, None))?;

    let changes = Changes::of(&head, &aligned, &rules);

    for at in 0..UNITS {
        let standing = changes.standing(at).ok_or("the rule is judged")?;
        let owed = usize::from(at % 10 == 0);
        assert_eq!(
            (standing.owed.certain, standing.new.total()),
            (owed, 0),
            "{at}"
        );
    }
    Ok(())
}
