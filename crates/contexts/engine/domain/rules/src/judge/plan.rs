// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each rule asks on one reading, its members and its second set, and the rules grouped by the view that they follow, so that each group shares one closure.

use std::collections::BTreeMap;
use std::rc::Rc;

use graph::{Cut, Followed, Role, Selector, Set, Unbound};

use super::Reading;
use super::asked::{Asked, Held, Subjected};
use super::{alone, naming, reaching};
use crate::rule::{Forbids, Form, Grain, Rule};
use crate::verdict::Found;

/// What one rule asks on one reading: its universe, its members, and what
/// they must not reach or name, or that they are judged against each other.
pub(super) struct Ask<R: Role> {
    /// The rule's place in the rule set.
    pub(super) rule: usize,
    /// The number of its universe.
    pub(super) universe: usize,
    /// What its members are asked under.
    pub(super) subject: Subjected,
    /// Its members, in the order of their names; none held where
    /// `by_set` says that they are read from the subject's set.
    pub(super) members: Rc<[Held<R>]>,
    /// Whether its members are each file of the subject's set, read from
    /// the set where they are judged and not held: a forbid with
    /// `direct = true` at the grain of files whose one second set holds
    /// files alone, of which only a member that names one can breach.
    pub(super) by_set: bool,
    /// What its members are judged against.
    pub(super) target: Target<R>,
    /// The grants of a forbid with `direct = true`, each the numbers of
    /// the sets asked of its path and of its `to`.
    pub(super) granted: Vec<(usize, usize)>,
}

/// What a rule's members are judged against.
pub(super) enum Target<R: Role> {
    /// A forbid's second set, one for every member: the number of the set
    /// asked.
    Static(usize),
    /// A forbid's second set for each member, in their order: one that
    /// names the member in hand.
    PerMember(Vec<Set<R>>),
    /// Each other: an acyclic rule's members.
    Members,
}

/// What a group of rules shares: their universe's number, and what they
/// follow, by its point and its labels.
type Shared = (usize, graph::Point, Vec<String>);

/// The asks of a group of rules: those judged on one closure of their view,
/// and the forbids that avoid a set or have a cut, of which that closure
/// shows only which may be broken.
struct Group<R: Role> {
    /// The asks judged together.
    together: Vec<Ask<R>>,
    /// The asks judged each alone.
    apart: Vec<Ask<R>>,
}

impl<R: Role> Default for Group<R> {
    fn default() -> Self {
        Self {
            together: Vec::new(),
            apart: Vec::new(),
        }
    }
}

/// Returns what `reading` finds of each rule of `rules` that `which` names,
/// in their order, each found by its identity with its proof; nothing for
/// a rule that it does not name; [`Unbound`] for a rule whose subject names
/// the member in hand. A group of rules whose closure on files would take
/// more than `pays` words is asked of the unit graph first. A rule with a
/// cut in `cuts`, at its own place, and a rule on reaching with a set to
/// avoid are each judged alone, on their own view, and only where the
/// closure of its group shows that it may be broken: a forbid as
/// [`reaching::hit`] says, and an acyclic rule where its group finds a
/// breach without the cut and the set to avoid, since neither adds one.
pub(super) fn found<R: Role>(
    asked: &mut Asked<'_, R>,
    rules: &[Rule],
    reading: Reading,
    (which, cuts): (&[bool], &[&Cut<R>]),
    pays: usize,
) -> Vec<Result<Found<R>, Unbound>> {
    let none = Cut::of([]);
    let mut found: Vec<Result<Found<R>, Unbound>> =
        rules.iter().map(|_| Ok(Found::new())).collect();
    let mut groups: BTreeMap<Shared, Group<R>> = BTreeMap::new();
    let mut again: Vec<usize> = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        if !which.get(at).copied().unwrap_or(false) {
            continue;
        }
        let ask = match planned(asked, rule, at, reading) {
            Ok(ask) => ask,
            Err(unbound) => {
                set(&mut found, at, Err(unbound));
                continue;
            }
        };
        let cut = cuts.get(at).copied().unwrap_or(&none);
        let apart = match &rule.form {
            Form::Forbid {
                forbids: Forbids::Naming,
                ..
            } => {
                let one = naming::found(asked, rule, reading, &ask, cut);
                set(&mut found, at, Ok(one));
                continue;
            }
            Form::Forbid { avoiding, .. } => {
                if avoiding.as_ref().is_some_and(Selector::names_a_member) {
                    set(&mut found, at, Err(Unbound));
                    continue;
                }
                avoiding.is_some() || !cut.is_empty()
            }
            Form::Acyclic { avoiding, .. } => {
                if avoiding.as_ref().is_some_and(Selector::names_a_member) {
                    set(&mut found, at, Err(Unbound));
                    continue;
                }
                if !cut.is_empty() || avoiding.is_some() {
                    again.push(at);
                }
                false
            }
        };
        let labels = rule.followed.labels().map(str::to_owned).collect();
        let shared = (ask.universe, rule.followed.point(), labels);
        let group = groups.entry(shared).or_default();
        if apart {
            group.apart.push(ask);
        } else {
            group.together.push(ask);
        }
    }
    for ((universe, point, labels), group) in groups {
        let named: Vec<&str> = labels.iter().map(String::as_str).collect();
        let followed = Followed::naming(point, &named);
        let view = asked.view(universe, reading.positive(), &followed);
        for (at, one) in reaching::found(asked, rules, &view, group.together, pays) {
            set(&mut found, at, Ok(one));
        }
        for ask in reaching::hit(asked, &view, group.apart, pays) {
            let at = ask.rule;
            let cut = cuts.get(at).copied().unwrap_or(&none);
            let one = alone::found(asked, rules, reading, ask, (cut, pays));
            set(&mut found, at, one);
        }
    }
    for at in again {
        let broken = found
            .get(at)
            .is_some_and(|one| one.as_ref().is_ok_and(|one| !one.is_empty()));
        let cut = cuts.get(at).copied().unwrap_or(&none);
        let (Some(rule), true) = (rules.get(at), broken) else {
            continue;
        };
        let one = ask(asked, rule, at, reading)
            .and_then(|ask| alone::found(asked, rules, reading, ask, (cut, pays)));
        set(&mut found, at, one);
    }
    found
}

/// Puts `one` at `at` of `found`.
fn set<R: Role>(
    found: &mut [Result<Found<R>, Unbound>],
    at: usize,
    one: Result<Found<R>, Unbound>,
) {
    if let Some(slot) = found.get_mut(at) {
        *slot = one;
    }
}

/// Returns what `rule`, at `at` of its rule set, asks on `reading`.
///
/// # Errors
///
/// Returns [`Unbound`] where its subject names the member in hand.
pub(super) fn ask<R: Role>(
    asked: &mut Asked<'_, R>,
    rule: &Rule,
    at: usize,
    reading: Reading,
) -> Result<Ask<R>, Unbound> {
    let universe = asked.universe(&rule.universe);
    let followed = &rule.followed;
    let subject = rule.form.subject();
    let (subjected, members) = asked.members(subject, universe, reading, followed)?;
    let target = match &rule.form {
        Form::Forbid { to, .. } if to.names_a_member() => {
            let (_, flipped) = asked.members(subject, universe, reading.flipped(), followed)?;
            let signs = reading.signs(followed);
            Target::PerMember(asked.in_hand(to, universe, signs, (&members, &flipped)))
        }
        Form::Forbid { to, .. } => Target::Static(asked.set(to, universe, reading, followed)?),
        Form::Acyclic { .. } => Target::Members,
    };
    Ok(Ask {
        rule: at,
        universe,
        subject: subjected,
        members,
        by_set: false,
        target,
        granted: granted(asked, rule, universe, reading)?,
    })
}

/// Returns the grants of `rule`, a forbid with `direct = true`, each the
/// numbers of the sets of its path and of its `to`, asked within the
/// universe numbered `universe` at the place of the other sign, as a
/// second set's part after `except` is; none for another rule (13.5 of
/// `docs/spec/rules.md`).
///
/// # Errors
///
/// Returns [`Unbound`] where a set of a grant names the member in hand.
fn granted<R: Role>(
    asked: &mut Asked<'_, R>,
    rule: &Rule,
    universe: usize,
    reading: Reading,
) -> Result<Vec<(usize, usize)>, Unbound> {
    let Form::Forbid { granted, .. } = &rule.form else {
        return Ok(Vec::new());
    };
    let (flipped, followed) = (reading.flipped(), &rule.followed);
    granted
        .iter()
        .map(|grant| {
            let path = asked.set(&grant.path, universe, flipped, followed)?;
            Ok((path, asked.set(&grant.to, universe, flipped, followed)?))
        })
        .collect()
}

/// Returns what [`ask`] returns, for the rules judged together; of a
/// forbid with `direct = true` at the grain of files whose one second set
/// holds files alone, with members read from the subject's set and not
/// held, for [`naming::found`], which reads them so.
///
/// # Errors
///
/// Returns [`Unbound`] where its subject names the member in hand.
fn planned<R: Role>(
    asked: &mut Asked<'_, R>,
    rule: &Rule,
    at: usize,
    reading: Reading,
) -> Result<Ask<R>, Unbound> {
    let universe = asked.universe(&rule.universe);
    let followed = &rule.followed;
    let subject = rule.form.subject();
    if let Form::Forbid {
        to,
        forbids: Forbids::Naming,
        ..
    } = &rule.form
        && subject.grain == Grain::Files
        && !to.names_a_member()
    {
        let second = asked.set(to, universe, reading, followed)?;
        let files_alone = asked
            .get(second)
            .is_some_and(|set| set.externals().next().is_none() && set.missing().next().is_none());
        if files_alone {
            let set = asked.set(&subject.set, universe, reading, followed)?;
            return Ok(Ask {
                rule: at,
                universe,
                subject: (set, subject.grain),
                members: Rc::from(Vec::new()),
                by_set: true,
                target: Target::Static(second),
                granted: granted(asked, rule, universe, reading)?,
            });
        }
    }
    ask(asked, rule, at, reading)
}
