// SPDX-License-Identifier: MIT OR Apache-2.0
//! What units make on a head, as the engine and the reference model each write it, so that the two are compared: a finding in the model's words, a grant, and a unit with its files.

use model::declarations as drawn;
use ordy_declarations::{Found, Granted, Grants, Placed, Says, Taken};

use super::selector;

/// Returns the model's word for what a finding of the engine `says`, of
/// those that the engine's units make on paths alone; none for what a
/// grant is on a graph.
pub(super) fn says(says: &Says) -> Option<drawn::Says> {
    match says {
        Says::MatchesNothing(_, pattern) => Some(drawn::Says::MatchesNothing(pattern.clone())),
        Says::NotExhaustive(path) => Some(drawn::Says::NotExhaustive(path.clone())),
        Says::SameName(unit) => Some(drawn::Says::SameName(unit.clone())),
        Says::NotAUnit(folder) => Some(drawn::Says::NotAUnit(folder.clone())),
        Says::Outside(text, unit) => Some(drawn::Says::Outside(text.clone(), unit.clone())),
        Says::OverLimit(limited) => Some(drawn::Says::OverLimit(
            limited.limit,
            limited.template.clone(),
            limited.rule.clone(),
            limited.place.line,
        )),
        Says::Unused { .. } | Says::Overridden { .. } => None,
    }
}

/// Returns the finding `found` in the model's words.
pub(super) fn found(found: &Found) -> Option<drawn::Found> {
    Some(drawn::Found {
        line: found.place.line,
        code: found.code.clone(),
        says: says(&found.says)?,
    })
}

/// Returns `grant`, an engine's grant, as the model writes it: its line,
/// its match, its entry, its unit, its rule, and its two sets in their
/// canonical forms.
pub(super) fn grant(grant: &Granted) -> (u32, String, String, String, String, String, String) {
    let entry = match &grant.entry {
        Grants::Reads(text) => format!("reads {text}"),
        Grants::Publishes(text) => format!("publishes {text}"),
        Grants::PublishesTo(text) => format!("publishes to {text}"),
    };
    (
        grant.place.line,
        grant.echoed.clone(),
        entry,
        grant.unit.clone(),
        grant.rule.clone(),
        grant.from.to_string(),
        grant.to.to_string(),
    )
}

/// Returns `granted`, a model's grant, as [`grant`] writes an engine's.
pub(super) fn drawn_grant(
    granted: &drawn::Granted,
) -> (u32, String, String, String, String, String, String) {
    let entry = match &granted.entry {
        drawn::Grants::Reads(text) => format!("reads {text}"),
        drawn::Grants::Publishes(text) => format!("publishes {text}"),
        drawn::Grants::PublishesTo(text) => format!("publishes to {text}"),
    };
    let canonical = |set| selector(set).map_or_else(String::new, |set| set.to_string());
    (
        granted.line,
        granted.echoed.clone(),
        entry,
        granted.unit.clone(),
        granted.rule.clone(),
        canonical(&granted.from),
        canonical(&granted.to),
    )
}

/// A unit as both sides write it: its name, its path and the paths of its
/// files.
pub(super) type Written = (String, String, Vec<String>);

/// Returns the engine's `units`, on a head whose files are at `paths`, as
/// the model writes its own.
pub(super) fn units_with_files(
    units: &[ordy_declarations::Unit],
    paths: &[String],
) -> Vec<Written> {
    let written = |unit: &ordy_declarations::Unit| {
        let files = unit.files.iter().filter_map(|at| paths.get(*at).cloned());
        (unit.name.clone(), unit.path.clone(), files.collect())
    };
    units.iter().map(written).collect()
}

/// Returns the model's `units`, each with its files.
pub(super) fn drawn_units(units: &[drawn::Unit]) -> Vec<Written> {
    let written = |unit: &drawn::Unit| (unit.name.clone(), unit.path.clone(), unit.files.clone());
    units.iter().map(written).collect()
}

/// An exception or an accept set aside, as both sides write it: its file,
/// its line, what it sets aside, the rule that it names as written, its two
/// ends in their canonical forms, why, the id that it names, the rule that
/// it sets aside and the unit whose own file holds it.
pub(super) type Aside = (
    String,
    u32,
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
);

/// Returns the engine's `placed` as the model writes it, the root's file
/// `ordy.toml`.
pub(super) fn aside(placed: &Placed) -> Aside {
    let taken = match &placed.aside.taken {
        Taken::Exception(mark) => format!("exception {}", mark.word()),
        Taken::Accept { owner } => format!("accept {owner}"),
    };
    (
        placed.aside.place.file.clone(),
        placed.aside.place.line,
        taken,
        placed.aside.rule.clone(),
        placed.aside.from.to_string(),
        placed.aside.to.to_string(),
        placed.aside.why.clone(),
        placed.named.clone(),
        placed.rule.clone(),
        placed.unit.clone(),
    )
}

/// Returns the model's `placed` as [`aside`] writes an engine's.
pub(super) fn drawn_aside(placed: &drawn::SetAside) -> Aside {
    let taken = match &placed.aside.taken {
        drawn::Taken::Exception(mark) => format!("exception {mark}"),
        drawn::Taken::Accept(owner) => format!("accept {owner}"),
    };
    let canonical = |set| selector(set).map_or_else(String::new, |set| set.to_string());
    (
        placed
            .aside
            .file
            .clone()
            .unwrap_or_else(|| "ordy.toml".to_owned()),
        placed.aside.line,
        taken,
        placed.aside.rule.clone(),
        canonical(&placed.aside.from),
        canonical(&placed.aside.to),
        placed.aside.why.clone(),
        placed.named.clone(),
        placed.rule.clone(),
        placed.unit.clone(),
    )
}
