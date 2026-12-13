// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a change written from its base: the overlay of the base's graph that gives each file relinked on the head its rows whole, removes each file that the head lacks, and gives each dotted name that the head's table of names gives otherwise what it gives there.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Given, Graph};
use crate::id::Role;
use crate::link::Rows;
use crate::overlay::{Gives, Overlay, OverlayError};

use super::Within;

/// Returns the overlay that writes the head of a change from `base`, the
/// base's graph: each file of `relinked`, linked on the head, given its
/// rows whole, its edges, its edges into external packages, its missing
/// imports and its module name, but each that `beside` holds, given its
/// edges beside its own, as [`Moves::beside`](super::Moves::beside) takes
/// them and [`Relinking::relink_beside`](crate::link::Relinking::relink_beside)
/// gives them; each path of `removed`, a file that the
/// head lacks, removed; and each dotted name that `within` holds and that
/// `table`, the head's table of those names, gives otherwise than the
/// base's, given what it gives there, or nothing where the head's has no
/// entry of it. Where `relinked`
/// holds each file that the change touches and each that it may move, as
/// [`moves`](super::moves) takes them, `beside` those of them that it
/// takes beside, and `within` the names that
/// [`names_moved`](super::names_moved) gives, the overlay writes the head
/// linked whole, byte for byte.
///
/// # Errors
///
/// What the overlay refuses as it is said: a path that is no path of a
/// file of a codebase, or a name that is no dotted name or no missing
/// import's.
pub fn head_overlay<R: Role>(
    base: &Graph<'_, R>,
    (relinked, beside, removed): (&BTreeMap<String, Rows>, &BTreeSet<String>, &BTreeSet<&str>),
    (table, within): (&BTreeMap<String, Gives>, Within<'_>),
) -> Result<Overlay, OverlayError> {
    let mut overlay = Overlay::default();
    for path in removed {
        overlay.remove(path)?;
    }
    for (path, rows) in relinked {
        if beside.contains(path) {
            overlay.beside(path, rows.edges.clone())?;
            continue;
        }
        overlay.edges(path, rows.edges.clone())?;
        overlay.externals(path, rows.externals.clone())?;
        overlay.module(path, rows.module.as_deref())?;
        overlay.missing(path, rows.missing.clone())?;
    }
    let held = table_of(base, within);
    for (name, gives) in table {
        if held.get(name) != Some(gives) {
            overlay.gives(name, gives.clone())?;
        }
    }
    for name in held.keys().filter(|name| !table.contains_key(*name)) {
        overlay.gives(name, Gives::Nothing)?;
    }
    Ok(overlay)
}

/// Returns the table of names of `graph`: what each dotted name that
/// `within` holds gives, a package with no file or the files at these
/// paths.
fn table_of<R: Role>(graph: &Graph<'_, R>, within: Within<'_>) -> BTreeMap<String, Gives> {
    let mut table = BTreeMap::new();
    for (name, given) in graph.given().filter(|(name, _)| within.holds(name)) {
        let gives = match given {
            Given::Package => Gives::Package,
            Given::File(_) | Given::Several(_) | Given::Nothing => {
                let files = graph.files_of(given).into_iter();
                let paths = files.filter_map(|file| graph.path(file).map(str::to_owned));
                Gives::Files(paths.collect())
            }
        };
        table.insert(name.to_owned(), gives);
    }
    table
}
