// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fourteen canonical cases, as committed: each holds on the reference model, its second layer waits for sections that the pages of `docs/spec/` give, and each of its lines hands the words it states under bash and under zsh.

use std::path::Path;

use model::{Implementation, Model};

use crate::case::checked;
use crate::pages::{Pages, numbers};
use crate::second::{SHELLS, handed};
use crate::wrong::{
    LaterAtImport, NamedUniverseIgnored, NamesAtEveryPoint, NothingMatchesNothing,
    OnlyWhatTheBaseLacksToo, ParentPackageNamed, RaisedOfTheBase, StrongestHop, TestsByDefault,
};

/// The canonical cases, each by its file's name under `docs/spec/cases/`.
const CASES: [&str; 14] = [
    "u01-first-hour.md",
    "u02-layered-monorepo.md",
    "u03-moved-contracts.md",
    "u04-one-import-many-pairs.md",
    "u05-selection.md",
    "u06-an-agent-s-plan.md",
    "u07-one-debt-item.md",
    "u08-bounds-for-each-member.md",
    "u09-import-time-budget.md",
    "u10-the-widest-hub.md",
    "u11-two-agents.md",
    "u12-a-small-library.md",
    "u13-a-package-over-two-roots.md",
    "u14-a-name-that-two-projects-hold.md",
];

/// The pages of `docs/spec/`, each by its file's name, with the numbers of
/// its sections and statements, read from the tree.
fn pages() -> std::io::Result<Pages> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec");
    let mut pages = Pages::new();
    for entry in std::fs::read_dir(&folder)? {
        let path = entry?.path();
        if let (Some(name), Some("md")) = (
            path.file_name(),
            path.extension().and_then(|extension| extension.to_str()),
        ) {
            let text = std::fs::read_to_string(&path)?;
            pages.insert(name.to_string_lossy().into_owned(), numbers(&text));
        }
    }
    Ok(pages)
}

/// Returns the names of the cases of `CASES` that fail on `implementation`,
/// each checked whole with `pages` the pages that its second layer may wait
/// for.
fn failing(
    implementation: &dyn Implementation,
    pages: &Pages,
) -> std::io::Result<Vec<&'static str>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");
    let mut failing = Vec::new();
    for name in CASES {
        let text = std::fs::read_to_string(folder.join(name))?;
        if checked(
            &format!("docs/spec/cases/{name}"),
            &text,
            implementation,
            pages,
        )
        .is_err()
        {
            failing.push(name);
        }
    }
    Ok(failing)
}

/// The folder of the specification's cases holds the fourteen canonical cases and no other file.
///
/// Scenario: the names of the files of `docs/spec/cases/` are listed and sorted, beside the fourteen names of `CASES`, in this file.
///
/// Expected behavior:
/// - the folder holds exactly the fourteen files that `CASES` names.
#[test]
fn the_folder_of_the_cases_holds_the_fourteen_canonical_cases() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");

    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();

    assert_eq!(names, CASES);
}

/// Every canonical case holds on the reference model, and waits for sections that the pages give.
///
/// Scenario: each case that `CASES` names is read from `docs/spec/cases/` and checked whole on the reference model, its second layer's sections held to the pages of `docs/spec/`, read from the tree.
///
/// Expected behavior:
/// - the pages read are the sixteen of `docs/spec/`, and `graph.md` gives its section 2 and its statement 2.6;
/// - no case gives a failure;
/// - the cases compare 41 judgments and 12 sets in all.
#[test]
fn every_canonical_case_holds_on_the_reference_model() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");
    let pages = pages().unwrap();

    let mut failures = Vec::new();
    let (mut judged, mut selected) = (0, 0);
    for name in CASES {
        let text = std::fs::read_to_string(folder.join(name)).unwrap();
        match checked(&format!("docs/spec/cases/{name}"), &text, &Model, &pages) {
            Ok((held, _)) => {
                judged += held.judged;
                selected += held.selected;
            }
            Err(found) => failures.extend(found),
        }
    }

    assert_eq!(
        pages.keys().collect::<Vec<_>>(),
        [
            "check.md",
            "compat.md",
            "documents.md",
            "graph.md",
            "impact.md",
            "init.md",
            "migrate.md",
            "output.md",
            "profile.md",
            "python.md",
            "questions.md",
            "record.md",
            "recorder.md",
            "rules.md",
            "selection.md",
            "selector.md"
        ]
    );
    assert!(pages["graph.md"].contains("2") && pages["graph.md"].contains("2.6"));
    assert_eq!(failures, Vec::<String>::new(), "{}", failures.join("\n"));
    assert_eq!((judged, selected), (41, 12));
}

/// Every command line of a canonical case hands its words under bash and under zsh.
///
/// Scenario: each line of the second layer of each case that `CASES` names is run under the two shells of `SHELLS`, in an empty folder, with `ordy` handing its words to the stand-in program `words`.
///
/// Expected behavior:
/// - no line fails, under either shell, and each hands exactly the words its case states;
/// - the cases give 36 lines in all.
#[test]
fn every_command_line_of_a_case_hands_its_words_under_bash_and_under_zsh() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty");
    std::fs::create_dir_all(&empty).unwrap();
    let pages = pages().unwrap();

    let mut failures = Vec::new();
    let mut run = 0;
    for name in CASES {
        let text = std::fs::read_to_string(folder.join(name)).unwrap();
        let case = format!("docs/spec/cases/{name}");
        let (_, lines) = checked(&case, &text, &Model, &pages).unwrap();
        for line in &lines {
            failures.extend(handed(
                &case,
                line,
                &SHELLS,
                Path::new(env!("CARGO_BIN_EXE_words")),
                &empty,
            ));
            run += 1;
        }
    }

    assert_eq!(failures, Vec::<String>::new(), "{}", failures.join("\n"));
    assert_eq!(run, 36);
}

/// The canonical cases catch an implementation that follows the edges that load later at import, and one that lets a route be as strong as its strongest hop.
///
/// Scenario: each case that `CASES` names is checked whole, its second layer's sections held to the pages read from the tree, on `LaterAtImport`, the model given each graph with every edge that loads later made to load at import, and on `StrongestHop`, the model given each graph with each edge loading at the strongest hop word of the edges that share a route with it.
///
/// Expected behavior:
/// - on `LaterAtImport` the cases that fail are exactly U1, whose `ledger` and `report` become a pair at import, and U9, whose budget counts `shop/heavy.py`;
/// - on `StrongestHop` the cases that fail are exactly U1 and U9, by the same routes, U9's counting `shop/types.py` too, and U2, whose client named for types only shares a route with `send.py`'s import of `invoice.py` at import.
#[test]
fn the_cases_catch_a_later_load_followed_at_import_and_a_route_as_strong_as_its_strongest_hop() {
    let pages = pages().unwrap();

    let later = failing(&LaterAtImport, &pages).unwrap();
    let strongest = failing(&StrongestHop, &pages).unwrap();

    assert_eq!(later, ["u01-first-hour.md", "u09-import-time-budget.md"]);
    assert_eq!(
        strongest,
        [
            "u01-first-hour.md",
            "u02-layered-monorepo.md",
            "u09-import-time-budget.md"
        ]
    );
}

/// The canonical cases catch an implementation that judges the tests of a rule that says nothing of them, and one that takes a parent package for a name.
///
/// Scenario: each case that `CASES` names is checked whole, its second layer's sections held to the pages read from the tree, on `TestsByDefault`, the model asked each rule as judging the tests too, and on `ParentPackageNamed`, the model given each graph with each edge by a parent package known by an import statement.
///
/// Expected behavior:
/// - on `TestsByDefault` the case that fails is exactly U3, whose forbid with `direct = true` is broken by the test that it does not judge;
/// - on `ParentPackageNamed` the cases that fail are exactly U1, whose cycles at import over import statements then pass through the shop's `__init__.py`, and U3, whose test then names the library's `__init__.py`.
#[test]
fn the_cases_catch_tests_judged_by_default_and_a_parent_package_taken_for_a_name() {
    let pages = pages().unwrap();

    let tests = failing(&TestsByDefault, &pages).unwrap();
    let parents = failing(&ParentPackageNamed, &pages).unwrap();

    assert_eq!(tests, ["u03-moved-contracts.md"]);
    assert_eq!(parents, ["u01-first-hour.md", "u03-moved-contracts.md"]);
}

/// The canonical cases catch an implementation whose forbids with `direct = true` name at every point.
///
/// Scenario: each case that `CASES` names is checked whole, its second layer's sections held to the pages read from the tree, on `NamesAtEveryPoint`, the model asked each forbid with `direct = true` up to `mentioned`.
///
/// Expected behavior:
/// - the case that fails is exactly U3, whose forbid with `direct = true` up to `loaded` is then broken by `charge.py`'s import for types only.
#[test]
fn the_cases_catch_a_forbid_with_direct_that_names_at_every_point() {
    let pages = pages().unwrap();

    let failing = failing(&NamesAtEveryPoint, &pages).unwrap();

    assert_eq!(failing, ["u03-moved-contracts.md"]);
}

/// The canonical cases catch an implementation that ignores a universe that a rule names.
///
/// Scenario: each case that `CASES` names is checked whole, its second layer's sections held to the pages read from the tree, on `NamedUniverseIgnored`, the model asked each rule that names its universe as saying nothing of tests.
///
/// Expected behavior:
/// - the case that fails is exactly U3, whose forbid on loads in the contract's universe is then not broken by the test inside a root.
#[test]
fn the_cases_catch_a_universe_that_a_rule_names_ignored() {
    let pages = pages().unwrap();

    let failing = failing(&NamedUniverseIgnored, &pages).unwrap();

    assert_eq!(failing, ["u03-moved-contracts.md"]);
}

/// The canonical cases catch an implementation that finds nothing to match nothing, one that raises what matches nothing on a base, and one that raises only what its base lacks too.
///
/// Scenario: each case that `CASES` names is checked whole, its second layer's sections held to the pages read from the tree, on `NothingMatchesNothing`, the model but for no finding of the declarations, on `RaisedOfTheBase`, the model but for raising what matches nothing on the base with the head's, and on `OnlyWhatTheBaseLacksToo`, the model but for raising, against a base, only what matches nothing on the base too.
///
/// Expected behavior:
/// - on `NothingMatchesNothing` the case that fails is exactly U6, whose rule for the first plan's file matches nothing on the second plan's head;
/// - on `RaisedOfTheBase` the case that fails is exactly U6, whose first plan's rule names a file that its base, the tree, does not hold yet;
/// - on `OnlyWhatTheBaseLacksToo` the case that fails is exactly U6, whose second plan's head, compared with the first plan's, lacks a file that its base holds.
#[test]
fn the_cases_catch_what_matches_nothing_left_untold_and_raised_of_a_base() {
    let pages = pages().unwrap();

    let untold = failing(&NothingMatchesNothing, &pages).unwrap();
    let of_the_base = failing(&RaisedOfTheBase, &pages).unwrap();
    let lacked_by_both = failing(&OnlyWhatTheBaseLacksToo, &pages).unwrap();

    assert_eq!(untold, ["u06-an-agent-s-plan.md"]);
    assert_eq!(of_the_base, ["u06-an-agent-s-plan.md"]);
    assert_eq!(lacked_by_both, ["u06-an-agent-s-plan.md"]);
}
