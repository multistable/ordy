// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reasons that the questions' leaves list in `errors`, held to the
//! order that the specification's pages give them.

use std::ffi::OsStr;
use std::sync::Arc;

use formats::{Outcome, Reason};
use ordy_cli::{answer, tree};
use run::{Because, InMemory, Unanswered};

use crate::spelt::stated;

/// The specification's page on the questions, whose section 4 names their refusals.
const QUESTIONS: &str = include_str!("../../../../../docs/spec/questions.md");

/// The specification's page on the output, whose 5.3 orders the refusals of every line.
const OUTPUT: &str = include_str!("../../../../../docs/spec/output.md");

/// Returns the item of `page` numbered `item` under the section headed `## <section>.`, or an empty text where there is none.
fn item(page: &str, section: u8, item: u8) -> &str {
    let heading = format!("\n## {section}. ");
    let numbered = format!("\n{item}. ");
    page.split_once(heading.as_str())
        .and_then(|(_, after)| after.split("\n## ").next())
        .and_then(|body| body.split_once(numbered.as_str()))
        .and_then(|(_, after)| after.split('\n').next())
        .unwrap_or_default()
}

/// Returns the names of reasons that `text` writes in backquotes, each once, in the order that it first writes them.
fn reasons(text: &str) -> Vec<&'static str> {
    let mut named: Vec<&'static str> = Vec::new();
    for word in text.split('`').skip(1).step_by(2) {
        if let Some(reason) = Reason::named(word)
            && !named.contains(&reason.name())
        {
            named.push(reason.name());
        }
    }
    named
}

/// The two reasons that 4.7 of the page on the questions names for `query` alone, which judge its selector's text.
const QUERY_ALONE: [&str; 2] = ["holds_units", "holds_missing"];

/// The reason that 4.7 names for every question but `query`, which takes no point.
const OF_A_POINT: &str = "invalid_point";

/// Each question lists in `errors` every reason that 4.6 and 4.7 of the page on the questions name for it, in the order of 4.7.
///
/// Scenario: the reasons of 5.3 of the page on the output, but for `unknown_command`, which a line to a leaf never meets, then those of 4.7 of the page on the questions, are read in the order that the pages write them; those of 4.6, the current folder's, are read too; `why`, `reach`, `dependents` and `query` are read from the program's tree.
///
/// Expected behavior:
/// - the pages give twenty-two reasons, `invalid_word` first and `names_nothing` last, `invalid_path` before `missing_objects`, and `holds_units` and `holds_missing` after `invalid_selector`;
/// - each of the twelve reasons of 4.6 is among them;
/// - `why`, `reach` and `dependents` each name in `errors` those twenty-two but `holds_units` and `holds_missing`, twenty, in that order; `query` names them but `invalid_point`, twenty-one, in that order;
/// - each question meets those twelve where the current folder is, and states no line for them.
#[test]
fn each_question_lists_every_reason_that_the_page_names_in_its_order() {
    let mut order: Vec<&str> = reasons(item(OUTPUT, 5, 3))
        .into_iter()
        .filter(|name| *name != "unknown_command")
        .collect();
    order.extend(reasons(item(QUESTIONS, 4, 7)));
    let here = reasons(item(QUESTIONS, 4, 6));
    let place = |name: &str| order.iter().position(|named| *named == name);
    let of = |leaf: &str| -> Vec<&str> {
        let left_out: &[&str] = if leaf == "query" {
            &[OF_A_POINT]
        } else {
            &QUERY_ALONE
        };
        order
            .iter()
            .copied()
            .filter(|name| !left_out.contains(name))
            .collect()
    };

    let tree = crate::profile::program();
    let questions: Vec<_> = tree
        .commands()
        .iter()
        .filter(|command| {
            ["why", "reach", "dependents", "query"].contains(&command.leaf().path.as_str())
        })
        .collect();

    assert_eq!(order.len(), 22);
    assert_eq!(order.first(), Some(&"invalid_word"));
    assert_eq!(order.last(), Some(&"names_nothing"));
    assert!(
        place("invalid_path") < place("missing_objects"),
        "{order:?}"
    );
    let selector = place("invalid_selector").map(|at| at + 1);
    assert_eq!(
        (place("holds_units"), place("holds_missing")),
        (selector, selector.map(|at| at + 1)),
        "{order:?}"
    );
    assert_eq!(here.len(), 12);
    assert!(here.iter().all(|name| order.contains(name)), "{here:?}");
    assert_eq!(questions.len(), 4);
    for command in questions {
        let path = command.leaf().path.as_str();
        let listed: Vec<&str> = command
            .leaf()
            .errors
            .iter()
            .map(|reason| reason.name())
            .collect();
        let mut met: Vec<&str> = command
            .met_here()
            .iter()
            .map(|reason| reason.name())
            .collect();
        let stated: Vec<&str> = command
            .refusing_lines()
            .iter()
            .map(|(reason, _)| reason.name())
            .collect();
        met.sort_unstable();
        let mut folder = here.clone();
        folder.sort_unstable();

        assert_eq!(listed, of(path), "{path}");
        assert_eq!(
            listed.len(),
            if path == "query" { 21 } else { 20 },
            "{path}"
        );
        assert_eq!(met, folder, "{path}");
        assert!(!stated.iter().any(|name| here.contains(name)), "{stated:?}");
    }
}

/// The revision that a refusal of a current folder's history is given for, which the example that names one asks at.
const REVISION: &str = "--at HEAD";

/// Returns the twelve refusals of a current folder that an engine gives, each with the reason that it is spelled as: the eight of the folder, the configuration's two among them, and the four of a revision that its history gives for `HEAD`.
fn of_the_folder() -> impl Iterator<Item = (Unanswered, Reason)> {
    of_the_tree().into_iter().chain(of_the_history())
}

/// Returns the eight refusals of a current folder's tree that an engine gives, each with the reason that it is spelled as, the configuration's two among them.
fn of_the_tree() -> [(Unanswered, Reason); 8] {
    let folder = |folder: &str| folder.to_owned();
    [
        (
            Unanswered::NoRepository {
                folder: folder("/tmp"),
            },
            Reason::NoRepository,
        ),
        (
            Unanswered::BareRepository {
                folder: folder("/work/shop.git"),
            },
            Reason::BareRepository,
        ),
        (
            Unanswered::InsideRepository {
                folder: folder("/work/shop/billing"),
                top: folder("/work/shop"),
                resolved: true,
            },
            Reason::InsideRepository,
        ),
        (
            Unanswered::Unreadable {
                folder: folder("/work/locked"),
                why: folder("permission denied"),
            },
            Reason::UnreadableFolder,
        ),
        (
            Unanswered::NotATree {
                folder: folder("/work/torn"),
                path: folder("pkg/core.py"),
                twice: true,
            },
            Reason::NotATree,
        ),
        (
            Unanswered::TwoConfigurations {
                folder: folder("."),
            },
            Reason::TwoConfigurations,
        ),
        (
            Unanswered::InvalidConfiguration {
                folder: folder("."),
                file: folder("ordy.toml"),
                line: Some(2),
                why: Because::words("`roots` holds `/opt/src`, a path from the system's top."),
            },
            Reason::InvalidConfiguration,
        ),
        (
            Unanswered::Unbuilt {
                folder: folder("/work/odd"),
                why: folder("no graph"),
            },
            Reason::UnbuiltGraph,
        ),
    ]
}

/// Returns the four refusals of a revision that a current folder's history gives for `HEAD`, each with the reason that it is spelled as.
fn of_the_history() -> [(Unanswered, Reason); 4] {
    let folder = |folder: &str| folder.to_owned();
    let id = || folder("0123456789abcdef0123456789abcdef01234567");
    [
        (
            Unanswered::NoSuchRevision {
                folder: folder("."),
                revision: folder("HEAD"),
            },
            Reason::NoSuchRevision,
        ),
        (
            Unanswered::ShallowHistory {
                folder: folder("."),
                revision: folder("HEAD"),
            },
            Reason::ShallowHistory,
        ),
        (
            Unanswered::MissingObjects {
                folder: folder("."),
                revision: id(),
                path: Some(folder("app.py")),
            },
            Reason::MissingObjects,
        ),
        (
            Unanswered::InvalidPath {
                folder: folder("."),
                revision: id(),
                path: folder(".GIT"),
                why: folder("a part is named `.git`, a repository's own folder"),
            },
            Reason::InvalidPath,
        ),
    ]
}

/// Returns whether `reason` is one that a current folder's history gives for the revision that `--at` names.
const fn of_a_revision(reason: Reason) -> bool {
    matches!(
        reason,
        Reason::NoSuchRevision
            | Reason::ShallowHistory
            | Reason::MissingObjects
            | Reason::InvalidPath
    )
}

/// Each question is refused for its current folder as the engine refuses that folder, for each of the twelve reasons that the folder alone meets.
///
/// Scenario: for each of the eight refusals of a current folder, the configuration's two among them, the program's tree is made over a stand-in that refuses the current folder so and was given no answer to any question, and the first example of `why`, `reach`, `dependents` and `query` is run as written; for each of the four refusals of a revision, the tree is made over a stand-in that refuses the revision `HEAD` of the current folder's history so, and the first example of each leaf that names `--at HEAD` is run as written.
///
/// Expected behavior:
/// - each of the forty-eight lines is refused with the reason of its folder's or its revision's refusal, under its own leaf's command;
/// - each exits with that reason's class.
#[test]
fn each_question_is_refused_for_its_current_folder_as_the_engine_refuses_it() {
    let mut wrong = Vec::new();
    let mut ran = 0;
    for (unanswered, reason) in of_the_folder() {
        let revision = of_a_revision(reason);
        let engine = if revision {
            InMemory::new().with_unanswered_at(".", "HEAD", unanswered)
        } else {
            InMemory::new().with_unanswered(".", unanswered)
        };
        let program = tree(Arc::new(engine));
        for path in ["why", "reach", "dependents", "query"] {
            let leaf = program
                .commands()
                .iter()
                .find(|command| command.leaf().path == path);
            let example = leaf
                .and_then(|command| {
                    let mut examples = command.leaf().examples.iter();
                    examples.find(|line| line.ends_with(REVISION) == revision)
                })
                .cloned();
            let Some((words, setting)) = example.as_deref().and_then(stated) else {
                wrong.push(format!("`{path}` gives no example that runs"));
                continue;
            };
            let answered = answer(
                &program,
                &words,
                setting.as_deref().map(OsStr::new),
                "1.2.3",
            );
            let refused = match answered.output().outcome() {
                Outcome::Refusal { refusal, .. } => refusal.known(),
                Outcome::Result { .. } => None,
            };
            ran += 1;
            let exit = reason.code().exit_class().number();
            let command = answered.output().command() == format!("ordy {path}");
            if (refused, answered.exit(), command) != (Some(reason), exit, true) {
                wrong.push(format!(
                    "`{path}` for `{}`: {refused:?}, {}",
                    reason.name(),
                    answered.exit()
                ));
            }
        }
    }

    assert_eq!(ran, 48);
    assert_eq!(wrong, Vec::<String>::new());
}
