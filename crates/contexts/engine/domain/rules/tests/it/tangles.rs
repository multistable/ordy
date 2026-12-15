// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check counts and builds of an acyclic rule at the grain of units, on graphs whose components hold many units, held equal to the whole comparison, which lists and builds every pair (1.6, 1.32 and section 7 of `docs/spec/rules.md`).

use std::ops::Range;

use graph::{
    Alignment, Base, Builder, Certainty, Followed, Graph, Head, Kind as Of, Loads, Point, Snapshot,
};
use model::Selector;
use model::graph::{Graph as Drawn, Kind, Unit};
use model::laws::{self, Case, Outcome, Random, check};
use model::rules::{Form, Grain, Subject, Universe};
use ordy_rules::{Changes, Grain as Sort, Identity, Member, Proof, Rule, Split, defaults};

use crate::changes::{differs, whole};
use crate::components::tangled;
use crate::engine::{frozen, rule};

/// Returns `graph` with three to ten units, `u0` on, each file in one of
/// them but one in six, which no unit holds.
fn in_units(random: &mut Random, graph: &Drawn) -> Result<Drawn, String> {
    let mut units: Vec<Unit> = (0..3 + random.below(8))
        .map(|at| Unit {
            name: format!("u{at}"),
            files: Vec::new(),
        })
        .collect();
    let many = units.len();
    for file in graph.files() {
        if random.one_in(6) {
            continue;
        }
        if let Some(unit) = units.get_mut(random.below(many)) {
            unit.files.push(file.clone());
        }
    }
    units.retain(|unit| !unit.files.is_empty());
    Drawn::new(graph.files().to_vec(), graph.edges().to_vec(), units)
        .map_err(|malformed| format!("{malformed:?}"))
}

/// Returns an acyclic rule at the grain of units over the units that hold
/// a source file, or over those that hold some of the graph's files, each
/// as likely, following what `laws::followed` draws, and, once in three,
/// avoiding a few of the graph's files, their reach or their dependents,
/// each as likely, so that the set to avoid may differ between the two
/// readings.
fn acyclic(random: &mut Random, graph: &Drawn) -> model::rules::Rule {
    let some = |random: &mut Random| -> Selector {
        let paths: Vec<&str> = graph
            .files()
            .iter()
            .filter(|_| random.one_in(3))
            .map(String::as_str)
            .collect();
        Selector::paths(&paths)
    };
    let set = if random.one_in(2) {
        Selector::Kind(Kind::Source)
    } else {
        Selector::units_of(some(random))
    };
    let avoiding = random.one_in(3).then(|| match random.below(3) {
        0 => Selector::reach(some(random)),
        1 => Selector::dependents(some(random)),
        _ => some(random),
    });
    model::rules::Rule {
        id: "units".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set,
                grain: Grain::Units,
            },
            avoiding,
        },
        followed: laws::followed(random),
        universe: Universe::Sources,
    }
}

/// Returns the outcome of the property that what is counted and built of an acyclic rule of many units is what the whole comparison lists, over `seeds`, as [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`] states.
fn holds_over(seeds: Range<u64>) -> Outcome {
    check(seeds, |random: &mut Random| {
        let drawn = tangled(random).map_err(|malformed| format!("{malformed:?}"))?;
        let base = in_units(random, &drawn)?;
        let mut bases = vec![base.clone()];
        if random.one_in(3) {
            bases.push(laws::changed(random, &base));
        }
        let head = laws::changed(random, &base);
        let drawn_rule = acyclic(random, &head);
        let (head, moves) = if random.one_in(2) {
            laws::moved(random, &head)
        } else {
            (head, model::rules::Moves::default())
        };
        let mut rules: Vec<Rule> = defaults().into_iter().map(|default| default.rule).collect();
        rules.extend(rule(&drawn_rule));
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
            if rule.id == "units" {
                let breaches = whole.new.len() + whole.owed.len() + whole.paid.len();
                met |= breaches > 0;
                could_fail |= whole.new.len() > 1 || whole.owed.len() > 1 || whole.paid.len() > 1;
            }
        }
        Ok(Case { met, could_fail })
    })
}

/// Each pair of an acyclic rule at the grain of units, counted new, owed or paid by the sets of the members that each member reaches and is reached by, is the one that the whole comparison lists, and each built is the one that it builds, with its proof and its cause.
///
/// Scenario: over the seeds 0 to 149, and in the test below over the next 150, a base of `tangled`, of twelve to thirty files with one or two rings and many more edges, whose files three to ten units hold, but one in six; once in three a second graph of the base, changed from the first; a head changed from the first, its files moved once in two. The rules are an acyclic rule at the grain of units over the units that hold a source file or some files, avoiding, once in three, a few files, their reach or their dependents, and the two default rules.
///
/// Expected behavior:
/// - each rule's standing, its owed breaches and the first two of them, its paid ones and the first of them, and the new ones that stand for the others are those of the whole comparison;
/// - the property holds on enough cases able to fail, those whose rule of units has two breaches or more of one standing.
#[test]
fn what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists() {
    let outcome = holds_over(0..150);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a tangle of units is what the whole comparison lists, on the next 150 seeds.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`], over the seeds 150 to 299.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists_from_150() {
    let outcome = holds_over(150..300);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// How many units [`star`] draws: 1,200 make 719,400 pairs.
const UNITS: usize = 1_200;

/// Returns a graph of `hub.py` and [`UNITS`] units, `u0000` on, each of
/// one file that loads `hub.py` at import, and that `hub.py` loads where
/// `back` says when: one tangle of every unit, or none.
fn star(back: Option<Loads>) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    builder.file("hub.py", Of::Source);
    let names: Vec<String> = (0..UNITS).map(|at| format!("u{at:04}")).collect();
    let statement = "import statement";
    for name in &names {
        let file = format!("{name}.py");
        builder.file(&file, Of::Source);
        builder.unit(name, &[&file]);
        builder.edge(
            &file,
            "hub.py",
            Certainty::Certain,
            Loads::AtImport,
            statement,
            None,
        );
        if let Some(loads) = back {
            builder.edge("hub.py", &file, Certainty::Certain, loads, statement, None);
        }
    }
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// An acyclic rule at the grain of units over every unit.
fn every_unit() -> Result<Rule, Box<dyn std::error::Error>> {
    Ok(Rule {
        id: "units".to_owned(),
        form: ordy_rules::Form::Acyclic {
            subject: ordy_rules::Subject {
                set: graph::Selector::read("unit:*", "")?,
                grain: Sort::Units,
            },
            avoiding: None,
        },
        followed: Followed::up_to(Point::AtImport),
        universe: ordy_rules::Universe::Sources,
    })
}

/// A tangle of many units, and of many files, is counted owed, and paid, by the sets of the members that each reaches and is reached by, and by the components that they share, and only the breaches asked for are built: its pairs are never listed, so that its cost follows its members.
///
/// Scenario: `hub.py` and 1,200 units of one file each, each loading `hub.py` at import, which loads each of them, so that every two units reach each other: 719,400 pairs of units, and 720,600 of files for the default cycle rule, which judges `hub.py` too. The head is compared with itself, and then a head where `hub.py` loads none of them with the tangle as its base. A rule that listed its pairs would build each of them on each graph, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - against itself, all 719,400 pairs of units are owed and certain, and so are the 720,600 of files; the first two owed of units, built, are `u0000` with `u0001` and with `u0002`, each proved through `hub.py` there and back;
/// - with `hub.py` loading none of them, the head has none, and the base's 719,400 and 720,600 are paid, the first of units `u0000` with `u0001`.
#[test]
fn a_tangle_of_many_members_is_counted_and_its_pairs_never_listed()
-> Result<(), Box<dyn std::error::Error>> {
    let (tangle, apart) = (star(Some(Loads::AtImport))?, star(None)?);
    let mut rules = vec![every_unit()?];
    rules.extend(defaults().into_iter().map(|default| default.rule));
    let all = |pairs| Split {
        certain: pairs,
        possible: 0,
    };
    let (units, files) = (UNITS * (UNITS - 1) / 2, (UNITS + 1) * UNITS / 2);
    let head: Graph<'_, Head> = Graph::of(&tangle);
    let base: Graph<'_, Base> = Graph::of(&tangle);
    let aligned = [Alignment::of(base, head)];

    let owed = Changes::of(&head, &aligned, &rules);

    let (of_units, of_files) = (owed.standing(0), owed.standing(1));
    let (of_units, of_files) = (of_units.ok_or("judged")?, of_files.ok_or("judged")?);
    assert_eq!((of_units.owed, of_files.owed), (all(units), all(files)));
    assert_eq!((of_units.new.total(), of_units.paid.total()), (0, 0));
    let built = owed.built(&owed.owed(0, 2));
    let named: Vec<[&str; 2]> = built
        .iter()
        .map(|built| built.breach.identity.fingerprint())
        .collect();
    assert_eq!(named, [["u0000", "u0001"], ["u0000", "u0002"]]);
    let Proof::Cycle { there, back } = &built[0].breach.proof else {
        return Err("an acyclic rule's breach is proved by a cycle".into());
    };
    let through = |chain: &graph::Witness<Head>| {
        let hops = chain.hops.iter();
        hops.map(|hop| head.path(hop.from())).collect::<Vec<_>>()
    };
    assert_eq!(through(there), [Some("u0000.py"), Some("hub.py")]);
    assert_eq!(through(back), [Some("u0001.py"), Some("hub.py")]);

    let head: Graph<'_, Head> = Graph::of(&apart);
    let aligned = [Alignment::of(base, head)];
    let paid = Changes::of(&head, &aligned, &rules);

    let (of_units, of_files) = (paid.standing(0), paid.standing(1));
    let (of_units, of_files) = (of_units.ok_or("judged")?, of_files.ok_or("judged")?);
    assert_eq!((of_units.paid, of_files.paid), (all(units), all(files)));
    assert_eq!((of_units.new.total(), of_units.owed.total()), (0, 0));
    let first = Identity::Acyclic {
        rule: "units".to_owned(),
        first: Member::Unit("u0000".to_owned()),
        second: Member::Unit("u0001".to_owned()),
    };
    assert_eq!(paid.paid(0, 1), [first]);
    Ok(())
}
