// SPDX-License-Identifier: MIT OR Apache-2.0
//! Three moves of a project's history compared across the moves that git finds in them: a vendored folder moved, a package moved under a new root, and modules moved into a subpackage, each a small tree whose cycles stand before and after the move; a pair whose members' order turns across a move; and a missing name written by a module moved by likeness, its breach and the cause of a hop into it (7.11 and 7.12 of `docs/spec/rules.md`).

use std::num::NonZeroU32;

use graph::{
    Alignment, Base, Builder, Certainty, Fails, Followed, Graph, Head, Kind, Loads, Point,
    Selector, Snapshot,
};
use ordy_rules::{
    Forbids, Form, Grain, Identity, Member, Rule, State, Subject, Universe, compare, judge_all,
};

/// Returns a graph of the source files `paths`, each edge of `edges` from
/// a path to a path, certain, at import by an import statement.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(paths: &[&str], edges: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to) in edges {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the acyclic rule of every source file.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn acyclic() -> Rule {
    Rule {
        id: "no-cycle".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: Selector::read("kind:source", "").unwrap(),
                grain: Grain::Files,
            },
            avoiding: None,
        },
        followed: Followed::up_to(Point::Mentioned),
        universe: Universe::Sources,
    }
}

/// What a comparison says: each breach of the head by its two members, or
/// a forbid's by its member and what it reaches, and its state, and each
/// paid breach likewise.
type Said = (Vec<(String, String, State)>, Vec<(String, String)>);

/// Returns the two members of an acyclic breach, or a forbid's member and
/// the name of what it reaches.
fn members(identity: &Identity) -> (String, String) {
    let name = |member: &Member| match member {
        Member::File(path) | Member::Unit(path) => path.clone(),
    };
    match identity {
        Identity::Acyclic { first, second, .. } => (name(first), name(second)),
        Identity::Forbid {
            member, reached, ..
        } => (name(member), reached.name().to_owned()),
    }
}

/// Returns what the acyclic rule says of the head `new` compared with the
/// base `old`, their files paired by their paths and across `moves`.
fn said(old: &Snapshot, new: &Snapshot, moves: &[(&str, &str)]) -> Said {
    said_by(acyclic(), old, new, moves)
}

/// Returns what `rule` says of the head `new` compared with the base `old`,
/// their files paired by their paths and across `moves`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn said_by(rule: Rule, old: &Snapshot, new: &Snapshot, moves: &[(&str, &str)]) -> Said {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let rules = [rule];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let aligned = Alignment::of(base, head).moved(moves.iter().copied());
    let one = compare(&aligned, &rules, &on_base, &on_head)
        .into_iter()
        .next()
        .unwrap()
        .unwrap();
    let stated = one
        .head
        .iter()
        .map(|stated| {
            let (first, second) = members(&stated.breach.identity);
            (first, second, stated.state)
        })
        .collect();
    let paid = one
        .paid
        .iter()
        .map(|breach| members(&breach.identity))
        .collect();
    (stated, paid)
}

/// Returns each pair of `pairs` with `state`.
fn with(state: State, pairs: &[(&str, &str)]) -> Vec<(String, String, State)> {
    pairs
        .iter()
        .map(|(first, second)| ((*first).to_owned(), (*second).to_owned(), state))
        .collect()
}

/// Returns each pair of `pairs`, owned.
fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(first, second)| ((*first).to_owned(), (*second).to_owned()))
        .collect()
}

/// A vendored folder moved keeps the cycles of its library owed.
///
/// Scenario: a base where `app/__init__.py` imports `app/vendor/web/__init__.py`, which imports `sessions.py`, which imports `adapters.py`, which imports the package back; a head where the folder is `app/_vendor/`, each file the same. The two are compared across the four moves that git finds, and with no move.
///
/// Expected behavior:
/// - across the moves, the head's three pairs of the cycle are owed and nothing is paid;
/// - with no move, the three are new and the base's three are paid.
#[test]
fn a_vendored_folder_moved_keeps_the_cycles_of_its_library_owed() {
    let tree = |folder: &str| {
        let top = format!("app/{folder}/__init__.py");
        let web = format!("app/{folder}/web/__init__.py");
        let adapters = format!("app/{folder}/web/adapters.py");
        let sessions = format!("app/{folder}/web/sessions.py");
        let (web, adapters, sessions) = (web.as_str(), adapters.as_str(), sessions.as_str());
        frozen(
            &["app/__init__.py", &top, web, adapters, sessions],
            &[
                ("app/__init__.py", web),
                (web, sessions),
                (sessions, adapters),
                (adapters, web),
            ],
        )
    };
    let (old, new) = (tree("vendor"), tree("_vendor"));
    let moves = [
        ("app/vendor/__init__.py", "app/_vendor/__init__.py"),
        ("app/vendor/web/__init__.py", "app/_vendor/web/__init__.py"),
        ("app/vendor/web/adapters.py", "app/_vendor/web/adapters.py"),
        ("app/vendor/web/sessions.py", "app/_vendor/web/sessions.py"),
    ];

    let across = said(&old, &new, &moves);
    let apart = said(&old, &new, &[]);

    let cycle = |folder: &str| {
        let web = format!("app/{folder}/web/__init__.py");
        let adapters = format!("app/{folder}/web/adapters.py");
        let sessions = format!("app/{folder}/web/sessions.py");
        vec![
            (web.clone(), adapters.clone()),
            (web, sessions.clone()),
            (adapters, sessions),
        ]
    };
    let state = |pairs: Vec<(String, String)>, state: State| -> Vec<(String, String, State)> {
        pairs
            .into_iter()
            .map(|(first, second)| (first, second, state))
            .collect()
    };
    assert_eq!(across, (state(cycle("_vendor"), State::Owed), Vec::new()));
    assert_eq!(
        apart,
        (state(cycle("_vendor"), State::New), cycle("vendor"))
    );
}

/// A package moved under a new root keeps its cycle owed.
///
/// Scenario: a base where `app/__init__.py` imports `app/locations.py`, and `app/locations.py` and `app/util.py` import each other; a head where the three stand under `src/app/_internal/` with the same imports, and a new `src/app/__init__.py` imports the package there. The two are compared across the three moves that git finds, and with no move.
///
/// Expected behavior:
/// - across the moves, the one pair of the cycle is owed and nothing is paid;
/// - with no move, it is new and the base's pair is paid.
#[test]
fn a_package_moved_under_a_new_root_keeps_its_cycle_owed() {
    let old = frozen(
        &["app/__init__.py", "app/locations.py", "app/util.py"],
        &[
            ("app/__init__.py", "app/locations.py"),
            ("app/locations.py", "app/util.py"),
            ("app/util.py", "app/locations.py"),
        ],
    );
    let (top, inner) = ("src/app/__init__.py", "src/app/_internal/__init__.py");
    let (locations, util) = (
        "src/app/_internal/locations.py",
        "src/app/_internal/util.py",
    );
    let new = frozen(
        &[top, inner, locations, util],
        &[
            (top, inner),
            (inner, locations),
            (locations, util),
            (util, locations),
        ],
    );
    let moves = [
        ("app/__init__.py", inner),
        ("app/locations.py", locations),
        ("app/util.py", util),
    ];

    let across = said(&old, &new, &moves);
    let apart = said(&old, &new, &[]);

    assert_eq!(
        across,
        (with(State::Owed, &[(locations, util)]), Vec::new())
    );
    assert_eq!(
        apart,
        (
            with(State::New, &[(locations, util)]),
            owned(&[("app/locations.py", "app/util.py")])
        )
    );
}

/// Modules moved into a subpackage keep the cycle of a module moved by likeness owed.
///
/// Scenario: a base where `app/main.py` and `app/basecommand.py` import each other, and `app/basecommand.py` imports `app/cmdoptions.py` and `app/status_codes.py`; a head where the last three stand in `app/cli/`, `basecommand.py` moved to `base_command.py`, with the same imports, `app/main.py` staying. The two are compared across the three moves that git finds, the move by likeness among them, and with no move.
///
/// Expected behavior:
/// - across the moves, the one pair of the cycle, between `app/cli/base_command.py` and `app/main.py`, is owed and nothing is paid;
/// - with no move, it is new and the base's pair is paid.
#[test]
fn modules_moved_into_a_subpackage_keep_the_cycle_of_a_module_moved_by_likeness_owed() {
    let old = frozen(
        &[
            "app/basecommand.py",
            "app/cmdoptions.py",
            "app/main.py",
            "app/status_codes.py",
        ],
        &[
            ("app/basecommand.py", "app/cmdoptions.py"),
            ("app/basecommand.py", "app/main.py"),
            ("app/basecommand.py", "app/status_codes.py"),
            ("app/main.py", "app/basecommand.py"),
        ],
    );
    let (command, options, codes) = (
        "app/cli/base_command.py",
        "app/cli/cmdoptions.py",
        "app/cli/status_codes.py",
    );
    let new = frozen(
        &[
            "app/cli/__init__.py",
            command,
            options,
            codes,
            "app/main.py",
        ],
        &[
            (command, options),
            (command, "app/main.py"),
            (command, codes),
            ("app/main.py", "app/cli/__init__.py"),
            ("app/main.py", command),
        ],
    );
    let moves = [
        ("app/basecommand.py", command),
        ("app/cmdoptions.py", options),
        ("app/status_codes.py", codes),
    ];

    let across = said(&old, &new, &moves);
    let apart = said(&old, &new, &[]);

    assert_eq!(
        across,
        (with(State::Owed, &[(command, "app/main.py")]), Vec::new())
    );
    assert_eq!(
        apart,
        (
            with(State::New, &[(command, "app/main.py")]),
            owned(&[("app/basecommand.py", "app/main.py")])
        )
    );
}

/// A pair whose members' order turns across a move is owed.
///
/// Scenario: a base where `app/main.py` and `app/util.py` import each other; a head where `app/util.py` is `app/_util.py`, with the same imports, so that the pair, `app/main.py` first in the base, is `app/_util.py` first in the head. The two are compared across the move, and with no move.
///
/// Expected behavior:
/// - across the move, the head's pair of `app/_util.py` and `app/main.py` is owed and nothing is paid;
/// - with no move, it is new and the base's pair is paid.
#[test]
fn a_pair_whose_members_order_turns_across_a_move_is_owed() {
    let old = frozen(
        &["app/main.py", "app/util.py"],
        &[
            ("app/main.py", "app/util.py"),
            ("app/util.py", "app/main.py"),
        ],
    );
    let new = frozen(
        &["app/_util.py", "app/main.py"],
        &[
            ("app/_util.py", "app/main.py"),
            ("app/main.py", "app/_util.py"),
        ],
    );

    let across = said(&old, &new, &[("app/util.py", "app/_util.py")]);
    let apart = said(&old, &new, &[]);

    assert_eq!(
        across,
        (
            with(State::Owed, &[("app/_util.py", "app/main.py")]),
            Vec::new()
        )
    );
    assert_eq!(
        apart,
        (
            with(State::New, &[("app/_util.py", "app/main.py")]),
            owned(&[("app/main.py", "app/util.py")])
        )
    );
}

/// Returns a graph of the source file at `path` alone, in the unit `unit`,
/// which writes the missing name `six.moves.urllib` at import.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn writing(path: &str, unit: &str) -> Snapshot {
    let mut builder = Builder::default();
    builder.file(path, Kind::Source);
    builder.module(path, "net");
    builder.unit(unit, &[path]);
    builder.package("six");
    let fails = Fails {
        caught: false,
        in_a_module: false,
        ..Fails::default()
    };
    let line = NonZeroU32::new(3);
    builder.missing(path, "six.moves.urllib", Loads::AtImport, line, fails);
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the forbid of the source files, at `grain`, that says
/// `direct = true` into `missing:`, up to `mentioned`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn written(grain: Grain) -> Rule {
    Rule {
        id: "written".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::read("kind:source", "").unwrap(),
                grain,
            },
            to: Selector::read("missing:", "").unwrap(),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::Mentioned),
        universe: Universe::Sources,
    }
}

/// Returns how many hops the cause of each breach of `rule` on the head
/// `new` holds, compared with the base `old` across `moves`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn caused(rule: Rule, old: &Snapshot, new: &Snapshot, moves: &[(&str, &str)]) -> Vec<usize> {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let rules = [rule];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let aligned = Alignment::of(base, head).moved(moves.iter().copied());
    let one = compare(&aligned, &rules, &on_base, &on_head)
        .into_iter()
        .next()
        .unwrap()
        .unwrap();
    one.head.iter().map(|stated| stated.cause.len()).collect()
}

/// A missing name written by a module moved by likeness keeps its breach owed.
///
/// Scenario: the source files are forbidden, with `direct = true`, to write `missing:`; a base where `pip/download.py` writes the missing name `six.moves.urllib` at import, and a head where git moves the module by likeness to `src/pip/_internal/download.py`, which writes the same name. The two are compared across the move, and with no move.
///
/// Expected behavior:
/// - across the move, the head's breach of `src/pip/_internal/download.py` with `six.moves.urllib` is owed and nothing is paid;
/// - with no move, it is new and the base's breach of `pip/download.py` is paid.
#[test]
fn a_missing_name_written_by_a_module_moved_by_likeness_keeps_its_breach_owed() {
    let (old, new) = ("pip/download.py", "src/pip/_internal/download.py");
    let (base, head) = (writing(old, "pip"), writing(new, "pip"));

    let across = said_by(written(Grain::Files), &base, &head, &[(old, new)]);
    let apart = said_by(written(Grain::Files), &base, &head, &[]);

    let name = "six.moves.urllib";
    assert_eq!(across, (with(State::Owed, &[(new, name)]), Vec::new()));
    assert_eq!(
        apart,
        (with(State::New, &[(new, name)]), owned(&[(old, name)]))
    );
}

/// A hop into a missing name from a module that moved is held by the base's module paired with it.
///
/// Scenario: the source files, at the grain of units, are forbidden with `direct = true` to write `missing:`; a base where `old/net.py`, in the unit `old`, writes `six.moves.urllib` at import, and a head where the module is `new/net.py`, in the unit `new`, which writes it too. The two are compared across the move, and with no move.
///
/// Expected behavior:
/// - the breach of `new` with `six.moves.urllib` is new either way, by its member, and the breach of `old` is paid;
/// - across the move it has no cause, since the base's `old/net.py` writes the same name; with no move, its cause is the one hop into the name.
#[test]
fn a_hop_into_a_missing_name_from_a_module_moved_is_held_by_the_module_paired_with_it() {
    let (old, new) = ("old/net.py", "new/net.py");
    let (base, head) = (writing(old, "old"), writing(new, "new"));
    let name = "six.moves.urllib";

    let said = said_by(written(Grain::Units), &base, &head, &[(old, new)]);
    let across = caused(written(Grain::Units), &base, &head, &[(old, new)]);
    let apart = caused(written(Grain::Units), &base, &head, &[]);

    assert_eq!(
        said,
        (with(State::New, &[("new", name)]), owned(&[("old", name)]))
    );
    assert_eq!((across, apart), (vec![0], vec![1]));
}
