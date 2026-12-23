// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's list of the projects passed over.

use std::fmt::Write as _;

use formats::{Bounded, Outcome, Output, PassedOver, RootSource, UsedRoot, Why};
use serde_json::Map;

use super::made::{profile, project, top, unread};
use crate::render;

/// The list of the projects passed over counts them all, and shows the first ten, each with why.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, with nothing else but 150 projects passed over for a form that is not read, `p000/pyproject.toml` to `p149/pyproject.toml`, each listed by project after the top with its inferred root, which is a root of the codebase too, of which the line names the first 100 in the order of their paths, is rendered with no next action.
///
/// Expected behavior:
/// - the list shows the first 10 files, `p000/pyproject.toml` to `p009/pyproject.toml`, each with why, and that 140 more are in it, counted from the total and not from the 100 that the line names.
#[test]
fn the_list_of_the_projects_passed_over_counts_them_all() {
    let passed: Vec<PassedOver> = (0..150)
        .map(|at| PassedOver {
            file: format!("p{at:03}/pyproject.toml"),
            why: Why::Form {
                detail: "the build backend `mesonpy` is not read".to_owned(),
            },
        })
        .collect();
    let over = |passed: &PassedOver| {
        let inferred = UsedRoot {
            folder: passed.file.trim_end_matches("/pyproject.toml").to_owned(),
            source: RootSource::Inferred,
        };
        project(
            Some(&passed.file),
            vec![inferred],
            Vec::new(),
            Some(passed.why.clone()),
        )
    };
    let top = project(None, vec![top()], Vec::new(), None);
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.by_project = Bounded::of(
        std::iter::once(top)
            .chain(passed.iter().map(over))
            .collect(),
    );
    held.roots.used = Bounded::of(
        std::iter::once(super::made::top())
            .chain(passed.iter().map(|passed| UsedRoot {
                folder: passed.file.trim_end_matches("/pyproject.toml").to_owned(),
                source: RootSource::Inferred,
            }))
            .collect(),
    );
    held.roots.passed_over = Bounded::of(passed);
    let output = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: held.value(),
        },
        Vec::new(),
    );

    let shown = (0..10).fold(String::new(), |mut shown, at| {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(
            shown,
            "    p{at:03}/pyproject.toml, a form that is not read: the build backend `mesonpy` is not read"
        );
        shown
    });
    assert!(
        render(&output).contains(&format!("  passed over:\n{shown}    … and 140 more\n")),
        "{}",
        render(&output)
    );
}
