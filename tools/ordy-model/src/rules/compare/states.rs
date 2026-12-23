// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's breaches against a base's, under the head's rule: new or owed, what of the base is paid, and the cause of each new breach (7.1 to 7.8 and 7.17 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, Graph};
use crate::selector::{Node, Unbound};

use super::super::breach::{Breach, Identity, Proof};
use super::super::read::read;
use super::super::rule::{Rule, Side};
use super::super::verdict::{judge, lenient, strict};
use super::cause::{Step, cause, holding};
use super::moved::{Moved, Moves, moved, named};
use super::paired::{Paired, paired};
use super::straight::straight;

/// The state of a head's breach (7.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The base has no breach of its identity, or its count has risen, or,
    /// of a forbid, the head joins it more closely: by a straight hop of it
    /// that the base does not hold, or as its rule by imports calls new
    /// (7.17).
    New,
    /// The base has a breach of its identity.
    Owed,
}

/// A breach of the head, with its state, and its cause where it is new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stated {
    /// The breach.
    pub breach: Breach,
    /// Its state (7.2, 7.3).
    pub state: State,
    /// The hops of its proof that the base does not hold, in the proof's
    /// order (7.8); none for an owed breach and a breach of a bound; of a
    /// forbid's breach whose identity the base holds, the first straight
    /// hop of it that the base does not hold, or else the cause that its
    /// rule by imports gives it (7.17). Where no package of
    /// either graph is paired with two of the other's, a new breach with no
    /// cause is one whose member, or what it reaches, is new to the rule's
    /// sets (7.9), though such a breach may have a cause too.
    pub cause: Vec<Step>,
}

/// A head compared with its base under the head's rule (section 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compared {
    /// Each breach of the head, in the order of the head's judgment.
    pub head: Vec<Stated>,
    /// Each breach of the base that is paid, in the order of the base's
    /// judgment (7.6).
    pub paid: Vec<Breach>,
}

/// What one reading finds of a rule: each breach by its identity, with its
/// proof.
type Found = BTreeMap<Identity, Proof>;

/// Returns each breach of `rule` on `head`, in the order of the head's
/// judgment, with its state against `base`, no file moved (7.1 to 7.4).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn compare(rule: &Rule, base: &Graph, head: &Graph) -> Result<Vec<(Breach, State)>, Unbound> {
    Ok(compared(rule, base, head, &Moves::default())?
        .head
        .into_iter()
        .map(|stated| (stated.breach, stated.state))
        .collect())
}

/// Returns `head` compared with `base` under `rule`, their files paired by
/// their paths and across `moves`: each breach of the head with its state
/// and cause, and each breach of the base that is paid (section 7), each
/// breach compared by its identity named in the other graph's paths
/// (7.11, 7.12), and a forbid's breach that the base owes so new where the
/// head has a straight hop of it that the base does not hold, the first
/// such hop its cause, or else where the same comparison of the rule by
/// imports calls its breach of that identity and certainty new, with the
/// cause that it gives (7.17).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn compared(
    rule: &Rule,
    base: &Graph,
    head: &Graph,
    moves: &Moves,
) -> Result<Compared, Unbound> {
    let packages = paired(base, head);
    let files = moved(base, head, moves);
    let on_base = (read(rule, base, strict())?, read(rule, base, lenient())?);
    let on_head = (read(rule, head, strict())?, read(rule, head, lenient())?);
    let mut stated = Vec::new();
    let mut by_imports: Option<Vec<Stated>> = None;
    for breach in judge(rule, head)?.breaches {
        let as_base = named(&breach.identity, |file| files.base(file).map(str::to_owned));
        let state = as_base.map_or(State::New, |identity| {
            let breach = Breach {
                identity,
                ..breach.clone()
            };
            state(&breach, &on_base.0, &on_base.1, &packages)
        });
        let (state, cause) = match state {
            State::New => (State::New, cause(rule, base, &breach, (&packages, &files))),
            State::Owed => match added(rule, (base, head), &breach, (&packages, &files))? {
                Some(first) => (State::New, vec![first]),
                None => {
                    match imports(asked(&mut by_imports, rule, [base, head], moves)?, &breach) {
                        Some(cause) => (State::New, cause),
                        None => (State::Owed, Vec::new()),
                    }
                }
            },
        };
        stated.push(Stated {
            breach,
            state,
            cause,
        });
    }
    let paid = judge(rule, base)?
        .breaches
        .into_iter()
        .filter(|breach| {
            let as_head = named(&breach.identity, |file| files.head(file).map(str::to_owned));
            as_head.is_none_or(|identity| {
                let breach = Breach {
                    identity,
                    ..breach.clone()
                };
                is_paid(&breach, &on_head.0, &on_head.1, &packages)
            })
        })
        .collect();
    Ok(Compared { head: stated, paid })
}

/// Returns the first straight hop of `breach`, a breach of `rule` on
/// `head` whose identity `base` holds, that the base does not hold, its
/// files paired as `files` pairs them and its packages as `packages` does;
/// none where every one is held (7.17).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn added(
    rule: &Rule,
    (base, head): (&Graph, &Graph),
    breach: &Breach,
    (packages, files): (&Paired, &Moved),
) -> Result<Option<Step>, Unbound> {
    #[cfg(test)]
    if super::super::fault::carries(super::super::fault::Fault::OwesAStraightHop) {
        return Ok(None);
    }
    let based = holding(rule, base, breach.certainty, (packages, files));
    Ok(straight(rule, head, breach)?
        .into_iter()
        .find(|step| !based(step)))
}

/// Returns the head's breaches of `rule` by imports compared, the base
/// `base` and the head `head`, its members moved by `moves`, kept in
/// `asked` once compared; none where the rule has no rule by imports
/// (7.17).
fn asked<'s>(
    asked: &'s mut Option<Vec<Stated>>,
    rule: &Rule,
    [base, head]: [&Graph; 2],
    moves: &Moves,
) -> Result<&'s [Stated], Unbound> {
    if asked.is_none() {
        let stated = match rule.by_imports([base, head]) {
            Some(rule) => compared(&rule, base, head, moves)?.head,
            None => Vec::new(),
        };
        *asked = Some(stated);
    }
    Ok(asked.as_deref().unwrap_or_default())
}

/// Returns the cause of `breach`, a forbid's breach of the head that the
/// base owes and no straight hop makes new, where the comparison of its
/// rule by imports, `by_imports`, calls new its breach of the same identity
/// and certainty: that breach's cause, which its proof by imports or its
/// straight hop gives (7.17).
fn imports(by_imports: &[Stated], breach: &Breach) -> Option<Vec<Step>> {
    #[cfg(test)]
    if super::super::fault::carries(super::super::fault::Fault::OwesAnImportRoute) {
        return None;
    }
    by_imports
        .iter()
        .find(|stated| {
            stated.state == State::New
                && stated.breach.identity == breach.identity
                && stated.breach.certainty == breach.certainty
        })
        .map(|stated| stated.cause.clone())
}

/// Returns the proof of the breach of `on` whose identity is `identity`
/// read through `names`: of an external package that it reaches, by any
/// name that `names` gives for it; of every other identity, as it is (7.4).
fn found<'f>(identity: &Identity, on: &'f Found, names: &[&str]) -> Option<&'f Proof> {
    let Identity::Forbid {
        rule,
        member,
        reached: Node::External(_),
    } = identity
    else {
        return on.get(identity);
    };
    names.iter().find_map(|name| {
        on.get(&Identity::Forbid {
            rule: rule.clone(),
            member: member.clone(),
            reached: Node::External((*name).to_owned()),
        })
    })
}

/// Returns the name of the external package that `identity` reaches, if
/// any.
fn package(identity: &Identity) -> Option<&str> {
    match identity {
        Identity::Forbid {
            reached: Node::External(name),
            ..
        } => Some(name),
        Identity::Forbid { .. } | Identity::Acyclic { .. } | Identity::Bound { .. } => None,
    }
}

/// Returns the state of `breach`, a head's, against the breaches that the
/// base's strict and lenient readings find, an external package that it
/// reaches by the names of the base's packages that `packages` pairs with
/// it: a certain breach against the lenient reading's, a possible one
/// against the strict reading's, and an upper side's count against the
/// base's count on that same reading (7.2 to 7.4).
#[must_use]
pub fn state(breach: &Breach, on_strict: &Found, on_lenient: &Found, packages: &Paired) -> State {
    let same_reading = match breach.certainty {
        Certainty::Certain => on_lenient,
        Certainty::Possible => on_strict,
    };
    let bases = package(&breach.identity).map_or_else(Vec::new, |name| packages.bases(name));
    let Some(before) = found(&breach.identity, same_reading, &bases) else {
        return State::New;
    };
    let upper = matches!(
        breach.identity,
        Identity::Bound {
            side: Side::Upper,
            ..
        }
    );
    let risen = matches!((&breach.proof, before), (Proof::Over { count: now, .. }, Proof::Over { count: then, .. }) if now > then);
    #[cfg(test)]
    let risen = risen && !super::super::fault::carries(super::super::fault::Fault::OwesARisenCount);
    if upper && risen {
        State::New
    } else {
        State::Owed
    }
}

/// Returns whether `breach`, a base's, is paid against the breaches that
/// the head's strict and lenient readings find, an external package that it
/// reaches by the names of the head's packages that `packages` pairs with
/// it: a certain breach where the lenient reading has none of its
/// identity, and a possible one where the strict reading has none (7.6).
#[must_use]
pub fn is_paid(breach: &Breach, on_strict: &Found, on_lenient: &Found, packages: &Paired) -> bool {
    let same_reading = match breach.certainty {
        Certainty::Certain => on_lenient,
        Certainty::Possible => on_strict,
    };
    #[cfg(test)]
    let same_reading =
        if super::super::fault::carries(super::super::fault::Fault::PaysOnTheStrictReading) {
            on_strict
        } else {
            same_reading
        };
    let heads = package(&breach.identity).map_or_else(Vec::new, |name| packages.heads(name));
    found(&breach.identity, same_reading, &heads).is_none()
}
