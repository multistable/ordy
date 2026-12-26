// SPDX-License-Identifier: MIT OR Apache-2.0
//! A declared forbid whose paths name a folder that the change renames, splits, joins or moves a file into or out of: a path that names no file of the base names there the files that the moves carry to it, and one that names a file names what it names (7.1 and 7.12 of `docs/spec/rules.md`).

use declarations::Table;
use ports::{MemoryProjects, MemoryRevisions, Revision, TreePath};

use super::super::declared::{declaring, rule, text};
use super::super::{commit, engine, engine_of, history, judged, tree};
use crate::check::{Finding, Judged, Verdict};

/// The bytes of the base's `ordy.toml`, which tell its document from the head's.
const WAS: &str = "# the base's rules\n";

/// The bytes of the head's `ordy.toml`.
const IS: &str = "# the rules\n";

/// The files of a tree, each with its text.
type Files<'files> = &'files [(&'files str, &'files str)];

/// A base where `p/a.py` and `p/c.py` each import `db.api`, and so load it and `db/__init__.py`: four breaches of a forbid of `p` loading `db`.
const BASE: [(&str, &str); 9] = [
    ("db/__init__.py", ""),
    ("db/api.py", "x = 1\n"),
    ("db/other.py", "z = 3\n"),
    ("p/__init__.py", ""),
    ("p/a.py", "import db.api\n"),
    ("p/b.py", "y = 2\n"),
    ("p/c.py", "import db.api\nc = 3\n"),
    ("r/__init__.py", ""),
    ("r/x.py", "import db.api\nw = 4\n"),
];

/// Returns the document that declares the forbid `no-db` of `from` loading `to`.
fn forbid((from, to): (&str, &str)) -> Table {
    declaring(vec![rule(
        "forbid",
        1,
        vec![
            text("id", 2, "no-db"),
            text("from", 3, from),
            text("to", 4, to),
        ],
    )])
}

/// Returns the projects' reader of a base whose `ordy.toml` declares `was` and a head whose `ordy.toml` declares `is`.
fn declared(was: (&str, &str), is: (&str, &str)) -> MemoryProjects {
    MemoryProjects::new()
        .with_document(WAS.as_bytes(), &[], Ok(Some(forbid(was))))
        .with_document(IS.as_bytes(), &[], Ok(Some(forbid(is))))
}

/// Returns the check of the base `base` beside an `ordy.toml` that declares the forbid `was`, and of the head `head` beside one that declares `is`.
fn checked(
    (base, was): (Files<'_>, (&str, &str)),
    (head, is): (Files<'_>, (&str, &str)),
) -> Judged {
    let base = [base, &[("ordy.toml", WAS)]].concat();
    let head = [head, &[("ordy.toml", IS)]].concat();
    judged(&engine(&head, history(&base, &head), declared(was, is))).unwrap()
}

/// Returns `files` with each path under a folder of `moved` under the folder that it moves to, and each file of `edits` with its new text.
fn moved(
    files: Files<'_>,
    moved: &[(&str, &str)],
    edits: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut head: Vec<(String, String)> = files
        .iter()
        .map(|(path, held)| {
            let to = moved.iter().find_map(|(from, to)| {
                let rest = path.strip_prefix(from)?.strip_prefix('/')?;
                Some(format!("{to}/{rest}"))
            });
            let text = edits
                .iter()
                .find(|(edited, _)| edited == path)
                .map_or(*held, |(_, text)| text);
            (to.unwrap_or_else(|| (*path).to_owned()), text.to_owned())
        })
        .collect();
    head.sort();
    head.dedup_by(|one, other| one.0 == other.0);
    head
}

/// Returns `files` as the pairs of texts that a tree is given.
fn listed(files: &[(String, String)]) -> Vec<(&str, &str)> {
    files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect()
}

/// Returns the verdict of `no-db` in `judged`, its certain breaches new, owed and paid, and whether the check refuses the change.
fn counted(judged: &Judged) -> (Option<Verdict>, [usize; 3], bool) {
    let rule = judged.rules.iter().find(|rule| rule.id == "no-db").unwrap();
    let counts = [rule.new.certain, rule.owed.certain, rule.paid.certain];
    (rule.verdict, counts, judged.refuses)
}

/// Returns the breaches of `no-db` in `found`, each by its two paths.
fn of_the_rule(found: &[Finding]) -> Vec<[String; 2]> {
    let found = found.iter().filter(|found| found.code == "no-db");
    found.map(|found| found.fingerprint.clone()).collect()
}

/// A folder renamed with its rule keeps its debt owed, whether the rule's subject or its second set is renamed, the empty `__init__.py` of the folder paired with its folder's.
///
/// Scenario: on one head `p` is renamed `q`, every file of the same bytes, and the forbid says `//q` where the base's said `//p`; on another, `db` is renamed `store`, `p/a.py` and `p/c.py` import `store.api`, and the forbid says `//store`.
///
/// Expected behavior:
/// - with `p` renamed, `no-db` is broken by four breaches, owed and none new or paid, and the check refuses nothing;
/// - with `db` renamed, the four breaches, two that reach `store/api.py` and two that reach the empty `store/__init__.py`, are owed and none new or paid, and the check refuses nothing.
#[test]
fn a_folder_renamed_with_its_rule_keeps_its_debt_owed() {
    let renamed = moved(&BASE, &[("p", "q")], &[]);
    let forbidden = moved(
        &BASE,
        &[("db", "store")],
        &[
            ("p/a.py", "import store.api\n"),
            ("p/c.py", "import store.api\nc = 3\n"),
        ],
    );

    let subject = checked(
        (&BASE, ("//p", "//db")),
        (&listed(&renamed), ("//q", "//db")),
    );
    let second = checked(
        (&BASE, ("//p", "//db")),
        (&listed(&forbidden), ("//p", "//store")),
    );

    assert_eq!(counted(&subject), (Some(Verdict::Broken), [0, 4, 0], false));
    assert_eq!(counted(&second), (Some(Verdict::Broken), [0, 4, 0], false));
    let reached = ["store/__init__.py", "store/api.py"];
    let owed = ["p/a.py", "p/c.py"].map(|file| reached.map(|to| [file.to_owned(), to.to_owned()]));
    assert_eq!(of_the_rule(&second.owed), owed.concat());
}

/// A folder split in two new folders, and two folders joined in a new one, keep their debt owed; a folder joined into one that the base holds brings its breaches as new, since that path names the base's own files.
///
/// Scenario: on one head `p` is split, `a.py` and `b.py` to `p1` and `c.py` to `p2`, and the forbid says `//p1 union //p2`; on another `p` and `r` are joined in `s`, and the forbid says `//s` where the base's said `//p union //r`; on a third `r/x.py` moves to `p/x.py`, and the forbid says `//p` where the base's said `//p union //r`.
///
/// Expected behavior:
/// - split, `no-db` has four breaches owed, none new or paid, and the check refuses nothing;
/// - joined in `s`, six breaches owed, the two of `x.py` among them, and none new or paid;
/// - joined into `p`, the four breaches of `p`'s own files, `a.py`'s and `c.py`'s, are owed and the two of `p/x.py` new, which refuse the check.
#[test]
fn a_folder_split_or_joined_in_new_folders_keeps_its_debt_and_one_joined_into_a_held_folder_brings_it_new()
 {
    let mut split = moved(&BASE, &[("p", "p1")], &[]);
    for (path, _) in &mut split {
        if path == "p1/c.py" {
            *path = "p2/c.py".to_owned();
        }
    }
    split.push(("p2/__init__.py".to_owned(), String::new()));
    split.sort();
    let joined = moved(&BASE, &[("p", "s"), ("r", "s")], &[]);
    let into = moved(&BASE, &[("r", "p")], &[]);

    let both = checked(
        (&BASE, ("//p", "//db")),
        (&listed(&split), ("//p1 union //p2", "//db")),
    );
    let one = checked(
        (&BASE, ("//p union //r", "//db")),
        (&listed(&joined), ("//s", "//db")),
    );
    let held = checked(
        (&BASE, ("//p union //r", "//db")),
        (&listed(&into), ("//p", "//db")),
    );

    assert_eq!(counted(&both), (Some(Verdict::Broken), [0, 4, 0], false));
    assert_eq!(counted(&one), (Some(Verdict::Broken), [0, 6, 0], false));
    assert_eq!(counted(&held), (Some(Verdict::Broken), [2, 4, 0], true));
    let owed = ["p/a.py", "p/c.py"]
        .map(|file| ["db/__init__.py", "db/api.py"].map(|to| [file.to_owned(), to.to_owned()]));
    assert_eq!(of_the_rule(&held.owed), owed.concat());
    let new = of_the_rule(&held.new);
    assert!(
        !new.is_empty() && new.iter().all(|[file, _]| file == "p/x.py"),
        "{new:?}"
    );
}

/// A file moved out of a rule's folder pays its breaches, and one moved into it brings its breaches as new, the rule the same on both sides.
///
/// Scenario: the forbid says `//p` on the base and on the head; on one head `p/a.py` moves to `r/a.py`, and on another `r/x.py` moves to `p/x.py`.
///
/// Expected behavior:
/// - moved out, the two breaches of `a.py` are paid and the two of `c.py` owed, none new, and the check refuses nothing;
/// - moved in, the two breaches of `p/x.py` are new and the four of the base owed, and the check is refused.
#[test]
fn a_file_moved_out_of_a_rule_s_folder_is_paid_and_one_moved_in_is_new() {
    let mut out = moved(&BASE, &[], &[]);
    for (path, _) in &mut out {
        if path == "p/a.py" {
            *path = "r/a.py".to_owned();
        }
    }
    out.sort();
    let mut into = moved(&BASE, &[], &[]);
    for (path, _) in &mut into {
        if path == "r/x.py" {
            *path = "p/x.py".to_owned();
        }
    }
    into.sort();

    let paid = checked((&BASE, ("//p", "//db")), (&listed(&out), ("//p", "//db")));
    let new = checked((&BASE, ("//p", "//db")), (&listed(&into), ("//p", "//db")));

    assert_eq!(counted(&paid), (Some(Verdict::Broken), [0, 2, 2], false));
    assert_eq!(counted(&new), (Some(Verdict::Broken), [2, 4, 0], true));
}

/// A breach that a change adds in a folder that it renames stays new beside the debt carried, a file rewritten past a move is another file, and a rule left at the old name names nothing and pays the debt.
///
/// Scenario: `p` is renamed `q`, and the forbid says `//q`; on one head `q/b.py` comes to import `db.other`; on another `q/a.py` is rewritten to import `os` alone; on a third the forbid still says `//p`.
///
/// Expected behavior:
/// - with `db.other` imported, the two breaches of `q/b.py` are new and refuse the check, and the four carried are owed;
/// - with `a.py` rewritten, the two breaches of `c.py` are owed, and those of `a.py`, a file that no move pairs, are neither owed nor paid;
/// - with the rule left at `//p`, `no-db` is kept, the base's four breaches are paid, and the check is refused, since `//p` names nothing on the head.
#[test]
fn a_breach_that_a_change_adds_in_a_renamed_folder_stays_new() {
    let added = moved(
        &BASE,
        &[("p", "q")],
        &[("p/b.py", "y = 2\nimport db.other\n")],
    );
    let rewritten = moved(&BASE, &[("p", "q")], &[("p/a.py", "import os\n")]);
    let renamed = moved(&BASE, &[("p", "q")], &[]);

    let new = checked((&BASE, ("//p", "//db")), (&listed(&added), ("//q", "//db")));
    let other = checked(
        (&BASE, ("//p", "//db")),
        (&listed(&rewritten), ("//q", "//db")),
    );
    let left = checked(
        (&BASE, ("//p", "//db")),
        (&listed(&renamed), ("//p", "//db")),
    );

    assert_eq!(counted(&new), (Some(Verdict::Broken), [2, 4, 0], true));
    assert_eq!(
        of_the_rule(&new.new),
        [
            ["q/b.py".to_owned(), "db/__init__.py".to_owned()],
            ["q/b.py".to_owned(), "db/other.py".to_owned()],
        ]
    );
    assert_eq!(counted(&other), (Some(Verdict::Broken), [0, 2, 0], false));
    assert_eq!(counted(&left), (Some(Verdict::Kept), [0, 0, 4], true));
}

/// A package whose `__init__.py` holds an import moves with that file, so the breaches of the package's own file are carried too.
///
/// Scenario: on a base where `p/__init__.py` also imports `db.api`, `p` is renamed `q`, and the forbid says `//q`.
///
/// Expected behavior:
/// - `no-db` has six breaches owed, the two of `q/__init__.py` among them, and none new or paid.
#[test]
fn a_package_whose_init_imports_is_carried_with_its_breaches() {
    let base: Vec<(&str, &str)> = BASE
        .iter()
        .map(|(path, held)| {
            if *path == "p/__init__.py" {
                (*path, "import db.api\nn = 1\n")
            } else {
                (*path, *held)
            }
        })
        .collect();
    let renamed = moved(&base, &[("p", "q")], &[]);

    let carried = checked(
        (&base, ("//p", "//db")),
        (&listed(&renamed), ("//q", "//db")),
    );

    assert_eq!(counted(&carried), (Some(Verdict::Broken), [0, 6, 0], false));
}

/// A folder renamed whose old path the head keeps as a link to the new one moves nothing: the head holds each file at both paths, so no move pairs, and the debt is neither carried nor paid.
///
/// Scenario: `p` is renamed `q`, and the head holds `p` as a link to `q`; the forbid says `//q` where the base's said `//p`.
///
/// Expected behavior:
/// - `no-db` has its four breaches of `q`'s files new, none owed and none paid, and the check is refused.
#[test]
fn a_folder_kept_at_its_old_path_by_a_link_carries_nothing() {
    let renamed = moved(&BASE, &[("p", "q")], &[]);
    let head_files = [listed(&renamed).as_slice(), &[("ordy.toml", IS)]].concat();
    let base_files = [&BASE[..], &[("ordy.toml", WAS)]].concat();
    let linked = |revision: Revision| {
        tree(revision, &head_files)
            .with_link(TreePath::new("p").unwrap(), "q")
            .unwrap()
    };
    let revisions = MemoryRevisions::new()
        .with("c1", commit("c1", &base_files))
        .with_parents("c2", linked(Revision::Fixed("c2".to_owned())), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main");
    let engine = engine_of(
        linked(Revision::Working),
        revisions,
        declared(("//p", "//db"), ("//q", "//db")),
    );

    let judged = judged(&engine).unwrap();

    assert_eq!(counted(&judged), (Some(Verdict::Broken), [4, 0, 0], true));
}

/// An `__init__.py` that a move takes elsewhere is paired by that move alone, and not with that of the folder that its folder moves to: the breaches of the head's new `__init__.py` stay new.
///
/// Scenario: on the base `p/__init__.py` imports `db.api`, and `p/a.py` imports nothing; the change renames `p` to `q`, moving `p/__init__.py` with its bytes to `q/core.py`, and adds a `q/__init__.py` that imports `db.api` too; the forbid says `//q` where the base's said `//p`.
///
/// Expected behavior:
/// - the two breaches of `q/core.py`, of `db/__init__.py` and `db/api.py`, are owed, since its move pairs it with `p/__init__.py`;
/// - the two of `q/__init__.py` are new, and the check is refused.
#[test]
fn an_init_that_a_move_takes_elsewhere_leaves_the_new_init_s_breaches_new() {
    let base = [
        ("db/__init__.py", ""),
        ("db/api.py", "x = 1\n"),
        ("p/__init__.py", "import db.api\nn = 1\n"),
        ("p/a.py", "y = 2\n"),
    ];
    let head = [
        ("db/__init__.py", ""),
        ("db/api.py", "x = 1\n"),
        ("q/__init__.py", "import db.api\n"),
        ("q/a.py", "y = 2\n"),
        ("q/core.py", "import db.api\nn = 1\n"),
    ];

    let judged = checked((&base, ("//p", "//db")), (&head, ("//q", "//db")));

    assert_eq!(counted(&judged), (Some(Verdict::Broken), [2, 2, 0], true));
    let owed = ["db/__init__.py", "db/api.py"].map(|to| ["q/core.py".to_owned(), to.to_owned()]);
    assert_eq!(of_the_rule(&judged.owed), owed);
}

/// A package renamed whose top folder holds its `__init__.py` and a subpackage alone keeps its breach owed: the move of the subpackage's module takes the top folder too, along the names that its two paths end with.
///
/// Scenario: on the base `app/x.py` imports `p.s.b`, where `p` holds an empty `__init__.py` and the subpackage `s` alone, and `s` an empty `__init__.py` and `b.py`; the change renames `p` to `q`, `x.py` imports `q.s.b`, and the forbid keeps `//app` from loading `//q` where the base's said `//p`.
///
/// Expected behavior:
/// - the three breaches of `x.py`, of `q/__init__.py`, `q/s/__init__.py` and `q/s/b.py`, are owed, none new or paid, and the check refuses nothing.
#[test]
fn a_package_whose_top_folder_holds_subpackages_alone_keeps_its_breach_owed() {
    let base = [
        ("app/__init__.py", ""),
        ("app/x.py", "import p.s.b\n"),
        ("p/__init__.py", ""),
        ("p/s/__init__.py", ""),
        ("p/s/b.py", "b = 1\n"),
    ];
    let head = [
        ("app/__init__.py", ""),
        ("app/x.py", "import q.s.b\n"),
        ("q/__init__.py", ""),
        ("q/s/__init__.py", ""),
        ("q/s/b.py", "b = 1\n"),
    ];

    let judged = checked((&base, ("//app", "//p")), (&head, ("//app", "//q")));

    assert_eq!(counted(&judged), (Some(Verdict::Broken), [0, 3, 0], false));
    let reached = ["q/__init__.py", "q/s/__init__.py", "q/s/b.py"];
    assert_eq!(
        of_the_rule(&judged.owed),
        reached.map(|to| ["app/x.py".to_owned(), to.to_owned()])
    );
}
