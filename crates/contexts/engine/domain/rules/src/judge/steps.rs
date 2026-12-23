// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which of the imports that an exception masks its rule could find: each that is a breach of the rule, or a step of one, on its view with no cut, read strictly, so that an exception that masks none of them changes nothing that the rule finds (16.7 of `docs/spec/rules.md`); and, in `straight.rs`, the imports that are alone a route of a forbid's breach on a head (7.17 there).

use std::collections::BTreeSet;

use graph::{FileId, Followed, Graph, IMPORT_STATEMENT, Node, Point, Role, Set};

use self::cycles::{mutual, tangled};
use self::walks::{Walks, Way};
use super::asked::Asked;
use super::naming::Granted;
use super::plan::{Ask, Target, ask};
use super::reading::Reading;
use crate::rule::{Forbids, Form, Grain, Rule};

mod cycles;
pub(super) mod straight;
mod walks;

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
    pub fn new(graph: &Graph<'bytes, R>) -> Self {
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
    let walks = Walks::new(&view, avoided.as_ref(), &ask.members, &rule.form);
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
    let members = walks.members(from, Way::Back, &BTreeSet::new());
    members
        .iter()
        .filter_map(|member| second(asked, ask, *member))
        .any(reaches)
}
