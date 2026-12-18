// SPDX-License-Identifier: MIT OR Apache-2.0
//! The base of a check: each merge base of the head's commit and the revision named, or the remote's default branch; its refusals, each with its option; a cut history; and several merge bases joined (section 2 of `docs/spec/check.md`, 7.13 of `docs/spec/rules.md`).

use ports::{MemoryProjects, MemoryRevisions};

use super::{FOLDER, NAMED, commit, engine, history, judged};
use crate::check::{Named, Unjudged};
use crate::engine::{Asked, Engine};
use crate::question::Unanswered;
use crate::resolve::{BaseAsked, Side, Unresolved};
use crate::spell::Refused;

/// A package of two plain files.
const PLAIN: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "x = 1\n"),
    ("shop/b.py", "y = 1\n"),
];

/// The same package, its two files loading each other at import.
const CYCLE: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "import shop.b\n"),
    ("shop/b.py", "import shop.a\n"),
];

/// Returns the history of `history`, `c1` plain and `HEAD`'s `c2` cyclic, whose remote's default branch has moved on from `c1` to `c3`, which holds the cycle too.
fn moved_on() -> MemoryRevisions {
    history(&PLAIN, &CYCLE)
        .with_parents("c3", commit("c3", &CYCLE), &["c1"])
        .named("origin/main", "c3")
}

/// The base is each merge base of the head's commit and the revision named, or the remote's default branch: never the revision itself, nor what the working tree holds.
///
/// Scenario: `c1` is plain; `HEAD`'s `c2`, its child, makes a cycle of two files, and the working tree holds the same; the remote's default branch `origin/main` has moved on to `c3`, another child of `c1` that makes the same cycle. The check is asked with no base, and with `--base c3`.
///
/// Expected behavior:
/// - with no base, the base is `origin/main`, the default branch, its one merge base `c1`, in a whole history;
/// - with `--base c3`, it is `c3`, asked, its one merge base `c1`;
/// - in each, the cycle is new, `c3`'s own cycle being no part of the base.
#[test]
fn the_base_is_each_merge_base_with_the_head_never_the_revision_itself() {
    let engine = engine(&CYCLE, moved_on(), MemoryProjects::new());

    let default = judged(&engine).unwrap();
    let named = engine
        .judge(&Asked::at(FOLDER), Some("c3"), Named::AtMost(NAMED))
        .unwrap();

    let base = |asked: &str, default: bool| BaseAsked {
        asked: asked.to_owned(),
        default,
        commits: vec!["c1".to_owned()],
        shallow: false,
    };
    assert_eq!(
        (default.base, default.new.len()),
        (base("origin/main", true), 1)
    );
    assert_eq!((named.base, named.new.len()), (base("c3", false), 1));
}

/// With no base named and no default branch recorded, the check is refused `no_default_base`, naming the remote and offering the branches that the history holds; no branch is guessed.
///
/// Scenario: a history with no `refs/remotes/<remote>/HEAD`, which holds `origin/master`; then one whose branch's upstream is the remote `upstream`, which holds no branch of the three names. The check is asked of each, and the first refusal spelled.
///
/// Expected behavior:
/// - the first is refused with the remote `origin` and the branch `origin/master` offered, and its spelling `no_default_base` offers it too;
/// - the second is refused with the remote `upstream` and no branch.
#[test]
fn with_no_default_branch_the_check_is_refused_and_no_branch_is_guessed() {
    let mut origin = MemoryRevisions::new()
        .with("c1", commit("c1", &PLAIN))
        .named("HEAD", "c1")
        .named("origin/master", "c1");
    let upstream = origin.clone().with_upstream("upstream");
    origin = origin.named("main", "c1");

    let refused = judged(&engine(&PLAIN, origin, MemoryProjects::new())).unwrap_err();
    let other = judged(&engine(&PLAIN, upstream, MemoryProjects::new())).unwrap_err();

    let none = |remote: &str, branches: &[&str]| {
        Unjudged::Unresolved(Unresolved::NoDefaultBase {
            folder: FOLDER.to_owned(),
            remote: remote.to_owned(),
            branches: branches.iter().map(|branch| (*branch).to_owned()).collect(),
        })
    };
    assert_eq!(refused, none("origin", &["origin/master"]));
    assert_eq!(other, none("upstream", &[]));
    let spelled = Refused::unjudged(FOLDER, refused);
    assert_eq!(
        (spelled.refusal.reason(), spelled.offered),
        ("no_default_base", vec!["origin/master".to_owned()])
    );
}

/// A revision that the history does not hold is refused on its side, as a cut history refuses it where the history is cut; two revisions that share no commit are refused `no_merge_base`, or as a cut history where the history is cut.
///
/// Scenario: a history of `c1` and its child `c2`, `HEAD`, beside an orphan commit `c9`; the check is asked with `--base nope`, with `--at nope`, and with `--base c9`, of the history whole and cut.
///
/// Expected behavior:
/// - whole, `--base nope` is no such revision on the base's side, `--at nope` on the head's, and `--base c9` no merge base with `c9`;
/// - cut, `--base nope` and `--base c9` are each a cut history of the revision asked, on the base's side.
#[test]
fn each_refusal_of_a_revision_holds_its_side() {
    let whole = history(&PLAIN, &PLAIN).with("c9", commit("c9", &PLAIN));
    let cut = whole.clone().cut();
    let asked = |history: &MemoryRevisions, at: Option<&str>, base: &str| {
        let engine = engine(&PLAIN, history.clone(), MemoryProjects::new());
        let asked = at.map_or_else(|| Asked::at(FOLDER), |at| Asked::at(FOLDER).at_revision(at));
        engine
            .judge(&asked, Some(base), Named::AtMost(NAMED))
            .unwrap_err()
    };
    let revision = |unanswered: fn(String, String) -> Unanswered, name: &str, side: Side| {
        Unjudged::from(Unresolved::of(
            unanswered(FOLDER.to_owned(), name.to_owned()),
            side,
        ))
    };
    let missing = |folder, revision| Unanswered::NoSuchRevision { folder, revision };
    let shallow = |folder, revision| Unanswered::ShallowHistory { folder, revision };

    assert_eq!(
        asked(&whole, None, "nope"),
        revision(missing, "nope", Side::Base)
    );
    assert_eq!(
        asked(&whole, Some("nope"), "c1"),
        revision(missing, "nope", Side::Head)
    );
    assert_eq!(
        asked(&whole, None, "c9"),
        Unjudged::Unresolved(Unresolved::NoMergeBase {
            folder: FOLDER.to_owned(),
            revision: "c9".to_owned(),
        })
    );
    assert_eq!(
        asked(&cut, None, "nope"),
        revision(shallow, "nope", Side::Base)
    );
    assert_eq!(asked(&cut, None, "c9"), revision(shallow, "c9", Side::Base));
}

/// A cut history that gives a merge base is read as a whole one, and the base says that it is cut.
///
/// Scenario: the history of `c1` and `HEAD`'s `c2`, cut; the check is asked with no base.
///
/// Expected behavior:
/// - it runs, its base `origin/main` with the merge base `c1`, and says that the history is cut.
#[test]
fn a_cut_history_that_gives_a_merge_base_is_read_and_says_so() {
    let engine = engine(&PLAIN, history(&PLAIN, &PLAIN).cut(), MemoryProjects::new());

    let base = judged(&engine).unwrap().base;

    assert_eq!(
        base,
        BaseAsked {
            asked: "origin/main".to_owned(),
            default: true,
            commits: vec!["c1".to_owned()],
            shallow: true,
        }
    );
}

/// Returns the files of a criss-cross whose imports `on` names: the cycle of `a1` and `a2` where it names `a`, `b1`'s import of `b2` where it names `b1` and `b2`'s of `b1` where it names `b2`, and the cycle of `c1` and `c2` where it names `c`.
fn crossed(on: &[&str]) -> Vec<(&'static str, &'static str)> {
    let pick = |name: &str, import: &'static str| {
        if on.contains(&name) {
            import
        } else {
            "x = 1\n"
        }
    };
    vec![
        ("shop/__init__.py", ""),
        ("shop/a1.py", pick("a", "import shop.a2\n")),
        ("shop/a2.py", pick("a", "import shop.a1\n")),
        ("shop/b1.py", pick("b1", "import shop.b2\n")),
        ("shop/b2.py", pick("b2", "import shop.b1\n")),
        ("shop/c1.py", pick("c", "import shop.c2\n")),
        ("shop/c2.py", pick("c", "import shop.c1\n")),
    ]
}

/// With several merge bases a breach is owed where any base owes it, a new breach's cause is the hops that no base holds, and a breach that every base pays is paid once.
///
/// Scenario: a criss-cross: `c2` and `c3`, children of `c1`, each merged into the other, as `HEAD`'s `c4` and the default branch's `c5`, so that `c2` and `c3` are both merge bases. `c2` holds the cycle of `a1` and `a2`, and `c3` `b1`'s import of `b2`; both hold the cycle of `c1` and `c2`. The head holds the cycle of `a1` and `a2`, and that of `b1` and `b2`, and not that of `c1` and `c2`.
///
/// Expected behavior:
/// - the base's merge bases are `c2` and `c3`;
/// - the cycle of `a1` and `a2`, which `c2` owes, is owed;
/// - the cycle of `b1` and `b2` is new, its cause the hop from `b2` alone, the second of its chain, since `c3` holds the other;
/// - the cycle of `c1` and `c2`, which both bases pay, is paid once, and the rule counts one of each.
#[test]
fn with_several_merge_bases_a_breach_is_owed_where_any_base_owes_it() {
    let head = crossed(&["a", "b1", "b2"]);
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &crossed(&[])))
        .with_parents("c2", commit("c2", &crossed(&["a", "c"])), &["c1"])
        .with_parents("c3", commit("c3", &crossed(&["b1", "c"])), &["c1"])
        .with_parents("c4", commit("c4", &head), &["c2", "c3"])
        .with_parents("c5", commit("c5", &head), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");
    let engine = engine(&head, history, MemoryProjects::new());

    let judged = judged(&engine).unwrap();

    let prints = |found: &[crate::check::Finding]| -> Vec<[String; 2]> {
        found
            .iter()
            .map(|found| found.fingerprint.clone())
            .collect()
    };
    let cycle_of = |a: &str, b: &str| [format!("shop/{a}.py"), format!("shop/{b}.py")];
    assert_eq!(judged.base.commits, ["c2", "c3"]);
    assert_eq!(prints(&judged.owed), [cycle_of("a1", "a2")]);
    assert_eq!(prints(&judged.new), [cycle_of("b1", "b2")]);
    assert_eq!(judged.new[0].cause, Some(vec![1]));
    let paid: Vec<&[String; 2]> = judged.paid.iter().map(|paid| &paid.fingerprint).collect();
    assert_eq!(paid, [&cycle_of("c1", "c2")]);
    let cycle = &judged.rules[0];
    assert_eq!(
        (cycle.new.certain, cycle.owed.certain, cycle.paid.certain),
        (1, 1, 1)
    );
}

/// The files of a commit, each its path and its text.
type Files<'a> = &'a [(&'a str, &'a str)];

/// Returns the criss-cross of `with_several_merge_bases_a_breach_is_owed_where_any_base_owes_it` over other files: `c2` holds `first`, `c3` holds `second`, both children of `c1`, which holds `plain`, and `HEAD`'s `c4` and the default branch's `c5` each merge the two and hold `head`; so that `c2` and `c3` are the merge bases, in that order.
fn criss_cross(
    plain: Files<'_>,
    (first, second): (Files<'_>, Files<'_>),
    head: Files<'_>,
) -> MemoryRevisions {
    MemoryRevisions::new()
        .with("c1", commit("c1", plain))
        .with_parents("c2", commit("c2", first), &["c1"])
        .with_parents("c3", commit("c3", second), &["c1"])
        .with_parents("c4", commit("c4", head), &["c2", "c3"])
        .with_parents("c5", commit("c5", head), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main")
}

/// A breach is owed where the second of two bases owes it and the first does not, and a new breach's cause is the hops that neither base holds, never those that the last base alone lacks.
///
/// Scenario: a criss-cross whose merge bases are `c2` and `c3`, in that order: `c2` holds `e1.py`'s import of `e2.py`, and `c3` the cycle of `d1.py` and `d2.py`; the head holds both cycles, of `d1` and `d2` and of `e1` and `e2`.
///
/// Expected behavior:
/// - the cycle of `d1` and `d2`, which `c3` alone owes, is owed;
/// - the cycle of `e1` and `e2` is new, its cause the hop from `e2` alone, the second of its chain, since `c2` holds the other, though `c3` holds neither.
#[test]
fn a_breach_that_the_second_base_alone_owes_is_owed_and_a_cause_is_against_every_base() {
    let files = |on: &[&str]| -> Vec<(&'static str, &'static str)> {
        let pick = |name: &str, import: &'static str| {
            if on.contains(&name) {
                import
            } else {
                "x = 1\n"
            }
        };
        vec![
            ("shop/__init__.py", ""),
            ("shop/d1.py", pick("d", "import shop.d2\n")),
            ("shop/d2.py", pick("d", "import shop.d1\n")),
            ("shop/e1.py", pick("e1", "import shop.e2\n")),
            ("shop/e2.py", pick("e2", "import shop.e1\n")),
        ]
    };
    let head = files(&["d", "e1", "e2"]);
    let history = criss_cross(&files(&[]), (&files(&["e1"]), &files(&["d"])), &head);
    let engine = engine(&head, history, MemoryProjects::new());

    let judged = judged(&engine).unwrap();

    let prints = |found: &[crate::check::Finding]| -> Vec<[String; 2]> {
        found
            .iter()
            .map(|found| found.fingerprint.clone())
            .collect()
    };
    let cycle_of = |a: &str, b: &str| [format!("shop/{a}.py"), format!("shop/{b}.py")];
    assert_eq!(judged.base.commits, ["c2", "c3"]);
    assert_eq!(prints(&judged.owed), [cycle_of("d1", "d2")]);
    assert_eq!(prints(&judged.new), [cycle_of("e1", "e2")]);
    assert_eq!(judged.new[0].cause, Some(vec![1]));
}

/// A breach that one base pays as possible and another as certain is paid once, and certain.
///
/// Scenario: a criss-cross whose merge bases are `c2` and `c3`, in that order: in `c2`, `a.py` writes `from shop import b`, which the package's `__init__.py`, binding the name `b`, may answer without loading `b.py`, and `b.py` imports `shop.a`, so that their cycle is possible; in `c3` each imports the other plainly, so that it is certain; the head imports nothing.
///
/// Expected behavior:
/// - the pair of `a.py` and `b.py` is paid once;
/// - the rule counts it as certain, and no possible breach as paid.
#[test]
fn a_breach_paid_as_possible_by_one_base_and_certain_by_another_is_paid_as_certain() {
    let possible = [
        ("shop/__init__.py", "b = 1\n"),
        ("shop/a.py", "from shop import b\n"),
        ("shop/b.py", "import shop.a\n"),
    ];
    let certain = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "import shop.b\n"),
        ("shop/b.py", "import shop.a\n"),
    ];
    let head = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 1\n"),
        ("shop/b.py", "y = 1\n"),
    ];
    let history = criss_cross(&head, (&possible, &certain), &head);
    let engine = engine(&head, history, MemoryProjects::new());

    let judged = judged(&engine).unwrap();

    let paid: Vec<&[String; 2]> = judged.paid.iter().map(|paid| &paid.fingerprint).collect();
    assert_eq!(paid, [&["shop/a.py".to_owned(), "shop/b.py".to_owned()]]);
    let cycle = &judged.rules[0].paid;
    assert_eq!((cycle.certain, cycle.possible), (1, 0));
}
