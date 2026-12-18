// SPDX-License-Identifier: MIT OR Apache-2.0
//! An `acyclic_siblings` contract drafted: for each ancestor and each generation below it that compat judges, the packages and modules of that generation as open units, and one acyclic rule over them whose universe is the ancestor and whose set to avoid is the ancestor's files of no unit, so that a route through a package's own file joins no two of its children, as grimp's squashed children do not (4.6 of `docs/spec/compat.md`). The units are one match, a `*` for each part below the ancestor, where its units that hold a file of compat's walk are the generation's on the head, so that a package added later is a member as compat makes it one; else each unit of its own, and the ancestor is listed `expanded`, as is an ancestor that a pattern names, since each has rules of its own. A generation that no module stands in yet is listed, since a match that names nothing refuses the check.

use std::collections::BTreeSet;

use graph::Role;

use crate::contract::Siblings;
use crate::migrate::Cause;
use crate::migrate::sets::{Side, named, naming, spelled, union};
use crate::modules::Scope;

use super::{Drafted, Drafting, Form, Rule};

/// The key of the contract's ancestors.
const ANCESTORS: &str = "ancestors";

/// The key of the packages whose descendants it does not judge.
const SKIPPED: &str = "skip_descendants";

/// A generation of an ancestor's descendants.
struct Generation<'a> {
    /// The ancestor as the contract writes it.
    written: &'a str,
    /// The ancestor.
    ancestor: &'a str,
    /// Its folder.
    top: &'a str,
    /// How many levels below it.
    depth: usize,
    /// The path of each unit and the paths of its files.
    members: Vec<(String, Vec<String>)>,
}

/// Drafts `form`: for each ancestor, each generation from its children to
/// the depth below it, skipping the descendants of a package skipped.
pub(super) fn siblings<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    form: &Siblings,
    drafted: &mut Drafted,
) {
    naming(drafting, (SKIPPED, Side::Imported, &form.skipped), drafted);
    let skipped: BTreeSet<String> = named(drafting, &form.skipped).into_iter().collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for written in naming(
        drafting,
        (ANCESTORS, Side::Importing, &form.ancestors),
        drafted,
    ) {
        if written.is_wild() {
            drafted.leave(Cause::Expanded, (ANCESTORS, &written.0), None);
        }
        for ancestor in drafting.modules.expand(written) {
            let top = drafting.places.folders(&ancestor).into_iter().next();
            let Some(top) = top.filter(|_| seen.insert(ancestor.clone())) else {
                continue;
            };
            let mut parents = vec![ancestor.clone()];
            for depth in 1..=form.depth.saturating_add(1) {
                let children: Vec<String> = parents
                    .iter()
                    .flat_map(|parent| drafting.modules.children(parent))
                    .collect();
                if children.is_empty() {
                    let what = (ANCESTORS, written.0.as_str());
                    drafted.leave(Cause::EmptyGeneration, what, Some(&ancestor));
                    break;
                }
                let members = children.iter().filter_map(|child| {
                    let folder = drafting.places.folders(child).into_iter().next();
                    let path = folder.or_else(|| drafting.places.unit(child))?;
                    Some((path, drafting.places.paths(child, Scope::Package)))
                });
                let generation = Generation {
                    written: &written.0,
                    ancestor: &ancestor,
                    top: &top,
                    depth,
                    members: members.collect(),
                };
                rule(drafting, &generation, drafted);
                parents = children
                    .into_iter()
                    .filter(|child| !skipped.contains(child))
                    .collect();
            }
        }
    }
}

/// Drafts the acyclic rule over the members of `generation`.
fn rule<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    generation: &Generation<'_>,
    drafted: &mut Drafted,
) {
    let Generation { ancestor, top, .. } = *generation;
    let id = format!("{}-{}-{}", drafted.id, spelled(ancestor), generation.depth);
    let paths: BTreeSet<String> = generation
        .members
        .iter()
        .map(|(path, _)| path.clone())
        .collect();
    if paths.is_empty() {
        return;
    }
    let stars = vec!["*".to_owned(); generation.depth];
    let (avoiding, matched) = if drafting.places.matched(top, &stars) == paths {
        let units = (top.to_owned(), stars, paths.iter().cloned().collect());
        (String::new(), Some(drafting.matching(units, None)))
    } else {
        for path in &paths {
            drafting.units.entry(path.clone()).or_default();
        }
        let files: Vec<String> = generation
            .members
            .iter()
            .flat_map(|(_, files)| files.iter().map(|file| format!("//{file}")))
            .collect();
        let what = (ANCESTORS, generation.written);
        drafted.leave(Cause::Expanded, what, Some(ancestor));
        (format!("\"//{top}\" except {}", union(&files)), None)
    };
    let members: Vec<String> = paths.into_iter().collect();
    let form = Form::Acyclic {
        members: members.clone(),
        top: top.to_owned(),
        avoiding,
        matched,
    };
    drafted
        .rules
        .push(Rule::of(id, form, (members, Vec::new())));
}
