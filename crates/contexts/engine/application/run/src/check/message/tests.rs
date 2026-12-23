// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line of a breach of each form, at each point, new and owed, and of one that a straight import alone makes new.

use graph::{Followed, Kind, Point, Selector};
use rules::{
    Declaration, Forbidden, Forbids, Form, Grain, Identity, Member, Mode, Rule, State, Subject,
    Universe,
};

use super::{message, straight};

/// Returns the declaration of a rule `stated` of the form `form`, up to `point`.
fn declared(form: Form, point: Point) -> Declaration {
    Declaration {
        rule: Rule {
            id: "stated".to_owned(),
            form,
            followed: Followed::up_to(point),
            universe: Universe::Sources,
        },
        mode: Mode::Hold,
        why: None,
        fix: None,
        place: None,
    }
}

/// Returns the subject of every source file.
fn sources() -> Subject {
    Subject {
        set: Selector::of_kind(Kind::Source),
        grain: Grain::Files,
    }
}

/// The line says what the rule judges: what a member loads, up to the point that the rule counts, what it names, or the cycle that two members close; and that the change makes it only where it does.
///
/// Scenario: a breach by `shop/a.py` of `shop/b.py` is told of an acyclic rule and of a forbid that judges loading, at each of the three points, and of a forbid that judges naming, with `shop/b.py` and with the external package `httpx`; each new, and the acyclic at import, the forbid at `loaded` and the one that names owed too; and a breach of the missing name `shop.gone`, new and owed.
///
/// Expected behavior:
/// - each line is the one below, its `now` there only where the breach is new;
/// - a missing name's line is the same, new and owed.
#[test]
fn the_line_of_a_breach_says_what_its_rule_judges_and_now_where_the_change_makes_it() {
    let points = [Point::AtImport, Point::Loaded, Point::Mentioned];
    let cycles = Form::Acyclic {
        subject: sources(),
        avoiding: None,
    };
    let acyclic = |point| declared(cycles.clone(), point);
    let forbid = |forbids, point| {
        let form = Form::Forbid {
            subject: sources(),
            to: Selector::of_kind(Kind::Source),
            forbids,
            avoiding: None,
            granted: Vec::new(),
        };
        declared(form, point)
    };
    let member = |path: &str| Member::File(path.to_owned());
    let closed = Identity::Acyclic {
        rule: "stated".to_owned(),
        first: member("shop/a.py"),
        second: member("shop/b.py"),
    };
    let reached = |reached| Identity::Forbid {
        rule: "stated".to_owned(),
        member: member("shop/a.py"),
        reached,
    };
    let file = reached(Forbidden::File("shop/b.py".to_owned()));
    let package = reached(Forbidden::Package("httpx".to_owned()));
    let missing = reached(Forbidden::Missing("shop.gone".to_owned()));
    let names = forbid(Forbids::Naming, Point::Mentioned);

    let cycles = points.map(|point| message(&acyclic(point), (&closed, &[]), State::New));
    let loads =
        points.map(|point| message(&forbid(Forbids::Reaching, point), (&file, &[]), State::New));
    let written = [&file, &package].map(|identity| message(&names, (identity, &[]), State::New));
    let owed = [
        message(&acyclic(Point::AtImport), (&closed, &[]), State::Owed),
        message(
            &forbid(Forbids::Reaching, Point::Loaded),
            (&file, &[]),
            State::Owed,
        ),
        message(&names, (&file, &[]), State::Owed),
    ];
    let nothing = [State::New, State::Owed].map(|state| message(&names, (&missing, &[]), state));

    assert_eq!(
        cycles,
        [
            "shop/a.py and shop/b.py now load each other at import.",
            "shop/a.py and shop/b.py now load each other.",
            "shop/a.py and shop/b.py now mention each other.",
        ]
    );
    assert_eq!(
        loads,
        [
            "shop/a.py can now load shop/b.py at import.",
            "shop/a.py can now load shop/b.py.",
            "shop/a.py can now reach shop/b.py, counting what is imported for types only.",
        ]
    );
    assert_eq!(
        written,
        [
            "shop/a.py now names shop/b.py.",
            "shop/a.py now names httpx.",
        ]
    );
    assert_eq!(
        owed,
        [
            "shop/a.py and shop/b.py load each other at import.",
            "shop/a.py can load shop/b.py.",
            "shop/a.py names shop/b.py.",
        ]
    );
    assert_eq!(
        nothing,
        ["shop/a.py imports shop.gone, which names nothing in the codebase."; 2]
    );
}

/// The line of an acyclic rule's breach whose routes pass members names them after the cycle, in the order that the routes pass them.
///
/// Scenario: a breach of `shop/a` and `shop/b` of an acyclic rule at import, new, whose routes pass `shop/c`; and one, owed, whose routes pass `shop/c`, `shop/d` and `shop/e`.
///
/// Expected behavior:
/// - each line is the one below.
#[test]
fn the_line_of_a_cycle_that_passes_members_names_them() {
    let cycles = Form::Acyclic {
        subject: sources(),
        avoiding: None,
    };
    let declaration = declared(cycles, Point::AtImport);
    let closed = Identity::Acyclic {
        rule: "stated".to_owned(),
        first: Member::Unit("shop/a".to_owned()),
        second: Member::Unit("shop/b".to_owned()),
    };

    let one = message(&declaration, (&closed, &["shop/c"]), State::New);
    let three = message(
        &declaration,
        (&closed, &["shop/c", "shop/d", "shop/e"]),
        State::Owed,
    );

    assert_eq!(
        one,
        "shop/a and shop/b now load each other at import, through shop/c."
    );
    assert_eq!(
        three,
        "shop/a and shop/b load each other at import, through shop/c, shop/d and shop/e."
    );
}

/// Returns the declaration of a forbid `stated` of every source file, that
/// judges as `forbids` says, up to `point`.
fn forbid(forbids: Forbids, point: Point) -> Declaration {
    let form = Form::Forbid {
        subject: sources(),
        to: Selector::of_kind(Kind::Source),
        forbids,
        avoiding: None,
        granted: Vec::new(),
    };
    declared(form, point)
}

/// The line of an owed breach that a straight import alone makes new says that its member could load what it reaches before and imports it straight now, from the import's file where the member is a unit (7.17 of `docs/spec/rules.md`).
///
/// Scenario: a breach by `shop/a.py` of `lib/b.py` of a forbid that judges loading, at each of the three points; one by the unit `shop` of `lib/b.py`, its import from `shop/a.py`, of a forbid at `loaded` and of one that judges naming; and one by `shop/a.py` of the missing name `shop.gone`; each made new by a straight import alone.
///
/// Expected behavior:
/// - each line is the one below;
/// - a missing name's line is the line of any new breach of it.
#[test]
fn the_line_of_a_breach_that_a_straight_import_makes_new_says_its_member_could_load_it_before() {
    let points = [Point::AtImport, Point::Loaded, Point::Mentioned];
    let reached = |member, reached| Identity::Forbid {
        rule: "stated".to_owned(),
        member,
        reached,
    };
    let file = reached(
        Member::File("shop/a.py".to_owned()),
        Forbidden::File("lib/b.py".to_owned()),
    );
    let unit = reached(
        Member::Unit("shop".to_owned()),
        Forbidden::File("lib/b.py".to_owned()),
    );
    let missing = reached(
        Member::File("shop/a.py".to_owned()),
        Forbidden::Missing("shop.gone".to_owned()),
    );

    let loads = points.map(|point| straight(&forbid(Forbids::Reaching, point), &file, "shop/a.py"));
    let of_a_unit = [Forbids::Reaching, Forbids::Naming]
        .map(|forbids| straight(&forbid(forbids, Point::Loaded), &unit, "shop/a.py"));
    let nothing = straight(
        &forbid(Forbids::Naming, Point::Mentioned),
        &missing,
        "shop/a.py",
    );

    assert_eq!(
        loads,
        [
            "shop/a.py could load lib/b.py at import before, and now imports it straight.",
            "shop/a.py could load lib/b.py before, and now imports it straight.",
            "shop/a.py could reach lib/b.py before, counting what is imported for types only, and now imports it straight.",
        ]
    );
    assert_eq!(
        of_a_unit,
        [
            "shop could load lib/b.py before, and now imports it straight from shop/a.py.",
            "shop named lib/b.py before, and now names it from shop/a.py too.",
        ]
    );
    assert_eq!(
        nothing,
        "shop/a.py imports shop.gone, which names nothing in the codebase."
    );
}
