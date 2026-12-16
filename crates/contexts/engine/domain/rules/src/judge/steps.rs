// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which of the imports that an exception masks its rule could find: each that is a breach of the rule, or a step of one, on its view with no cut, read strictly, so that an exception that masks none of them changes nothing that the rule finds (16.7 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{Components, FileId, Followed, Graph, IMPORT_STATEMENT, Node, Point, Role, Set, View};

use super::asked::{Asked, Held};
use super::naming::Granted;
use super::plan::{Ask, Target, ask};
use super::reading::Reading;
use crate::rule::{Forbids, Form, Grain, Rule};

/// Imports of a graph: each from a file to a file or an external package,
/// by its two ends, and each missing import by its file and the missing
/// name that it writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imports<R: Role> {
    /// The imports between a file and a file or an external package.
    pub edges: BTreeSet<(FileId<R>, Node<R>)>,
    /// The missing imports.
    pub missing: BTreeSet<(FileId<R>, String)>,
}

impl<R: Role> Default for Imports<R> {
    fn default() -> Self {
        Self {
            edges: BTreeSet::new(),
            missing: BTreeSet::new(),
        }
    }
}

impl<R: Role> Imports<R> {
    /// Returns whether it holds no import.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.missing.is_empty()
    }

    /// Returns how many imports it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.edges.len().saturating_add(self.missing.len())
    }

    /// Adds each import of `other`.
    pub fn extend(&mut self, other: Self) {
        self.edges.extend(other.edges);
        self.missing.extend(other.missing);
    }
}

/// Returns the imports of `imports`, imports of `graph`, that are breaches
/// of `rule`, or steps of one, on its view with no cut, read strictly: of
/// a forbid with `direct = true`, each from a file of a member to its
/// second set that no grant lets through; of another forbid, each that a
/// route from a member to its second set can take; of an acyclic rule,
/// each that a route from one member to another that reaches it back can
/// take; each route taking no step in the rule's set to avoid (1.13, 1.32,
/// 1.35 and 1.37). None of a rule whose sets name the member in hand where
/// none is.
#[must_use]
pub fn steps<R: Role>(graph: &Graph<'_, R>, rule: &Rule, imports: &Imports<R>) -> Imports<R> {
    Stepping::new(graph).steps(rule, imports)
}

/// What is asked of one graph to tell, of the exceptions of each of many
/// rules, which imports are breaches or steps of one, each set asked once
/// for them all, as [`steps`] tells it of one rule.
pub struct Stepping<'bytes, R: Role> {
    /// What is asked of the graph.
    asked: Asked<'bytes, R>,
}

impl<'bytes, R: Role> Stepping<'bytes, R> {
    /// Returns what is asked of `graph`, nothing yet.
    #[must_use]
    pub const fn new(graph: &Graph<'bytes, R>) -> Self {
        Self {
            asked: Asked::new(graph),
        }
    }

    /// Returns the imports of `imports` that are breaches of `rule`, or
    /// steps of one, as [`steps`] says.
    pub fn steps(&mut self, rule: &Rule, imports: &Imports<R>) -> Imports<R> {
        stepped(&mut self.asked, rule, imports)
    }
}

/// Returns what [`steps`] returns, each set asked of `asked`.
fn stepped<R: Role>(asked: &mut Asked<'_, R>, rule: &Rule, imports: &Imports<R>) -> Imports<R> {
    let graph = *asked.graph();
    let reading = Reading::Strict;
    let Ok(ask) = ask(asked, rule, 0, reading) else {
        return Imports::default();
    };
    let (avoiding, naming) = match &rule.form {
        Form::Forbid {
            avoiding, forbids, ..
        } => (avoiding.as_ref(), *forbids == Forbids::Naming),
        Form::Acyclic { avoiding, .. } => (avoiding.as_ref(), false),
    };
    let avoided = match avoiding {
        Some(selector) => {
            let flipped = reading.flipped();
            match asked.set(selector, ask.universe, flipped, &rule.followed) {
                Ok(at) => asked.get(at).cloned(),
                Err(_) => return Imports::default(),
            }
        }
        None => None,
    };
    let followed = if naming {
        Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT])
    } else {
        rule.followed.clone()
    };
    let view = asked.view(ask.universe, reading.positive(), &followed);
    let walks = Walks {
        view: &view,
        avoided: avoided.as_ref(),
        owners: owners(&ask.members),
        files: graph.files().len(),
    };
    let asked = &*asked;
    match &rule.form {
        Form::Forbid { .. } if naming => {
            named(asked, &ask, (&walks, rule.followed.point()), imports)
        }
        Form::Forbid { .. } => Imports {
            edges: imports
                .edges
                .iter()
                .filter(|edge| reached(asked, &ask, &walks, **edge))
                .copied()
                .collect(),
            missing: BTreeSet::new(),
        },
        Form::Acyclic { .. } => {
            let grain = rule.form.subject().grain;
            let edges = imports.edges.iter().filter_map(|(from, to)| match to {
                Node::File(to) => Some((*from, *to)),
                Node::External(_) => None,
            });
            let edges: Vec<(FileId<R>, FileId<R>)> = edges.collect();
            let stepped: Vec<(FileId<R>, FileId<R>)> = if grain == Grain::Files && avoided.is_none()
            {
                let components = view.components();
                let stepped = edges
                    .iter()
                    .filter(|edge| tangled(&walks, &components, **edge));
                stepped.copied().collect()
            } else {
                mutual(&ask.members, &walks, &edges)
            };
            Imports {
                edges: stepped
                    .into_iter()
                    .map(|(from, to)| (from, Node::File(to)))
                    .collect(),
                missing: BTreeSet::new(),
            }
        }
    }
}

/// Which way a walk goes along the edges.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// From a file to what it imports.
    Forward,
    /// From a file to what imports it.
    Back,
}

/// What the walks of one rule read: its view, its set to avoid, where it
/// has one, and the members that hold each file, by their places.
struct Walks<'v, 'bytes, R: Role> {
    /// The view, with no cut.
    view: &'v View<'bytes, R>,
    /// The set to avoid.
    avoided: Option<&'v Set<R>>,
    /// The places of the members that hold each file, by the file's place.
    owners: BTreeMap<FileId<R>, Vec<usize>>,
    /// How many files the graph holds.
    files: usize,
}

impl<R: Role> Walks<'_, '_, R> {
    /// Returns whether a route may take a step through `file`: one outside
    /// the set to avoid (1.32).
    fn passes(&self, file: FileId<R>) -> bool {
        let graph = self.view.graph();
        self.avoided.is_none_or(|set| !set.holds_file(&graph, file))
    }

    /// Returns the places of the members that hold `file`.
    fn owners(&self, file: FileId<R>) -> &[usize] {
        self.owners.get(&file).map_or(&[][..], Vec::as_slice)
    }

    /// Walks from `start` along the edges the way `way` says, by routes that take no step in the set to avoid, and
    /// returns whether `found` holds of a node that they reach, `start`
    /// aside; the walk stops at the first.
    fn finds(&self, start: FileId<R>, way: Way, mut found: impl FnMut(Node<R>) -> bool) -> bool {
        let mut seen = vec![false; self.files];
        if let Some(seen) = seen.get_mut(place(start)) {
            *seen = true;
        }
        let mut next: VecDeque<FileId<R>> = VecDeque::from([start]);
        while let Some(file) = next.pop_front() {
            if file != start && !self.passes(file) {
                continue;
            }
            if way == Way::Forward
                && self
                    .view
                    .externals_from(file)
                    .any(|external| found(Node::External(external.package)))
            {
                return true;
            }
            let mut step = |step: FileId<R>| {
                let seen = seen.get_mut(place(step));
                if seen.is_some_and(|seen| !std::mem::replace(seen, true)) {
                    if found(Node::File(step)) {
                        return true;
                    }
                    next.push_back(step);
                }
                false
            };
            let stepped = if way == Way::Forward {
                self.view.edges_from(file).any(|edge| step(edge.to))
            } else {
                self.view.edges_to(file).any(|edge| step(edge.from))
            };
            if stepped {
                return true;
            }
        }
        false
    }

    /// Returns the places of the members that `file` reaches, or that reach
    /// it, the way `way` says, by routes that take no step
    /// in the set to avoid: of a file that a route may take no step
    /// through, those that hold it alone.
    fn members(&self, file: FileId<R>, way: Way) -> BTreeSet<usize> {
        let mut members: BTreeSet<usize> = self.owners(file).iter().copied().collect();
        if self.passes(file) {
            self.finds(file, way, |node| {
                if let Node::File(file) = node {
                    members.extend(self.owners(file));
                }
                false
            });
        }
        members
    }
}

/// Returns the place of `file` among its graph's files.
fn place<R: Role>(file: FileId<R>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}

/// Returns the places of the members that hold each file, as `members` hold
/// them.
fn owners<R: Role>(members: &[Held<R>]) -> BTreeMap<FileId<R>, Vec<usize>> {
    let mut owners: BTreeMap<FileId<R>, Vec<usize>> = BTreeMap::new();
    for (at, held) in members.iter().enumerate() {
        for file in &held.files {
            owners.entry(*file).or_default().push(at);
        }
    }
    owners
}

/// Returns the second set of the member at `member` of `ask`: one for
/// every member, or its own; none of an acyclic rule.
fn second<'a, R: Role>(
    asked: &'a Asked<'_, R>,
    ask: &'a Ask<R>,
    member: usize,
) -> Option<&'a Set<R>> {
    match &ask.target {
        Target::Static(at) => asked.get(*at),
        Target::PerMember(sets) => sets.get(member),
        Target::Members => None,
    }
}

/// Returns whether `set` holds `node`, a file or an external package of
/// `graph`.
fn holds<R: Role>(graph: &Graph<'_, R>, set: &Set<R>, node: Node<R>) -> bool {
    match node {
        Node::File(file) => set.holds_file(graph, file),
        Node::External(package) => set.externals().any(|held| held == package),
    }
}

/// Returns the imports of `imports` that are breaches of the forbid with
/// `direct = true` of `ask`: each from a file of a member to its second
/// set, by an edge that no grant lets through, or a missing import of a
/// name of it (1.13, 1.37, 13.5).
fn named<R: Role>(
    asked: &Asked<'_, R>,
    ask: &Ask<R>,
    (walks, point): (&Walks<'_, '_, R>, Point),
    imports: &Imports<R>,
) -> Imports<R> {
    let graph = asked.graph();
    let granted = Granted::of(asked, ask);
    let to_member = |from: FileId<R>, holds: &dyn Fn(&Set<R>) -> bool| {
        let members = walks.owners(from).iter();
        members
            .filter_map(|member| second(asked, ask, *member))
            .any(holds)
    };
    let edges = imports.edges.iter().filter(|(from, to)| {
        let through = match to {
            Node::File(file) => {
                let mut edges = walks.view.edges_from(*from);
                edges.any(|edge| edge.to == *file && !granted.lets(&edge))
            }
            Node::External(_) => true,
        };
        through && to_member(*from, &|set: &Set<R>| holds(graph, set, *to))
    });
    let missing = imports.missing.iter().filter(|(from, name)| {
        let mut written = graph.writing_from(*from);
        let at_point = written.any(|import| {
            graph.written(import) == Some(name.as_str()) && point.includes(import.loads)
        });
        at_point
            && to_member(*from, &|set: &Set<R>| {
                set.missing().any(|held| held == name)
            })
    });
    Imports {
        edges: edges.copied().collect(),
        missing: missing.cloned().collect(),
    }
}

/// Returns whether `edge` is a step of a breach of the forbid of `ask`: a
/// member reaches its file, or holds it, and its second end is in the
/// member's second set or reaches it, by routes that take no step in the
/// set to avoid (1.5, 1.32).
fn reached<R: Role>(
    asked: &Asked<'_, R>,
    ask: &Ask<R>,
    walks: &Walks<'_, '_, R>,
    (from, to): (FileId<R>, Node<R>),
) -> bool {
    let graph = asked.graph();
    let reaches = |set: &Set<R>| {
        holds(graph, set, to)
            || matches!(to, Node::File(file) if walks.passes(file)
                && walks.finds(file, Way::Forward, |node| holds(graph, set, node)))
    };
    if let Target::Static(at) = &ask.target {
        let Some(set) = asked.get(*at) else {
            return false;
        };
        let member = !walks.owners(from).is_empty()
            || (walks.passes(from)
                && walks.finds(
                    from,
                    Way::Back,
                    |node| matches!(node, Node::File(file) if !walks.owners(file).is_empty()),
                ));
        return member && reaches(set);
    }
    let members = walks.members(from, Way::Back);
    members
        .iter()
        .filter_map(|member| second(asked, ask, *member))
        .any(reaches)
}

/// Returns whether the import from `from` to `to` is a step of a breach of
/// an acyclic rule at the grain of files with no set to avoid: its two
/// files are in one of `components` that holds two members (1.6).
fn tangled<R: Role>(
    walks: &Walks<'_, '_, R>,
    components: &Components<R>,
    (from, to): (FileId<R>, FileId<R>),
) -> bool {
    let Some(component) = components.of(from) else {
        return false;
    };
    let held = component
        .iter()
        .filter(|file| !walks.owners(**file).is_empty());
    component.contains(&to) && held.take(2).count() == 2
}

/// Returns the imports of `edges`, each from a file to a file, that are
/// steps of a breach of an acyclic rule whose members are `members`: a
/// member reaches the first file, the second reaches another member, and
/// that member reaches the first back, by routes that take no step in the
/// set to avoid (1.6, 1.32). With no set to avoid, an import whose two
/// files share a component that holds files of two members is one at
/// once, a route there and back running through every file of it; every
/// other first file is walked back from once, and each second walked on
/// from once.
fn mutual<R: Role>(
    members: &[Held<R>],
    walks: &Walks<'_, '_, R>,
    edges: &[(FileId<R>, FileId<R>)],
) -> Vec<(FileId<R>, FileId<R>)> {
    let components = walks.avoided.is_none().then(|| walks.view.components());
    let shared = |(from, to): (FileId<R>, FileId<R>)| {
        let Some(component) = components.as_ref().and_then(|held| held.of(from)) else {
            return false;
        };
        let mut owners = component.iter().flat_map(|file| walks.owners(*file));
        let first = owners.next();
        component.contains(&to) && first.is_some_and(|first| owners.any(|other| *other != *first))
    };
    let mut back: BTreeMap<FileId<R>, Vec<Vec<usize>>> = BTreeMap::new();
    let mut ahead: BTreeMap<FileId<R>, BTreeSet<usize>> = BTreeMap::new();
    let mut stepped = Vec::new();
    for (from, to) in edges {
        if shared((*from, *to)) {
            stepped.push((*from, *to));
            continue;
        }
        let labels = back.entry(*from).or_insert_with(|| {
            let firsts = walks.members(*from, Way::Back);
            if firsts.is_empty() {
                Vec::new()
            } else {
                reaching_two(members, walks, &firsts)
            }
        });
        if labels.is_empty() {
            continue;
        }
        let seconds = ahead
            .entry(*to)
            .or_insert_with(|| walks.members(*to, Way::Forward));
        let found = seconds.iter().any(|second| {
            let files = members
                .get(*second)
                .map_or(&[][..], |held| held.files.as_slice());
            files.iter().any(|file| {
                let held = labels.get(place(*file)).map_or(&[][..], Vec::as_slice);
                held.iter().any(|first| first != second)
            })
        });
        if found {
            stepped.push((*from, *to));
        }
    }
    stepped
}

/// Returns, for each file by its place, of those that reach a member of
/// `firsts` by a route that takes no step in the set to avoid, two of those
/// members that it reaches, or the one where it reaches one alone: a walk
/// back from their files that visits each file at most twice.
fn reaching_two<R: Role>(
    members: &[Held<R>],
    walks: &Walks<'_, '_, R>,
    firsts: &BTreeSet<usize>,
) -> Vec<Vec<usize>> {
    let mut labels: Vec<Vec<usize>> = vec![Vec::new(); walks.files];
    let mut next: VecDeque<(FileId<R>, usize)> = VecDeque::new();
    let mut label = |file: FileId<R>, first: usize, next: &mut VecDeque<(FileId<R>, usize)>| {
        let Some(held) = labels.get_mut(place(file)) else {
            return;
        };
        if held.len() < 2 && !held.contains(&first) {
            held.push(first);
            next.push_back((file, first));
        }
    };
    for first in firsts {
        let files = members
            .get(*first)
            .map_or(&[][..], |held| held.files.as_slice());
        for file in files {
            label(*file, *first, &mut next);
        }
    }
    while let Some((file, first)) = next.pop_front() {
        if !walks.passes(file) && !walks.owners(file).contains(&first) {
            continue;
        }
        for edge in walks.view.edges_to(file) {
            label(edge.from, first, &mut next);
        }
    }
    labels
}
