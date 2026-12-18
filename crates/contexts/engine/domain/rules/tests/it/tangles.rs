// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check counts and builds of an acyclic rule at the grain of units, or with a set to avoid, on graphs whose components hold many members, held equal to the whole comparison, which lists and builds every pair (1.6, 1.32 and section 7 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use graph::{
    Alignment, Base, Builder, Certainty, Followed, Forest, Graph, Head, Kind as Of, Loads, Point,
    Role, Snapshot,
};
use model::Selector;
use model::graph::{Graph as Drawn, Kind, Unit};
use model::laws::{self, Case, Outcome, Random, check};
use model::rules::{Form, Grain, Subject, Universe};
use ordy_rules::{Changes, Grain as Sort, Identity, Member, Proof, Rule, Split, defaults};

use crate::changes::{differs, whole};
use crate::components::{in_units, tangled};
use crate::engine::{frozen, rule};

/// Returns the units of `drawn`, on `graph`, its frozen form: each of its
/// units, and, where `inner` is given, inside each that holds two files or
/// more a unit of its own, `<unit>/<inner>`, of every other of its files,
/// from the first, so that the members of a rule of units may nest, as a
/// base's do where the head's `[[units]]` place its files (13.1 and 13.10
/// of `docs/spec/rules.md`).
pub(crate) fn forest<R: Role>(
    graph: &Graph<'_, R>,
    drawn: &Drawn,
    inner: Option<&str>,
) -> Result<Forest<R>, String> {
    let mut units: Vec<(String, Vec<graph::FileId<R>>)> = Vec::new();
    for unit in drawn.units() {
        let files: Vec<_> = unit
            .files
            .iter()
            .filter_map(|path| graph.file(path))
            .collect();
        if let (Some(inner), true) = (inner, files.len() > 1) {
            let held = files.iter().step_by(2).copied().collect();
            units.push((format!("{}/{inner}", unit.name), held));
        }
        units.push((unit.name.clone(), files));
    }
    Forest::of(graph, units).map_err(|tangled| format!("{tangled:?}"))
}

/// Returns `drawn` with each file that `moves` takes to another path at
/// that path, a move whose path is taken already left out: a graph of the
/// base that holds the new path of a file that the head moves from the
/// other, as a history whose bases straddle the move does (7.11 and 7.13
/// of `docs/spec/rules.md`).
fn renamed(drawn: &Drawn, moves: &model::rules::Moves) -> Result<Drawn, String> {
    let files: BTreeSet<&str> = drawn.files().iter().map(String::as_str).collect();
    let mut to: BTreeMap<&str, &str> = BTreeMap::new();
    let mut taken: BTreeSet<&str> = BTreeSet::new();
    for (from, path) in moves.each() {
        if files.contains(from) && !files.contains(path) && taken.insert(path) {
            to.entry(from).or_insert(path);
        }
    }
    let path = |file: &String| {
        to.get(file.as_str())
            .map_or_else(|| file.clone(), |path| (*path).to_owned())
    };
    let edges = drawn.edges().iter().map(|edge| {
        let mut edge = edge.clone();
        edge.from = path(&edge.from);
        edge.to = path(&edge.to);
        edge
    });
    let units = drawn.units().iter().map(|unit| Unit {
        name: unit.name.clone(),
        files: unit.files.iter().map(path).collect(),
    });
    let files = drawn.files().iter().map(path).collect();
    Drawn::new(files, edges.collect(), units.collect())
        .map_err(|malformed| format!("{malformed:?}"))
}

/// Returns `drawn` with a file of no edge at the new path of each file that
/// `moves` takes from it, where it holds none: a graph of the base against
/// which no move pairs, since it holds each move's new path, so that a
/// moved file keeps its own path there, and one breach is under two pairs
/// of the head's keys across two graphs (7.11 and 7.13 of
/// `docs/spec/rules.md`).
fn beside(drawn: &Drawn, moves: &model::rules::Moves) -> Result<Drawn, String> {
    let mut files = drawn.files().to_vec();
    for (from, path) in moves.each() {
        if files.iter().any(|file| file == from) && !files.iter().any(|file| file == path) {
            files.push(path.to_owned());
        }
    }
    Drawn::new(files, drawn.edges().to_vec(), drawn.units().to_vec())
        .map_err(|malformed| format!("{malformed:?}"))
}

/// Which graphs of the base a case draws.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Second {
    /// One graph, or two of the kinds that [`holds_over`] draws.
    Drawn,
    /// Two always: the first, and one changed from it with the files that
    /// the head moves, the first and some others, at their new paths, so
    /// that the two name a member apart and may hold one pair at two
    /// certainties.
    ChangedApart,
}

/// How often a drawn acyclic rule avoids a set.
#[derive(Clone, Copy)]
pub(crate) enum Avoids {
    /// Always.
    Always,
    /// Once in three, or always at the grain of files, whose rules with no
    /// set to avoid `components.rs` holds.
    OnceInThree,
}

/// Returns an acyclic rule, at the grain of units twice in three and of
/// files once, over the units or files that hold a source file, or over
/// some of the graph's files, each as likely, following what
/// `laws::followed` draws, and avoiding, as `avoids` says, a few of the
/// graph's files, their reach or their dependents, each as likely, so that
/// the set to avoid may differ between the two readings.
pub(crate) fn acyclic(random: &mut Random, graph: &Drawn, avoids: Avoids) -> model::rules::Rule {
    let some = |random: &mut Random| -> Selector {
        let paths: Vec<&str> = graph
            .files()
            .iter()
            .filter(|_| random.one_in(3))
            .map(String::as_str)
            .collect();
        Selector::paths(&paths)
    };
    let grain = if random.one_in(3) {
        Grain::Files
    } else {
        Grain::Units
    };
    let set = match (random.one_in(2), grain) {
        (true, _) => Selector::Kind(Kind::Source),
        (false, Grain::Units) => Selector::units_of(some(random)),
        (false, Grain::Files) => some(random),
    };
    let avoids = match avoids {
        Avoids::Always => true,
        Avoids::OnceInThree => grain == Grain::Files || random.one_in(3),
    };
    let avoiding = avoids.then(|| match random.below(3) {
        0 => Selector::reach(some(random)),
        1 => Selector::dependents(some(random)),
        _ => some(random),
    });
    model::rules::Rule {
        id: "drawn".to_owned(),
        form: Form::Acyclic {
            subject: Subject { set, grain },
            avoiding,
        },
        followed: laws::followed(random),
        universe: Universe::Sources,
    }
}

/// Returns the outcome of the property that what is counted and built of an acyclic rule of many units, or with a set to avoid, is what the whole comparison lists, over `seeds`, its rule avoiding a set as `avoids` says, as [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`] states.
fn holds_over(seeds: Range<u64>, avoids: Avoids, second: Second) -> Outcome {
    check(seeds, |random: &mut Random| {
        let drawn = tangled(random).map_err(|malformed| format!("{malformed:?}"))?;
        let base = in_units(random, &drawn)?;
        let mut bases = vec![base.clone()];
        let apart = second == Second::ChangedApart;
        if !apart && random.one_in(3) {
            bases.push(laws::changed(random, &base));
        }
        let head = laws::changed(random, &base);
        let drawn_rule = acyclic(random, &head, avoids);
        let (head, moves) = if apart || random.one_in(2) {
            laws::moved(random, &head)
        } else {
            (head, model::rules::Moves::default())
        };
        if bases.len() == 1 && moves.each().next().is_some() && (apart || random.one_in(2)) {
            let kind = if apart { 2 } else { random.below(4) };
            let second = match kind {
                0 => renamed(&base, &moves)?,
                1 => beside(&base, &moves)?,
                2 => {
                    let mut each = moves.each();
                    let first = each.next();
                    let rest = each.filter(|_| random.one_in(2));
                    let some: Vec<(&str, &str)> = first.into_iter().chain(rest).collect();
                    let changed = laws::changed(random, &base);
                    renamed(&changed, &model::rules::Moves::of(&some))?
                }
                _ => base.clone(),
            };
            bases.push(second);
        }
        let inner = random.one_in(2).then_some("in");
        let mut rules: Vec<Rule> = defaults().into_iter().map(|default| default.rule).collect();
        rules.extend(rule(&drawn_rule));
        let frozen_bases: Vec<_> = bases.iter().map(frozen).collect();
        let frozen_head = frozen(&head);
        let base_units = bases
            .iter()
            .zip(&frozen_bases)
            .map(|(drawn, base)| forest::<Base>(&Graph::of(base), drawn, inner))
            .collect::<Result<Vec<_>, String>>()?;
        let head_units = forest::<Head>(&Graph::of(&frozen_head), &head, inner)?;
        let head: Graph<'_, Head> = Graph::of(&frozen_head).with_units(&head_units);
        let aligned: Vec<Alignment<'_, '_>> = frozen_bases
            .iter()
            .zip(&base_units)
            .map(|(base, units)| {
                let base = Graph::of(base).with_units(units);
                Alignment::of(base, head).moved(moves.each())
            })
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
            if rule.id == "drawn" {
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
/// Scenario: over the seeds 0 to 74, and in the three tests below over the next 225, a base of `tangled`, of twelve to thirty files with one or two rings and many more edges, whose files three to ten units hold, but one in six, and once in two a unit inside each, of every other of its files, so that members nest; once in three a second graph of the base, changed from the first; a head changed from the first, its files moved once in two; and, where it is moved and the base has no second graph, once in two a second graph, each as likely: the first with the moved files at their new paths, so that two graphs of the base name one pair of the head's keys by two identities; the first with a file beside at each move's new path, so that two pairs of keys name one identity; a graph changed from the first, with some of the moved files at their new paths, so that its pairs may stand at another certainty; or the first again, so that the two name each pair alike. The rules are an acyclic rule, at the grain of units twice in three, over the units or files that hold a source file or some files, avoiding a few files, their reach or their dependents, once in three at the grain of units and always at the grain of files, and the two default rules.
///
/// Expected behavior:
/// - each rule's standing, its owed breaches and the first two of them, its paid ones and the first of them, and the new ones that stand for the others are those of the whole comparison;
/// - the property holds on enough cases able to fail, those whose drawn rule has two breaches or more of one standing.
#[test]
fn what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists() {
    let outcome = holds_over(0..75, Avoids::OnceInThree, Second::Drawn);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a tangle of units is what the whole comparison lists, on the seeds 75 to 149.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`], over the seeds 75 to 149.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists_from_75() {
    let outcome = holds_over(75..150, Avoids::OnceInThree, Second::Drawn);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a tangle of units is what the whole comparison lists, on the seeds 150 to 224.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`], over the seeds 150 to 224, and in the test below over the next 75.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists_from_150() {
    let outcome = holds_over(150..225, Avoids::OnceInThree, Second::Drawn);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// What is counted and built of a tangle of units is what the whole comparison lists, on the seeds 225 to 299.
///
/// Scenario: as in [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`], over the seeds 225 to 299.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists_from_225() {
    let outcome = holds_over(225..300, Avoids::OnceInThree, Second::Drawn);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// The pairs of an acyclic rule that avoids a set, read from one closure of its view split at the set, are those that reach each other by routes that take no step in it, as the whole comparison finds them by a search from each member, at both grains, and each is built as it builds it.
///
/// Scenario: over the seeds 300 to 374, and in the test below over the next 75, as in [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`], but the drawn rule always avoids a set: a few files, their reach or their dependents.
///
/// Expected behavior:
/// - each rule's standing, its breaches owed, new and paid, and each built, are those of the whole comparison;
/// - the property holds on enough cases able to fail.
#[test]
fn the_pairs_of_a_view_split_at_a_set_to_avoid_are_those_that_avoid_it() {
    let outcome = holds_over(300..375, Avoids::Always, Second::Drawn);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// The pairs of a view split at a set to avoid are those that avoid it, on the next 75 seeds.
///
/// Scenario: as in [`the_pairs_of_a_view_split_at_a_set_to_avoid_are_those_that_avoid_it`], over the seeds 375 to 449.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn the_pairs_of_a_view_split_at_a_set_to_avoid_are_those_that_avoid_it_from_375() {
    let outcome = holds_over(375..450, Avoids::Always, Second::Drawn);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// Two graphs of the base that name a member apart, the head's move pairing against one of them alone, count each breach that the head pays once, as certain where either pays it as certain, as the whole comparison does.
///
/// Scenario: over the seeds 450 to 524, and in the test below over the next 75, as in [`what_is_counted_and_built_of_a_tangle_of_units_is_what_the_whole_comparison_lists`], but the head's files are always moved, and the base always has a second graph, changed from the first, with the first moved file and some of the others at their new paths.
///
/// Expected behavior:
/// - each rule's standing, its breaches owed, new and paid, and each built, are those of the whole comparison;
/// - the property holds on enough cases able to fail.
#[test]
fn a_breach_that_two_graphs_name_apart_is_paid_once_at_its_surest() {
    let outcome = holds_over(450..525, Avoids::OnceInThree, Second::ChangedApart);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// A breach that two graphs name apart is paid once at its surest, on the next 75 seeds.
///
/// Scenario: as in [`a_breach_that_two_graphs_name_apart_is_paid_once_at_its_surest`], over the seeds 525 to 599.
///
/// Expected behavior:
/// - the property holds there, on enough cases able to fail.
#[test]
fn a_breach_that_two_graphs_name_apart_is_paid_once_at_its_surest_from_525() {
    let outcome = holds_over(525..600, Avoids::OnceInThree, Second::ChangedApart);

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}

/// How many units [`star`] draws: 1,200 make 719,400 pairs.
const UNITS: usize = 1_200;

/// Returns a graph of `hub.py`, `lone.py`, which loads nothing and which
/// nothing loads, and [`UNITS`] units, `u0000` on, each of one file that
/// loads `hub.py` at import, and that `hub.py` loads where `back` says
/// when: one tangle of every unit, or none.
fn star(back: Option<Loads>) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    builder.file("hub.py", Of::Source);
    builder.file("lone.py", Of::Source);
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

/// Returns an acyclic rule of `id` over `set`, at `grain`, that avoids
/// `avoiding` where it is given, following the edges at import.
fn acyclic_over(
    id: &str,
    (set, grain): (&str, Sort),
    avoiding: Option<&str>,
) -> Result<Rule, Box<dyn std::error::Error>> {
    Ok(Rule {
        id: id.to_owned(),
        form: ordy_rules::Form::Acyclic {
            subject: ordy_rules::Subject {
                set: graph::Selector::read(set, "")?,
                grain,
            },
            avoiding: avoiding
                .map(|text| graph::Selector::read(text, ""))
                .transpose()?,
        },
        followed: Followed::up_to(Point::AtImport),
        universe: ordy_rules::Universe::Sources,
    })
}

/// Returns the standings of the first three rules of `changes`.
fn stood(changes: &Changes<'_>) -> Result<[ordy_rules::Standing; 3], Box<dyn std::error::Error>> {
    let at = |place| changes.standing(place).ok_or("the rule is judged");
    Ok([at(0)?, at(1)?, at(2)?])
}

/// A tangle of many units, and of many files with a set to avoid and with none, is counted new, owed and paid by the sets of the members that each reaches and is reached by, and by the components that they share, its leads are found with no pair built, and only the breaches asked for are built: its pairs are never listed, so that its cost follows its members.
///
/// Scenario: `hub.py`, `lone.py` and 1,200 units of one file each, each loading `hub.py` at import, which loads each of them, so that every two units reach each other: 719,400 pairs of units; 720,600 pairs of files for the default cycle rule, which judges `hub.py` too; and as many for an acyclic rule of every source file that avoids `lone.py`, on no route. The head is compared with itself; then a head where `hub.py` loads none of them with the tangle as its base; then the tangle with that as its base. A rule that listed its pairs would build each of them on each graph, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - against itself, every pair of each rule is owed and certain; the first two owed of units, built, are `u0000` with `u0001` and with `u0002`, each proved through `hub.py` there and back;
/// - with `hub.py` loading none of them, the head has none, and the base's pairs are paid, the first of units `u0000` with `u0001`;
/// - the tangle against that base has every pair new and certain; the rule of units, whose members no added import joins, is led by its first, `u0000` with `u0001`, and each rule of files by the 1,200 pairs of `hub.py` that an added import joins.
#[test]
fn a_tangle_of_many_members_is_counted_and_its_pairs_never_listed()
-> Result<(), Box<dyn std::error::Error>> {
    let (tangle, apart) = (star(Some(Loads::AtImport))?, star(None)?);
    let mut rules = vec![acyclic_over("units", ("unit:*", Sort::Units), None)?];
    rules.extend(defaults().into_iter().map(|default| default.rule));
    rules.insert(
        2,
        acyclic_over("files", ("kind:source", Sort::Files), Some("//lone.py"))?,
    );
    let all = |pairs| Split {
        certain: pairs,
        possible: 0,
    };
    let (units, files) = (all(UNITS * (UNITS - 1) / 2), all((UNITS + 1) * UNITS / 2));
    let (tangled, untangled): (Graph<'_, Head>, Graph<'_, Head>) =
        (Graph::of(&tangle), Graph::of(&apart));
    let (base, alone): (Graph<'_, Base>, Graph<'_, Base>) = (Graph::of(&tangle), Graph::of(&apart));

    let owed = [Alignment::of(base, tangled)];
    let owed = Changes::of(&tangled, &owed, &rules);
    let paid = [Alignment::of(base, untangled)];
    let paid = Changes::of(&untangled, &paid, &rules);
    let new = [Alignment::of(alone, tangled)];
    let new = Changes::of(&tangled, &new, &rules);

    let [of_units, of_cycles, of_files] = stood(&owed)?;
    assert_eq!(
        [of_units.owed, of_cycles.owed, of_files.owed],
        [units, files, files]
    );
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
    let through = |route: &ordy_rules::Route<Head>| {
        let hops = route.chains().flatten();
        hops.map(|hop| tangled.path(hop.from())).collect::<Vec<_>>()
    };
    assert_eq!(through(there), [Some("u0000.py"), Some("hub.py")]);
    assert_eq!(through(back), [Some("u0001.py"), Some("hub.py")]);

    let [of_units, of_cycles, of_files] = stood(&paid)?;
    assert_eq!(
        [of_units.paid, of_cycles.paid, of_files.paid],
        [units, files, files]
    );
    assert_eq!((of_units.new.total(), of_units.owed.total()), (0, 0));
    let first = Identity::Acyclic {
        rule: "units".to_owned(),
        first: Member::Unit("u0000".to_owned()),
        second: Member::Unit("u0001".to_owned()),
    };
    assert_eq!(paid.paid(0, 1), [first]);

    let [of_units, of_cycles, of_files] = stood(&new)?;
    assert_eq!(
        [of_units.new, of_cycles.new, of_files.new],
        [units, files, files]
    );
    let counts = [new.leads(0).len(), new.leads(1).len(), new.leads(2).len()];
    assert_eq!(counts, [1, UNITS, UNITS]);
    let first = new.built(new.leads(0));
    let first: Vec<[&str; 2]> = first
        .iter()
        .map(|built| built.breach.identity.fingerprint())
        .collect();
    assert_eq!(first, [["u0000", "u0001"]]);
    Ok(())
}
