// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fold of Python's recorded answers over the orders of a run's path that are allowed: from one tree's answers, a file asked and what is taken as known of the order, what a reading of that file's statement must give, each edge with its certainty, each missing import and each external package.
//!
//! **Allowed.** A [`Policy`] says which orders of the tree's roots a run's
//! path may stand in. Where the roots are given, the one order given.
//! Where none is, a project gives its roots together, in its own order
//! ([`Tree::by_project`]), and the projects stand either in any order, or
//! with the file's own project first ([`Tree::own`]) and the others after
//! it in any order; under the second, the projects stand in any order for
//! a statement whose name passes through a namespace package of which at
//! least two roots hold an `__init__.py` and at least two projects give a
//! root that holds one: on one of the orders that have the own project
//! first, Python holds, for a prefix of the name, an `__init__.py` that
//! extends its path with no regular package above it, another root holds
//! an `__init__.py` of that prefix, and at least two projects give a root
//! that holds one, whichever project's files they are. There the order
//! of the projects can change which `__init__.py` a run takes. Several
//! under roots that one project alone gives leave the own project first:
//! that project's own order of its roots says which of them runs.
//!
//! **Recorded.** An allowed order is answered by the recorded order that
//! has the same roots in the same order, the roots that stand last on
//! every recorded order ([`Tree::last`]) moved after the others: such a
//! root holds the files that ask and nothing that is asked for, so where
//! it stands changes no answer, which the recorded trees whose fourth
//! root stands in every place show.
//!
//! **Counted.** The file's module name is its name under the deepest
//! root by which an order gives the file (1.10): of the names under which
//! it ran, the one of fewest parts, on the one order given, on the orders
//! that have the projects in any order, or, with the own project first,
//! on the orders that have it first, also for a statement for which the
//! projects then stand in any order, so that a file has one name whatever
//! statement of it is read. The orders that count are the allowed orders
//! on which it ran under that name (2.56). Where it has no module name,
//! every allowed order counts, each by the first answer recorded on it:
//! a name from the top is looked up as on any order, and a statement with
//! a level names nothing.
//!
//! **Folded.** Each order that counts gives what [`expected`] makes of
//! its answer, with the difference of the entry of [`super::BOUNDS`] that
//! names the statement applied, as under given roots. An edge is certain
//! where every such order gives it as certain, and possible where some
//! order gives it and not every one as certain. Where every such order
//! writes a missing import or names an external package, the fold names
//! each external package that one of them names, or, where none names
//! any, writes each missing import that one writes; where some order
//! writes neither, the fold writes neither.
//!
//! Nothing here calls the lookup of `crate::written`, and nothing here is
//! made for a large tree: every allowed order is gone over.

use std::collections::BTreeSet;

use super::bounds::bound;
use super::expected::{Gives, expected, namespace};
use super::text::{Answer, Question, Recorded};
use super::tree::Tree;

/// What is taken as known of the order in which a run's path holds a
/// tree's roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Policy {
    /// The roots are given: the path holds them in this order.
    Given(Vec<String>),
    /// No root is given, and a file's own project stands first, save for
    /// a statement whose name passes through a namespace package of which
    /// at least two roots hold an `__init__.py` and at least two projects
    /// give a root that holds one: for it the projects stand in any order.
    OwnFirst,
    /// No root is given, and the projects stand in any order.
    AnyOrder,
}

/// On how many of the orders that count a statement writes a missing
/// import or names an external package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failing {
    /// On none of them.
    OnNone,
    /// On some of them, and not on every one.
    OnSome,
    /// On every one.
    OnEvery,
}

/// What the fold of one file's answers gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folded {
    /// What a reading of the file's statement must give.
    pub gives: Gives,
    /// On how many of the orders that count the statement fails.
    pub fails: Failing,
    /// How many orders are allowed.
    pub allowed: usize,
    /// How many of them count.
    pub counted: usize,
}

/// Returns each order of `count` things, as their places: the one
/// enumerator of orders of the readings that go over every order, this
/// fold and the drawn law of `written`'s tests. The model's own lookup
/// goes over no order, and does not call it.
pub(crate) fn orders_of(count: usize) -> Vec<Vec<usize>> {
    let mut orders = vec![Vec::new()];
    for _ in 0..count {
        orders = orders
            .into_iter()
            .flat_map(|order: Vec<usize>| {
                let rest = (0..count).filter(|place| !order.contains(place));
                let longer = rest.map(|place| [order.as_slice(), &[place]].concat());
                longer.collect::<Vec<_>>()
            })
            .collect();
    }
    orders
}

/// Returns each order of the roots of `tree` in which its projects give
/// their roots together, each in its own order, a root that two give
/// standing once, where the order first has it: the projects in any
/// order, or, where `first` names a project's folder, that project first
/// and the others in any order.
fn of_projects(tree: &Tree, first: Option<&str>) -> Vec<Vec<String>> {
    let projects = tree.by_project();
    let mut orders: Vec<Vec<String>> = Vec::new();
    for places in orders_of(projects.len()) {
        let folders = places.iter().filter_map(|place| projects.get(*place));
        let leads = folders.clone().next().map(|(folder, _)| folder.as_str());
        if first.is_some() && leads != first {
            continue;
        }
        let mut order: Vec<String> = Vec::new();
        for root in folders.flat_map(|(_, roots)| roots) {
            if !order.contains(root) {
                order.push(root.clone());
            }
        }
        if !orders.contains(&order) {
            orders.push(order);
        }
    }
    orders
}

/// Returns the answers of `question` on `order`, an order of the roots
/// of `tree`: those of the recorded order that has the roots which stand
/// last on every recorded order moved after the others.
fn answers_on<'answer>(
    tree: &Tree,
    question: &'answer Question,
    order: &[String],
) -> Vec<&'answer Answer> {
    let ordered = order.iter().filter(|root| !tree.last.contains(root));
    let recorded: Vec<&String> = ordered.chain(&tree.last).collect();
    let on_order = question
        .answers
        .iter()
        .filter(|(of, _)| of.iter().collect::<Vec<_>>() == recorded);
    on_order.map(|(_, answer)| answer).collect()
}

/// How a file's module name is found over the orders that are gone
/// over.
enum Named {
    /// It is the name of fewest parts under which the file ran on one of
    /// those orders, or none where it ran under no name.
    OnThem,
    /// It is this name, or none: the one that other orders give the file.
    As(Option<String>),
}

/// Returns the file's module name, found as `named` says, and the answer
/// of each of `orders` that counts. An
/// order counts where the file ran on it under that name, by that
/// answer; and each order counts for a file of no name, by the first
/// answer recorded on it. None where an order has no recorded answer.
fn counted<'answer>(
    tree: &Tree,
    question: &'answer Question,
    orders: &[Vec<String>],
    named: Named,
) -> Option<(Option<String>, Vec<&'answer Answer>)> {
    let mut by_order = Vec::new();
    for order in orders {
        let on_order = answers_on(tree, question, order);
        if on_order.is_empty() {
            return None;
        }
        by_order.push(on_order);
    }
    let fewest = || {
        let answers = by_order.iter().flatten();
        let ran_as = answers.filter_map(|answer| answer.module.as_ref());
        ran_as.min_by_key(|name| name.split('.').count()).cloned()
    };
    let module = match named {
        Named::OnThem => fewest(),
        Named::As(name) => name,
    };
    let counts = |on_order: Vec<&'answer Answer>| {
        let mut answers = on_order.into_iter();
        match &module {
            Some(_) => answers.find(|answer| answer.module == module),
            None => answers.next(),
        }
    };
    let answers = by_order.into_iter().filter_map(counts).collect();
    Some((module, answers))
}

/// Returns whether, on `answer`, the name asked for passes through a
/// namespace package of which at least two roots hold an `__init__.py`
/// and at least two projects give a root that holds one: Python holds,
/// for a prefix of the name, an `__init__.py` that extends its path,
/// every package above it being a namespace package, another root of
/// `tree` holds an `__init__.py` of that prefix, and at least two
/// projects of [`Tree::by_project`] give a root that holds one.
fn passes_through(tree: &Tree, answer: &Answer) -> bool {
    let projects = tree.by_project();
    for (above, held) in answer.loaded.iter().enumerate() {
        let Some(path) = held else {
            continue;
        };
        if !namespace(tree, Some(path)) {
            return false;
        }
        let parts: Vec<&str> = path.split('/').collect();
        let Some(under) = parts.len().checked_sub(above.saturating_add(2)) else {
            continue;
        };
        let below = parts.get(under..).unwrap_or_default().join("/");
        let holds = |root: &&String| {
            let there = if *root == "." {
                below.clone()
            } else {
                format!("{root}/{below}")
            };
            tree.text(&there).is_some()
        };
        let holders: Vec<&String> = tree.roots.iter().chain(&tree.last).filter(holds).collect();
        let gives =
            |(_, roots): &&(String, Vec<String>)| holders.iter().any(|root| roots.contains(*root));
        if holders.len() > 1 && projects.iter().filter(gives).count() > 1 {
            return true;
        }
    }
    false
}

/// Returns what the statement of `file` gives on the order of `answer`:
/// what [`expected`] makes of the answer, with the difference of the
/// bound that names the statement applied; none where that bound says
/// nothing true of the answer.
fn on_one_order(tree: &Tree, file: &str, answer: &Answer) -> Option<Gives> {
    let python = expected(tree, file, answer);
    match bound(&tree.name, file) {
        None => Some(python),
        Some((_, bound)) => bound.applied(&python),
    }
}

/// Returns the fold of the answers of `file`, a file asked of the tree
/// of `recorded`, over the orders that `policy` allows: the module's doc
/// says how. None where the file is not asked, where an allowed order
/// has no recorded answer, and where a bound that names the statement
/// says nothing true of an answer.
#[must_use]
pub fn folded(recorded: &Recorded, file: &str, policy: &Policy) -> Option<Folded> {
    let tree = &recorded.tree;
    let question = recorded.questions.iter().find(|one| one.file == file)?;
    let own = tree.own(file);
    let (allowed, named) = match policy {
        Policy::Given(order) => (vec![order.clone()], Named::OnThem),
        Policy::AnyOrder => (of_projects(tree, None), Named::OnThem),
        Policy::OwnFirst => {
            let first = of_projects(tree, own.as_deref());
            let (module, answers) = counted(tree, question, &first, Named::OnThem)?;
            if answers.iter().any(|answer| passes_through(tree, answer)) {
                (of_projects(tree, None), Named::As(module))
            } else {
                (first, Named::OnThem)
            }
        }
    };
    let (module, answers) = counted(tree, question, &allowed, named)?;
    let on_each: Option<Vec<Gives>> = answers
        .iter()
        .map(|answer| on_one_order(tree, file, answer))
        .collect();
    let on_each = on_each?;
    let all = |of: fn(&Gives) -> &BTreeSet<String>| -> BTreeSet<String> {
        on_each.iter().flat_map(|gives| of(gives).clone()).collect()
    };
    let on_every = |path: &String| on_each.iter().all(|gives| gives.certain.contains(path));
    let edges: BTreeSet<String> = &all(|gives| &gives.certain) | &all(|gives| &gives.possible);
    let (certain, possible) = edges.into_iter().partition(on_every);
    let writes = |gives: &&Gives| !gives.missing.is_empty() || !gives.external.is_empty();
    let fails = match on_each.iter().filter(writes).count() {
        0 => Failing::OnNone,
        every if every == on_each.len() => Failing::OnEvery,
        _ => Failing::OnSome,
    };
    let mut external = all(|gives| &gives.external);
    let mut missing = all(|gives| &gives.missing);
    if fails != Failing::OnEvery {
        external.clear();
    }
    if fails != Failing::OnEvery || !external.is_empty() {
        missing.clear();
    }
    let folded = Gives {
        module,
        certain,
        possible,
        external,
        missing,
    };
    Some(Folded {
        gives: folded,
        fails,
        allowed: allowed.len(),
        counted: on_each.len(),
    })
}
