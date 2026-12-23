// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head pays each breach of its base that it no longer owes, and each new breach has the hops that the head adds as its cause, the certain breaches balancing (7.6 to 7.10 of `docs/spec/rules.md`).

use std::collections::BTreeSet;
use std::fmt::Debug;

use crate::graph::{Certainty, Followed, Graph};
use crate::rules::{
    self, Breach, Compared, Forbids, Form, Grain, Moves, Rule, State, Subject, Universe,
};
use crate::selector::Selector;

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::{Implementation, Model};
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Returns a base and a head drawn from `drawn`, one of two ways as
/// likely: the head changed from it as a change makes one, by
/// [`strategy::changed`], with each file left out once in four by
/// [`strategy::lacking`]; or a head drawn apart by [`strategy::graph`], of
/// its own edges, units, kinds and packages over files of the same names.
/// Once in two, one of the two, as likely, gains a namespace package of
/// each package's name by [`strategy::renamed`], and the third answer says
/// so.
fn drawn(random: &mut Random, drawn: Graph) -> (Graph, Graph, bool) {
    let other = if random.one_in(2) {
        let changed = strategy::changed(random, &drawn);
        strategy::lacking(random, &changed)
    } else {
        strategy::graph(random, Mix::Mixed)
    };
    match (random.one_in(2), random.one_in(2)) {
        (true, true) => {
            let renamed = strategy::renamed(random, &other);
            (drawn, renamed, true)
        }
        (true, false) => (strategy::renamed(random, &drawn), other, true),
        (false, _) => (drawn, other, false),
    }
}

/// Returns a forbid of the members that [`strategy::subject`] draws on
/// `base` to each external package that `base` or `head` names, by the
/// first part of its name, so that a package and the one that a namespace
/// package renames are both in its second set; following every edge, by
/// what its members reach or, once in two, name. `None` where neither graph
/// names a package.
fn packaged(random: &mut Random, base: &Graph, head: &Graph) -> Option<Rule> {
    let parts: BTreeSet<&str> = base
        .externals()
        .iter()
        .chain(head.externals())
        .filter_map(|edge| edge.package.split('.').next())
        .collect();
    let to = parts
        .into_iter()
        .map(Selector::external)
        .reduce(Selector::union)?;
    let forbids = if random.one_in(2) {
        Forbids::Naming
    } else {
        Forbids::Reaching
    };
    Some(Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: strategy::subject(random, base),
            to,
            forbids,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    })
}

/// Returns, once in two, a forbid of the files of `head` that write a
/// missing import whose certainty `base` writes otherwise, by file or by
/// unit as likely, naming any missing name and following every edge: a
/// change that adds or drops the rule that ignores the file of a missing
/// part (2.68 of `docs/spec/graph.md`) breaches it at one certainty in one
/// graph and at the other in the other. `None` where no missing import
/// turned, and nothing drawn.
fn turned(random: &mut Random, base: &Graph, head: &Graph) -> Option<Rule> {
    let files: BTreeSet<&str> = head
        .missing()
        .iter()
        .filter(|import| {
            base.missing().iter().any(|was| {
                (&was.file, &was.name) == (&import.file, &import.name)
                    && was.certainty != import.certainty
            })
        })
        .map(|import| import.file.as_str())
        .collect();
    if files.is_empty() || random.one_in(2) {
        return None;
    }
    let grain = if random.one_in(2) {
        Grain::Files
    } else {
        Grain::Units
    };
    Some(Rule {
        id: "rule".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::paths(&files.into_iter().collect::<Vec<_>>()),
                grain,
            },
            to: Selector::missing(None),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::default(),
        universe: Universe::Sources,
    })
}

/// Returns a rule that `implementation` judges: one of
/// [`strategy::rule`] on `base`; or, where `renamed` gives the head and one
/// of the two gained namespace packages, once in two one of `packaged`; or, where
/// a missing import's certainty turned from `base` to `head`, one of
/// `turned`.
fn judged_rule(
    random: &mut Random,
    implementation: &dyn Implementation,
    (base, head): (&Graph, &Graph),
    renamed: Option<&Graph>,
) -> Rule {
    strategy::judged(random, implementation, |random| {
        let packages = match renamed {
            Some(head) if random.one_in(2) => packaged(random, base, head),
            Some(_) | None => None,
        };
        packages
            .or_else(|| turned(random, base, head))
            .unwrap_or_else(|| strategy::rule(random, base))
    })
}

/// Returns how many of `breaches` are certain.
fn certain<'b>(breaches: impl Iterator<Item = &'b Breach>) -> usize {
    breaches
        .filter(|breach| breach.certainty == Certainty::Certain)
        .count()
}

/// Holds, where no package of `base` or `head` is paired with two of the
/// other's and `rule` is no bound, that the head's certain breaches and the
/// certain ones paid in `answered` number the base's certain breaches and
/// the certain new ones whose identity the base does not hold, and not
/// those that a straight hop or the rule by imports makes new (7.7, 7.17),
/// and that each new breach with an empty cause is one whose member or what
/// it reaches joined the rule's sets, or, of one whose identity the base
/// holds, the sets of the rule by imports (7.9, 7.17).
fn one_to_one(
    rule: &Rule,
    (base, head, moves): (&Graph, &Graph, &Moves),
    answered: &Compared,
    case: &dyn Debug,
) -> Result<(), String> {
    let packages = rules::paired(base, head);
    let files = rules::moved(base, head, moves);
    if !packages.one_to_one() || matches!(rule.form, Form::Bound { .. }) {
        return Ok(());
    }
    let on_base = Model.judge(base, rule).map_err(|_| refused(rule))?;
    let readings = (
        rules::read(rule, base, rules::strict()).map_err(|_| refused(rule))?,
        rules::read(rule, base, rules::lenient()).map_err(|_| refused(rule))?,
    );
    let by_identity = |breach: &Breach| {
        rules::named(&breach.identity, |file| files.base(file).map(str::to_owned)).map_or(
            State::New,
            |identity| {
                let breach = Breach {
                    identity,
                    ..breach.clone()
                };
                rules::state(&breach, &readings.0, &readings.1, &packages)
            },
        )
    };
    let on_head = certain(answered.head.iter().map(|stated| &stated.breach));
    let new = certain(
        answered
            .head
            .iter()
            .filter(|stated| {
                stated.state == State::New && by_identity(&stated.breach) == State::New
            })
            .map(|stated| &stated.breach),
    );
    let paid = certain(answered.paid.iter());
    law(
        on_head + paid == certain(on_base.breaches.iter()) + new,
        "rules 7.7",
        case,
    )?;
    let by_imports = rule.by_imports([base, head]);
    for stated in &answered.head {
        if stated.state == State::New && stated.cause.is_empty() {
            let made = match (by_identity(&stated.breach), &by_imports) {
                (State::Owed, Some(by_imports)) => by_imports,
                (State::Owed | State::New, _) => rule,
            };
            let joined = rules::joined(made, (base, head), &stated.breach, (&packages, &files))
                .map_err(|_| refused(rule))?;
            law(joined, "rules 7.9", &(case, stated))?;
        }
    }
    Ok(())
}

/// Holds that `head` compared with itself under `rule` pays nothing and owes
/// every breach, with no cause (7.6, 7.8), and, unless the rule is a bound,
/// that no breach of it is one whose member or what it reaches joined the
/// rule's sets (7.9): where nothing changed, nothing is new to them.
fn with_itself(
    implementation: &dyn Implementation,
    rule: &Rule,
    head: &Graph,
    case: &dyn Debug,
) -> Result<(), String> {
    let itself = implementation
        .compared(rule, head, head, &Moves::default())
        .map_err(|_| refused(rule))?;
    law(
        itself.paid.is_empty()
            && itself
                .head
                .iter()
                .all(|stated| stated.state == State::Owed && stated.cause.is_empty()),
        "rules 7.6, a head compared with itself",
        &(case, &itself),
    )?;
    if matches!(rule.form, Form::Bound { .. }) {
        return Ok(());
    }
    let packages = rules::paired(head, head);
    let files = rules::moved(head, head, &Moves::default());
    for stated in &itself.head {
        let joined = rules::joined(rule, (head, head), &stated.breach, (&packages, &files))
            .map_err(|_| refused(rule))?;
        law(
            !joined,
            "rules 7.9, a head compared with itself",
            &(case, stated),
        )?;
    }
    Ok(())
}

/// Holds, on one case, 7.6 to 7.10 of the rules page against the model's
/// lists and never the implementation's own: a rule of [`strategy::rule`]
/// on a base of [`strategy::graph`] with certain and possible edges, and a
/// head drawn from it as a change makes one or apart from it, namespace
/// packages added to one of the two once in two, and then, once in two, a
/// rule of `packaged`, a forbid of every package that either names, or,
/// where a missing import's certainty turned, once in two a rule of
/// `turned`, a forbid of the files that write it naming any missing name;
/// and, once in two, the head's files moved by [`strategy::moved`], with the
/// moves given. The comparison gives the model's states (7.1 to 7.4 and
/// 7.17, an external package read through the pairing of 7.10 and a file
/// through that of 7.11), the model's paid breaches (7.6), and for each
/// breach of the head the model's cause (7.8, 7.17). Where no package of
/// either graph pairs with two of the other's and the rule is no bound, the
/// head's certain breaches and the certain ones paid number the base's
/// certain breaches and the certain new ones whose identity the base does
/// not hold (7.7), and a new breach with an empty
/// cause, of a forbid or an acyclic rule, is one whose member or what it
/// reaches joined the rule's sets (7.9). A head compared with itself pays
/// nothing and owes every breach, with no cause, and none of its breaches
/// joined the rule's sets. A case meets the law's
/// premise where the head has a breach or the base pays one, and could
/// fail where a breach is paid or a cause holds a hop.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn paid_and_caused_breaches_balance(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let first = strategy::graph(random, Mix::Mixed);
    let (base, head, renamed) = drawn(random, first);
    let rule = judged_rule(
        random,
        implementation,
        (&base, &head),
        renamed.then_some(&head),
    );
    let (head, moves) = if random.one_in(2) {
        strategy::moved(random, &head)
    } else {
        (head, Moves::default())
    };
    let answered = implementation
        .compared(&rule, &base, &head, &moves)
        .map_err(|_| refused(&rule))?;
    let model = rules::compared(&rule, &base, &head, &moves).map_err(|_| refused(&rule))?;
    let case = (&rule, &base, &head, &moves, &answered);
    let states = |compared: &Compared| -> Vec<(Breach, State)> {
        compared
            .head
            .iter()
            .map(|stated| (stated.breach.clone(), stated.state))
            .collect()
    };
    law(
        states(&answered) == states(&model),
        "rules 7.1 to 7.4",
        &case,
    )?;
    law(answered.paid == model.paid, "rules 7.6", &case)?;
    let causes = |compared: &Compared| -> Vec<Vec<rules::Step>> {
        compared
            .head
            .iter()
            .map(|stated| stated.cause.clone())
            .collect()
    };
    law(causes(&answered) == causes(&model), "rules 7.8", &case)?;
    one_to_one(&rule, (&base, &head, &moves), &answered, &case)?;
    with_itself(implementation, &rule, &head, &case)?;
    let telling =
        !answered.paid.is_empty() || answered.head.iter().any(|stated| !stated.cause.is_empty());
    Ok(if answered.head.is_empty() && answered.paid.is_empty() {
        Case::VACUOUS
    } else {
        met(telling)
    })
}
