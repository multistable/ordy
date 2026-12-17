// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of the law of points alone, so that each check of `a_later_point_never_follows_fewer_edges` is seen to fail at its own statement.

use crate::graph::{Files, Graph, Point};
use crate::laws::{Implementation, Model};
use crate::rules::fault::{Fault, carrying};
use crate::rules::{Breach, Declared, Holds, Judgment, OnUnits, Rule, State};
use crate::selector::{Own, Selector, Unbound};

/// The one check of the law that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// A reach given `at-import` follows every edge, and one given
    /// `mentioned` the edges at import alone: selector 3.8, reach.
    Reach,
    /// The same of a dependents: selector 3.8, dependents.
    Dependents,
    /// An imports given `at-import` names by every edge by an import
    /// statement, and one given `mentioned` by those at import alone:
    /// selector 3.16, imports.
    Imports,
    /// The same of an importers: selector 3.16, importers.
    Importers,
    /// A rule that holds on smaller graphs reads each point as a set of
    /// hop words: rules 4.8, on smaller graphs.
    Smaller,
    /// A rule that holds on larger graphs reads each point as a set of
    /// hop words: rules 4.8, on larger graphs.
    Larger,
}

/// The model, but wrong for its check alone.
pub(super) struct WrongFor(pub(super) Check);

/// Returns `point` with its ends swapped: `at-import` for `mentioned`, and
/// the reverse.
const fn swapped(point: Point) -> Point {
    match point {
        Point::AtImport => Point::Mentioned,
        Point::Loaded => Point::Loaded,
        Point::Mentioned => Point::AtImport,
    }
}

/// Returns `own` with its point's ends swapped.
fn reversed(own: &Own) -> Own {
    Own {
        when: own.when.map(swapped),
        ..own.clone()
    }
}

/// Returns `selector` with the point of each reach, where `check` is the
/// reach's, or of each dependents, where it is theirs, reversed.
fn reversing(selector: &Selector, check: Check) -> Selector {
    let part = |inner: &Selector| Box::new(reversing(inner, check));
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
        Selector::Reach(set, own) if check == Check::Reach => {
            Selector::Reach(part(set), reversed(own))
        }
        Selector::Dependents(set, own) if check == Check::Dependents => {
            Selector::Dependents(part(set), reversed(own))
        }
        Selector::Reach(set, own) => Selector::Reach(part(set), own.clone()),
        Selector::Dependents(set, own) => Selector::Dependents(part(set), own.clone()),
        Selector::Imports(set, own) if check == Check::Imports => {
            Selector::Imports(part(set), own.map(swapped))
        }
        Selector::Importers(set, own) if check == Check::Importers => {
            Selector::Importers(part(set), own.map(swapped))
        }
        Selector::Imports(set, own) => Selector::Imports(part(set), *own),
        Selector::Importers(set, own) => Selector::Importers(part(set), *own),
        Selector::Units(set) => Selector::Units(part(set)),
        Selector::Files(set) => Selector::Files(part(set)),
    }
}

impl WrongFor {
    /// Returns what `run` returns, carrying the fault that reads a point as
    /// a set of hop words where the check is the sign of `rule`.
    fn on<T>(&self, rule: &Rule, run: impl FnOnce() -> T) -> T {
        if matches!(
            (self.0, Model.holds(rule)),
            (Check::Smaller, Holds::OnSmaller) | (Check::Larger, Holds::OnLarger)
        ) {
            carrying(Fault::PointIsASet, run)
        } else {
            run()
        }
    }
}

impl Implementation for WrongFor {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, &reversing(selector, self.0))
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        self.on(rule, || Model.judge(graph, rule))
    }
    fn holds(&self, rule: &Rule) -> Holds {
        Model.holds(rule)
    }
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        self.on(rule, || Model.on_units(graph, rule))
    }
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        self.on(rule, || Model.compare(rule, base, head))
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
