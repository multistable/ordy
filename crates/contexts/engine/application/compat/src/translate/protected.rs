// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `protected` contract read into forbids of naming: one for each protected module, to it, from every file of the universe outside the allowed importers, a set made once and shared by each forbid as the first of the two that it intersects, and outside the module (4.5 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::Role;
use rules::Forbids;

use super::{Among, Paired, Session, Side, expanded, forbid_of, selector};
use crate::contract::Protected;
use crate::fields::Expression;
use crate::modules::{Modules, Scope};

/// Returns the forbids of `form`, the contract `id`.
///
/// # Errors
///
/// Why the contract is not judged, in grimp's words: a protected module
/// named without a wildcard that the graph does not hold, an external
/// package among them where none is read or no file imports it; and so an
/// allowed importer, read as a package, or one that is an external package,
/// which has no descendants to allow.
pub(super) fn rules<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Protected,
) -> Result<Vec<Paired>, String> {
    let scope = form.scope;
    let absent = |expression: &Expression| {
        (!expression.is_wild() && !modules.present(&expression.0))
            .then(|| format!("\"{}\" not present in the graph.", expression.0))
    };
    let squashed = |expression: &Expression| {
        let mut names = modules.expand(expression).into_iter();
        names
            .any(|name| modules.external(&name).is_some())
            .then(|| "Cannot find descendants of a squashed module.".to_owned())
    };
    let packages = form.allowed.iter().filter(|_| scope == Scope::Package);
    let refused = packages
        .filter_map(|allowed| absent(allowed).or_else(|| squashed(allowed)))
        .chain(form.modules.iter().filter_map(absent))
        .next();
    if let Some(why) = refused {
        return Err(why);
    }
    let universe = selector(&session.text)?;
    let mut outside = universe.clone();
    for name in expanded(modules, &form.allowed) {
        if let Some(text) = modules.text(&name, scope) {
            outside = outside.except(selector(&text)?);
        }
    }
    let protected: BTreeSet<String> = form
        .modules
        .iter()
        .flat_map(|expression| modules.expand(expression))
        .collect();
    let mut rules = Vec::new();
    for name in protected {
        let Some(text) = modules.imported(&name, scope) else {
            continue;
        };
        let to = selector(&text)?;
        let rule = forbid_of(
            session,
            format!("{id}/{name}"),
            (
                outside.clone().and(universe.clone().except(to.clone())),
                to,
                None,
            ),
            Forbids::Naming,
        );
        rules.push(Paired {
            rule,
            importer: Side::Own,
            imported: Side::Among(Among::of([(name, scope)])),
            overlapping: None,
        });
    }
    Ok(rules)
}
