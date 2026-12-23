// SPDX-License-Identifier: MIT OR Apache-2.0
//! A missing import that a stub alone declares, of a module whose source the base holds: a change that takes the source away and leaves its stub, a possible breach that says so (2.90 of `docs/spec/graph.md`, 11.3 of `docs/spec/rules.md`, 4.1 of `docs/spec/check.md`).

use ports::{MemoryProjects, MemoryRevisions};

use super::super::declared::{OWN, declaring, rule, set, text};
use super::super::{commit, engine, history, judged};
use crate::check::{Judged, Verdict};
use crate::question::Sure;

/// A module's text, and its stub's.
const SOURCE: &str = "def go():\n    pass\n";

/// The base: the module `fast.legacy` with its stub beside it, which
/// `fast/user.py` and `fast/also.py` import.
const BASE: [(&str, &str); 5] = [
    ("fast/__init__.py", ""),
    ("fast/also.py", "import fast.legacy\n"),
    ("fast/legacy.py", SOURCE),
    ("fast/legacy.pyi", "def go() -> None: ...\n"),
    ("fast/user.py", "from fast.legacy import go\n"),
];

/// Returns `files` without those at `gone`, and with `added`.
fn changed<'a>(
    files: &[(&'a str, &'a str)],
    gone: &[&str],
    added: &[(&'a str, &'a str)],
) -> Vec<(&'a str, &'a str)> {
    let kept = files.iter().filter(|(path, _)| !gone.contains(path));
    kept.chain(added).copied().collect()
}

/// Returns what the check of the change from `base` to `head` judges, the
/// working tree holding the head.
fn checked(base: &[(&str, &str)], head: &[(&str, &str)]) -> Judged {
    judged(&engine(head, history(base, head), MemoryProjects::new())).unwrap()
}

/// Returns each new breach of the rule `code`: its importer, how sure it is,
/// and its fix.
fn told<'j>(judged: &'j Judged, code: &str) -> Vec<(&'j str, Sure, Option<&'j str>)> {
    let of = judged.new.iter().filter(|breach| breach.code == code);
    of.map(|breach| {
        (
            breach.chain[0].file.as_str(),
            breach.sure,
            breach.fix.as_deref(),
        )
    })
    .collect()
}

/// The breach of the missing rule that `importer` makes where the stub is left.
fn left_by(importer: &str) -> (&str, Sure, Option<&str>) {
    (importer, Sure::Possible, Some(rules::A_STUB_LEFT))
}

/// A change that takes a module's source away and leaves its stub makes each import of it a possible breach, which says so and refuses nothing.
///
/// Scenario: the base holds `BASE`; the change removes `fast/legacy.py` and keeps `fast/legacy.pyi`.
///
/// Expected behavior:
/// - the missing rule's new breaches are those of `fast/also.py` and `fast/user.py`, each possible, with the fix said of a stub left;
/// - the rule is possibly broken, and the check refuses nothing.
#[test]
fn a_change_that_removes_a_module_and_leaves_its_stub_is_a_possible_breach() {
    let judged = checked(&BASE, &changed(&BASE, &["fast/legacy.py"], &[]));

    let missing = told(&judged, "ordy/no-missing-import");
    assert_eq!(missing, [left_by("fast/also.py"), left_by("fast/user.py")]);
    let rule = &judged.rules[1];
    assert_eq!(
        (rule.verdict, rule.new.possible, judged.refuses),
        (Some(Verdict::PossiblyBroken), 2, false)
    );
}

/// A change that renames a module and leaves its stub is the same, and so is an importer that the change adds.
///
/// Scenario: from `BASE`, one change moves `fast/legacy.py` to `fast/modern.py`; another removes it and adds `fast/third.py`, which imports `fast.legacy`.
///
/// Expected behavior:
/// - the first finds the possible breaches of `fast/also.py` and `fast/user.py`;
/// - the second those and the one of `fast/third.py`, each with the fix said of a stub left.
#[test]
fn a_rename_and_an_importer_that_the_change_adds_are_possible_breaches_too() {
    let renamed = changed(&BASE, &["fast/legacy.py"], &[("fast/modern.py", SOURCE)]);
    let third = changed(
        &BASE,
        &["fast/legacy.py"],
        &[("fast/third.py", "import fast.legacy\n")],
    );

    let renamed = checked(&BASE, &renamed);
    let third = checked(&BASE, &third);

    let two = [left_by("fast/also.py"), left_by("fast/user.py")];
    assert_eq!(told(&renamed, "ordy/no-missing-import"), two);
    let three = [two[0], left_by("fast/third.py"), two[1]];
    assert_eq!(told(&third, "ordy/no-missing-import"), three);
}

/// A stub left where the base gives a file only below its name is the same: `fast._fast` is a folder of the base, no file, and the change takes away the file beneath it.
///
/// Scenario: the base holds the stub `fast/_fast.pyi` beside the folder `fast/_fast`, which holds `sub.py` alone and no `__init__.py`, and `fast/user.py`, which imports `fast._fast.sub`; the change removes `fast/_fast/sub.py`.
///
/// Expected behavior:
/// - the missing rule's new breach is that of `fast/user.py`, possible, with the fix said of a stub left, and the check refuses nothing.
#[test]
fn a_stub_left_over_a_folder_whose_file_the_change_removes_is_a_possible_breach() {
    let base = [
        ("fast/__init__.py", ""),
        ("fast/_fast.pyi", "def go() -> None: ...\n"),
        ("fast/_fast/sub.py", SOURCE),
        ("fast/user.py", "import fast._fast.sub\n"),
    ];

    let judged = checked(&base, &changed(&base, &["fast/_fast/sub.py"], &[]));

    let missing = told(&judged, "ordy/no-missing-import");
    assert_eq!(missing, [left_by("fast/user.py")]);
    assert!(!judged.refuses);
}

/// A change that removes the module and its stub breaks its importers surely, and refuses.
///
/// Scenario: from `BASE`, the change removes `fast/legacy.py` and `fast/legacy.pyi`.
///
/// Expected behavior:
/// - the missing rule's new breaches are those of `fast/also.py` and `fast/user.py`, each certain, with the rule's own fix;
/// - the rule is broken, and the check refuses the change.
#[test]
fn a_change_that_removes_the_module_and_its_stub_is_a_certain_breach() {
    let judged = checked(
        &BASE,
        &changed(&BASE, &["fast/legacy.py", "fast/legacy.pyi"], &[]),
    );

    let defaults = rules::defaults();
    let fix = defaults[1].fix.as_deref();
    let certain = |importer| (importer, Sure::Certain, fix);
    let missing = told(&judged, "ordy/no-missing-import");
    assert_eq!(missing, [certain("fast/also.py"), certain("fast/user.py")]);
    assert_eq!(
        (judged.rules[1].verdict, judged.refuses),
        (Some(Verdict::Broken), true)
    );
}

/// A module whose source becomes a Cython source, and one whose base held its stub alone, stay undecided.
///
/// Scenario: from `BASE`, one change replaces `fast/legacy.py` with `fast/legacy.pyx`, its stub kept. Another history's base holds `BASE` without `fast/legacy.py`, its stub alone, and its change adds `fast/third.py`, which imports `fast.legacy`.
///
/// Expected behavior:
/// - neither finds a new breach;
/// - the missing rule leaves the first's two imports undecided, and the second's three, each as an extension module.
#[test]
fn a_cython_source_and_a_stub_that_the_base_held_alone_stay_undecided() {
    let cython = changed(&BASE, &["fast/legacy.py"], &[("fast/legacy.pyx", SOURCE)]);
    let compiled = changed(&BASE, &["fast/legacy.py"], &[]);
    let added = changed(&compiled, &[], &[("fast/third.py", "import fast.legacy\n")]);

    let cython = checked(&BASE, &cython);
    let compiled = checked(&compiled, &added);

    let undecided = |judged: &Judged| {
        let counted = judged.rules[1].undecided.as_ref();
        (
            judged.new.len(),
            counted.map(|counted| counted.extension_module),
        )
    };
    assert_eq!(undecided(&cython), (0, Some(2)));
    assert_eq!(undecided(&compiled), (0, Some(3)));
}

/// Of two merge bases, the one that holds the module's source is enough.
///
/// Scenario: `c1` holds `BASE` without `fast/legacy.py`; its children `c2`, which adds `README.md`, and `c3`, which adds `fast/legacy.py`, are the two merge bases of `HEAD`'s `c4` and the default branch's `c5`, which each merge them and hold `c1`'s files.
///
/// Expected behavior:
/// - the missing rule's new breaches are those of `fast/also.py` and `fast/user.py`, each possible, with the fix said of a stub left.
#[test]
fn of_two_bases_one_that_holds_the_module_s_source_is_enough() {
    let plain = changed(&BASE, &["fast/legacy.py"], &[]);
    let first = changed(&plain, &[], &[("README.md", "")]);
    let second = changed(&plain, &[], &[("fast/legacy.py", SOURCE)]);
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &plain))
        .with_parents("c2", commit("c2", &first), &["c1"])
        .with_parents("c3", commit("c3", &second), &["c1"])
        .with_parents("c4", commit("c4", &plain), &["c2", "c3"])
        .with_parents("c5", commit("c5", &plain), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");

    let judged = judged(&engine(&plain, history, MemoryProjects::new())).unwrap();

    let missing = told(&judged, "ordy/no-missing-import");
    assert_eq!(missing, [left_by("fast/also.py"), left_by("fast/user.py")]);
}

/// A declared rule of missing names that holds its possible breaches refuses a stub left.
///
/// Scenario: `ordy.toml` declares a direct forbid of `fast` naming `missing:` with `possible = "hold"`, in the base and the head; from `BASE`, the change removes `fast/legacy.py` and keeps its stub.
///
/// Expected behavior:
/// - the declared rule's new breaches are those of `fast/also.py` and `fast/user.py`, each possible, with no fix, which it states none of;
/// - the check refuses the change.
#[test]
fn a_rule_that_holds_its_possible_breaches_refuses_a_stub_left() {
    let entries = vec![
        text("id", 2, "fast-names-what-is-there"),
        text("from", 3, "fast"),
        text("to", 4, "missing:"),
        set("direct", 5),
        text("possible", 6, "hold"),
    ];
    let document = declaring(vec![rule("forbid", 1, entries)]);
    let base = changed(&BASE, &[], &[("ordy.toml", OWN)]);
    let head = changed(&base, &["fast/legacy.py"], &[]);
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(document)));

    let judged = judged(&engine(&head, history(&base, &head), projects)).unwrap();

    let possible = |importer| (importer, Sure::Possible, None);
    let declared = told(&judged, "fast-names-what-is-there");
    assert_eq!(
        declared,
        [possible("fast/also.py"), possible("fast/user.py")]
    );
    assert!(judged.refuses);
}
