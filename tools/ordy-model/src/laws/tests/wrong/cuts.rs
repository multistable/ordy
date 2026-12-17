// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one reading of a cut, so that `a_cut_leaves_out_its_edges_alone` is seen to fail at 1.35.

use crate::graph::{Files, Graph};
use crate::laws::{Implementation, Model};
use crate::rules::{Breach, Cut, Declared, Holds, Judgment, OnUnits, Rule, State};
use crate::selector::{Selector, Unbound};

/// The one reading of a cut that each implementation gets wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cuts {
    /// A rule is judged as though its cut held no edge.
    Blind,
    /// The cut's edges into external packages are followed still.
    FilesAlone,
}

/// The model, but wrong for one reading of a cut alone.
pub(crate) struct WrongCut(pub(crate) Cuts);

impl Implementation for WrongCut {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Model.select(graph, selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
    }
    fn judge_without(&self, graph: &Graph, rule: &Rule, cut: &Cut) -> Result<Judgment, Unbound> {
        match self.0 {
            Cuts::Blind => Model.judge(graph, rule),
            Cuts::FilesAlone => {
                let files = Cut {
                    files: cut.files.clone(),
                    ..Cut::default()
                };
                Model.judge_without(graph, rule, &files)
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
