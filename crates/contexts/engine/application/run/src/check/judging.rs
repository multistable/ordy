// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules judged on a head and on each graph of its base: each rule's verdict on the head and its counts, whether the check refuses the change, what of each declaration matches nothing, and the breaches that it names, each of the head's with its state and, where it is new, its cause (section 7 of `docs/spec/rules.md`: 7.11 and 7.12 for the files that a move pairs, 7.13 for several bases). No more than the named ones are built: every other is counted (4.1 of `docs/spec/check.md`).

use std::collections::{BTreeMap, BTreeSet};

use declarations::Placed;
use graph::{
    Alignment, Atoms, Base, Certainty, Graph, Head, Selector, Set, Signs, UnitId, nameable,
};
use rules::{
    Changes, Declaration, Grain, Handle, Mode, Rule, Split, Standing, Verdict as Judged, declared,
    undecided, unimportable,
};

use super::answer::{Finding, Judgement, Misdeclared, Paid, Totals, Undecided, Verdict, Wrong};
use super::aside::{SetAside, set_aside, taking_nothing};
use super::finding::{accepting, at_an_ignored_path, found};
use crate::build::IgnoredAt;

/// Why a rule that names the member in hand where none is given is judged
/// on no graph (1.33 of `docs/spec/rules.md`, 4.3 of
/// `docs/spec/selector.md`).
const UNBOUND: &str = "The rule holds `self` or `siblings(self)` where no member is in hand: in the set that gives its members, or in the set to avoid. Name that set by its paths, units and kinds, and keep the two for the second set.";

#[cfg(test)]
thread_local! {
    /// How many members this thread's rules read, each time that they
    /// collected one or compared one, asking whether a unit above one of
    /// their members is a member too.
    static MEMBERS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many members this thread's rules read, collecting them or
/// comparing them, asking whether a unit above one of their members is a
/// member too, and starts the count again.
#[cfg(test)]
pub(crate) fn members_read() -> usize {
    MEMBERS_READ.with(std::cell::Cell::take)
}

/// Counts one member read, collected or compared.
fn member_read() {
    #[cfg(test)]
    MEMBERS_READ.with(|read| read.set(read.get() + 1));
}

/// Returns the units of `set` on `head`, in the order of their ids, each
/// counted as read.
fn members(set: &Set<Head>, head: &Graph<'_, Head>) -> Vec<UnitId<Head>> {
    set.units(head).inspect(|_| member_read()).collect()
}

/// What [`ruled_with`] judges: the declared rules and those that units
/// make, each rule held to its unit, by its id, judged in place of the one
/// declared (15.5 of `docs/spec/rules.md`), and the exceptions and the
/// accepts placed (section 16 there), each with whether the base declares
/// it too; the rules judged on no graph with why, and the findings of the
/// declarations that units raise.
pub(crate) type Ruling<'r> = (
    (
        &'r [Declaration],
        &'r [Declaration],
        &'r BTreeMap<String, Rule>,
        (&'r [Placed], &'r [bool]),
    ),
    &'r [(Declaration, String)],
    Vec<Misdeclared>,
);

/// Why a rule whose members are units that nest is judged on no graph
/// (13.10 of `docs/spec/rules.md`).
const NEST: &str = "The rule's members are units, and two of them nest, so that a file would stand for two members:";

/// How many rules, new breaches, owed breaches and paid breaches a check
/// names, of each: it counts the rest. Which it names is its producer's
/// choice (2.2 of `docs/spec/record.md`): `ordy check` names 20 at most,
/// and an answer recorded to be compared names every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// The first ones, at most this many of each.
    AtMost(usize),
    /// Every one.
    Every,
}

impl Named {
    /// Returns how many of each are named at most.
    pub(crate) const fn most(self) -> usize {
        match self {
            Self::AtMost(most) => most,
            Self::Every => usize::MAX,
        }
    }
}

/// What the rules of a check say of its head and its bases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ruled {
    /// Whether the check refuses the change: a rule refuses it as its mode
    /// says, or a declaration matches nothing (5.1 of
    /// `docs/spec/check.md`).
    pub(crate) refuses: bool,
    /// How many rules and breaches there are, named or not.
    pub(crate) totals: Totals,
    /// The judgements of the rules that are named, in the order of their
    /// ids.
    pub(crate) rules: Vec<Judgement>,
    /// The findings of the declarations, in the order of their places, the
    /// file and then the line, and of one rule its patterns before the rule
    /// itself.
    pub(crate) declarations: Vec<Misdeclared>,
    /// The new breaches that are named, in the order of their codes and
    /// then their fingerprints.
    pub(crate) new: Vec<Finding>,
    /// The owed breaches that are named, the first ones in the same order.
    pub(crate) owed: Vec<Finding>,
    /// The base's breaches that the head pays and that are named, the
    /// first ones in the same order.
    pub(crate) paid: Vec<Paid>,
}

/// The moves that take files of a base to the head's, each from a path of
/// the base to a path of the head (7.11 of `docs/spec/rules.md`).
pub(crate) type Moves = Vec<(String, String)>;

/// One rule of a check: its place among those judged and what it counts,
/// or why it was judged on no graph; and what its exceptions mask and
/// whether an accept names it.
struct Each<'r> {
    /// The rule.
    rule: &'r Declaration,
    /// What it counts, or why it counts nothing.
    stands: Result<(usize, Standing), String>,
    /// The imports that its exceptions mask on the head, where it has one,
    /// and whether an accept names it.
    aside: (Option<usize>, bool),
}

impl Each<'_> {
    /// Returns whether the rule refuses the change, as its mode says: in
    /// `report`, never; in `hold`, where it was judged on no graph or has a
    /// new certain breach, and, where it holds possible breaches too, a new
    /// possible one (5.1 of `docs/spec/check.md`).
    const fn refuses(&self) -> bool {
        match (self.rule.mode, &self.stands) {
            (Mode::Report, _) => false,
            (Mode::Hold | Mode::HoldPossible, Err(_)) => true,
            (Mode::Hold, Ok((_, standing))) => standing.new.certain > 0,
            (Mode::HoldPossible, Ok((_, standing))) => standing.new.total() > 0,
        }
    }

    /// Returns the place of the rule's group among the rules that are
    /// named, the rules of the first groups first: those with a new
    /// breach, so that the rule of each new breach named is named too;
    /// those that were not judged; those with any other breach; the rest.
    const fn group(&self) -> u8 {
        match &self.stands {
            Ok((_, standing)) if standing.new.total() > 0 => 0,
            Err(_) => 1,
            Ok((_, standing)) if standing.owed.total() + standing.paid.total() > 0 => 2,
            Ok(_) => 3,
        }
    }

    /// Returns the rule's judgement on `head`, whose files that install
    /// names are `installers`.
    fn judgement(&self, head: &Graph<'_, Head>, installers: &[String]) -> Judgement {
        let id = self.rule.rule.id.clone();
        let (mode, place) = (self.rule.mode, self.rule.place.clone());
        match &self.stands {
            Ok((_, standing)) => Judgement {
                id,
                mode,
                place,
                verdict: Some(verdict(standing.verdict)),
                new: standing.new,
                owed: standing.owed,
                paid: standing.paid,
                undecided: undecided(head, &self.rule.rule).map(|counted| Undecided {
                    total: counted.total,
                    installed: counted.installed,
                    caught: counted.caught,
                    in_a_module: counted.in_a_module,
                    extension_module: counted.extension_module,
                    no_module_name: counted.no_module_name,
                    installers: installers.to_vec(),
                }),
                refused: None,
                accepted: self.aside.1.then_some(standing.accepted),
                masked: self.aside.0,
            },
            Err(why) => Judgement {
                id,
                mode,
                place,
                verdict: None,
                new: Split::default(),
                owed: Split::default(),
                paid: Split::default(),
                undecided: None,
                refused: Some(why.clone()),
                accepted: None,
                masked: None,
            },
        }
    }
}

/// Returns the verdict of a judgment.
const fn verdict(judged: Judged) -> Verdict {
    match judged {
        Judged::Kept => Verdict::Kept,
        Judged::PossiblyBroken => Verdict::PossiblyBroken,
        Judged::Broken => Verdict::Broken,
    }
}

/// Returns the new breaches that a check names of `changes`, whose rules
/// stand at `places`, given in the order of their ids: the first lead of
/// each rule, then the second of each, and so on, until `named` holds them
/// (4.1 of `docs/spec/check.md`).
fn in_turn(changes: &Changes<'_>, places: &[usize], named: Named) -> Vec<Handle> {
    let of = |place: &usize| changes.leads(*place);
    let most = places.iter().map(|place| of(place).len()).max();
    (0..most.unwrap_or(0))
        .flat_map(|turn| places.iter().filter_map(move |place| of(place).get(turn)))
        .take(named.most())
        .copied()
        .collect()
}

/// Returns how many rules `each` holds and how many breaches of each
/// standing there are over those judged, the owed ones that no accept
/// takes on among them (16.6 of `docs/spec/rules.md`); and the places of
/// the rules judged, in their order.
fn totalled(each: &[Each<'_>]) -> (Totals, Vec<usize>) {
    let mut totals = Totals {
        rules: each.len(),
        ..Totals::default()
    };
    let mut places: Vec<usize> = Vec::new();
    for (place, standing) in each.iter().filter_map(|each| each.stands.as_ref().ok()) {
        places.push(*place);
        totals.new = totals.new.saturating_add(standing.new.total());
        totals.owed = totals.owed.saturating_add(standing.owed.total());
        let unaccepted = &mut totals.unaccepted;
        let (owed, accepted) = (standing.owed, standing.accepted);
        let less = |owed: usize, accepted: usize| owed.saturating_sub(accepted);
        unaccepted.certain = unaccepted
            .certain
            .saturating_add(less(owed.certain, accepted.certain));
        unaccepted.possible = unaccepted
            .possible
            .saturating_add(less(owed.possible, accepted.possible));
        totals.paid = totals.paid.saturating_add(standing.paid.total());
    }
    (totals, places)
}

/// Returns the first items that `of` gives of the rule at each of `places`
/// in turn, as many as `most` names, given how many more may be named.
fn first<T>(places: &[usize], most: Named, of: impl Fn(usize, usize) -> Vec<T>) -> Vec<T> {
    let mut named: Vec<T> = Vec::new();
    for place in places {
        let left = most.most().saturating_sub(named.len());
        named.extend(of(*place, left));
    }
    named
}

/// Returns the findings of the declaration of `rule` on the head whose atoms
/// are `head`: each of its patterns that matches nothing, and then the rule,
/// where it does (1.23 to 1.26 of `docs/spec/rules.md`), and then the rule
/// again, where it is a forbid that the head could never breach, whose
/// second set names no module and no file that an edge comes into (1.39
/// there); none of a default rule, which holds no pattern and is declared
/// by no file (11.6 there).
fn nothing(head: &Atoms<'_, Head>, rule: &Declaration) -> Vec<Misdeclared> {
    let (Some(place), Ok(unmatched)) = (&rule.place, declared(&rule.rule, head)) else {
        return Vec::new();
    };
    let graph = head.graph();
    let unnamed = unimportable(&rule.rule, head)
        .and_then(|file| graph.path(file))
        .map(|path| Wrong::Unimportable(Selector::written_path(path), nameable(path)));
    unmatched
        .into_iter()
        .map(Wrong::Unmatched)
        .chain(unnamed)
        .map(|what| Misdeclared {
            code: rule.rule.id.clone(),
            place: place.clone(),
            what,
            related: Vec::new(),
        })
        .collect()
}

/// Returns the two units of the subject of `rule` on `head` of which the
/// first holds the second, where the rule's members are units and two of
/// them nest: such a rule is judged on no graph (13.10 of
/// `docs/spec/rules.md`). The members come in the order of their names,
/// which is the order of their ids, so that whether a unit above one is a
/// member is found by halves.
fn nesting(head: &Graph<'_, Head>, rule: &Rule) -> Option<(String, String)> {
    let subject = rule.form.subject();
    if subject.grain != Grain::Units || !subject.set.names_units() {
        return None;
    }
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &rule.followed,
    };
    // The set is read once, here, and kept by no name.
    let units = members(&subject.set.set(head, signs, None).ok()?, head);
    let member = |outer: UnitId<Head>| {
        let compared = units.binary_search_by(|unit| {
            member_read();
            unit.cmp(&outer)
        });
        compared.is_ok()
    };
    units.iter().find_map(|unit| {
        let mut above = head.unit_parent(*unit);
        while let Some(outer) = above {
            if member(outer) {
                let name = |unit| head.unit_name(unit).unwrap_or_default().to_owned();
                return Some((name(outer), name(*unit)));
            }
            above = head.unit_parent(outer);
        }
        None
    })
}

/// Returns `found`, the findings of the declarations, in the order of
/// their places, the file and then the line; of one rule, as they come.
fn by_place(found: impl Iterator<Item = Misdeclared>) -> Vec<Misdeclared> {
    let mut found: Vec<Misdeclared> = found.collect();
    found.sort_by(|one, other| one.place.cmp(&other.place));
    found
}

/// Returns the alignment of `head` with each of `bases`, through its moves.
fn aligned<'g, 'b>(
    head: &Graph<'g, Head>,
    bases: &'b [(Graph<'g, Base>, &Moves)],
) -> Vec<Alignment<'g, 'b>> {
    bases
        .iter()
        .map(|(base, moves)| {
            let pairs = moves.iter().map(|(from, to)| (from.as_str(), to.as_str()));
            Alignment::of(*base, *head).moved(pairs)
        })
        .collect()
}

/// Returns `rules` sorted out: those judged; those judged on no graph,
/// with why: a rule misplaced, and a rule whose member units nest; and a
/// finding of the declarations of each of the second (13.10 of
/// `docs/spec/rules.md`).
fn sorted_out<'r>(
    head: &Graph<'_, Head>,
    rules: impl Iterator<Item = &'r Declaration>,
) -> (
    Vec<&'r Declaration>,
    Vec<(&'r Declaration, String)>,
    Vec<Misdeclared>,
) {
    let mut nested: Vec<Misdeclared> = Vec::new();
    let mut unjudged: Vec<(&Declaration, String)> = Vec::new();
    let mut judged: Vec<&Declaration> = Vec::new();
    for rule in rules {
        if let Some(place) = rule.rule.misplaced() {
            unjudged.push((rule, place.to_string()));
        } else if let (Some((outer, inner)), Some(place)) = (nesting(head, &rule.rule), &rule.place)
        {
            unjudged.push((rule, format!("{NEST} `{outer}` holds `{inner}`.")));
            nested.push(Misdeclared {
                code: rule.rule.id.clone(),
                place: place.clone(),
                what: Wrong::UnitsNest(outer, inner),
                related: Vec::new(),
            });
        } else {
            judged.push(rule);
        }
    }
    (judged, unjudged, nested)
}

/// Returns what `rules` say of the head compared with each of `bases`, one
/// at least, each with the moves that take its files to the head's (7.11
/// and 7.12 of `docs/spec/rules.md`): a rule that holds missing names where
/// 1.38 there refuses them is judged on no graph, and says where; each
/// other rule is judged on the head and on each base, as 7.13 there joins
/// several bases, its breaches counted new, owed and paid; the breaches
/// that the check names are found, with the cause of each new one; the
/// missing imports that a rule leaves undecided, with the head's files that
/// install names, the first of `outside`; each finding of a missing import
/// whose file would stand at an ignored path with the rule that ignores it,
/// the second; and what of the declaration of each rule judged matches
/// nothing. Of `rules`, `refused`, rules judged on no graph with why, and
/// `found`, the findings of the declarations that units raise: a declared
/// rule whose members are units that nest is judged on no graph too, with a
/// finding of its own (13.10 of `docs/spec/rules.md`). `atoms` are the
/// head's atoms, through which what of a declaration matches nothing is
/// asked; and `most`, how many of each it names.
pub(crate) fn ruled_with(
    atoms: &Atoms<'_, Head>,
    bases: &[(Graph<'_, Base>, &Moves)],
    ((rules, made, narrowed, asides), refused, misdeclared): Ruling<'_>,
    ((installers, ignored), most): ((&[String], &[IgnoredAt]), Named),
) -> Ruled {
    let head = atoms.graph();
    // A rule that units make is no declaration of its own: what of it
    // names nothing is told of its units (13.9 of `docs/spec/rules.md`).
    let made_ids: BTreeSet<&str> = made.iter().map(|rule| rule.rule.id.as_str()).collect();
    let (judged, mut unjudged, nested) = sorted_out(head, rules.iter().chain(made));
    unjudged.extend(refused.iter().map(|(rule, why)| (rule, why.clone())));
    let within = |rule: &&Declaration| narrowed.get(&rule.rule.id).unwrap_or(&rule.rule).clone();
    let asked: Vec<Rule> = judged.iter().map(within).collect();
    let aligned = aligned(head, bases);
    let set = set_aside(head, &aligned, &asked, asides);
    let changes = Changes::set_aside(head, &aligned, (&asked, &set.asides));
    let stands = judged.iter().enumerate().map(|(place, rule)| Each {
        rule,
        stands: changes
            .standing(place)
            .map(|standing| (place, standing))
            .ok_or_else(|| UNBOUND.to_owned()),
        aside: set.of(place),
    });
    let unjudged = unjudged.into_iter().map(|(rule, why)| Each {
        rule,
        stands: Err(why),
        aside: (None, false),
    });
    let mut each: Vec<Each<'_>> = stands.chain(unjudged).collect();
    each.sort_by(|one, other| one.rule.rule.id.cmp(&other.rule.rule.id));

    let (totals, places) = totalled(&each);
    let found = |handles: &[Handle]| -> Vec<Finding> {
        let built = changes.built(handles);
        let found = handles.iter().zip(&built).filter_map(|(handle, built)| {
            let rule = built.breach.identity.rule();
            let place = judged.iter().position(|each| each.rule.id == rule)?;
            let accept = accepting(&set, place, (&changes, handle));
            let finding = found(head, judged.get(place)?, (built, handle.state, accept))?;
            Some(at_an_ignored_path(finding, (head, ignored)))
        });
        let mut found: Vec<Finding> = found.collect();
        found.sort_by(|one, other| {
            (&one.code, &one.fingerprint).cmp(&(&other.code, &other.fingerprint))
        });
        found
    };
    let declarations = by_place(
        each.iter()
            .filter(|each| each.stands.is_ok())
            .filter(|each| !made_ids.contains(each.rule.rule.id.as_str()))
            .flat_map(|each| nothing(atoms, each.rule))
            .chain(misdeclared)
            .chain(nested)
            .chain(told_of(&set, &changes))
            .chain(taking_nothing(&set, (&asked, &changes), &places)),
    );
    let paid = first(&places, most, |place, many| changes.paid(place, many));
    let mut named: Vec<&Each<'_>> = each.iter().collect();
    named.sort_by_key(|each| each.group());
    named.truncate(most.most());
    named.sort_by(|one, other| one.rule.rule.id.cmp(&other.rule.rule.id));
    Ruled {
        refuses: each.iter().any(Each::refuses)
            || declarations.iter().any(|found| found.what.refuses()),
        totals,
        rules: named
            .into_iter()
            .map(|each| each.judgement(head, installers))
            .collect(),
        declarations,
        new: found(&in_turn(&changes, &places, most)),
        owed: found(&first(&places, most, |place, many| {
            changes.owed(place, many)
        })),
        paid: paid.iter().map(paid_of).collect(),
    }
}

/// Returns the findings of what sets nothing aside in `set`, but of a rule
/// that `changes` judges on no graph: what such a rule sets aside is told
/// nothing (16.7 of `docs/spec/rules.md`).
fn told_of(set: &SetAside, changes: &Changes<'_>) -> Vec<Misdeclared> {
    let judged =
        |place: &Option<usize>| place.is_none_or(|place| changes.standing(place).is_some());
    let found = set.found.iter().filter(|(place, _)| judged(place));
    found.map(|(_, found)| found.clone()).collect()
}

/// Returns the base's breach of `identity`, which the head pays.
fn paid_of(identity: &rules::Identity) -> Paid {
    Paid {
        code: identity.rule().to_owned(),
        fingerprint: identity.fingerprint().map(str::to_owned),
    }
}
