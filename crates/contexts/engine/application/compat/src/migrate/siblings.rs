// SPDX-License-Identifier: MIT OR Apache-2.0
//! An `acyclic_siblings` contract drafted: for each ancestor and each generation below it that compat judges, the packages and modules of that generation as open units, and one acyclic rule over them whose universe is the ancestor and whose set to avoid is the ancestor's files of no unit, so that a route through a package's own file joins no two of its children, as grimp's squashed children do not (4.6 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::Role;

use crate::contract::Siblings;
use crate::modules::Scope;

use super::drafts::{Drafted, Drafting, Form, Rule};
use super::sets::{named, slug, union};

/// Returns the path of the unit of the module `name`: its folder, or its
/// file without `.py`; none where it has neither.
fn unit_path<R: Role>(drafting: &Drafting<'_, '_, '_, R>, name: &str) -> Option<String> {
    if let Some(folder) = drafting.places.folders(name).into_iter().next() {
        return Some(folder);
    }
    drafting
        .places
        .paths(name, Scope::Module)
        .into_iter()
        .find_map(|path| path.strip_suffix(".py").map(str::to_owned))
}

/// Drafts `form`: for each ancestor, each generation from its children to
/// the depth below it, skipping the descendants of a package skipped, with
/// two members or more.
pub(super) fn siblings<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    form: &Siblings,
    drafted: &mut Drafted,
) {
    let skipped: BTreeSet<String> = named(drafting, &form.skipped).into_iter().collect();
    for ancestor in named(drafting, &form.ancestors) {
        let Some(top) = drafting.places.folders(&ancestor).into_iter().next() else {
            continue;
        };
        let mut parents = vec![ancestor.clone()];
        for generation in 1..=form.depth.saturating_add(1) {
            let children: Vec<String> = parents
                .iter()
                .flat_map(|parent| drafting.modules.children(parent))
                .collect();
            if children.is_empty() {
                break;
            }
            let members: Vec<(String, Vec<String>)> = children
                .iter()
                .filter_map(|child| {
                    let path = unit_path(drafting, child)?;
                    let files = drafting.places.paths(child, Scope::Package);
                    Some((path, files))
                })
                .collect();
            if members.len() >= 2 {
                rule(drafting, (&ancestor, &top, generation), &members, drafted);
            }
            parents = children
                .into_iter()
                .filter(|child| !skipped.contains(child))
                .collect();
        }
    }
}

/// Drafts the acyclic rule of the generation `generation` of `ancestor`,
/// whose folder is `top`, over `members`, each a unit's path and the paths
/// of its files.
fn rule<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    (ancestor, top, generation): (&str, &str, usize),
    members: &[(String, Vec<String>)],
    drafted: &mut Drafted,
) {
    for (path, _) in members {
        drafting.units.entry(path.clone()).or_default();
    }
    let files: Vec<String> = members
        .iter()
        .flat_map(|(_, files)| files.iter().map(|file| format!("//{file}")))
        .collect();
    let universe = format!("\"//{top}\" intersect ({})", drafting.places.universe());
    let avoiding = format!("\"//{top}\" except {}", union(&files));
    drafted.rules.push(Rule {
        id: format!("{}-{}-{generation}", drafted.id, slug(ancestor)),
        form: Form::Acyclic {
            members: members.iter().map(|(path, _)| path.clone()).collect(),
            universe,
            avoiding,
        },
        subject: members.iter().map(|(path, _)| path.clone()).collect(),
        second: Vec::new(),
        home: None,
    });
}
