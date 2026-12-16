// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with `direct = true`, judged by one edge of an import statement: by the edges into its second set, where one set serves every member, so that a subject of many members costs what its second set's importers cost; and by the missing imports by which its members' files write a missing name of the second set (1.13, 1.14, 1.37 and 3.1 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{
    Certainty, Cut, Edge, External, ExternalId, FileId, Followed, Hop, IMPORT_STATEMENT, MissingAt,
    Point, Role, Set, View,
};

use super::Reading;
use super::asked::Asked;
use super::plan::{Ask, Target};
use crate::breach::{Forbidden, Identity, Member, Proof};
use crate::rule::Rule;
use crate::verdict::Found;

/// Returns what `reading` finds of `rule`, a forbid with `direct = true`,
/// as `ask` says that it asks: each member and file of its second set that
/// a file of the member names by an edge of an import statement up to the
/// rule's point, on the graph of the reading's positive places within the
/// rule's universe, proved by the edge from the first of the member's files
/// that names it, the edge that comes first where several do; no edge that
/// `cut` holds names anything (1.35). Of one second set, it walks the edges
/// from its smaller side: those leaving the members' files where they are
/// fewer than the files named, else those entering the files named, so that
/// the closures of a match of units walk each edge at most twice in all.
pub(super) fn found<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    reading: Reading,
    ask: &Ask<R>,
    cut: &Cut<R>,
) -> Found<R> {
    let followed = Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT]);
    let view = asked
        .view(ask.universe, reading.positive(), &followed)
        .without(cut);
    let granted = Granted::of(asked, ask);
    let mut named: BTreeMap<(usize, FileId<R>), Edge<R>> = BTreeMap::new();
    let mut keep = |member: usize, edge: Edge<R>| {
        if granted.lets(&edge) {
            return;
        }
        let first = named.entry((member, edge.to)).or_insert(edge);
        if order(&edge) < order(first) {
            *first = edge;
        }
    };
    let graph = asked.graph();
    if let (true, Target::Static(set)) = (ask.by_set, &ask.target) {
        return by_set(asked, rule, (&view, &granted), ask.subject.0, *set);
    }
    match &ask.target {
        Target::Static(set) => statically(asked, &view, ask, *set, &mut keep),
        Target::PerMember(sets) => {
            for ((at, held), set) in ask.members.iter().enumerate().zip(sets) {
                for file in &held.files {
                    for edge in view.edges_from(*file) {
                        if set.holds_file(graph, edge.to) {
                            keep(at, edge);
                        }
                    }
                }
            }
        }
        Target::Members => {}
    }
    let files = named.into_iter().filter_map(|((member, file), edge)| {
        let held = ask.members.get(member)?;
        let identity = Identity::Forbid {
            rule: rule.id.clone(),
            member: held.member.clone(),
            reached: Forbidden::File(graph.path(file)?.to_owned()),
        };
        Some((identity, Proof::Hop(Hop::File(edge))))
    });
    let packages =
        packages(asked, &view, ask)
            .into_iter()
            .filter_map(|((member, package), edge)| {
                let held = ask.members.get(member)?;
                let identity = Identity::Forbid {
                    rule: rule.id.clone(),
                    member: held.member.clone(),
                    reached: Forbidden::Package(graph.external_name(package)?.to_owned()),
                };
                Some((identity, Proof::Hop(Hop::External(edge))))
            });
    files
        .chain(packages)
        .chain(missing(asked, (rule, cut), reading, ask))
        .collect()
}

/// Keeps, by `keep`, each edge of `view` from a file of a member of `ask`
/// to a file of the second set numbered `set`, for the member that holds
/// the file: walked from the smaller side, the edges leaving the members'
/// files where they are fewer than the files of the set, else the edges
/// entering those.
fn statically<R: Role>(
    asked: &Asked<'_, R>,
    view: &View<'_, R>,
    ask: &Ask<R>,
    set: usize,
    keep: &mut impl FnMut(usize, Edge<R>),
) {
    let graph = asked.graph();
    let mut owner = vec![usize::MAX; graph.files().len()];
    for (at, held) in ask.members.iter().enumerate() {
        for file in &held.files {
            if let Some(slot) = owner.get_mut(place(*file)) {
                *slot = at;
            }
        }
    }
    let second = asked.get(set);
    let to: Vec<FileId<R>> = second.map_or_else(Vec::new, |set| set.files(graph).collect());
    let members: usize = ask.members.iter().map(|held| held.files.len()).sum();
    if members < to.len() {
        // Fewer member files than files named: walk the edges that
        // leave the members, each file for the member that the
        // walk back would credit it to.
        for (at, held) in ask.members.iter().enumerate() {
            for file in &held.files {
                if owner.get(place(*file)) != Some(&at) {
                    continue;
                }
                for edge in view.edges_from(*file) {
                    if second.is_some_and(|set| set.holds_file(graph, edge.to)) {
                        keep(at, edge);
                    }
                }
            }
        }
    } else {
        for file in to {
            for edge in view.edges_to(file) {
                if let Some(member) = owner.get(place(edge.from)).filter(|at| **at != usize::MAX) {
                    keep(*member, edge);
                }
            }
        }
    }
}

/// Returns the breaches of `rule`, a forbid with `direct = true` at the
/// grain of files whose second set, numbered `second`, holds files alone:
/// each file of the subject's set, numbered `subject`, and file of the
/// second set that it names by an edge of `view`, proved by the edge that
/// comes first where several do, walked from the smaller of the two sets,
/// so that no member is held that names nothing of it.
fn by_set<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    (view, granted): (&View<'_, R>, &Granted<'_, '_, R>),
    subject: usize,
    second: usize,
) -> Found<R> {
    let graph = asked.graph();
    let (Some(members), Some(to)) = (asked.get(subject), asked.get(second)) else {
        return Found::new();
    };
    let mut named: BTreeMap<(FileId<R>, FileId<R>), Edge<R>> = BTreeMap::new();
    let mut keep = |edge: Edge<R>| {
        if granted.lets(&edge) {
            return;
        }
        let first = named.entry((edge.from, edge.to)).or_insert(edge);
        if order(&edge) < order(first) {
            *first = edge;
        }
    };
    if members.file_count(graph) < to.file_count(graph) {
        for file in members.files(graph) {
            for edge in view.edges_from(file) {
                if to.holds_file(graph, edge.to) {
                    keep(edge);
                }
            }
        }
    } else {
        for file in to.files(graph) {
            for edge in view.edges_to(file) {
                if members.holds_file(graph, edge.from) {
                    keep(edge);
                }
            }
        }
    }
    named
        .into_iter()
        .filter_map(|((member, file), edge)| {
            let identity = Identity::Forbid {
                rule: rule.id.clone(),
                member: Member::File(graph.path(member)?.to_owned()),
                reached: Forbidden::File(graph.path(file)?.to_owned()),
            };
            Some((identity, Proof::Hop(Hop::File(edge))))
        })
        .collect()
}

/// Returns the breaches of `rule`, as `ask` asks it, of missing names: each
/// member and missing name of its second set that a file of the member
/// writes up to the rule's point, by a missing import that `reading` reads
/// at a positive place, proved by the missing import that [`written`]
/// gives (1.37), and none of a missing import that `cut` holds.
fn missing<R: Role>(
    asked: &Asked<'_, R>,
    (rule, cut): (&Rule, &Cut<R>),
    reading: Reading,
    ask: &Ask<R>,
) -> Vec<(Identity, Proof<R>)> {
    let written = written(asked, (ask, cut), rule.followed.point(), reading.positive());
    written
        .into_iter()
        .filter_map(|((member, name), at)| {
            let held = ask.members.get(member)?;
            let identity = Identity::Forbid {
                rule: rule.id.clone(),
                member: held.member.clone(),
                reached: Forbidden::Missing(name.to_owned()),
            };
            Some((identity, Proof::Hop(Hop::Missing(at))))
        })
        .collect()
}

/// Returns, for each member of `ask` and each missing name of its second
/// set that a file of it writes at a hop word that `point` includes, by a
/// missing import that the graph of `certainty` holds, the missing import
/// by which it writes it: a certain one first, then, of the member's
/// files, the first by its path, and of its missing imports of the name
/// the first by its hop word (1.37), and none that `cut` holds by its file
/// and its name; nothing is asked where no second set holds one.
fn written<'bytes, R: Role>(
    asked: &Asked<'bytes, R>,
    (ask, cut): (&Ask<R>, &Cut<R>),
    point: Point,
    certainty: Certainty,
) -> BTreeMap<(usize, &'bytes str), MissingAt<R>> {
    let graph = asked.graph();
    let names =
        |set: &graph::Set<R>| -> BTreeSet<String> { set.missing().map(str::to_owned).collect() };
    let wanted: Vec<BTreeSet<String>> = match &ask.target {
        Target::Static(set) => {
            let one = asked.get(*set).map_or_else(BTreeSet::new, names);
            if one.is_empty() {
                return BTreeMap::new();
            }
            vec![one; ask.members.len()]
        }
        Target::PerMember(sets) => sets.iter().map(names).collect(),
        Target::Members => Vec::new(),
    };
    let mut written: BTreeMap<(usize, &'bytes str), MissingAt<R>> = BTreeMap::new();
    for ((at, held), wanted) in ask.members.iter().enumerate().zip(&wanted) {
        if wanted.is_empty() {
            continue;
        }
        for file in &held.files {
            for import in graph.writing_from(*file) {
                let Some(name) = graph.written(import) else {
                    continue;
                };
                let held = import.certainty <= certainty && !cut.cuts_missing(*file, name);
                if held && point.includes(import.loads) && wanted.contains(name) {
                    let first = written.entry((at, name)).or_insert(import);
                    let order = |at: &MissingAt<R>| (at.certainty, at.from, at.loads);
                    if order(&import) < order(first) {
                        *first = import;
                    }
                }
            }
        }
    }
    written
}

/// Returns, for each member of `ask` and each external package of its
/// second set that a file of it names on `view`, the edge by which it names
/// it: of the member's files, the first by its path, and of its edges into
/// the package the first by its hop word (1.30; 2.26 and 3.11 of
/// `docs/spec/graph.md`). Nothing is asked where no second set holds a
/// package.
fn packages<R: Role>(
    asked: &Asked<'_, R>,
    view: &View<'_, R>,
    ask: &Ask<R>,
) -> BTreeMap<(usize, ExternalId<R>), External<R>> {
    let wanted: Vec<BTreeSet<ExternalId<R>>> = match &ask.target {
        Target::Static(set) => {
            let one: BTreeSet<ExternalId<R>> = asked
                .get(*set)
                .map_or_else(BTreeSet::new, |set| set.externals().collect());
            if one.is_empty() {
                return BTreeMap::new();
            }
            vec![one; ask.members.len()]
        }
        Target::PerMember(sets) => sets.iter().map(|set| set.externals().collect()).collect(),
        Target::Members => Vec::new(),
    };
    let mut named: BTreeMap<(usize, ExternalId<R>), External<R>> = BTreeMap::new();
    for ((at, held), wanted) in ask.members.iter().enumerate().zip(&wanted) {
        if wanted.is_empty() {
            continue;
        }
        for file in &held.files {
            for edge in view.externals_from(*file) {
                if wanted.contains(&edge.package) {
                    let first = named.entry((at, edge.package)).or_insert(edge);
                    if (edge.from, edge.loads) < (first.from, first.loads) {
                        *first = edge;
                    }
                }
            }
        }
    }
    named
}

/// What the grants of a forbid with `direct = true` let through, each the
/// sets of its path and of its `to` (13.5 of `docs/spec/rules.md`).
pub(super) struct Granted<'a, 'bytes, R: Role> {
    /// What is asked of the graph.
    asked: &'a Asked<'bytes, R>,
    /// Each grant's sets: of its path, and of its `to`.
    sets: Vec<(&'a Set<R>, &'a Set<R>)>,
}

impl<'a, 'bytes, R: Role> Granted<'a, 'bytes, R> {
    /// Returns the grants of `ask`, each by its sets as `asked` holds them.
    pub(super) fn of(asked: &'a Asked<'bytes, R>, ask: &Ask<R>) -> Self {
        let sets = ask.granted.iter();
        let sets = sets.filter_map(|(path, to)| Some((asked.get(*path)?, asked.get(*to)?)));
        Self {
            asked,
            sets: sets.collect(),
        }
    }

    /// Returns whether a grant lets `edge` through: one whose path holds
    /// the file that it goes to, and whose `to` the file that it leaves.
    pub(super) fn lets(&self, edge: &Edge<R>) -> bool {
        let graph = self.asked.graph();
        self.sets
            .iter()
            .any(|(path, to)| path.holds_file(graph, edge.to) && to.holds_file(graph, edge.from))
    }
}

/// Returns what orders the edges of one member to one file: the file that
/// it goes from, by its path, then its hop word, then a certain edge before
/// a possible one, then its mechanism (3.1 of `docs/spec/rules.md`, 3.11 of
/// `docs/spec/graph.md`).
fn order<R: Role>(edge: &Edge<R>) -> impl Ord + use<R> {
    (edge.from, edge.loads, edge.certainty, edge.mechanism)
}

/// Returns the place of `file` in its graph's list of files.
fn place<R: Role>(file: FileId<R>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}
