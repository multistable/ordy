// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the forbids of one form cost where their breaches are many and new, each member's chains read from one search; and where each avoids a set of its own, judged alone where one closure of each set would cost more (7.15 of `docs/spec/rules.md`, 4.6 of `docs/spec/check.md`).

use graph::{Alignment, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Snapshot};
use ordy_rules::{
    Changes, Forbidden, Forbids, Form, Grain, Identity, Member, Rule, Subject, Universe, Verdict,
};

/// How many members, each a unit's file, the graph of new breaches holds.
const MEMBERS: usize = 100;

/// How many files `t/` holds beside `t/index.py` there.
const TARGETS: usize = 200;

/// How many files `lib/`, which `hub.py` loads too, holds there.
const LIBRARY: usize = 2_000;

/// Adds to `builder` the edge at import by an import statement from
/// `from` to `to`.
fn edge(builder: &mut Builder, from: &str, to: &str) {
    builder.edge(
        from,
        to,
        Certainty::Certain,
        Loads::AtImport,
        "import statement",
        None,
    );
}

/// Returns `builder` frozen and opened.
fn frozen(builder: Builder) -> Result<Snapshot, Box<dyn std::error::Error>> {
    Ok(Snapshot::open(builder.freeze()?.into_bytes())?)
}

/// Returns the forbid `<unit>/no-t` of `subject` of each of `count` units,
/// `u000` on, as `subject` writes it from the unit's name, to `t/`,
/// avoiding what `avoiding` writes from it, where it writes anything,
/// following the edges at import.
fn given(
    count: usize,
    subject: impl Fn(&str) -> String,
    avoiding: impl Fn(&str) -> Option<String>,
) -> Result<Vec<Rule>, Box<dyn std::error::Error>> {
    (0..count)
        .map(|at| {
            let unit = format!("u{at:03}");
            let read = |text: &str| graph::Selector::read(text, "");
            Ok(Rule {
                id: format!("{unit}/no-t"),
                form: Form::Forbid {
                    subject: Subject {
                        set: read(&subject(&unit))?,
                        grain: Grain::Files,
                    },
                    to: read("//t")?,
                    forbids: Forbids::Reaching,
                    avoiding: avoiding(&unit).map(|text| read(&text)).transpose()?,
                    granted: Vec::new(),
                },
                followed: Followed::up_to(Point::AtImport),
                universe: Universe::Sources,
            })
        })
        .collect()
}

/// Returns a graph of `hub.py`, which loads each of the [`LIBRARY`] files
/// of `lib/`; `aside.py`, which loads nothing and which nothing loads;
/// `t/index.py`, which loads each of the [`TARGETS`] other files of `t/`;
/// and [`MEMBERS`] units, `u000` on, each of one file that loads `hub.py`;
/// and the edges `added`.
fn fanned(added: &[(&str, &str)]) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    builder.file("hub.py", Kind::Source);
    builder.file("aside.py", Kind::Source);
    builder.file("t/index.py", Kind::Source);
    for at in 0..TARGETS {
        let target = format!("t/t{at:03}.py");
        builder.file(&target, Kind::Source);
        edge(&mut builder, "t/index.py", &target);
    }
    for at in 0..LIBRARY {
        let file = format!("lib/l{at:04}.py");
        builder.file(&file, Kind::Source);
        edge(&mut builder, "hub.py", &file);
    }
    for (from, to) in added {
        edge(&mut builder, from, to);
    }
    for at in 0..MEMBERS {
        let (name, file) = (format!("u{at:03}"), format!("u{at:03}.py"));
        builder.file(&file, Kind::Source);
        builder.unit(&name, &[&file]);
        edge(&mut builder, &file, "hub.py");
    }
    frozen(builder)
}

/// The many new breaches of the forbids of one form are proved, to choose those that stand for the others, from one search for each member, and not one for each breach.
///
/// Scenario: 100 units of one file each load `hub.py`; the head adds one import, of `t/index.py` by `hub.py`, `hub.py` loads the 2,000 files of `lib/`, and `t/index.py` the 200 other files of `t/`. Each unit has a forbid to `t/` that avoids `aside.py`, on no route, so that the 100 share one closure: 100 rules, and 20,100 breaches, each new. A check that searched once for each new breach to prove it would search 20,100 times, each through `lib/`, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - each rule has 201 new certain breaches, and none owed or paid;
/// - the one breach that stands for all of `u000/no-t`'s is `u000.py` reaching `t/index.py`, whose chain holds the added import.
#[test]
fn the_new_breaches_of_one_form_are_proved_from_one_search_for_each_member()
-> Result<(), Box<dyn std::error::Error>> {
    let (base, head) = (fanned(&[])?, fanned(&[("hub.py", "t/index.py")])?);
    let graph: Graph<'_, Head> = Graph::of(&head);
    let aligned = [Alignment::of(Graph::of(&base), graph)];
    let rules = given(
        MEMBERS,
        |unit| format!("unit:{unit}"),
        |_| Some("//aside.py".to_owned()),
    )?;

    let changes = Changes::of(&graph, &aligned, &rules);

    for at in 0..MEMBERS {
        let standing = changes.standing(at).ok_or("the rule is judged")?;
        let counted = (
            standing.new.certain,
            standing.owed.total(),
            standing.paid.total(),
        );
        assert_eq!(counted, (TARGETS + 1, 0, 0), "{at}");
    }
    let leads = changes.built(changes.leads(0));
    let identities: Vec<&Identity> = leads.iter().map(|built| &built.breach.identity).collect();
    let first = Identity::Forbid {
        rule: "u000/no-t".to_owned(),
        member: Member::File("u000.py".to_owned()),
        reached: Forbidden::File("t/index.py".to_owned()),
    };
    assert_eq!(identities, [&first]);
    Ok(())
}

/// How many units the graph of sets to avoid holds.
const AVOIDING: usize = 300;

/// How many files `t/` holds in the graph of sets to avoid.
const WIDE: usize = 5_000;

/// The forbids that each avoid a set of their own, of a second set of many files, are each judged alone, by a walk back from their second set, where splitting the view at each set would cost more: one closure of many columns for each.
///
/// Scenario: 300 units, each of `main.py` and `adapter.py`, `main.py` loading `adapter.py`, which loads `hub.py`, which loads each of the 5,000 files of `t/`. Each unit has a forbid of its `main.py` to `t/` avoiding its own `adapter.py`, judged with the head as its own base: each reaches `t/` on the view, and none by a route that avoids its adapter. A check that split the view at each adapter would take 300 closures of 5,000 columns, which the test's four seconds do not allow.
///
/// Expected behavior:
/// - each rule is kept, with no breach new, owed or paid.
#[test]
fn forbids_that_avoid_sets_of_their_own_are_judged_alone_where_a_closure_costs_more()
-> Result<(), Box<dyn std::error::Error>> {
    let mut builder = Builder::default();
    builder.file("hub.py", Kind::Source);
    for at in 0..WIDE {
        let target = format!("t/t{at:04}.py");
        builder.file(&target, Kind::Source);
        edge(&mut builder, "hub.py", &target);
    }
    for at in 0..AVOIDING {
        let (main, adapter) = (format!("u{at:03}/main.py"), format!("u{at:03}/adapter.py"));
        builder.file(&main, Kind::Source);
        builder.file(&adapter, Kind::Source);
        edge(&mut builder, &main, &adapter);
        edge(&mut builder, &adapter, "hub.py");
    }
    let snapshot = frozen(builder)?;
    let head: Graph<'_, Head> = Graph::of(&snapshot);
    let aligned = [Alignment::of(Graph::of(&snapshot), head)];
    let rules = given(
        AVOIDING,
        |unit| format!("//{unit}/main.py"),
        |unit| Some(format!("//{unit}/adapter.py")),
    )?;

    let changes = Changes::of(&head, &aligned, &rules);

    for at in 0..AVOIDING {
        let standing = changes.standing(at).ok_or("the rule is judged")?;
        let counted = (
            standing.new.total(),
            standing.owed.total(),
            standing.paid.total(),
        );
        assert_eq!(
            (standing.verdict, counted),
            (Verdict::Kept, (0, 0, 0)),
            "{at}"
        );
    }
    Ok(())
}
