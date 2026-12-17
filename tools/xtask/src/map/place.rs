// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a crate's folder puts it (MAP-002): `crates/<row>/<crate>`,
//! `crates/<row>` for a row that is one crate, the folder of a layer of a
//! context, or `tools/<name>` for a tool that the map lists. A folder that is
//! none of these puts the crate nowhere, and so does a folder whose name is
//! not its crate's.

use crate::finding::Finding;
use crate::map::table::{Holds, Table};
use crate::map::workspace::{Member, PUBLISHED, published};
use crate::stages::quoted;

/// The id of a crate that sits in no row, context, layer or tool.
pub const LINT: &str = "MAP-002";

/// Names where the map puts a crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// In a row that is not the contexts' own.
    Row(String),
    /// In a layer of a context.
    Layer {
        /// The context.
        context: String,
        /// The layer.
        layer: String,
    },
    /// A member outside the rows, under `tools/`.
    Tool(String),
}

impl Place {
    /// Returns the place as a reader names it, such as ``layer `domain` of context `engine` ``.
    #[must_use]
    pub fn shown(&self) -> String {
        match self {
            Self::Row(row) => format!("row `{row}`"),
            Self::Layer { context, layer } => format!("layer `{layer}` of context `{context}`"),
            Self::Tool(tool) => format!("tool `{tool}`"),
        }
    }

    /// Returns the row the place is in; the contexts' row for a layer, and
    /// none for a tool.
    #[must_use]
    pub fn row<'t>(&'t self, table: &'t Table) -> Option<&'t str> {
        match self {
            Self::Row(row) => Some(row),
            Self::Layer { .. } => table.contexts_row().map(|row| row.name.as_str()),
            Self::Tool(_) => None,
        }
    }
}

/// Holds a member and where the map puts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed<'w> {
    /// The member.
    pub member: &'w Member,
    /// Its place.
    pub place: Place,
}

impl Placed<'_> {
    /// Returns the member's place as the map spells a crate's:
    /// `<context>.<layer>.<crate>`, `<row>.<crate>`, `<row>` for a row that is
    /// one crate, and `tools.<name>` for a tool.
    #[must_use]
    pub fn spelled(&self, table: &Table) -> String {
        let word = &self.member.word;
        match &self.place {
            Place::Layer { context, layer } => format!("{context}.{layer}.{word}"),
            Place::Row(row)
                if table
                    .row(row)
                    .is_some_and(|(_, found)| found.holds == Holds::Itself) =>
            {
                row.clone()
            }
            Place::Row(row) => format!("{row}.{word}"),
            Place::Tool(tool) => format!("tools.{tool}"),
        }
    }
}

/// Returns where the map puts a member, or the finding that says it is
/// nowhere. A folder that names a place but not its crate is a finding too,
/// and the crate keeps the place, so that its dependencies are still judged.
/// A tool may also take the name that [`published`] gives its folder, so
/// that no crate of a registry shares the name of one that crates depend on.
#[must_use]
pub fn locate(table: &Table, member: &Member) -> (Option<Place>, Option<Finding>) {
    let parts: Vec<&str> = member.folder.split('/').collect();
    let place = match parts.as_slice() {
        ["tools", tool] => {
            return match table.tool(tool) {
                Some(_) if member.name == published(tool) => {
                    (Some(Place::Tool((*tool).to_owned())), None)
                }
                Some(_) => (
                    Some(Place::Tool((*tool).to_owned())),
                    named(member, tool, tool),
                ),
                None => (None, Some(unlisted_tool(member, tool))),
            };
        }
        ["crates", row] => table
            .row(row)
            .filter(|(_, found)| found.holds == Holds::Itself)
            .map(|_| (Place::Row((*row).to_owned()), *row)),
        ["crates", row, leaf] => table
            .row(row)
            .filter(|(_, found)| found.holds == Holds::Crates)
            .map(|_| (Place::Row((*row).to_owned()), *leaf)),
        ["crates", row, context, layer, leaf] => table
            .row(row)
            .filter(|(_, found)| found.holds == Holds::Contexts)
            .filter(|_| table.contexts.iter().any(|known| known.name == *context))
            .filter(|_| table.layer(layer).is_some())
            .map(|_| {
                let place = Place::Layer {
                    context: (*context).to_owned(),
                    layer: (*layer).to_owned(),
                };
                (place, *leaf)
            }),
        _ => None,
    };
    match place {
        Some((place, leaf)) => (Some(place), named(member, leaf, &published(leaf))),
        None => (None, Some(nowhere(table, member))),
    }
}

/// The finding when a crate is not named for its folder: a tool by the
/// folder's name, `wanted`, or by the name that [`published`] gives it,
/// and a crate of the product by that name alone.
fn named(member: &Member, leaf: &str, wanted: &str) -> Option<Finding> {
    (wanted != member.name).then(|| {
        Finding::new(
            LINT,
            &member.manifest,
            1,
            &format!(
                "The crate `{}` sits in the folder `{}`, whose name is `{leaf}`, so its manifest names it `{wanted}`: a crate of the product is named `{PUBLISHED}` and its folder's name, the program `{}` alone, and a tool by its folder's name.",
                member.name,
                member.folder,
                published(PUBLISHED.trim_end_matches('-'))
            ),
            &format!(
                "Set `name` to `{wanted}` in this manifest, or rename the folder, and change its entry in `members` of the root `Cargo.toml` with it."
            ),
        )
    })
}

fn unlisted_tool(member: &Member, tool: &str) -> Finding {
    Finding::new(
        LINT,
        &member.manifest,
        1,
        &format!(
            "The crate `{}` sits in `tools/{tool}`, and `crates/map.toml` lists no tool `{tool}`.",
            member.name
        ),
        &format!(
            "Add `[tool.{tool}]` with its `may_depend_on` to `crates/map.toml`, or move the crate into a row's folder under `crates/`."
        ),
    )
}

fn nowhere(table: &Table, member: &Member) -> Finding {
    let rows: Vec<&str> = table.rows.iter().map(|row| row.name.as_str()).collect();
    let layers: Vec<&str> = table
        .layers
        .iter()
        .map(|layer| layer.name.as_str())
        .collect();
    let contexts = table
        .contexts_row()
        .map_or_else(|| "contexts".to_owned(), |row| row.name.clone());
    Finding::new(
        LINT,
        &member.manifest,
        1,
        &format!(
            "The crate `{}` sits in `{}`, which is the folder of no row, no layer of a context and no tool, so the map holds it to nothing.",
            member.name, member.folder
        ),
        &format!(
            "Move it to `crates/<row>/{}`, with a row among {}, or to `crates/{contexts}/<context>/<layer>/{}`, with a layer among {}.",
            member.word,
            quoted(&rows),
            member.word,
            quoted(&layers)
        ),
    )
}

/// Returns the findings on `members` of the root `Cargo.toml`: an entry that
/// is a pattern, an entry named twice, and a crate on disk that no entry
/// names. `entries` are the entries with their lines, `disk` the folders of
/// the crates on disk.
#[must_use]
pub fn members(entries: &[(String, u32)], disk: &[String]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let named: Vec<(String, u32)> = entries
        .iter()
        .map(|(entry, line)| (folder(entry), *line))
        .collect();
    for (index, (entry, line)) in named.iter().enumerate() {
        if entry.contains(['*', '?', '[']) {
            findings.push(Finding::new(
                LINT,
                "Cargo.toml",
                *line,
                &format!("`members` names crates by the pattern `{entry}`, so a crate put in its folder joins the workspace with no line of the change naming it."),
                "Name each crate's folder in `members`, one entry each.",
            ));
        } else if named
            .iter()
            .take(index)
            .any(|(earlier, _)| earlier == entry)
        {
            findings.push(Finding::new(
                LINT,
                "Cargo.toml",
                *line,
                &format!("`members` names `{entry}` a second time, and cargo keeps one of the two without a word."),
                "Remove this entry, so that each crate is named once.",
            ));
        }
    }
    let left_out = disk
        .iter()
        .filter(|found| !named.iter().any(|(entry, _)| names(entry, found)));
    for crate_folder in left_out {
        findings.push(Finding::new(
            LINT,
            &format!("{crate_folder}/Cargo.toml"),
            1,
            &format!("The crate in `{crate_folder}` is not named in `members` of the root `Cargo.toml`, so no stage of `verify` builds, lints or tests it."),
            &format!("Add `\"{crate_folder}\"` to `members` in the root `Cargo.toml`, or remove the folder."),
        ));
    }
    findings
}

/// Returns whether an entry of `members` names the crate in `crate_folder`:
/// the same folder, or a pattern that holds it, which is already its own
/// finding. A pattern holds a folder of as many parts, each part matched in
/// turn, and any path is held to a pattern of paths the same way.
#[must_use]
pub fn names(entry: &str, crate_folder: &str) -> bool {
    let (wanted, found): (Vec<&str>, Vec<&str>) = (
        entry.split('/').collect(),
        crate_folder.split('/').collect(),
    );
    wanted.len() == found.len()
        && wanted
            .iter()
            .zip(&found)
            .all(|(pattern, part)| matches(pattern.as_bytes(), part.as_bytes()))
}

/// Whether one part of a path matches one part of a pattern: `*` stands for
/// any run of characters, `?` for one, and a part with a `[` for any part,
/// since cargo reads a class there that this lint does not.
pub(crate) fn matches(pattern: &[u8], part: &[u8]) -> bool {
    if pattern.contains(&b'[') {
        return true;
    }
    match (pattern.split_first(), part.split_first()) {
        (None, None) => true,
        (Some((b'*', rest)), _) => {
            matches(rest, part)
                || part
                    .split_first()
                    .is_some_and(|(_, tail)| matches(pattern, tail))
        }
        (Some((b'?', rest)), Some((_, tail))) => matches(rest, tail),
        (Some((wanted, rest)), Some((found, tail))) => wanted == found && matches(rest, tail),
        (Some(_), None) | (None, Some(_)) => false,
    }
}

/// An entry of `members` as a folder from the root.
fn folder(entry: &str) -> String {
    entry
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_owned()
}

#[cfg(test)]
mod tests;
