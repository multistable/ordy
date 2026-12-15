// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of the law that what a file names it reaches, so that each check of `what_a_file_names_it_reaches` is seen to fail at its own statement, and the mirror pair of imports and importers in `selectors_are_an_algebra`; three of them are right up to `mentioned` and wrong before it, so that each check is seen to compare up to one point.

use crate::graph::{Edge, Files, Followed, Graph, IMPORT_STATEMENT, Point};
use crate::laws::{Implementation, Model};
use crate::rules::{
    Breach, Declared, Forbids, Form, Holds, Judgment, OnUnits, Rule, State, Subject,
};
use crate::selector::{Own, Selector, Unbound};

/// The one check that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hop {
    /// The imports of a set are its importers: selector 3.15, imports.
    Imports,
    /// The importers of a set are its imports: selector 3.15, importers,
    /// and the mirror pair of selector 3.14.
    Importers,
    /// A forbid with `direct = true` breaches where a file of the second
    /// set names a file of the member: rules 1.15.
    Direct,
    /// An imports names up to `mentioned` whatever point it is given:
    /// selector 3.15, imports, where the two are asked up to one point.
    ImportsAtEveryPoint,
    /// An importers names up to `mentioned` whatever point it is given:
    /// selector 3.15, importers, where the two are asked up to one point.
    ImportersAtEveryPoint,
    /// A forbid with `direct = true` judges what its members name up to
    /// `mentioned` whatever its rule's point, its sets read as the model
    /// reads them: rules 1.15, up to a point before `mentioned`.
    DirectAtEveryPoint,
}

/// The model, but wrong for its hop alone.
pub(crate) struct WrongHop(pub(crate) Hop);

/// Returns `selector` with each imports made importers, where `hop` is the
/// imports', or each importers made imports, where it is the importers'; or
/// with each imports, or each importers, given `mentioned` in place of what
/// it is given, where `hop` is the one that names at every point.
fn turned(selector: &Selector, hop: Hop) -> Selector {
    let part = |inner: &Selector| Box::new(turned(inner, hop));
    match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => selector.clone(),
        Selector::Union(one, other) => Selector::Union(part(one), part(other)),
        Selector::Intersection(one, other) => Selector::Intersection(part(one), part(other)),
        Selector::Difference(one, other) => Selector::Difference(part(one), part(other)),
        Selector::Reach(set, own) => Selector::Reach(part(set), own.clone()),
        Selector::Dependents(set, own) => Selector::Dependents(part(set), own.clone()),
        Selector::Imports(set, own) if hop == Hop::Imports => Selector::Importers(part(set), *own),
        Selector::Imports(set, _) if hop == Hop::ImportsAtEveryPoint => {
            Selector::Imports(part(set), Some(Point::Mentioned))
        }
        Selector::Importers(set, _) if hop == Hop::ImportersAtEveryPoint => {
            Selector::Importers(part(set), Some(Point::Mentioned))
        }
        Selector::Importers(set, own) if hop == Hop::Importers => {
            Selector::Imports(part(set), *own)
        }
        Selector::Imports(set, own) => Selector::Imports(part(set), *own),
        Selector::Importers(set, own) => Selector::Importers(part(set), *own),
        Selector::Units(set) => Selector::Units(part(set)),
        Selector::Files(set) => Selector::Files(part(set)),
    }
}

/// Returns `graph` with each edge by an import statement turned around.
fn reversed(graph: &Graph) -> Graph {
    graph.with_edges(
        graph
            .edges()
            .iter()
            .map(|edge| {
                if edge.mechanism == IMPORT_STATEMENT {
                    Edge {
                        from: edge.to.clone(),
                        to: edge.from.clone(),
                        ..edge.clone()
                    }
                } else {
                    edge.clone()
                }
            })
            .collect(),
    )
}

/// Returns `selector` with each reach, dependents, imports and importers
/// that is given no point of its own given `point`.
fn pinned(selector: &Selector, point: Point) -> Selector {
    let part = |inner: &Selector| Box::new(pinned(inner, point));
    let own = |own: &Own| Own {
        when: own.when.or(Some(point)),
        ..own.clone()
    };
    match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => selector.clone(),
        Selector::Union(one, other) => Selector::Union(part(one), part(other)),
        Selector::Intersection(one, other) => Selector::Intersection(part(one), part(other)),
        Selector::Difference(one, other) => Selector::Difference(part(one), part(other)),
        Selector::Reach(set, given) => Selector::Reach(part(set), own(given)),
        Selector::Dependents(set, given) => Selector::Dependents(part(set), own(given)),
        Selector::Imports(set, given) => Selector::Imports(part(set), given.or(Some(point))),
        Selector::Importers(set, given) => Selector::Importers(part(set), given.or(Some(point))),
        Selector::Units(set) => Selector::Units(part(set)),
        Selector::Files(set) => Selector::Files(part(set)),
    }
}

/// Returns the forbid with `direct = true` of `subject` and `to` that
/// `rule` is, following the edges up to `mentioned`, each operator of its
/// sets that is given no point given the rule's own: the same sets, and
/// what its members name up to `mentioned`.
fn at_every_point(rule: &Rule, subject: &Subject, to: &Selector) -> Rule {
    let point = rule.followed.up_to;
    Rule {
        form: Form::Forbid {
            subject: Subject {
                set: pinned(&subject.set, point),
                grain: subject.grain,
            },
            to: pinned(to, point),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed {
            up_to: Point::Mentioned,
            mechanisms: rule.followed.mechanisms.clone(),
        },
        ..rule.clone()
    }
}

impl Implementation for WrongHop {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, &turned(selector, self.0))
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        match (&rule.form, self.0) {
            (
                Form::Forbid {
                    forbids: Forbids::Naming,
                    ..
                },
                Hop::Direct,
            ) => Model.judge(&reversed(graph), rule),
            (
                Form::Forbid {
                    subject,
                    to,
                    forbids: Forbids::Naming,
                    ..
                },
                Hop::DirectAtEveryPoint,
            ) => Model.judge(graph, &at_every_point(rule, subject, to)),
            (Form::Forbid { .. } | Form::Acyclic { .. } | Form::Bound { .. }, _) => {
                Model.judge(graph, rule)
            }
        }
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        Model.on_units(graph, rule)
    }
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Model.compare(rule, base, head)
    }
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        Model.declared(rule, base, head)
    }
}
