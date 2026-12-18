// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts read as the ignored imports of the contract that their rule is written in, under a comment that says what each is, `design: <why>` or `debt (owner: <owner>): <why>`, which a migration reads back as an exception or an accept: each pair of what their two ends name, `importer -> imported`, a package's modules below it named by `<package>.**`, where it matches an import of the head, once a contract; and of an accept, each first import of a route between its ends that no such pair matches. An aside whose ends no import joins is left out, since import-linter refuses the whole file for an ignored import that matches none. An accept is widened: the file masks every import that its ends name, where an accept takes on only the breaches that the base holds.

use std::collections::{BTreeMap, BTreeSet};

use declarations::{Placed, Taken};

use super::frozen::{Contract, Listing};
use super::imports::Imports;
use super::names::{Names, names_alone};
use super::sets::{Modules, read};

/// An ignored import as it is written: its importer and what it imports.
type Import = (String, String);

/// What the asides freeze to beside the contracts.
#[derive(Debug, Default)]
pub(super) struct Ignored {
    /// What of them the file writes otherwise than they say, or not at all,
    /// each with its aside and why.
    pub(super) listed: Vec<(Listing, Placed, String)>,
}

/// Returns the comment that `placed` is written under.
fn comment(placed: &Placed) -> String {
    let why = placed
        .aside
        .why
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    match &placed.aside.taken {
        Taken::Exception => format!("design: {why}"),
        Taken::Accept { owner } => format!("debt (owner: {owner}): {why}"),
    }
}

/// Returns the patterns that `modules` writes on a side of an ignored
/// import: each module or expression, and, where it names a package with
/// its modules below, those modules too, unless its last part already
/// names them; each external package.
fn patterns(modules: &Modules) -> Vec<String> {
    let mut patterns = Vec::new();
    for name in &modules.names {
        patterns.push(name.clone());
        if !modules.own && !name.ends_with("**") {
            patterns.push(format!("{name}.**"));
        }
    }
    patterns.extend(modules.external.iter().cloned());
    patterns
}

/// Returns the ignored imports that `placed` writes, read on `names` and
/// `imports`, each by its importer and its imported, and whether one is
/// into an external package.
///
/// # Errors
///
/// Why it has no flat form: an end that names no module, takes some out,
/// or names an external package as the importer; or ends that no import of
/// the head joins.
fn written(
    (names, imports): (&Names, &Imports),
    placed: &Placed,
) -> Result<(Vec<Import>, BTreeSet<String>), String> {
    let from = read(names, &placed.aside.from)?;
    let to = read(names, &placed.aside.to)?;
    if !from.external.is_empty() || !from.taken.is_empty() || !to.taken.is_empty() {
        return Err("Its ends take modules out, or name an external package as the importer, which an ignored import cannot.".to_owned());
    }
    let mut written: Vec<Import> = Vec::new();
    for importer in patterns(&from) {
        for imported in patterns(&to) {
            if imports.matched((&importer, &imported)) {
                written.push((importer.clone(), imported));
            }
        }
    }
    if matches!(placed.aside.taken, Taken::Accept { .. }) {
        let cut: Vec<(String, String)> = imports
            .cut(&from, &to)
            .into_iter()
            .filter(|(importer, imported)| {
                !written
                    .iter()
                    .any(|(one, other)| names_alone(one, importer) && names_alone(other, imported))
            })
            .collect();
        written.extend(cut);
    }
    if written.is_empty() {
        return Err("No import of the head joins its ends, and import-linter refuses the whole file for an ignored import that matches none.".to_owned());
    }
    let external = written
        .iter()
        .filter(|(_, imported)| to.external.contains(imported))
        .map(|(_, imported)| imported.clone())
        .collect();
    Ok((written, external))
}

/// Adds each of `asides` to the ignored imports of the contract of its rule
/// among `contracts`, read on `names` and the head's `imports`.
pub(super) fn ignored(
    (names, imports): (&Names, &Imports),
    asides: &[Placed],
    contracts: &mut [Contract],
) -> Ignored {
    let mut of: BTreeMap<&str, usize> = BTreeMap::new();
    for (at, contract) in contracts.iter().enumerate() {
        for rule in &contract.rules {
            of.entry(rule.as_str()).or_insert(at);
        }
    }
    let of: BTreeMap<String, usize> = of
        .into_iter()
        .map(|(rule, at)| (rule.to_owned(), at))
        .collect();
    let mut frozen = Ignored::default();
    for placed in asides {
        let Some(at) = placed.rule.as_deref().and_then(|rule| of.get(rule)) else {
            continue;
        };
        let Some(contract) = contracts.get_mut(*at) else {
            continue;
        };
        match written((names, imports), placed) {
            Ok((written, external)) => {
                let above = comment(placed);
                contract.external.extend(external);
                for (importer, imported) in written {
                    let import = format!("{importer} -> {imported}");
                    if contract.ignores.iter().all(|(_, held)| *held != import) {
                        contract.ignores.push((vec![above.clone()], import));
                    }
                }
                if matches!(placed.aside.taken, Taken::Accept { .. }) {
                    let why = "It is an accept, and the file masks every import that its ends name, where an accept takes on only the breaches that the base holds.";
                    frozen
                        .listed
                        .push((Listing::Widened, placed.clone(), why.to_owned()));
                }
            }
            Err(why) => frozen.listed.push((Listing::LeftOut, placed.clone(), why)),
        }
    }
    frozen
}
