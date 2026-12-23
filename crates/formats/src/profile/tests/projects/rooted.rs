// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project rooted at its own folder and then at its folder `src`, each inferred, read from the list by project (9.8 and 2.9 of `docs/spec/profile.md`).

use serde_json::json;

use super::super::example::{planted, whole};
use super::{inferred, project, projects};
use crate::Profile;

/// A reader reads a project whose roots are inferred as its own folder and then its folder `src`.
///
/// Scenario: the example's profile is read with its roots changed to the top, `src` and `tools`, each inferred, nothing dropped, and its top's project, `pyproject.toml`, rooted at the top and then `src`, each inferred.
///
/// Expected behavior:
/// - the profile is read, its top's project with the two roots, in that order.
#[test]
fn a_reader_reads_a_project_inferred_at_its_folder_and_then_its_src() {
    let both = json!([inferred("."), inferred("src")]);
    let twice = planted(|profile| {
        let roots = json!([inferred("."), inferred("src"), inferred("tools")]);
        profile["roots"]["used"] = whole("roots", &roots);
        profile["roots"]["dropped"] = whole("roots", &json!([]));
        projects(profile)[0] = project("pyproject.toml", &both, &json!([]));
    });

    let read = Profile::read(&twice).map(|profile| {
        let top = profile.roots.by_project.items().first().cloned();
        top.map(|project| {
            project
                .used
                .items()
                .iter()
                .map(|root| root.folder.clone())
                .collect::<Vec<_>>()
        })
    });

    assert_eq!(read, Ok(Some(vec![".".to_owned(), "src".to_owned()])));
}
