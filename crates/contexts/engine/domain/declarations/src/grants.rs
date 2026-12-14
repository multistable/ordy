// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the grants of units are on a head: an entry of `publishes` with a `to` that no file of its `to` names a file of through, and a grant whose every pair one constraint forbids (13.12 and 13.13 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Certainty, FileId, Followed, Graph, Point, Role, Selector, Set, Signs};
use rules::{Declaration, Form, Universe, universe_files};

use crate::resolve::{Found, Granted, Grants, Says};

/// A constraint as a grant is weighed against it: its id, the files of its
/// subject and of its second set within its universe, and its own grants,
/// each the files of its path and of its `to`.
struct Constraint<R: Role> {
    /// The rule's id.
    id: String,
    /// The files of its subject.
    subject: Set<R>,
    /// The files of its second set.
    to: Set<R>,
    /// Its grants.
    granted: Vec<(Set<R>, Set<R>)>,
}

/// Returns the findings of `grants`, the grants of the units of a head
/// `graph` whose rules are `rules`, each by its entry: `unused`, of an entry
/// of `publishes` with a `to` through which, in no unit, a file of its `to`
/// names a file of its path; and `overridden`, of an entry that, in every
/// unit where it takes a pair out of its rule, takes only pairs that one
/// other rule forbids, a forbid whose sets name no member (13.12, 13.13).
/// Each set is read on the lenient reading, so that a pair is forbidden
/// where it surely is; and a pair is of two source files.
#[must_use]
pub fn weighed<R: Role>(
    graph: &Graph<'_, R>,
    grants: &[Granted],
    rules: &[Declaration],
) -> Vec<Found> {
    if grants.is_empty() {
        return Vec::new();
    }
    let every = Followed::up_to(Point::Mentioned);
    let signs = |followed| Signs {
        positive: Certainty::Certain,
        negative: Certainty::Possible,
        followed,
    };
    let read = |selector: &Selector, followed| selector.set(graph, signs(followed), None).ok();
    let mut universes: Vec<(&Universe, Set<R>)> = Vec::new();
    let mut constraints: Vec<Constraint<R>> = Vec::new();
    let mut judged: BTreeMap<&str, Set<R>> = BTreeMap::new();
    for declared in rules {
        let universe = &declared.rule.universe;
        let within = if let Some((_, files)) = universes.iter().find(|(held, _)| *held == universe)
        {
            files.clone()
        } else {
            let files = Set::of_files(universe_files(graph, universe), []);
            universes.push((universe, files.clone()));
            files
        };
        constraints.extend(constraint(graph, declared, &read, &within));
        judged.insert(&declared.rule.id, within);
    }
    let mut by_entry: BTreeMap<(u32, &Grants), Vec<&Granted>> = BTreeMap::new();
    for grant in grants {
        by_entry
            .entry((grant.place.line, &grant.entry))
            .or_default()
            .push(grant);
    }
    let mut found = Vec::new();
    let at = |grant: &Granted, says| Found {
        place: grant.place.clone(),
        code: grant.rule.clone(),
        says,
        why: None,
        fix: None,
    };
    for ((_, entry), granted) in by_entry {
        if matches!(entry, Grants::PublishesTo(_))
            && !granted.iter().any(|grant| used(graph, grant, &every))
        {
            found.extend(
                granted
                    .iter()
                    .map(|grant| at(grant, Says::Unused(grant.echoed.clone()))),
            );
        }
        let weighing = (constraints.as_slice(), &judged);
        for (grant, by) in overridden(graph, &granted, weighing, &read, &every) {
            found.push(at(
                grant,
                Says::Overridden {
                    grant: entry.clone(),
                    echoed: grant.echoed.clone(),
                    by,
                },
            ));
        }
    }
    found
}

/// Returns `declared` as a constraint, read by `read` within the files of
/// its universe, `universe`: a forbid whose sets name no member; none for
/// another rule.
fn constraint<'f, R: Role>(
    graph: &Graph<'_, R>,
    declared: &'f Declaration,
    read: &impl Fn(&Selector, &'f Followed) -> Option<Set<R>>,
    universe: &Set<R>,
) -> Option<Constraint<R>> {
    let rule = &declared.rule;
    let Form::Forbid {
        subject,
        to,
        granted,
        ..
    } = &rule.form
    else {
        return None;
    };
    if subject.set.names_a_member() || to.names_a_member() {
        return None;
    }
    let within = |set: Set<R>| set.into_files(graph).intersection(universe.clone(), graph);
    let followed = &rule.followed;
    let granted = granted
        .iter()
        .map(|grant| Some((read(&grant.path, followed)?, read(&grant.to, followed)?)))
        .collect::<Option<_>>()?;
    Some(Constraint {
        id: rule.id.clone(),
        subject: within(read(&subject.set, followed)?),
        to: within(read(to, followed)?),
        granted,
    })
}

/// Returns whether, through `grant`, a file of its `from` names a file of
/// its `to`, by an edge of an import statement up to `mentioned`, possible
/// or certain.
fn used<R: Role>(graph: &Graph<'_, R>, grant: &Granted, every: &Followed) -> bool {
    let named = grant.to.clone().and(grant.from.clone().imports());
    let strict = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: every,
    };
    named
        .set(graph, strict, None)
        .is_ok_and(|set| set.files(graph).next().is_some())
}

/// Returns each grant of `granted`, the grants of one entry, one for each
/// unit, that takes a pair out of its rule, with the id of the rule that
/// overrides it, where each such grant takes only pairs that one rule of
/// the constraints, other than its own, forbids: its sides read within the
/// files that its own rule judges, `judged` by the rules' ids. None where
/// one such grant is not so overridden, or none takes a pair (13.13 of
/// `docs/spec/rules.md`).
fn overridden<'g, 'f, R: Role>(
    graph: &Graph<'_, R>,
    granted: &[&'g Granted],
    (constraints, judged): (&[Constraint<R>], &BTreeMap<&str, Set<R>>),
    read: &impl Fn(&Selector, &'f Followed) -> Option<Set<R>>,
    every: &'f Followed,
) -> Vec<(&'g Granted, String)> {
    let mut by = Vec::new();
    for grant in granted {
        let (Some(from), Some(to)) = (read(&grant.from, every), read(&grant.to, every)) else {
            return Vec::new();
        };
        let within = |set: Set<R>| match judged.get(grant.rule.as_str()) {
            Some(files) => set.into_files(graph).intersection(files.clone(), graph),
            None => set,
        };
        let from: Vec<FileId<R>> = within(from).files(graph).collect();
        let to: Vec<FileId<R>> = within(to).files(graph).collect();
        if from.is_empty() || to.is_empty() {
            continue;
        }
        let holds = |set: &Set<R>, files: &[FileId<R>]| {
            files.iter().all(|file| set.holds_file(graph, *file))
        };
        let meets = |set: &Set<R>, files: &[FileId<R>]| {
            files.iter().any(|file| set.holds_file(graph, *file))
        };
        let covering = constraints.iter().find(|constraint| {
            constraint.id != grant.rule
                && holds(&constraint.subject, &from)
                && holds(&constraint.to, &to)
                && constraint
                    .granted
                    .iter()
                    .all(|(path, by)| !meets(by, &from) || !meets(path, &to))
        });
        match covering {
            Some(covering) => by.push((*grant, covering.id.clone())),
            None => return Vec::new(),
        }
    }
    by
}
