// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the grants of units are on a head: an entry of `publishes` with a `to` that no file of its `to` names a file of through, and a grant whose every pair one constraint forbids (13.12 and 13.13 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Atoms, Certainty, FileId, Followed, Graph, Point, Role, Selector, Set, Signs};
use rules::{Declaration, Form, Place, Universe, universe_set};

use crate::findings::Emptied;
use crate::local::folder_of;
use crate::resolve::{Found, Granted, Grants, Says};

/// A constraint as a grant is weighed against it: its id, the files of its
/// subject and of its second set within its universe, and its own grants,
/// each the files of its path and of its `to`.
struct Constraint<R: Role> {
    /// The rule's id.
    id: String,
    /// Where it is declared; none of a rule that the program declares.
    place: Option<Place>,
    /// The folder of the file that declares it, from the top: the top's,
    /// empty, for the root and for a rule that the program declares.
    folder: String,
    /// The files of its subject.
    subject: Set<R>,
    /// The files of its second set.
    to: Set<R>,
    /// Its grants.
    granted: Vec<(Set<R>, Set<R>)>,
}

/// Returns the findings of `grants`, the grants of the units of a head whose
/// rules are `rules`, each by its entry, each set and universe asked through
/// `head`, the head's atoms: `unused`, of an entry of `publishes` with a `to`
/// through which, in no unit, a file of its `to` names a file of its path; and
/// `overridden`, of an entry that, in every unit where it takes a pair out of
/// its rule, takes only pairs that one other rule forbids, a forbid whose sets
/// name no member (13.12, 13.13). Each set is read on the lenient reading, so
/// that a pair is forbidden where it surely is; and a pair is of two source
/// files.
#[must_use]
pub fn weighed<R: Role>(
    head: &Atoms<'_, R>,
    grants: &[Granted],
    rules: &[Declaration],
) -> Vec<Found> {
    if grants.is_empty() {
        return Vec::new();
    }
    let graph = head.graph();
    let every = Followed::up_to(Point::Mentioned);
    let signs = |followed| Signs {
        positive: Certainty::Certain,
        negative: Certainty::Possible,
        followed,
    };
    // A pattern that the grants and rules of many units share, as a glob
    // of `reads` that each unit reads alike, is found once.
    let read = |selector: &Selector, followed| head.set(selector, signs(followed), None).ok();
    let mut universes: Vec<(&Universe, Set<R>)> = Vec::new();
    let mut constraints: Vec<Constraint<R>> = Vec::new();
    let mut judged: BTreeMap<&str, Set<R>> = BTreeMap::new();
    for declared in rules {
        let universe = &declared.rule.universe;
        let within = if let Some((_, files)) = universes.iter().find(|(held, _)| *held == universe)
        {
            files.clone()
        } else {
            let files = universe_set(head, universe);
            universes.push((universe, files.clone()));
            files
        };
        constraints.extend(constraint(graph, declared, &read, &within));
        judged.insert(&declared.rule.id, within);
    }
    let mut found = Vec::new();
    let at = |grant: &Granted, says| Found {
        place: Place {
            file: grant.place.file.clone(),
            line: grant.line,
        },
        code: grant.rule.clone(),
        says,
        why: None,
        fix: None,
        alone: Emptied::Nothing,
    };
    for ((_, _, entry, _), granted) in by_entry(grants) {
        let weighed: Vec<(&Granted, Option<Sides<R>>)> = granted
            .iter()
            .map(|grant| (*grant, sides(graph, grant, &judged, (&read, &every))))
            .collect();
        let taking = weighed.iter().filter(|(_, sides)| {
            sides
                .as_ref()
                .is_some_and(|(from, to)| !from.is_empty() && !to.is_empty())
        });
        let mut told: Vec<Found> = Vec::new();
        if matches!(entry, Grants::PublishesTo(_))
            && !granted.iter().any(|grant| used(head, grant, &every))
        {
            let unused = |grant: &Granted| Says::Unused {
                path: grant.echoed.clone(),
                to: grant.to_echoed.clone().unwrap_or_default(),
            };
            told.extend(taking.map(|(grant, _)| at(grant, unused(grant))));
        }
        for (grant, (by, place)) in overridden(graph, &weighed, &constraints) {
            told.push(at(
                grant,
                Says::Overridden {
                    grant: entry.clone(),
                    echoed: grant.echoed.clone(),
                    to: grant.to_echoed.clone(),
                    by,
                    place,
                },
            ));
        }
        found.extend(once(
            told,
            granted.first().and_then(|grant| grant.template.as_ref()),
        ));
    }
    found
}

/// An entry by which grants are told: the file and the line of its
/// table, the entry and its place among its key's.
type EntryKey<'g> = (&'g str, u32, &'g Grants, usize);

/// Returns `grants` by their entries: by the file and the line of their
/// table, the entry and its place among its key's, so that a template's
/// entry is one across every `[[units]]` that applies it.
fn by_entry(grants: &[Granted]) -> BTreeMap<EntryKey<'_>, Vec<&Granted>> {
    let mut by_entry: BTreeMap<EntryKey<'_>, Vec<&Granted>> = BTreeMap::new();
    for grant in grants {
        let key = (
            grant.place.file.as_str(),
            grant.place.line,
            &grant.entry,
            grant.slot,
        );
        by_entry.entry(key).or_default().push(grant);
    }
    by_entry
}

/// Returns whether a rule declared in the folder `folder` stands above a
/// grant declared in `home`, or beside it: a constraint wins over a grant
/// of the same file or of a file beneath its folder, and one beneath the
/// grant's tightens its own subtree without overriding it (15.6 of
/// `docs/spec/rules.md`).
fn ancestral(folder: &str, home: &str) -> bool {
    folder.is_empty()
        || folder == home
        || home
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns `told`, the findings of one entry, one for each unit; or, of a
/// template's entry, whose findings are about the template, the first of
/// each word alone, with `template` as its code (14.7 of
/// `docs/spec/rules.md`).
fn once(told: Vec<Found>, template: Option<&String>) -> Vec<Found> {
    let Some(code) = template else {
        return told;
    };
    let mut kept: Vec<Found> = Vec::new();
    for found in told {
        let word = |found: &Found| std::mem::discriminant(&found.says);
        if !kept.iter().any(|held| word(held) == word(&found)) {
            kept.push(Found {
                code: code.clone(),
                ..found
            });
        }
    }
    kept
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
    let file = declared
        .place
        .as_ref()
        .map_or("", |place| place.file.as_str());
    Some(Constraint {
        id: rule.id.clone(),
        place: declared.place.clone(),
        folder: folder_of(file).to_owned(),
        subject: within(read(&subject.set, followed)?),
        to: within(read(to, followed)?),
        granted,
    })
}

/// Returns whether, through `grant`, a file of its `from` names a file of
/// its `to`, by an edge of an import statement up to `mentioned`, possible
/// or certain: whether a file of `from` is among the importers of the
/// files of `to`, walked from those files, which the entry's path names,
/// and not from `from`, every file of the units of its `to`; an external
/// package of the path is none of them (13.12 of `docs/spec/rules.md`).
fn used<R: Role>(atoms: &Atoms<'_, R>, grant: &Granted, every: &Followed) -> bool {
    let named = grant.from.clone().and(grant.to.clone().files().importers());
    let strict = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: every,
    };
    atoms
        .set(&named, strict, None)
        .is_ok_and(|set| set.files(atoms.graph()).next().is_some())
}

/// The rule that overrides a grant: its id, and where it is declared.
type Overriding = (String, Option<Place>);

/// The two sides of a grant on a graph: the files that may name, and the
/// files that they may name.
type Sides<R> = (Vec<FileId<R>>, Vec<FileId<R>>);

/// Returns the sides of `grant` on `graph`, read by `read` up to `every`,
/// each within the files that its own rule judges, `judged` by the rules'
/// ids; none where a side is no set.
fn sides<'f, R: Role>(
    graph: &Graph<'_, R>,
    grant: &Granted,
    judged: &BTreeMap<&str, Set<R>>,
    (read, every): (
        &impl Fn(&Selector, &'f Followed) -> Option<Set<R>>,
        &'f Followed,
    ),
) -> Option<Sides<R>> {
    let within = |set: Set<R>| match judged.get(grant.rule.as_str()) {
        Some(files) => set.into_files(graph).intersection(files.clone(), graph),
        None => set,
    };
    let from: Vec<FileId<R>> = within(read(&grant.from, every)?).files(graph).collect();
    let to: Vec<FileId<R>> = within(read(&grant.to, every)?).files(graph).collect();
    Some((from, to))
}

/// Returns each grant of `weighed`, the grants of one entry, one for each
/// unit, with its sides, that takes a pair out of its rule, with the id of
/// the rule that overrides it, the first by its id whatever the order of
/// `constraints`, where each such grant takes only pairs that one rule of
/// `constraints`, other than its own, forbids. None where one
/// such grant is not so overridden, or none takes a pair (13.13 of
/// `docs/spec/rules.md`).
fn overridden<'g, R: Role>(
    graph: &Graph<'_, R>,
    weighed: &[(&'g Granted, Option<Sides<R>>)],
    constraints: &[Constraint<R>],
) -> Vec<(&'g Granted, Overriding)> {
    let mut by = Vec::new();
    for (grant, sides) in weighed {
        let Some((from, to)) = sides else {
            return Vec::new();
        };
        if from.is_empty() || to.is_empty() {
            continue;
        }
        let holds = |set: &Set<R>, files: &[FileId<R>]| {
            files.iter().all(|file| set.holds_file(graph, *file))
        };
        let meets = |set: &Set<R>, files: &[FileId<R>]| {
            files.iter().any(|file| set.holds_file(graph, *file))
        };
        let home = folder_of(&grant.place.file);
        let covering = constraints.iter().filter(|constraint| {
            constraint.id != grant.rule
                && ancestral(&constraint.folder, home)
                && holds(&constraint.subject, from)
                && holds(&constraint.to, to)
                && constraint
                    .granted
                    .iter()
                    .all(|(path, by)| !meets(by, from) || !meets(path, to))
        });
        match covering.min_by(|one, other| one.id.cmp(&other.id)) {
            Some(covering) => by.push((*grant, (covering.id.clone(), covering.place.clone()))),
            None => return Vec::new(),
        }
    }
    by
}
