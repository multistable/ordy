// SPDX-License-Identifier: MIT OR Apache-2.0
//! The expressions that a set's globs are written as: each glob's, with each `**` kept and taken as no part, the sets of them, and the modules that a set of them names.

use std::collections::BTreeSet;

use super::{Reach, covered, covers};

/// Returns the modules among `under` that an expression of `written`
/// names, as `reach` says.
pub(super) fn written_names<'m>(
    under: &BTreeSet<&'m str>,
    written: &[String],
    reach: Reach,
) -> BTreeSet<&'m str> {
    under
        .iter()
        .filter(|module| {
            written.iter().any(|expression| {
                let wanted: Vec<&str> = expression.split('.').collect();
                let held: Vec<&str> = module.split('.').collect();
                covered(&wanted, &held, reach)
            })
        })
        .copied()
        .collect()
}

/// Returns the fewest modules of `named`, among the modules `under`, each
/// of which names with those below it modules of `named` alone, and which
/// together name each module of `named`; none where no such modules do.
pub(super) fn fewest(under: &BTreeSet<&str>, named: &BTreeSet<&str>) -> Option<BTreeSet<String>> {
    let mut fewest: Vec<&str> = Vec::new();
    for module in named {
        let below = format!("{module}.");
        let whole = under
            .range(*module..)
            .take_while(|held| *held == module || held.starts_with(&below))
            .all(|held| named.contains(held));
        if whole && !fewest.iter().any(|kept| covers(kept, module)) {
            fewest.push(module);
        }
    }
    named
        .iter()
        .all(|module| fewest.iter().any(|kept| covers(kept, module)))
        .then(|| fewest.into_iter().map(str::to_owned).collect())
}

/// Returns the sets of the expressions of `spread` that are not empty, the
/// smaller first and, of one size, in the order of `spread`; `spread` alone
/// where it holds more than six.
pub(super) fn subsets(spread: &[String]) -> Vec<Vec<String>> {
    if spread.len() > 6 {
        return vec![spread.to_vec()];
    }
    let mut subsets: Vec<Vec<String>> = (1_u32..1 << spread.len())
        .map(|mask| {
            spread
                .iter()
                .zip(0_u32..)
                .filter(|(_, at)| mask & (1 << at) != 0)
                .map(|(expression, _)| expression.clone())
                .collect()
        })
        .collect();
    subsets.sort_by_key(Vec::len);
    subsets
}

/// Returns each expression that `expression` stands for where each `**`
/// is kept or taken as no part: import-linter's `**` is one part or more,
/// and a native glob's none or more.
pub(super) fn spread(expression: &str) -> Vec<String> {
    let mut spread: Vec<Vec<&str>> = vec![Vec::new()];
    for part in expression.split('.') {
        let mut grown = Vec::new();
        for parts in spread {
            let mut kept = parts.clone();
            kept.push(part);
            grown.push(kept);
            if part == "**" {
                grown.push(parts);
            }
        }
        spread = grown;
    }
    spread
        .into_iter()
        .filter(|parts| !parts.is_empty())
        .map(|parts| parts.join("."))
        .collect()
}
