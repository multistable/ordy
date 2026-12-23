// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the build's tests read of a codebase once it is linked: its profile, its cycles and the projects passed over.

use ports::Revision;

use crate::build::read::AsRead;
use crate::build::{Linked, linked, profiled, roots_found};
use crate::profile::Profile;

/// Returns the profile of `read` linked under the roots that `given` gives, or under those of its projects where none is, or why it has none.
pub(super) fn profile_of(read: &AsRead, given: &[&str]) -> Result<Profile, graph::Unfound> {
    let given: Vec<String> = given.iter().map(|root| (*root).to_owned()).collect();
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let found = roots_found(&files, &read.projects, &given)?;
    let nothing = graph::Declaring::default();
    let builder = linked(read, &found, (&|_| false, &nothing), &graph::InTurn).unwrap();
    let said = read.said(builder.unresolved_calls());
    let statements = builder.statements();
    let snapshot = builder.freeze().unwrap();
    let linked = Linked {
        found,
        statements,
        ignored: Vec::new(),
        layer: crate::build::Layer::default(),
    };
    Ok(profiled(&snapshot, &said, &linked, Revision::Working))
}

/// Returns the cycles of `read` linked under the roots that `given` gives, or why it has none.
pub(super) fn cycles(read: &AsRead, given: &[&str]) -> Result<Vec<Vec<String>>, graph::Unfound> {
    Ok(profile_of(read, given)?
        .cycles()
        .iter()
        .map(|cycle| cycle.files().to_vec())
        .collect())
}

/// Returns the files of the projects that the profile of `read`, linked under the roots of its projects, says were passed over, or why it has no roots.
pub(super) fn passed_over(read: &AsRead) -> Result<Vec<String>, graph::Unfound> {
    profile_of(read, &[]).map(|profile| {
        profile
            .roots()
            .passed()
            .iter()
            .map(|passed| passed.file.clone())
            .collect()
    })
}
