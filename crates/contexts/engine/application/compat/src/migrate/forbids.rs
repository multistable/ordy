// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `forbidden` contract and a `protected` one drafted as forbids, each judging what compat's reading of it judges (4.2 and 4.5 of `docs/spec/compat.md`).

use std::collections::BTreeMap;

use graph::Role;

use crate::contract::{Forbidden, Protected};
use crate::translate::overlap;

use super::Cause;
use super::drafts::{Drafted, Drafting, Form, Rule};
use super::sets::{Written, named, slug, together, union, written};

/// Drafts `form`: the sources grouped by the forbidden modules that they
/// do not overlap, as compat skips a pair that overlaps, one forbid for
/// each group, on reaching, or on naming where indirect imports are
/// allowed; a forbidden module that the graph does not hold is left, as it
/// forbids nothing.
pub(super) fn forbidden<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Forbidden,
    drafted: &mut Drafted,
) {
    let sources = named(drafting, &form.sources);
    let mut targets = Vec::new();
    for target in named(drafting, &form.targets) {
        if written(drafting, &target, form.scope).is_some() {
            targets.push(target);
        } else {
            drafted.leave(Cause::ForbidsNothing, &target, None);
        }
    }
    let mut groups: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
    for source in &sources {
        let left: Vec<String> = targets
            .iter()
            .filter(|target| !overlap(source, target, form.scope))
            .cloned()
            .collect();
        if !left.is_empty() {
            groups.entry(left).or_default().push(source.clone());
        }
    }
    let many = groups.len() > 1;
    for (at, (targets, sources)) in groups.iter().enumerate() {
        let from = together(drafting, sources, form.scope);
        let to = together(drafting, targets, form.scope);
        if from.is_empty() || to.is_empty() {
            continue;
        }
        let id = if many {
            format!("{}-{}", drafted.id, at + 1)
        } else {
            drafted.id.clone()
        };
        drafted.rules.push(Rule {
            id,
            form: Form::Forbid {
                from: from.texts,
                to: to.texts,
                avoiding: None,
                direct: form.indirect,
            },
            subject: from.paths,
            second: to.paths,
            home: None,
        });
    }
}

/// Drafts `form`: for each protected module, a forbid on naming from every
/// file of the root packages outside it and outside the allowed importers,
/// to it, as compat reads it.
pub(super) fn protected<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    form: &Protected,
    drafted: &mut Drafted,
) {
    let protected = named(drafting, &form.modules);
    let allowed = together(drafting, &named(drafting, &form.allowed), form.scope);
    let roots: Vec<String> = drafting
        .session
        .roots
        .iter()
        .flat_map(|root| drafting.places.folders(root))
        .collect();
    let tops: Vec<String> = roots.iter().map(|root| format!("//{root}")).collect();
    let many = protected.len() > 1;
    for module in &protected {
        let Some(to) = written(drafting, module, form.scope) else {
            drafted.leave(Cause::ForbidsNothing, module, None);
            continue;
        };
        let mut out = Written::default();
        out.extend(&to);
        out.extend(&allowed);
        let paths: Vec<String> = out.paths.iter().map(|path| format!("//{path}")).collect();
        let from = if paths.is_empty() {
            union(&tops)
        } else {
            format!("{} except {}", union(&tops), union(&paths))
        };
        let id = if many {
            format!("{}-{}", drafted.id, slug(module))
        } else {
            drafted.id.clone()
        };
        drafted.rules.push(Rule {
            id,
            form: Form::Forbid {
                from: vec![from],
                to: to.texts,
                avoiding: None,
                direct: true,
            },
            subject: roots.clone(),
            second: to.paths,
            home: None,
        });
    }
}
