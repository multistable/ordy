// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong for one check of what a head pays and causes, so that each check of `paid_and_caused_breaches_balance` is seen to fail at its own statement.

use crate::graph::Graph;
use crate::laws::{Implementation, Model};
use crate::rules::{
    self, Breach, Compared, Declared, Holds, Judgment, Moves, OnUnits, Rule, State, Stated,
    lenient, strict,
};
use crate::selector::{Selector, Unbound};

/// The one check that each implementation is wrong for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paying {
    /// A certain breach of the base is paid only where the head has no
    /// breach of its identity at all: rules 7.6.
    OnTheStrictReading,
    /// The cause of a new breach is every hop of its proof: rules 7.8.
    EveryHop,
    /// External packages are paired by the same name alone: rules 7.1 to
    /// 7.4, the identity of a breach of a package that a namespace package
    /// renames.
    ByNameAlone,
}

/// The model, but wrong for its check alone.
pub(crate) struct WrongPaid(pub(crate) Paying);

impl WrongPaid {
    /// Returns `head` compared with `base` across `moves` as the model
    /// compares them, each breach read through the pairing of files as the
    /// model reads it, but wrong for its one check.
    fn wrong(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
        moves: &Moves,
    ) -> Result<Compared, Unbound> {
        let files = rules::moved(base, head, moves);
        let packages = match self.0 {
            Paying::ByNameAlone => rules::paired(base, base),
            Paying::OnTheStrictReading | Paying::EveryHop => rules::paired(base, head),
        };
        let on_base = (
            rules::read(rule, base, strict())?,
            rules::read(rule, base, lenient())?,
        );
        let on_head = (
            rules::read(rule, head, strict())?,
            rules::read(rule, head, lenient())?,
        );
        let by_imports = match rule.by_imports([base, head]) {
            Some(by_imports) => rules::compared(&by_imports, base, head, moves)?.head,
            None => Vec::new(),
        };
        let mut stated = Vec::new();
        for breach in rules::judge(rule, head)?.breaches {
            let as_base =
                rules::named(&breach.identity, |file| files.base(file).map(str::to_owned));
            let state = as_base.map_or(State::New, |identity| {
                let breach = Breach {
                    identity,
                    ..breach.clone()
                };
                rules::state(&breach, &on_base.0, &on_base.1, &packages)
            });
            let straight = match state {
                State::Owed => rules::added(rule, (base, head), &breach, (&packages, &files))?,
                State::New => None,
            };
            let imported = by_imports.iter().find(|stated| {
                stated.state == State::New
                    && stated.breach.identity == breach.identity
                    && stated.breach.certainty == breach.certainty
            });
            let (state, cause) = match (state, straight, self.0) {
                (State::Owed, None, _) => imported.map_or((State::Owed, Vec::new()), |stated| {
                    (State::New, stated.cause.clone())
                }),
                (State::Owed, Some(first), _) => (State::New, vec![first]),
                (State::New, _, Paying::EveryHop) => (State::New, rules::steps(&breach)),
                (State::New, _, Paying::OnTheStrictReading | Paying::ByNameAlone) => (
                    State::New,
                    rules::cause(rule, base, &breach, (&packages, &files)),
                ),
            };
            stated.push(Stated {
                breach,
                state,
                cause,
            });
        }
        let lenient_of_head = match self.0 {
            Paying::OnTheStrictReading => &on_head.0,
            Paying::EveryHop | Paying::ByNameAlone => &on_head.1,
        };
        let paid = rules::judge(rule, base)?
            .breaches
            .into_iter()
            .filter(|breach| {
                let as_head =
                    rules::named(&breach.identity, |file| files.head(file).map(str::to_owned));
                as_head.is_none_or(|identity| {
                    let breach = Breach {
                        identity,
                        ..breach.clone()
                    };
                    rules::is_paid(&breach, &on_head.0, lenient_of_head, &packages)
                })
            })
            .collect();
        Ok(Compared { head: stated, paid })
    }
}

impl Implementation for WrongPaid {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<crate::graph::Files, Unbound> {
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
        Ok(self
            .wrong(rule, base, head, &Moves::default())?
            .head
            .into_iter()
            .map(|stated| (stated.breach, stated.state))
            .collect())
    }
    fn compared(
        &self,
        rule: &Rule,
        base: &Graph,
        head: &Graph,
        moves: &Moves,
    ) -> Result<Compared, Unbound> {
        self.wrong(rule, base, head, moves)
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
