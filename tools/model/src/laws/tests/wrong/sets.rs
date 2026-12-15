// SPDX-License-Identifier: MIT OR Apache-2.0
//! Implementations each wrong in one place of the sets that hold packages or units, and of a set to avoid, so that each law of `laws/sets.rs` is seen to fail at the statement that the place breaks; and one wrong for the sign of a set to avoid.

use std::collections::BTreeSet;

use crate::graph::{Files, Graph};
use crate::laws::{Implementation, Model};
use crate::rules::{Breach, Declared, Form, Holds, Judgment, OnUnits, Rule, State, Subject};
use crate::selector::{Node, Own, Refused, Selector, Set, Unbound};

/// The one place in which each implementation is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wrong {
    /// A reach and a dependents avoid nothing: selector 3.21.
    AvoidsNothing,
    /// A reach and a dependents leave out what they avoid, the last of a
    /// route too: selector 3.22.
    LeavesOutTheLast,
    /// A reach and a dependents start at nothing that they avoid: selector
    /// 3.22.
    StartsAtNoneAvoided,
    /// A reach holds no package that its argument does not: selector 3.18.
    ReachesNoPackage,
    /// A package's importers are none: selector 3.14.
    ImportedByNone,
    /// The units of a set are its files: selector 7.1.
    UnitsAreFiles,
    /// The units of a set of units are none: selector 7.2.
    NoUnitsOfUnits,
    /// The files of a set are the set: selector 7.4.
    FilesKeepPackages,
    /// The union of two sets of units is one of files: selector 2.5.
    UnitsJoinAsFiles,
    /// A set holds the first package given alone: selector 1.5.
    FirstPackage,
    /// A selector is read with the two parts of an `intersect` swapped:
    /// selector 8.27.
    SwapsWhatItReads,
    /// The first operand of an operation has no parentheses: selector 8.27.
    NoParentheses,
    /// A relative path is read from the top: selector 8.25.
    ReadsFromTheTop,
    /// A reach is read with no set to avoid: selector 8.27.
    ReadsNoAvoided,
    /// A call is written with no point: selector 8.28.
    WritesNoPoint,
    /// A rule's sign is that of its sets with none to avoid: rules 4.5.
    SignOfNoneAvoided,
}

/// The model, but wrong in one place.
pub(crate) struct WrongSets(pub(crate) Wrong);

/// Returns `set` with each selector that it holds, at any depth, replaced by
/// what `at` gives for it, from the innermost.
fn rewritten(set: &Selector, at: &dyn Fn(Selector) -> Selector) -> Selector {
    let part = |inner: &Selector| Box::new(rewritten(inner, at));
    let own = |own: &Own| Own {
        avoiding: own.avoiding.as_ref().map(|avoided| part(avoided)),
        ..own.clone()
    };
    at(match set {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => set.clone(),
        Selector::Union(one, other) => Selector::Union(part(one), part(other)),
        Selector::Intersection(one, other) => Selector::Intersection(part(one), part(other)),
        Selector::Difference(one, other) => Selector::Difference(part(one), part(other)),
        Selector::Reach(set, given) => Selector::Reach(part(set), own(given)),
        Selector::Dependents(set, given) => Selector::Dependents(part(set), own(given)),
        Selector::Imports(set, point) => Selector::Imports(part(set), *point),
        Selector::Importers(set, point) => Selector::Importers(part(set), *point),
        Selector::Units(set) => Selector::Units(part(set)),
        Selector::Files(set) => Selector::Files(part(set)),
    })
}

/// Returns `selector` with no set to avoid, where it is a reach or a
/// dependents.
fn avoiding_nothing(mut selector: Selector) -> Selector {
    if let Selector::Reach(_, own) | Selector::Dependents(_, own) = &mut selector {
        own.avoiding = None;
    }
    selector
}

/// Returns `selector` with no point of its own, where it is a call that takes
/// one.
fn without_a_point(mut selector: Selector) -> Selector {
    if let Selector::Reach(_, own) | Selector::Dependents(_, own) = &mut selector {
        own.when = None;
    }
    if let Selector::Imports(_, when) | Selector::Importers(_, when) = &mut selector {
        *when = None;
    }
    selector
}

/// Returns `selector` where it avoids nothing, and otherwise less what it
/// avoids, its argument kept.
fn less_the_last(selector: Selector) -> Selector {
    if let Selector::Reach(part, own) | Selector::Dependents(part, own) = &selector
        && let Some(avoided) = &own.avoiding
    {
        let left = Selector::difference((**avoided).clone(), (**part).clone());
        return Selector::difference(selector, left);
    }
    selector
}

/// Returns `selector` where it avoids nothing, and otherwise its argument
/// joined to what it gives of the argument less what it avoids.
fn started_past(selector: Selector) -> Selector {
    let past = |part: &Selector, own: &Own| {
        own.avoiding
            .as_ref()
            .map(|avoided| Box::new(Selector::difference(part.clone(), (**avoided).clone())))
    };
    if let Selector::Reach(part, own) = &selector
        && let Some(past) = past(part, own)
    {
        return Selector::union((**part).clone(), Selector::Reach(past, own.clone()));
    }
    if let Selector::Dependents(part, own) = &selector
        && let Some(past) = past(part, own)
    {
        return Selector::union((**part).clone(), Selector::Dependents(past, own.clone()));
    }
    selector
}

/// Returns `selector` with a reach made the files of it, joined to its
/// argument.
fn reaching_files(selector: Selector) -> Selector {
    if let Selector::Reach(part, _) = &selector {
        let part = (**part).clone();
        return Selector::union(part, Selector::files_of(selector));
    }
    selector
}

/// Returns `selector` with the importers of a set made those of its files.
fn importers_of_files(selector: Selector) -> Selector {
    if let Selector::Importers(part, point) = selector {
        return Selector::Importers(Box::new(Selector::Files(part)), point);
    }
    selector
}

/// Returns `selector` with the units of a set made its files.
fn files_for_units(selector: Selector) -> Selector {
    if let Selector::Units(part) = selector {
        return Selector::Files(part);
    }
    selector
}

/// Returns `selector` with the files of a set made the set.
fn sets_for_files(selector: Selector) -> Selector {
    if let Selector::Files(part) = selector {
        return Selector::union(*part, Selector::Paths(Vec::new()));
    }
    selector
}

/// Returns `selector` with the union of two sets made one of files.
fn unions_of_files(selector: Selector) -> Selector {
    if let Selector::Union(one, other) = selector {
        return Selector::union(Selector::Union(one, other), Selector::Paths(Vec::new()));
    }
    selector
}

/// Returns `set` with no package but the first that `graph` gives.
fn first_package(graph: &Graph, set: Set) -> Set {
    let first = graph.externals().first().map(|edge| &edge.package);
    match set {
        Set::Files(nodes) => Set::Files(
            nodes
                .into_iter()
                .filter(|node| match node {
                    Node::File(_) | Node::Missing(_) => true,
                    Node::External(name) => Some(name) == first,
                })
                .collect(),
        ),
        Set::Units(names) => Set::Units(names),
    }
}

impl Implementation for WrongSets {
    fn select(&self, graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
        Ok(self.set(graph, selector)?.files(graph))
    }
    fn set(&self, graph: &Graph, selector: &Selector) -> Result<Set, Unbound> {
        let of = |at: &dyn Fn(Selector) -> Selector| Model.set(graph, &rewritten(selector, at));
        match self.0 {
            Wrong::AvoidsNothing => of(&avoiding_nothing),
            Wrong::LeavesOutTheLast => of(&less_the_last),
            Wrong::StartsAtNoneAvoided => of(&started_past),
            Wrong::ReachesNoPackage => of(&reaching_files),
            Wrong::ImportedByNone => of(&importers_of_files),
            Wrong::UnitsAreFiles => of(&files_for_units),
            Wrong::NoUnitsOfUnits => {
                if let Selector::Units(part) = selector
                    && matches!(Model.set(graph, part)?, Set::Units(_))
                {
                    return Ok(Set::Units(BTreeSet::new()));
                }
                Model.set(graph, selector)
            }
            Wrong::FilesKeepPackages => of(&sets_for_files),
            Wrong::UnitsJoinAsFiles => of(&unions_of_files),
            Wrong::FirstPackage => Ok(first_package(graph, Model.set(graph, selector)?)),
            Wrong::SignOfNoneAvoided
            | Wrong::SwapsWhatItReads
            | Wrong::NoParentheses
            | Wrong::ReadsFromTheTop
            | Wrong::ReadsNoAvoided
            | Wrong::WritesNoPoint => Model.set(graph, selector),
        }
    }
    fn read(&self, text: &str, base: &str) -> Result<Selector, Refused> {
        let base = if self.0 == Wrong::ReadsFromTheTop {
            ""
        } else {
            base
        };
        let read = Model.read(text, base)?;
        Ok(if self.0 == Wrong::SwapsWhatItReads {
            rewritten(&read, &|selector| {
                if let Selector::Intersection(one, other) = selector {
                    return Selector::Intersection(other, one);
                }
                selector
            })
        } else if self.0 == Wrong::ReadsNoAvoided {
            rewritten(&read, &avoiding_nothing)
        } else {
            read
        })
    }
    fn canonical(&self, selector: &Selector) -> Option<String> {
        if self.0 == Wrong::NoParentheses {
            return Model
                .canonical(selector)
                .map(|text| match text.strip_prefix('(') {
                    Some(rest) => rest.replacen(')', "", 1),
                    None => text,
                });
        }
        if self.0 == Wrong::WritesNoPoint {
            return Model.canonical(&rewritten(selector, &|selector| without_a_point(selector)));
        }
        Model.canonical(selector)
    }
    fn judge(&self, graph: &Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        Model.judge(graph, rule)
    }
    fn holds(&self, rule: &Rule) -> Holds {
        if self.0 != Wrong::SignOfNoneAvoided {
            return Model.holds(rule);
        }
        let mut rule = rule.clone();
        let strip = |set: &mut Selector| *set = rewritten(set, &avoiding_nothing);
        match &mut rule.form {
            Form::Forbid { subject, to, .. } => {
                strip(&mut subject.set);
                strip(to);
            }
            Form::Acyclic { subject, .. } => strip(&mut subject.set),
            Form::Bound { subject, count, .. } => {
                if let Some(Subject { set, .. }) = subject {
                    strip(set);
                }
                strip(count);
            }
        }
        Model.holds(&rule)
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
