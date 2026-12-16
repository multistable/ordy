// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `forbidden` contract read into forbids: one for each forbidden module, from every source module, avoiding the forbidden module's files, its pairs each what import-linter's search of that pair finds and those that overlap skipped, as import-linter skips them; or, of direct imports alone, one from its source modules to its forbidden modules where no pair overlaps (4.2 of `docs/spec/compat.md`).

use std::sync::Arc;

use graph::{Role, Selector};
use rules::Forbids;

use super::{
    Among, Paired, Session, Side, absent, expanded, forbid, forbid_of, overlap, selector, union,
    within,
};
use crate::contract::Forbidden;
use crate::modules::Modules;

/// A module, by its name and its selector's text.
type Named = (String, String);

/// Returns the forbidden modules of `forbidden` outside the root packages.
///
/// # Errors
///
/// As import-linter refuses them: where the session does not include
/// external packages, or where one is below an external package's top.
fn outside<'f>(session: &Session, forbidden: &'f [String]) -> Result<Vec<&'f String>, String> {
    let outside: Vec<&String> = forbidden
        .iter()
        .filter(|name| !session.roots.iter().any(|root| within(name, root)))
        .collect();
    if !outside.is_empty() && !session.external {
        return Err("The top level configuration must have include_external_packages=True when there are external forbidden modules.".to_owned());
    }
    if let Some(dotted) = outside.iter().find(|name| name.contains('.')) {
        return Err(format!(
            "Invalid forbidden module {dotted}: subpackages of external packages are not valid."
        ));
    }
    Ok(outside)
}

/// Returns the forbids of `form`, the contract `id`.
///
/// # Errors
///
/// Why the contract is not judged, as import-linter refuses it: a source
/// module that the codebase does not hold, or a forbidden module outside
/// the root packages where the session does not include external
/// packages, or below an external package's top.
pub(super) fn rules<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Forbidden,
) -> Result<Vec<Paired>, String> {
    let sources = expanded(modules, &form.sources);
    let forbidden = expanded(modules, &form.targets);
    if let Some(why) = absent(modules, &sources) {
        return Err(why);
    }
    let outside = outside(session, &forbidden)?;
    let scope = form.scope;
    let text = |name: &str| -> Option<String> {
        if outside.iter().any(|held| *held == name) {
            return modules.external(name).map(|_| format!("ext:{name}"));
        }
        modules.text(name, scope)
    };
    let present: Vec<Named> = forbidden
        .iter()
        .filter_map(|name| Some((name.clone(), text(name)?)))
        .collect();
    let from: Vec<Named> = sources
        .iter()
        .filter_map(|name| Some((name.clone(), modules.text(name, scope)?)))
        .collect();
    paired(session, id, (&from, &present), form)
}

/// Returns the forbids of the contract `id` from the source modules `from`
/// to the forbidden modules `present`, each by its name and its selector's
/// text, as `form` reads them: of direct imports alone where no pair
/// overlaps, one from them all to them all; else one for each forbidden
/// module that a source does not overlap, from every source, avoiding the
/// forbidden module's files, so that a route that goes on through them is
/// no breach, as a layer's forbid avoids the layers above it (5.1), and
/// whose pairs that overlap are none of its own. A pair's breaches are
/// those of the forbid of its forbidden module from its source's files, so
/// each pair is what a forbid of its own would find, and the sources are
/// read once for every forbidden module.
///
/// # Errors
///
/// Why a selector is refused.
fn paired(
    session: &Session,
    id: &str,
    (from, present): (&[Named], &[Named]),
    form: &Forbidden,
) -> Result<Vec<Paired>, String> {
    let scope = form.scope;
    let forbids = if form.indirect {
        Forbids::Naming
    } else {
        Forbids::Reaching
    };
    let overlapping = from.iter().any(|source| {
        present
            .iter()
            .any(|target| overlap(&source.0, &target.0, scope))
    });
    let among = |names: &[&Named]| Among::of(names.iter().map(|(name, _)| (name.clone(), scope)));
    if form.indirect && !overlapping {
        let froms: Vec<&Named> = from.iter().collect();
        let tos: Vec<&Named> = present.iter().collect();
        let texts = |held: &[&Named]| {
            union(
                &held
                    .iter()
                    .map(|(_, text)| text.clone())
                    .collect::<Vec<_>>(),
            )
        };
        let (Some(subject), Some(to)) = (texts(&froms), texts(&tos)) else {
            return Ok(Vec::new());
        };
        let rule = forbid(session, id.to_owned(), (&subject, &to, None), forbids)?;
        return Ok(vec![Paired {
            rule,
            importer: Side::Among(among(&froms)),
            imported: Side::Among(among(&tos)),
            overlapping: None,
        }]);
    }
    let mut subject: Option<Selector> = None;
    for (_, text) in from {
        let one = selector(text)?;
        subject = Some(match subject {
            None => one,
            Some(held) => held.or(one),
        });
    }
    let Some(subject) = subject else {
        return Ok(Vec::new());
    };
    let sources = among(&from.iter().collect::<Vec<_>>());
    let mut rules = Vec::new();
    for target in present {
        if from
            .iter()
            .all(|source| overlap(&source.0, &target.0, scope))
        {
            continue;
        }
        let to = selector(&target.1)?;
        let rule = forbid_of(
            session,
            format!("{id}/{}", target.0),
            (subject.clone(), to.clone(), Some(to)),
            forbids,
        );
        rules.push(Paired {
            rule,
            importer: Side::Among(Arc::clone(&sources)),
            imported: Side::Among(among(&[target])),
            overlapping: Some(scope),
        });
    }
    Ok(rules)
}
