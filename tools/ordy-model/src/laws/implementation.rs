// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an implementation of the pages answers, which each law is asked of, and the model's own answers.

use std::collections::BTreeSet;

use crate::declarations::{self, Declarations, Fault, Table};
use crate::graph::{Files, Followed, Graph};
use crate::rules::{
    self, Breach, Compared, Cut, Declared, Holds, Judgment, Moves, OnUnits, Rule, State,
};
use crate::selector::{self, Nodes, Refused, Selector, Set, Unbound};
use crate::witness::{self, Reached, Way, Witness};

/// What an implementation of the three pages answers. Each law of
/// [`crate::laws`] is a property of these answers, so that the model and
/// every faster implementation are held by one text.
pub trait Implementation {
    /// Returns the files of the set that `selector` names on `graph`, asked outside a
    /// rule: on its strict reading, every edge followed where its reach and
    /// dependents are given no point, with no member in hand.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the selector holds `self` or
    /// `siblings(self)`.
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound>;

    /// Returns the set that `selector` names on `graph`, of either sort, asked
    /// as [`Implementation::select`] asks for its files.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Implementation::select`] does.
    fn set(&self, graph: &Graph, selector: &Selector) -> Result<Set, Unbound> {
        selector::set(selector, graph, rules::strict(), None)
    }

    /// Returns the selector that `text` writes, its paths read from the folder
    /// `base`.
    ///
    /// # Errors
    ///
    /// Returns why the text writes none.
    fn read(&self, text: &str, base: &str) -> Result<Selector, Refused> {
        selector::read(text, base)
    }

    /// Returns the canonical form of `selector`, and `None` where no text
    /// writes it.
    fn canonical(&self, selector: &Selector) -> Option<String> {
        selector::canonical(selector)
    }

    /// Returns the witness from `from` to `to` on `graph`, following what
    /// `followed` follows and avoiding `avoided`, or `None` where there is
    /// none.
    fn witness(
        &self,
        graph: &Graph,
        from: &Nodes,
        to: &Nodes,
        followed: &Followed,
        avoided: &Nodes,
    ) -> Option<Witness> {
        witness::witness(graph, from, to, followed, avoided)
    }

    /// Returns what a question's reach, or dependents, of `asked` holds on
    /// `graph`, following what `followed` follows and avoiding `avoided`,
    /// each node with how surely.
    fn reached(
        &self,
        graph: &Graph,
        asked: &Nodes,
        followed: &Followed,
        avoided: &Nodes,
        way: Way,
    ) -> Reached {
        witness::reached(graph, asked, followed, avoided, way)
    }

    /// Returns whether the implementation judges `rule`: every rule, unless
    /// it says otherwise. A law draws only rules that its implementation
    /// judges, by [`crate::laws::judged`], so that one which judges some
    /// forms alone is held on those, and never asked of another.
    fn judges(&self, _rule: &Rule) -> bool {
        true
    }

    /// Returns the judgment of `rule` on `graph`.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the rule holds `self` or `siblings(self)`
    /// where no member is in hand.
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound>;

    /// Returns the judgment of `rule` on `graph` with the cut `cut`: its
    /// routes and what its members name follow no edge that the cut holds
    /// (1.35); the model's, unless the implementation judges cuts itself.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Implementation::judge`] does.
    fn judge_without(&self, graph: &Graph, rule: &Rule, cut: &Cut) -> Result<Judgment, Unbound> {
        rules::judge_without(rule, graph, cut)
    }

    /// Returns the sign of `rule`.
    fn holds(&self, rule: &Rule) -> Holds;

    /// Returns what the unit graph of `graph` shows of `rule`.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Implementation::judge`] does.
    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound>;

    /// Returns each breach of `rule` on `head`, with its state against
    /// `base`.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Implementation::judge`] does.
    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound>;

    /// Returns `head` compared with `base` under `rule`, their files paired
    /// by their paths and across `moves`: each breach of the head with its
    /// state and cause, and each breach of the base that is paid; the
    /// model's, unless it says otherwise.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Implementation::judge`] does.
    fn compared(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
        moves: &Moves,
    ) -> Result<Compared, Unbound> {
        rules::compared(rule, base, head, moves)
    }

    /// Returns what `document`, a configuration's top, declares; the model's,
    /// unless the implementation reads documents itself.
    ///
    /// # Errors
    ///
    /// Returns the faults of its text, where it has one.
    fn declarations(&self, document: &Table) -> Result<Declarations, BTreeSet<Fault>> {
        declarations::read(document)
    }

    /// Returns what of the declaration of `rule`, the head's rule, matches
    /// nothing where `head` is judged, against `base` where one is
    /// compared: the findings of the declarations, read on the head alone.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Implementation::judge`] does.
    fn declared(
        &self,
        rule: &Rule,
        base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound>;
}

/// The reference model: each answer as the pages state it, in the plainest
/// code.
#[derive(Clone, Copy, Debug, Default)]
pub struct Model;

impl Implementation for Model {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        selector::evaluate(selector, graph, rules::strict(), None)
    }

    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        rules::judge(rule, graph)
    }

    fn holds(&self, rule: &Rule) -> Holds {
        rules::holds(rule)
    }

    fn on_units(&self, graph: &Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        rules::on_units(rule, graph)
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        rules::compare(rule, base, head)
    }

    fn declared(
        &self,
        rule: &Rule,
        _base: Option<&Graph>,
        head: &Graph,
    ) -> Result<Declared, Unbound> {
        rules::declared(rule, head)
    }
}
