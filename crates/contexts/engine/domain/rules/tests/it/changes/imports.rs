// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid's owed breach made new where the change joins its pair by imports and the base joined it only through a package's `__init__.py`, as its rule by imports calls it new, counted and built by a check and compared alone on changes written by hand: its proof and its cause that rule's, a standing accept that does not take it on, an exception that masks its import from that rule too, and a rule with no rule by imports compared as before (7.17 and 16.6 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use std::num::NonZeroU32;

use graph::{
    Alignment, Base, Builder, Certainty, Cut, Followed, Graph, Head, Hop, Kind, Loads, Node, Point,
    Selector, Snapshot,
};
use ordy_rules::{
    Accept, Aside, Changes, Forbids, Form, Grain, Proof, Rule, Split, Standing, State, Subject,
    Universe, compare, judge_all,
};

/// The package's `__init__.py`, which imports each of its modules.
const INIT: &str = "pkg/__init__.py";

/// The files of every graph here: a package's `__init__.py` and four of
/// its modules.
const FILES: [&str; 5] = [
    INIT,
    "pkg/models.py",
    "pkg/content.py",
    "pkg/decoders.py",
    "pkg/cookies.py",
];

/// The edges of every graph here: each module loads the package's
/// `__init__.py` by a parent package, and that file imports each module.
fn package() -> Vec<(&'static str, &'static str, &'static str)> {
    let modules = FILES.iter().skip(1);
    let up = modules
        .clone()
        .map(|module| (*module, INIT, "parent package"));
    let down = modules.map(|module| (INIT, *module, "import statement"));
    up.chain(down).collect()
}

/// Returns a graph of [`FILES`] with the edges of [`package`] and each of
/// `imports`, a certain import at import of a file's path to another's, at
/// the line of its place among them, counted from 1.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(imports: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    for file in FILES {
        builder.file(file, Kind::Source);
    }
    for (from, to, mechanism) in package() {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            mechanism,
            None,
        );
    }
    for (line, (from, to)) in (1..).zip(imports) {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            NonZeroU32::new(line),
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the forbid `pkg/apart` of `pkg/models.py` to `to`, file by
/// file, following `followed`, or with `direct = true` on what it names.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn forbid(to: &str, forbids: Forbids, followed: Followed) -> Rule {
    let set = |text: &str| Selector::read(text, "").unwrap();
    Rule {
        id: "pkg/apart".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: set("//pkg/models.py"),
                grain: Grain::Files,
            },
            to: set(&format!("//{to}")),
            forbids,
            avoiding: None,
            granted: Vec::new(),
        },
        followed,
        universe: Universe::Sources,
    }
}

/// Returns the forbid of `pkg/models.py` to `to` on what it loads, by
/// every mechanism.
fn loading(to: &str) -> Rule {
    forbid(to, Forbids::Reaching, Followed::up_to(Point::Loaded))
}

/// A lead as its state, its proof's hops, its cause, the import that it
/// stands for, and whether its rule by imports and a straight hop make it
/// new.
type Lead = (State, Vec<String>, Vec<String>, Option<String>, bool, bool);

/// What a check says of the rule: what it counts, how many breaches each
/// accept takes on, and each lead, each hop as its two paths.
type Said = (Standing, Vec<usize>, Vec<Lead>);

/// Returns `hop`, of `head`, as its two paths.
fn named(head: &Graph<'_, Head>, hop: &Hop<Head>) -> String {
    let path = |file| head.path(file).unwrap_or_default().to_owned();
    match hop {
        Hop::File(edge) => format!("{} {}", path(edge.from), path(edge.to)),
        Hop::External(_) | Hop::Missing(_) => format!("{} out", path(hop.from())),
    }
}

/// Returns what a check says of `rule` on the change from `base` to `head`,
/// with `accepts`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn said(rule: Rule, (base, head): (&Snapshot, &Snapshot), accepts: Vec<Accept>) -> Said {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let aligned = [Alignment::of(base, head)];
    let rules = [rule];
    let asides = [Aside {
        accepts,
        ..Aside::default()
    }];
    let changes = Changes::set_aside(&head, &aligned, (&rules, &asides));
    let leads = changes
        .built(changes.leads(0))
        .into_iter()
        .zip(changes.leads(0))
        .map(|(built, handle)| {
            let hops = match &built.breach.proof {
                Proof::Chain(chain) => chain.hops.iter().map(|hop| named(&head, hop)).collect(),
                Proof::Hop(hop) => vec![named(&head, hop)],
                Proof::Cycle { .. } => Vec::new(),
            };
            let cause = built.cause.iter().map(|hop| named(&head, hop)).collect();
            let import = built.import.as_ref().map(|hop| named(&head, hop));
            let made = (built.imports, built.straight);
            (handle.state, hops, cause, import, made.0, made.1)
        })
        .collect();
    (changes.standing(0).unwrap(), changes.taken(0), leads)
}

/// Returns each breach of the head that the comparison of `rule` alone
/// states, with its state, its state by its identity alone and its cause.
fn stated(rule: Rule, (base, head): (&Snapshot, &Snapshot)) -> Vec<(State, State, Vec<String>)> {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let rules = [rule];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let compared = compare(&Alignment::of(base, head), &rules, &on_base, &on_head);
    compared
        .iter()
        .flatten()
        .flat_map(|one| &one.head)
        .map(|stated| {
            let cause = stated.cause.iter().map(|hop| named(&head, hop)).collect();
            (stated.state, stated.by_identity, cause)
        })
        .collect()
}

/// Returns what a check counts of `rule` on the change from `base` to
/// `head`, with an exception of the rule that masks the import from `from`
/// to `to`, two paths, on the head, and on the base too where it `stands`
/// there.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn excepted(
    rule: Rule,
    (base, head): (&Snapshot, &Snapshot),
    ((from, to), stands): ((&str, &str), bool),
) -> Standing {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(base), Graph::of(head));
    let on_head = Cut::of([(head.file(from).unwrap(), Node::File(head.file(to).unwrap()))]);
    let on_base = Cut::of([(base.file(from).unwrap(), Node::File(base.file(to).unwrap()))]);
    let aligned = [Alignment::of(base, head)];
    let rules = [rule];
    let asides = [Aside {
        head: on_head,
        bases: if stands { vec![on_base] } else { Vec::new() },
        ..Aside::default()
    }];
    let changes = Changes::set_aside(&head, &aligned, (&rules, &asides));
    changes.standing(0).unwrap()
}

/// Returns `certain` certain breaches.
const fn certain(certain: usize) -> Split {
    Split {
        certain,
        possible: 0,
    }
}

/// Returns `from` and `to`, two paths, as a hop's two paths.
fn hop(from: &str, to: &str) -> String {
    format!("{from} {to}")
}

/// A change that joins a forbid's pair by imports, where the base joined it only through the package's `__init__.py`, makes its owed breach new, proved by the route of imports, its cause the import that the base did not hold; compared alone, it is new too, owed by its identity.
///
/// Scenario: the forbid of `pkg/models.py` to `pkg/decoders.py` on what it loads. Each module loads `pkg/__init__.py` by a parent package, which imports each module, so the base owes the breach; the base imports `pkg/models.py` to `pkg/content.py`, and the head adds `pkg/content.py` to `pkg/decoders.py`.
///
/// Expected behavior:
/// - one certain breach new and none owed;
/// - its lead is proved by `pkg/models.py` to `pkg/content.py` to `pkg/decoders.py`, its cause the second hop alone, it stands for no import, and its rule by imports, not a straight hop, makes it new;
/// - compared alone, it is new, owed by its identity, with the same cause.
#[test]
fn a_route_by_imports_where_the_base_went_only_through_a_package_is_new() {
    let base = frozen(&[("pkg/models.py", "pkg/content.py")]);
    let head = frozen(&[
        ("pkg/models.py", "pkg/content.py"),
        ("pkg/content.py", "pkg/decoders.py"),
    ]);
    let added = hop("pkg/content.py", "pkg/decoders.py");

    let (standing, _, leads) = said(loading("pkg/decoders.py"), (&base, &head), Vec::new());
    let alone = stated(loading("pkg/decoders.py"), (&base, &head));

    assert_eq!((standing.new, standing.owed), (certain(1), certain(0)));
    assert_eq!(
        leads,
        [(
            State::New,
            vec![hop("pkg/models.py", "pkg/content.py"), added.clone()],
            vec![added.clone()],
            None,
            true,
            false
        )]
    );
    assert_eq!(alone, [(State::New, State::Owed, vec![added])]);
}

/// An import of a package's `__init__.py` from a module that loaded it before only on the way to itself is a route by imports that the base had not, and so new; the import its proof, its cause and the import that it stands for.
///
/// Scenario: the forbid of `pkg/models.py` to `pkg/__init__.py` on what it loads, which the base owes by the parent package; the head adds `pkg/models.py` to `pkg/__init__.py` by an import statement.
///
/// Expected behavior:
/// - one certain breach new and none owed;
/// - its lead is proved by the import alone, which is its cause and the import that it stands for, made new by its rule by imports.
#[test]
fn importing_a_package_loaded_before_only_on_the_way_is_new() {
    let base = frozen(&[]);
    let head = frozen(&[("pkg/models.py", INIT)]);
    let added = hop("pkg/models.py", INIT);

    let (standing, _, leads) = said(loading(INIT), (&base, &head), Vec::new());

    assert_eq!((standing.new, standing.owed), (certain(1), certain(0)));
    assert_eq!(
        leads,
        [(
            State::New,
            vec![added.clone()],
            vec![added.clone()],
            Some(added),
            true,
            false
        )]
    );
}

/// A route by imports that the base had too leaves the breach owed, though the change adds another.
///
/// Scenario: the forbid of `pkg/models.py` to `pkg/decoders.py` on what it loads. The base imports `pkg/models.py` to `pkg/content.py` and `pkg/content.py` to `pkg/decoders.py`; the head adds `pkg/models.py` to `pkg/cookies.py` and `pkg/cookies.py` to `pkg/decoders.py`.
///
/// Expected behavior:
/// - none new and one certain owed; compared alone, it is owed.
#[test]
fn a_route_by_imports_that_the_base_had_too_is_owed() {
    let before = [
        ("pkg/models.py", "pkg/content.py"),
        ("pkg/content.py", "pkg/decoders.py"),
    ];
    let base = frozen(&before);
    let head = frozen(&[
        before[0],
        before[1],
        ("pkg/models.py", "pkg/cookies.py"),
        ("pkg/cookies.py", "pkg/decoders.py"),
    ]);

    let (standing, _, _) = said(loading("pkg/decoders.py"), (&base, &head), Vec::new());
    let alone = stated(loading("pkg/decoders.py"), (&base, &head));

    assert_eq!((standing.new, standing.owed), (certain(0), certain(1)));
    assert_eq!(alone, [(State::Owed, State::Owed, Vec::new())]);
}

/// A rule with no rule by imports is compared as before: a forbid with `direct = true`, one that follows import statements alone, and one that follows parent packages alone; a forbid that follows every mechanism has one that follows each but `parent package`.
///
/// Scenario: the rules by imports of the forbid of `pkg/models.py` to `pkg/decoders.py` on what it loads, with `direct = true`, on import statements alone and on parent packages alone are asked for. The change of the first test is judged by the forbid on import statements alone, and that of the second by the forbid of `pkg/models.py` to `pkg/__init__.py` on parent packages alone.
///
/// Expected behavior:
/// - the forbid on what it loads has a rule by imports, following each mechanism but `parent package`; the other three have none;
/// - on import statements alone, the base has no breach, so the head's one is new by its identity, and not by imports;
/// - on parent packages alone, the head's import is not followed, so the breach is owed.
#[test]
fn a_rule_with_no_rule_by_imports_is_compared_as_before() {
    let statements = Followed::naming(Point::Loaded, &["import statement"]);
    let parents = Followed::naming(Point::Loaded, &["parent package"]);
    let to = "pkg/decoders.py";
    let by_imports = loading(to).by_imports().map(|rule| {
        let labels: Vec<String> = rule.followed.labels().map(str::to_owned).collect();
        labels
    });
    let others = [
        forbid(to, Forbids::Naming, Followed::up_to(Point::Loaded)),
        forbid(to, Forbids::Reaching, statements.clone()),
        forbid(to, Forbids::Reaching, parents.clone()),
    ];
    let first = (
        frozen(&[("pkg/models.py", "pkg/content.py")]),
        frozen(&[
            ("pkg/models.py", "pkg/content.py"),
            ("pkg/content.py", "pkg/decoders.py"),
        ]),
    );
    let second = (frozen(&[]), frozen(&[("pkg/models.py", INIT)]));

    let (imports, _, leads) = said(
        forbid(to, Forbids::Reaching, statements),
        (&first.0, &first.1),
        Vec::new(),
    );
    let (loaded, _, _) = said(
        forbid(INIT, Forbids::Reaching, parents),
        (&second.0, &second.1),
        Vec::new(),
    );

    let mut every: Vec<String> = graph::MECHANISMS
        .iter()
        .filter(|label| **label != graph::PARENT_PACKAGE)
        .map(|label| (*label).to_owned())
        .collect();
    every.sort();
    assert_eq!(by_imports, Some(every));
    assert!(others.iter().all(|rule| rule.by_imports().is_none()));
    assert_eq!((imports.new, imports.owed), (certain(1), certain(0)));
    assert!(leads.iter().all(|(.., by_imports, _)| !by_imports));
    assert_eq!((loaded.new, loaded.owed), (certain(0), certain(1)));
}

/// A standing accept does not take on a breach that the rule by imports makes new, and a new accept does.
///
/// Scenario: the change of the first test, counted with a standing accept of `pkg/models.py`'s breaches of `pkg/decoders.py`, then with a new one.
///
/// Expected behavior:
/// - with the standing accept: one new, none accepted, and the accept takes on none;
/// - with the new accept: none new, one accepted among the owed, and the accept takes on one.
#[test]
fn a_standing_accept_does_not_take_on_a_breach_new_by_imports_and_a_new_one_does() {
    let base = frozen(&[("pkg/models.py", "pkg/content.py")]);
    let head = frozen(&[
        ("pkg/models.py", "pkg/content.py"),
        ("pkg/content.py", "pkg/decoders.py"),
    ]);
    let accept = |standing| Accept {
        members: ["pkg/models.py".to_owned()].into(),
        seconds: ["pkg/decoders.py".to_owned()].into(),
        standing,
    };

    let (kept, taken_by_kept, _) = said(
        loading("pkg/decoders.py"),
        (&base, &head),
        vec![accept(true)],
    );
    let (added, taken_by_added, _) = said(
        loading("pkg/decoders.py"),
        (&base, &head),
        vec![accept(false)],
    );

    assert_eq!(
        (kept.new, kept.accepted, taken_by_kept),
        (certain(1), certain(0), vec![0])
    );
    assert_eq!(
        (added.new, added.owed, added.accepted, taken_by_added),
        (certain(0), certain(1), certain(1), vec![1])
    );
}

/// An exception that masks the import by which a change joins the pair by imports masks it from the rule by imports too: the breach stays owed, whether the exception is new or the base declares it too, and is new with no exception.
///
/// Scenario: the change of the first test, which adds `pkg/content.py` to `pkg/decoders.py`, counted by the forbid of `pkg/models.py` to `pkg/decoders.py` on what it loads with an exception of that import on the head alone; then with the exception on the base too; then with none.
///
/// Expected behavior:
/// - with the exception on the head alone: none new and one owed;
/// - with the exception on both graphs: none new and one owed;
/// - with none: one new and none owed.
#[test]
fn an_exception_that_masks_the_import_leaves_the_breach_owed() {
    let base = frozen(&[("pkg/models.py", "pkg/content.py")]);
    let head = frozen(&[
        ("pkg/models.py", "pkg/content.py"),
        ("pkg/content.py", "pkg/decoders.py"),
    ]);
    let masked = ("pkg/content.py", "pkg/decoders.py");

    let new = excepted(loading("pkg/decoders.py"), (&base, &head), (masked, false));
    let standing = excepted(loading("pkg/decoders.py"), (&base, &head), (masked, true));
    let (none, _, _) = said(loading("pkg/decoders.py"), (&base, &head), Vec::new());

    assert_eq!((new.new, new.owed), (certain(0), certain(1)));
    assert_eq!((standing.new, standing.owed), (certain(0), certain(1)));
    assert_eq!((none.new, none.owed), (certain(1), certain(0)));
}
