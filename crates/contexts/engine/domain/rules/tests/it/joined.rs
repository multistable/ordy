// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether an import that a change adds joins the two members of an acyclic rule's breach, read from the head, the base and the rule alone, as the reference against which the engine's leads are held (4.6 of `docs/spec/check.md`; 1.3 and 7.8 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Alignment, Certainty, Edge, FileId, Graph, Head, Role, Set, Signs, View};
use ordy_rules::{Breach, Grain, Identity, Rule, Universe, universe_files};

/// Returns the view of `graph` on which `rule` is read at `certainty`:
/// the edges that it follows, between the files of its universe (1.10).
fn view<'g, R: Role>(graph: &Graph<'g, R>, rule: &Rule, certainty: Certainty) -> View<'g, R> {
    let view = graph.view(certainty, &rule.followed);
    match &rule.universe {
        Universe::Sources => view.sources(),
        Universe::WithTests => view,
        Universe::Named(_) => {
            let files = Set::of_files(universe_files(graph, &rule.universe), []);
            view.within(&files)
        }
    }
}

/// Returns the members of `rule` on `head` on the reading that finds a
/// breach of `certainty`, each by its name with its files (1.3, 5.1).
fn members(
    head: &Graph<'_, Head>,
    rule: &Rule,
    certainty: Certainty,
) -> BTreeMap<String, Vec<FileId<Head>>> {
    let (positive, negative) = match certainty {
        Certainty::Certain => (Certainty::Certain, Certainty::Possible),
        Certainty::Possible => (Certainty::Possible, Certainty::Certain),
    };
    let signs = Signs {
        positive,
        negative,
        followed: &rule.followed,
    };
    let subject = rule.form.subject();
    let set = match &rule.universe {
        Universe::WithTests => subject.set.set(head, signs, None),
        Universe::Sources | Universe::Named(_) => {
            let files = Set::of_files(universe_files(head, &rule.universe), []);
            subject.set.set_within(head, signs, None, &files)
        }
    };
    let Ok(set) = set.map(|set| set.into_files(head)) else {
        return BTreeMap::new();
    };
    let mut members: BTreeMap<String, Vec<FileId<Head>>> = BTreeMap::new();
    let name = |path: Option<&str>| path.unwrap_or_default().to_owned();
    match subject.grain {
        Grain::Files => {
            for file in set.files(head) {
                members.insert(name(head.path(file)), vec![file]);
            }
        }
        Grain::Units if subject.set.names_units() => {
            let named = subject.set.set(head, signs, None);
            for unit in named.iter().flat_map(|named| named.units(head)) {
                let files = head
                    .unit_files(unit)
                    .filter(|file| set.holds_file(head, *file));
                let files: Vec<FileId<Head>> = files.collect();
                if !files.is_empty() {
                    members.insert(name(head.unit_name(unit)), files);
                }
            }
        }
        Grain::Units => {
            for file in set.files(head) {
                for unit in head.units_of(file) {
                    let entry = members.entry(name(head.unit_name(unit)));
                    entry.or_default().push(file);
                }
            }
        }
    }
    members
}

/// Returns whether no graph of the base that `aligned` pairs with the head
/// holds `edge`, of the head, on the reading of `rule` at `certainty`: an
/// edge between the files paired with its two that the rule follows there
/// (7.8).
fn added(
    aligned: &[Alignment<'_, '_>],
    rule: &Rule,
    certainty: Certainty,
    edge: Edge<Head>,
) -> bool {
    aligned.iter().all(|aligned| {
        let (Some(from), Some(to)) = (aligned.base_file(edge.from), aligned.base_file(edge.to))
        else {
            return true;
        };
        let base = aligned.base();
        !view(&base, rule, certainty)
            .edges_from(from)
            .any(|held| held.to == to)
    })
}

/// Returns whether `breach`, of the acyclic rule `rule` on `head`, has two
/// members that an import that the change adds against every graph of the
/// base of `aligned` joins, from a file of one to a file of the other, on
/// the reading that finds it (4.6 of `docs/spec/check.md`).
pub(crate) fn joined(
    head: &Graph<'_, Head>,
    aligned: &[Alignment<'_, '_>],
    rule: &Rule,
    breach: &Breach<Head>,
) -> bool {
    let Identity::Acyclic { first, second, .. } = &breach.identity else {
        return false;
    };
    let certainty = breach.certainty;
    let members = members(head, rule, certainty);
    let files = |name: &str| members.get(name).map_or(&[][..], Vec::as_slice);
    let (one, other) = (files(first.name()), files(second.name()));
    let on = view(head, rule, certainty);
    let joins = |from: &[FileId<Head>], to: &[FileId<Head>]| {
        from.iter().any(|file| {
            on.edges_from(*file)
                .any(|edge| to.contains(&edge.to) && added(aligned, rule, certainty, edge))
        })
    };
    joins(one, other) || joins(other, one)
}
