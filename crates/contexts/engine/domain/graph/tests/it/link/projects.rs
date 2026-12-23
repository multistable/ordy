// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a change written from its base over several projects and roots, held to the head linked whole byte for byte: the drawn changes that a wider draw found writing another head, a project that loses its last file standing first, and a child pytest's asker relinked whole.

use std::collections::BTreeSet;

use facts::{Callee, Values};
use ordy_graph::{Found, LazyMode, Rooted};

use super::changed::Side;
use super::head::{heads, written_from_base};
use super::relink::calling;

/// The seeds of the drawn changes, beyond those that `head.rs` draws, whose
/// head written from its base differed from the head linked whole: one
/// where a project lost its last file standing first, and four where an
/// edge's certainty or line read whether another root bears the same name.
const WIDER: [u64; 5] = [6701, 20219, 22521, 23809, 28525];

/// The heads of the drawn changes that a wider draw found are the heads linked whole.
///
/// Scenario: the changes drawn from the seeds 6701, 20219, 22521, 23809 and 28525, as `head.rs` draws them, each over several projects with nested roots: a removal that leaves a project with no file standing first (22521), and removals after which a name that two roots gave is given by one, so that an edge into the other root's file under another name becomes certain or takes another line.
///
/// Expected behavior:
/// - each head written from its base is the head linked whole, byte for byte, and no entry moves outside the names moved.
#[test]
fn the_head_of_each_change_that_a_wider_draw_found_is_the_head_linked_whole() {
    for seed in WIDER {
        let written = written_from_base(seed).unwrap();

        assert!(
            written.overlaid == written.whole,
            "seed {seed}: the bytes differ"
        );
        assert!(
            written.escaped.is_empty(),
            "seed {seed}: {:?}",
            written.escaped
        );
    }
}

/// Returns a project rooted at `root`, inferred.
fn inferred(root: &str) -> Rooted {
    Rooted::Inferred {
        roots: vec![root.to_owned()],
        dropped: Vec::new(),
    }
}

/// A change that removes a project's last file standing first moves a name that no path at, above or beneath it moves, and the head written from its base is the head linked whole.
///
/// Scenario: four projects: the top, `lib`, `src`, which states the roots `src` and `src/ns`, and `src/ns`; files `lib/ns/c.py`, `src/ns/c.py`, `src/ns/ns/c.py` and `src/a.py`, the one file for which `src` stands first. The change removes `src/a.py`; apart, a change adds it to a base without it.
///
/// Expected behavior:
/// - `ns.c`, which `src`'s orders read as `src/ns/c.py`, is given as the head linked whole gives it;
/// - each head written from its base is the head linked whole, byte for byte.
#[test]
fn a_project_that_loses_its_last_file_standing_first_moves_the_names_that_its_orders_read() {
    let with_a: Side = ["lib/ns/c.py", "src/ns/c.py", "src/ns/ns/c.py", "src/a.py"]
        .into_iter()
        .map(|path| (path.to_owned(), calling(Vec::new())))
        .collect();
    let mut without_a = with_a.clone();
    without_a.remove("src/a.py");
    let found = Found::Projects(vec![
        (".".to_owned(), inferred(".")),
        ("lib".to_owned(), inferred("lib")),
        (
            "src".to_owned(),
            Rooted::Stated {
                root: "src".to_owned(),
                more: vec!["src/ns".to_owned()],
                dropped: Vec::new(),
            },
        ),
        ("src/ns".to_owned(), inferred("src/ns")),
    ]);

    for (how, base, head) in [
        ("removed", &with_a, &without_a),
        ("added", &without_a, &with_a),
    ] {
        let written = heads((base, head), &BTreeSet::new(), (&found, LazyMode::Normal)).unwrap();

        assert!(written.escaped.is_empty(), "{how}: {:?}", written.escaped);
        assert!(written.overlaid == written.whole, "{how}: the bytes differ");
    }
}

/// A file that runs a child pytest is relinked whole where a file is added at the top beneath a folder that its path names, never given its edges beside its own: the folder at the top comes first and hides the project's, so that the program loses edges as well as gaining one.
///
/// Scenario: two projects, the top and `svc`; `svc/run.py` runs pytest given `checks/`, which names `svc/checks` from the project's folder, beside `svc/checks/test_a.py`; the change adds `checks/test_x.py` at the top.
///
/// Expected behavior:
/// - `svc/run.py` is among the files that the change may move, and not among those given their edges beside;
/// - the head written from its base is the head linked whole, byte for byte.
#[test]
fn a_child_pytest_s_asker_is_relinked_whole_never_given_its_edges_beside() {
    let items = Values::Known(vec!["checks/".to_owned()]);
    let base: Side = [
        (
            "svc/run.py".to_owned(),
            calling(vec![(Callee::Pytest, items)]),
        ),
        ("svc/checks/test_a.py".to_owned(), calling(Vec::new())),
    ]
    .into_iter()
    .collect();
    let mut head = base.clone();
    head.insert("checks/test_x.py".to_owned(), calling(Vec::new()));
    let found = Found::Projects(vec![
        (".".to_owned(), inferred(".")),
        ("svc".to_owned(), inferred("svc")),
    ]);

    let written = heads((&base, &head), &BTreeSet::new(), (&found, LazyMode::Normal)).unwrap();

    assert!(written.taken.contains("svc/run.py"), "{:?}", written.taken);
    assert!(
        !written.beside.contains("svc/run.py"),
        "{:?}",
        written.beside
    );
    assert!(written.overlaid == written.whole, "the bytes differ");
}
