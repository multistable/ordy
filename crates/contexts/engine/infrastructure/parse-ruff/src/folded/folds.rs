// SPDX-License-Identifier: MIT OR Apache-2.0
//! The kept values of a file's computed strings, and of the arguments of
//! its calls that name modules: each folded in the order of the text, in
//! each way that its cases take (`forms.rs`), and found again by its
//! expression's address.

use std::collections::BTreeSet;

use facts::{Callee, Values};
use ruff_python_ast::{Expr, ExprCall, Stmt};

use super::anchor::{Folding, Start};
use super::called::{Called, Given, given, the_library_s, value};
use super::forms::{Folder, Item, Runs};
use super::fuel::weight;
use super::gather::Gather;
use super::kept;
use super::programs::{self, Ran, any};
use super::scopes::Unseen;

/// A start and a value that the facts keep.
type Kept = (Option<Start>, Values);

/// The kept values of a file's computed strings, each by the address of its
/// expression in the file's syntax tree, which the walk reads after.
#[derive(Default)]
pub(crate) struct Folds {
    /// Each kept value, sorted by its expression's address, an expression
    /// with several values once for each.
    kept: Vec<(usize, Kept)>,
    /// Each call that names modules, sorted by its address: the values of
    /// its argument that names them, or none where it is no such call after
    /// all, its function's name being bound otherwise, or its argument no
    /// string where it names modules only by one.
    calls: Vec<(usize, Option<Vec<Kept>>)>,
    /// Each list or tuple that runs a program, sorted by its address: what
    /// the program is and what it loads.
    programs: Vec<(usize, Callee, Vec<Kept>)>,
}

/// What was read of the argument that names a call's modules.
pub(crate) enum Argued<'k> {
    /// It was not read: any string.
    Unread,
    /// The call names no modules after all: its function's name is bound
    /// otherwise, or its argument is no string where it names modules only
    /// by one.
    Refused,
    /// The values of the argument, each with its start.
    Values(&'k [Kept]),
}

impl Folds {
    /// Returns whether no value was kept.
    pub(crate) const fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// Returns what was read of `call`'s argument that names its modules.
    pub(crate) fn of_call(&self, call: &ExprCall) -> Argued<'_> {
        let address = std::ptr::from_ref(call).addr();
        let Ok(at) = self.calls.binary_search_by_key(&address, |(kept, _)| *kept) else {
            return Argued::Unread;
        };
        match self.calls.get(at).map(|(_, values)| values.as_deref()) {
            None => Argued::Unread,
            Some(None) => Argued::Refused,
            Some(Some(values)) => Argued::Values(values),
        }
    }

    /// Returns what the program that `expression`, a list or a tuple of a
    /// program's arguments, runs is and loads, where it runs one.
    pub(crate) fn of_argv(&self, expression: &Expr) -> Option<(Callee, &[Kept])> {
        let address = std::ptr::from_ref(expression).addr();
        let at = self
            .programs
            .binary_search_by_key(&address, |(kept, ..)| *kept)
            .ok()?;
        let (_, callee, values) = self.programs.get(at)?;
        Some((*callee, values))
    }

    /// Returns the starts and the values kept of `expression`, each once.
    pub(crate) fn of(&self, expression: &Expr) -> &[(usize, Kept)] {
        let address = std::ptr::from_ref(expression).addr();
        let from = self.kept.partition_point(|(kept, _)| *kept < address);
        let to = self.kept.partition_point(|(kept, _)| *kept <= address);
        self.kept.get(from..to).unwrap_or_default()
    }
}

/// Returns the kept values of the computed strings of `statements`, a
/// file's of `bytes` bytes, where a statement at the top was not read at
/// each of `left_out`: such a statement may bind any of the module's names.
/// The strings are folded in the order of the text, so that the fuel runs
/// out at the same one whatever the order of the walk.
pub(crate) fn folds(statements: &[Stmt], bytes: usize, left_out: &[usize]) -> Folds {
    let mut gather = Gather::module(statements);
    if !left_out.is_empty() {
        gather.writes.may(Unseen::Namespaces);
    }
    let mut candidates = std::mem::take(&mut gather.candidates);
    let mut arguments = std::mem::take(&mut gather.arguments);
    let mut argvs = std::mem::take(&mut gather.argvs);
    if candidates.is_empty() && arguments.is_empty() && argvs.is_empty() {
        return Folds::default();
    }
    candidates.sort_by_key(|(start, _, _)| *start);
    let scopes = gather.scopes();
    let mut folder = Folder::new(&scopes, bytes);
    let mut kept = Vec::new();
    for (_, expression, scope) in candidates {
        let alternatives = folder.alternatives(expression, scope);
        // The facts' copy burns what it copies, so that a value shared by
        // many names is kept no more often than the fuel pays for.
        let paid = alternatives
            .iter()
            .all(|folding| folder.fuel.burns(weight(&folding.rest)));
        if let Some(values) = kept_of(&alternatives).filter(|_| paid) {
            let address = std::ptr::from_ref(expression).addr();
            kept.extend(values.into_iter().map(|values| (address, values)));
        }
    }
    kept.sort_by_key(|(address, _)| *address);
    // The arguments are folded after the computed strings, so that the
    // fuel that they burn leaves the computed strings' values as they were;
    // one that the fuel does not pay for is not kept, and is any string.
    arguments.sort_by_key(|(start, ..)| *start);
    let mut calls = Vec::new();
    for (_, call, called, scope) in arguments {
        let address = std::ptr::from_ref(call).addr();
        let bound = called
            .bare
            .is_none_or(|name| the_library_s(&scopes, name, scope));
        let argument = given(call, called);
        let values = if bound {
            argued(&mut folder, argument, scope, called)
        } else {
            None
        };
        calls.push((address, values));
    }
    calls.sort_by_key(|(address, _)| *address);
    calls.dedup_by_key(|(address, _)| *address);
    // The programs' arguments are folded last, for the same reason.
    argvs.sort_by_key(|(start, ..)| *start);
    let mut programs = Vec::new();
    for (_, expression, items, scope) in argvs {
        let runs = match items {
            Some(items) => folder.runs(&items, scope),
            None => Some(Runs::Unread),
        };
        if let Some(runs) = runs {
            let address = std::ptr::from_ref(expression).addr();
            let (callee, values) = ran(&mut folder, runs, scope);
            programs.push((address, callee, values));
        }
    }
    programs.sort_by_key(|(address, ..)| *address);
    programs.dedup_by_key(|(address, ..)| *address);
    Folds {
        kept,
        calls,
        programs,
    }
}

/// Returns each way that `expression`, read in the scope at `scope`, may
/// be, each with its start and its values and whether it is a `str`; none
/// where the fuel does not pay for keeping them.
fn ways<'a>(
    folder: &mut Folder<'a, '_>,
    expression: &'a Expr,
    scope: usize,
) -> Option<Vec<(Option<Start>, Values, bool)>> {
    let alternatives = folder.alternatives(expression, scope);
    let mut paid = true;
    for folding in &alternatives {
        paid = paid && folder.fuel.burns(weight(&folding.rest));
    }
    paid.then(|| {
        alternatives
            .iter()
            .map(|folding| {
                let (start, values) = value(folding, Given::Name(expression));
                (start, values, folding.text)
            })
            .collect()
    })
}

/// Returns the texts of `item`, read in the scope at `scope`, in every way
/// that it may be: an item's known strings, with no anchor; none where it
/// is not worked out or the fuel does not pay for it.
fn texts<'a>(folder: &mut Folder<'a, '_>, item: &Item<'a>, scope: usize) -> Option<Vec<String>> {
    let expression = match item {
        Item::Text(text) => return Some(vec![text.clone()]),
        Item::Written(expression) if expression.is_starred_expr() => return None,
        Item::Written(expression) => *expression,
    };
    let mut each = Vec::new();
    for (start, values, _) in ways(folder, expression, scope)? {
        let Values::Known(strings) = values else {
            return None;
        };
        if start.is_some() {
            return None;
        }
        each.extend(strings);
    }
    Some(each)
}

/// Returns what the program that `runs`, read in the scope at `scope`, is
/// and what it loads (`programs.rs`): any string where a way of its code,
/// its module or an item of pytest's is not worked out, or where an option
/// is not.
fn ran<'a>(folder: &mut Folder<'a, '_>, runs: Runs<'a>, scope: usize) -> (Callee, Vec<Kept>) {
    let read = match runs {
        Runs::Unread => None,
        Runs::Code(Item::Text(code)) => {
            let code = Values::Known(vec![code]);
            Some(vec![(None, programs::code(Some(code), Ran::Apart))])
        }
        Runs::Code(Item::Written(code)) => ways(folder, code, scope).map(|ways| {
            ways.into_iter()
                .map(|(start, values, text)| {
                    let code = (text && start.is_none()).then_some(values);
                    (None, programs::code(code, Ran::Apart))
                })
                .collect()
        }),
        Runs::Module(Item::Text(module)) => {
            Some(vec![(None, programs::module(Values::Known(vec![module])))])
        }
        Runs::Module(Item::Written(module)) => ways(folder, module, scope).map(|ways| {
            ways.into_iter()
                .map(|(start, values, _)| (start, programs::module(values)))
                .collect()
        }),
        Runs::Pytest(items) => {
            let texts: Vec<Option<Vec<String>>> = items
                .into_iter()
                .map(|item| texts(folder, &Item::Written(item), scope))
                .collect();
            return (Callee::Pytest, vec![(None, programs::items(&texts))]);
        }
    };
    let values = read.map_or_else(|| vec![(None, any())], merged);
    (Callee::Program, values)
}

/// Returns the values of `argument`, the argument that names the modules
/// of a call that `called` reads, in the scope at `scope`; none where the
/// call names modules only by a string and its argument may be no string.
fn argued<'a>(
    folder: &mut Folder<'a, '_>,
    argument: Given<'a>,
    scope: usize,
    called: Called<'_>,
) -> Option<Vec<Kept>> {
    let of_a_string = called.of_a_string();
    let argument = match argument {
        Given::Sealed { globals, .. } if !folder.may_give_builtins(globals, scope) => {
            return Some(vec![(None, Values::Known(Vec::new()))]);
        }
        Given::Sealed { code, .. } => code.map_or(Given::Absent, Given::Code),
        Given::Name(_)
        | Given::Imported { .. }
        | Given::Path(_)
        | Given::Code(_)
        | Given::Target(_)
        | Given::Absent => argument,
    };
    let Some(expression) = argument.expression() else {
        return (!of_a_string).then(|| vec![(None, any())]);
    };
    // `None` is no name: a call given it imports nothing, where the folding
    // would read it as the text that `str` gives it. A path of `None` is no
    // path given: the call lists every module on Python's own path, any
    // string.
    if matches!(expression, Expr::NoneLiteral(_)) {
        let values = match argument {
            _ if of_a_string => return None,
            Given::Path(_) => any(),
            Given::Name(_)
            | Given::Imported { .. }
            | Given::Target(_)
            | Given::Code(_)
            | Given::Sealed { .. }
            | Given::Absent => Values::Known(Vec::new()),
        };
        return Some(vec![(None, values)]);
    }
    let alternatives = if matches!(argument, Given::Path(_)) {
        vec![folder.path(expression, scope)]
    } else {
        folder.alternatives(expression, scope)
    };
    if of_a_string && !alternatives.iter().all(|folding| folding.text) {
        return None;
    }
    let mut paid = true;
    for folding in &alternatives {
        paid = paid && folder.fuel.burns(weight(&folding.rest));
    }
    if !paid {
        return Some(vec![(None, any())]);
    }
    Some(merged(
        alternatives
            .iter()
            .map(|folding| value(folding, argument))
            .collect(),
    ))
}

/// Returns what the facts keep of an expression that may be each of
/// `alternatives`: the value of each that may name a module or a package,
/// as `kept.rs` says, the known strings of each start as one; none where one
/// of them that may name one is kept by no value, so that the values kept
/// admit every string that the expression can be that may.
fn kept_of(alternatives: &[Folding]) -> Option<Vec<Kept>> {
    let mut values = Vec::with_capacity(alternatives.len());
    for folding in alternatives {
        match kept::kept(folding) {
            Some(value) => values.push(value),
            None if kept::droppable(folding) => {}
            None => return None,
        }
    }
    (!values.is_empty()).then(|| merged(values))
}

/// Returns `values` with the known strings of each start as one value, in
/// order and each once, and each other value once, in the order met.
fn merged(values: Vec<Kept>) -> Vec<Kept> {
    let mut merged: Vec<Kept> = Vec::with_capacity(values.len());
    for (start, value) in values {
        let known = merged.iter().position(|(other, held)| {
            *other == start && matches!(held, Values::Known(_)) && matches!(value, Values::Known(_))
        });
        if let (Some(at), Values::Known(strings)) = (known, &value)
            && let Some((_, Values::Known(held))) = merged.get_mut(at)
        {
            let all: BTreeSet<String> = held.drain(..).chain(strings.iter().cloned()).collect();
            held.extend(all);
        } else if !merged
            .iter()
            .any(|(other, held)| *other == start && *held == value)
        {
            merged.push((start, value));
        }
    }
    merged
}
