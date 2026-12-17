// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each rule that speaks for one unit, a local file's or a template's instance, held to that unit on a head: an end of it that lies inside the unit is read, on every graph, as its intersection with the unit, and a rule of which neither end does is told `outside` and judged on no graph (15.5 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Atoms, Certainty, Followed, Graph, Role, Selector, Set, Signs};
use rules::{Declaration, Form, Grain, Place, Rule, Subject, Universe, universe_set};

use crate::findings::Emptied;
use crate::resolve::{Found, Says};

/// A rule that speaks for one unit: its id, the unit's name, and, of a
/// template's instance, the rule that gives it: the template's code, its
/// id in the template and where it is declared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Within {
    /// The rule's id.
    pub rule: String,
    /// The unit's name.
    pub unit: String,
    /// Of a template's instance, the code of a finding about the template,
    /// the rule's id in it, and where it is declared.
    pub given: Option<(String, String, Place)>,
}

/// What the rules that speak for one unit are on a head: each held to its
/// unit, by its id; each with no end in its unit, with why; and the
/// findings `outside`, of a local file's rule once and of a template's rule
/// once, whatever the number of its instances that fall outside.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Each rule held to its unit, by its id: the rule judged in place of
    /// the one declared.
    pub narrowed: BTreeMap<String, Rule>,
    /// Each rule judged on no graph, with why.
    pub refused: Vec<(Declaration, String)>,
    /// The findings of the declarations, in the order of their places.
    pub found: Vec<Found>,
}

/// Why a rule that speaks of no pair with an end in its unit is judged on
/// no graph.
const OUTSIDE: &str = "The rule speaks for one unit, and no end of it, an acyclic rule's members or a forbid's first set or second, holds only files of that unit on the head, so it speaks of pairs with no end there and is not judged.";

/// Returns the rules of `scoped`, of `rules`, held to their units on the head
/// whose atoms are `atoms`, each universe and each glob and kind of the ends
/// asked through them: an end of a rule lies inside its unit where, read with
/// every possible edge at a positive place within the rule's universe, it holds
/// files of the unit alone, and no external package or missing name, and one
/// that names `self` or `siblings(self)`, read with no member in hand, never
/// does; the subject first, then a forbid's second set. That end is narrowed to
/// the unit, its files, or the units inside it of a subject of units; a rule of
/// which neither end lies inside is refused, and told (15.5 of
/// `docs/spec/rules.md`).
#[must_use]
pub fn within<R: Role>(atoms: &Atoms<'_, R>, scoped: &[Within], rules: &[Declaration]) -> Held {
    let graph = atoms.graph();
    let mut held = Held::default();
    let mut told: Vec<(String, String)> = Vec::new();
    let mut units: BTreeMap<&str, Set<R>> = BTreeMap::new();
    let mut universes: Vec<(&Universe, Set<R>)> = Vec::new();
    let by_id = rules.iter().map(|rule| (rule.rule.id.as_str(), rule));
    let by_id: BTreeMap<&str, &Declaration> = by_id.collect();
    for each in scoped {
        let Some(declared) = by_id.get(each.rule.as_str()).copied() else {
            continue;
        };
        let universe = &declared.rule.universe;
        if !universes.iter().any(|(read, _)| *read == universe) {
            universes.push((universe, universe_set(atoms, universe)));
        }
        let within = universes.iter().find(|(read, _)| *read == universe);
        let Some((_, within)) = within else {
            continue;
        };
        let unit = units
            .entry(&each.unit)
            .or_insert_with(|| files_of(graph, &each.unit));
        match narrowed(atoms, &declared.rule, (&each.unit, unit), within) {
            Scope::Inside(rule) => {
                held.narrowed.insert(each.rule.clone(), *rule);
            }
            Scope::Outside => {
                held.refused.push((declared.clone(), OUTSIDE.to_owned()));
                held.found.extend(outside(each, declared, &mut told));
            }
        }
    }
    held.found.sort();
    held
}

/// Returns the finding `outside` of `declared`, the rule of `each`, of no
/// end in its unit: of a local file's rule, at its place; of a template's,
/// about the template, at its rule's place, once, as `told`, the rules of
/// templates told, says.
fn outside(
    each: &Within,
    declared: &Declaration,
    told: &mut Vec<(String, String)>,
) -> Option<Found> {
    let (code, place) = match &each.given {
        Some((code, id, place)) => {
            let key = (code.clone(), id.clone());
            if told.contains(&key) {
                return None;
            }
            told.push(key);
            (code.clone(), place.clone())
        }
        None => (each.rule.clone(), declared.place.clone()?),
    };
    Some(Found {
        place,
        code,
        says: Says::Outside(None, each.unit.clone()),
        why: None,
        fix: None,
        alone: Emptied::Nothing,
    })
}

/// Returns the files of the unit named `name` on `graph`.
fn files_of<R: Role>(graph: &Graph<'_, R>, name: &str) -> Set<R> {
    let every = Followed::up_to(rules_point());
    let signs = widest(&every);
    Selector::unit(name)
        .set(graph, signs, None)
        .map_or_else(|_| Set::of_files([], []), |set| set.into_files(graph))
}

/// Returns the point up to which the files of a unit are read: any, since
/// a unit's files follow no edge.
const fn rules_point() -> graph::Point {
    graph::Point::Mentioned
}

/// Returns the signs that read a set at its widest: every possible edge at
/// a positive place, and the certain ones alone at a negative place.
const fn widest(followed: &Followed) -> Signs<'_> {
    Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed,
    }
}

/// What a rule that speaks for one unit is on a head.
enum Scope {
    /// An end of it lies inside the unit: the rule with that end narrowed
    /// to the unit.
    Inside(Box<Rule>),
    /// Neither end lies inside the unit.
    Outside,
}

/// Returns `rule`, of the unit named `name` whose files are `unit`, held
/// to that unit on the graph of `atoms`, its sets read through them within
/// `universe`, the files of its universe; an end that cannot be read with
/// no member in hand lies inside no unit.
fn narrowed<R: Role>(
    atoms: &Atoms<'_, R>,
    rule: &Rule,
    (name, unit): (&str, &Set<R>),
    universe: &Set<R>,
) -> Scope {
    let graph = atoms.graph();
    let signs = widest(&rule.followed);
    // An end that names `self` or `siblings(self)` cannot be read with no
    // member in hand: it lies inside no unit.
    let inside = |set: &Selector| -> bool {
        let Ok(read) = atoms.set_within(set, signs, None, universe) else {
            return false;
        };
        let foreign = read.externals().next().is_some() || read.missing().next().is_some();
        let files: Vec<_> = read.into_files(graph).files(graph).collect();
        !foreign && files.iter().all(|file| unit.holds_file(graph, *file))
    };
    let own = Selector::unit(name).files();
    let mut held = rule.clone();
    match &mut held.form {
        Form::Forbid { subject, to, .. } => {
            if inside(&subject.set) {
                narrow(graph, subject, (name, unit), &own);
            } else if inside(to) {
                *to = to.clone().and(own);
            } else {
                return Scope::Outside;
            }
        }
        Form::Acyclic { subject, .. } => {
            if !inside(&subject.set) {
                return Scope::Outside;
            }
            narrow(graph, subject, (name, unit), &own);
        }
    }
    Scope::Inside(Box::new(held))
}

/// Narrows `subject` to the unit named `name`, whose files are `unit` and
/// whose selector of files is `own`: a subject of files to its files of the
/// unit, and one of units to the units whose files the unit holds, so that
/// its grain stays its sort.
fn narrow<R: Role>(
    graph: &Graph<'_, R>,
    subject: &mut Subject,
    (name, unit): (&str, &Set<R>),
    own: &Selector,
) {
    match subject.grain {
        Grain::Files => subject.set = subject.set.clone().and(own.clone()),
        Grain::Units => {
            let inside = graph.units().filter_map(|held| {
                let named = graph.unit_name(held)?;
                let files = files_of(graph, named);
                let mut each = files.files(graph).peekable();
                let some = each.peek().is_some();
                (some && each.all(|file| unit.holds_file(graph, file))).then_some(named)
            });
            let units = inside
                .map(Selector::unit)
                .reduce(Selector::or)
                .unwrap_or_else(|| Selector::unit(name));
            subject.set = subject.set.clone().and(units);
        }
    }
}
