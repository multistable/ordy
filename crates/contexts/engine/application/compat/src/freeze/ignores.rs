// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts read as the ignored imports of the contract that their rule is written in: each pair of the modules that their two ends name, `importer -> imported`, once a contract, under a comment that says what it is, `design: <why>` or `debt (owner: <owner>): <why>`, which a migration reads back as an exception or an accept. An accept is widened: the file masks every import that its ends name, where an accept takes on only the breaches that the base holds.

use std::collections::BTreeMap;

use declarations::{Placed, Taken};

use super::frozen::{Contract, Listing};
use super::names::Names;
use super::sets::read;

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

/// Returns the ignored imports that `placed` writes, read on `names`.
///
/// # Errors
///
/// Why it has no flat form: an end that names no module, takes some out,
/// or names an external package as the importer.
fn imports(names: &Names, placed: &Placed) -> Result<(Vec<String>, bool), String> {
    let from = read(names, &placed.aside.from)?;
    let to = read(names, &placed.aside.to)?;
    if !from.external.is_empty() || !from.taken.is_empty() || !to.taken.is_empty() {
        return Err("Its ends take modules out, or name an external package as the importer, which an ignored import cannot.".to_owned());
    }
    let mut written = Vec::new();
    for importer in &from.names {
        for imported in to.names.iter().chain(&to.external) {
            written.push(format!("{importer} -> {imported}"));
        }
    }
    Ok((written, !to.external.is_empty()))
}

/// Adds each of `asides` to the ignored imports of the contract of its rule
/// among `contracts`, read on `names`.
pub(super) fn ignored(names: &Names, asides: &[Placed], contracts: &mut [Contract]) -> Ignored {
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
        match imports(names, placed) {
            Ok((written, external)) => {
                contract.external |= external;
                let above = comment(placed);
                for import in written {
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
