// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of what matches nothing, so that each check of `what_matches_nothing_is_read_from_the_head_and_no_edge`, and the checks of it in the laws of listing and of order, are each seen to fail at their own statement.

use crate::graph::{Files, Graph};
use crate::laws::{Implementation, Model};
use crate::rules::{
    self, Breach, Declared, Form, Holds, Judgment, OnUnits, Rule, State, Subject, Unmatched,
};
use crate::selector::{Selector, Unbound, evaluate};

/// The one check that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Raised {
    /// A rule matches nothing, too, where its subject's set names no file
    /// on either reading of the graph in hand, by its edges: rules 1.25, no
    /// edge.
    ByTheEdges,
    /// What matches nothing on the base is raised with what matches nothing
    /// on the head: rules 7.5.
    OfTheBase,
    /// A rule matches nothing, too, where no path and no unit of its
    /// subject's set names a file of its universe, a kind being read as
    /// naming none: rules 1.25, no member.
    KindsUnread,
    /// A unit that the graph has, and that holds no file there, is told as
    /// no finding: rules 1.23, on a graph that lacks files.
    EmptyUnitsUntold,
    /// What matches nothing is read from the first path alone of each list
    /// of paths of the rule's subject: rules 8.1, what matches nothing.
    FirstPathAlone,
}

/// The model, but wrong for its check alone.
pub(crate) struct WrongDeclared(pub(crate) Raised);

/// Returns the subject of `rule`, where it has one.
const fn subject_of(rule: &Rule) -> Option<&Subject> {
    match &rule.form {
        Form::Forbid { subject, .. } | Form::Acyclic { subject, .. } => Some(subject),
        Form::Bound { subject, .. } => subject.as_ref(),
    }
}

/// Returns whether `rule` has a subject whose set names no file on either
/// reading of `head`, following the rule's edges in its universe.
fn emptied(rule: &Rule, head: &Graph) -> bool {
    let graph = rule.universe.of(head);
    subject_of(rule).is_some_and(|subject| {
        [rules::strict(), rules::lenient()]
            .into_iter()
            .all(|reading| {
                evaluate(
                    &subject.set,
                    &graph,
                    reading.following(&rule.followed),
                    None,
                )
                .is_ok_and(|files| files.is_empty())
            })
    })
}

/// Returns `set` with each path, unit and kind that it holds, at any depth,
/// replaced by what `atom` gives for it.
fn rewritten(set: &Selector, atom: fn(&Selector) -> Selector) -> Selector {
    let both = |first: &Selector, second: &Selector| {
        (
            Box::new(rewritten(first, atom)),
            Box::new(rewritten(second, atom)),
        )
    };
    match set {
        Selector::Paths(_) | Selector::Unit(_) | Selector::Kind(_) => atom(set),
        Selector::External(_) | Selector::Missing(_) | Selector::Member | Selector::Siblings => {
            set.clone()
        }
        Selector::Union(first, second) => {
            let (first, second) = both(first, second);
            Selector::Union(first, second)
        }
        Selector::Intersection(first, second) => {
            let (first, second) = both(first, second);
            Selector::Intersection(first, second)
        }
        Selector::Difference(first, second) => {
            let (first, second) = both(first, second);
            Selector::Difference(first, second)
        }
        Selector::Reach(part, own) => Selector::Reach(Box::new(rewritten(part, atom)), own.clone()),
        Selector::Dependents(part, own) => {
            Selector::Dependents(Box::new(rewritten(part, atom)), own.clone())
        }
        Selector::Imports(part, own) => Selector::Imports(Box::new(rewritten(part, atom)), *own),
        Selector::Importers(part, own) => {
            Selector::Importers(Box::new(rewritten(part, atom)), *own)
        }
        Selector::Units(part) => Selector::Units(Box::new(rewritten(part, atom))),
        Selector::Files(part) => Selector::Files(Box::new(rewritten(part, atom))),
    }
}

/// Returns `set` where it is no kind, and, where it is one, a path that no
/// graph that the strategies draw has a file at, so that the kind is read as
/// naming none.
fn no_kind(set: &Selector) -> Selector {
    match set {
        Selector::Kind(_) => Selector::Paths(vec!["unread/kind.py".to_owned()]),
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Union(..)
        | Selector::Intersection(..)
        | Selector::Difference(..)
        | Selector::Reach(..)
        | Selector::Dependents(..)
        | Selector::Imports(..)
        | Selector::Importers(..)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Units(_)
        | Selector::Files(_)
        | Selector::Member
        | Selector::Siblings => set.clone(),
    }
}

/// Returns `set` where it is no list of paths, and its first path alone
/// where it is one.
fn first_path(set: &Selector) -> Selector {
    match set {
        Selector::Paths(paths) => Selector::Paths(paths.iter().take(1).cloned().collect()),
        Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::Union(..)
        | Selector::Intersection(..)
        | Selector::Difference(..)
        | Selector::Reach(..)
        | Selector::Dependents(..)
        | Selector::Imports(..)
        | Selector::Importers(..)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Units(_)
        | Selector::Files(_)
        | Selector::Member
        | Selector::Siblings => set.clone(),
    }
}

/// Returns `rule` with each path, unit and kind of its subject's set
/// replaced by what `atom` gives for it.
fn with_subject(rule: &Rule, atom: fn(&Selector) -> Selector) -> Rule {
    let unread = |subject: &Subject| Subject {
        set: rewritten(&subject.set, atom),
        grain: subject.grain,
    };
    let form = match &rule.form {
        Form::Forbid {
            subject,
            to,
            forbids,
            avoiding,
            granted,
        } => Form::Forbid {
            subject: unread(subject),
            to: to.clone(),
            forbids: *forbids,
            avoiding: avoiding.clone(),
            granted: granted.clone(),
        },
        Form::Acyclic { subject, avoiding } => Form::Acyclic {
            subject: unread(subject),
            avoiding: avoiding.clone(),
        },
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => Form::Bound {
            subject: subject.as_ref().map(unread),
            count: count.clone(),
            side: *side,
            limit: *limit,
        },
    };
    Rule {
        form,
        ..rule.clone()
    }
}

impl Implementation for WrongDeclared {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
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
        let mut found = Model.declared(rule, None, head)?;
        match (self.0, base) {
            (Raised::ByTheEdges, _) => {
                if emptied(rule, head) {
                    found.insert(Unmatched::Rule);
                }
            }
            (Raised::OfTheBase, Some(base)) => found.extend(Model.declared(rule, None, base)?),
            (Raised::OfTheBase, None) => {}
            (Raised::KindsUnread, _) => {
                let unread = Model.declared(&with_subject(rule, no_kind), None, head)?;
                if unread.contains(&Unmatched::Rule) {
                    found.insert(Unmatched::Rule);
                }
            }
            (Raised::EmptyUnitsUntold, _) => found.retain(|unmatched| match unmatched {
                Unmatched::Unit(name) => !head.units().iter().any(|unit| unit.name == *name),
                Unmatched::Path(_) | Unmatched::Rule => true,
            }),
            (Raised::FirstPathAlone, _) => {
                found = Model.declared(&with_subject(rule, first_path), None, head)?;
            }
        }
        Ok(found)
    }
}
