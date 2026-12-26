// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of a question asked at a revision: each that asks a question carries `--at` and the commit that the answer read, by its id (section 5 of `docs/spec/questions.md`).

use ::run::{Counted, Found, Given, InMemory, Members, Part, Sure};

use super::next::nothing;
use super::{COMMIT, HERE, asked, chain, found, next, of, to};

/// After a question asked at a revision, each next action that asks a question carries `--at` and the commit that the answer says it read, by its id, and never the name that the line gave.
///
/// Scenario: an engine answers `why a.py --to d.py` with a witness through `b.py` and `c.py`, and `reach a.py` with 101 files, each found as one file; and refuses `reach b.py` as its one name naming nothing, with `//a.py` in its place; each answer says, and the refusal poses again, the commit [`COMMIT`]. Each is asked with `--at HEAD`.
///
/// Expected behavior:
/// - after the witness: `why //a.py --to //d.py --avoiding //b.py --at <commit>`, `dependents //d.py --at <commit>`, then the description of `why`;
/// - after the reach cut at 100: `reach //a.py --only kind:source --at <commit>`, the same with `kind:test`, then the description of `reach`;
/// - after the name that names nothing: `reach //a.py --at <commit>`, then the description of `reach` and the list of every leaf.
#[test]
fn the_next_actions_of_a_question_at_a_revision_carry_its_commit_by_its_id() {
    let at = || Given {
        at: Some(COMMIT.to_owned()),
        ..Given::default()
    };
    let many = Members {
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(
            (0..101)
                .map(|file| (format!("f{file:03}.py"), Sure::Certain))
                .collect(),
        ),
        packages: Counted::of(Vec::new()),
        unresolved: None,
        found: Found {
            given: at(),
            ..found(Some("//a.py"), None)
        },
    };
    let routed = Found {
        given: at(),
        ..found(Some("//a.py"), Some("//d.py"))
    };
    let engine = || {
        InMemory::new()
            .with_why(
                HERE,
                to("a.py", "d.py"),
                Ok(chain(
                    "d.py",
                    Some(&["b.py", "c.py", "d.py"]),
                    routed.clone(),
                )),
            )
            .with_reach(HERE, of("a.py"), Ok(many.clone()))
            .with_reach(
                HERE,
                of("b.py"),
                nothing(
                    Part::Asked,
                    ("//b.py", "//b.py"),
                    &["//a.py"],
                    ("//b.py", None, at()),
                ),
            )
    };

    let why = asked(engine(), "why a.py --to d.py --at HEAD");
    let reach = asked(engine(), "reach a.py --at HEAD");
    let refused = asked(engine(), "reach b.py --at HEAD");

    assert_eq!(
        next(&why),
        [
            format!("ordy why //a.py --to //d.py --avoiding //b.py --at {COMMIT}"),
            format!("ordy dependents //d.py --at {COMMIT}"),
            "ordy describe why".to_owned(),
        ]
    );
    assert_eq!(
        next(&reach),
        [
            format!("ordy reach //a.py --only kind:source --at {COMMIT}"),
            format!("ordy reach //a.py --only kind:test --at {COMMIT}"),
            "ordy describe reach".to_owned(),
        ]
    );
    assert_eq!(
        next(&refused),
        [
            format!("ordy reach //a.py --at {COMMIT}"),
            "ordy describe reach".to_owned(),
            "ordy describe".to_owned(),
        ]
    );
}
