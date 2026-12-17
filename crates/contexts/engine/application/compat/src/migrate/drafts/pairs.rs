// SPDX-License-Identifier: MIT OR Apache-2.0
//! How two module expressions of a contract can name modules that overlap, read from the two texts alone and from no file of the tree, so that what a migration writes to keep them apart holds for a module added later: import-linter skips the pair of a source and a forbidden module where one is the other or, read as packages, holds it (4.2 of `docs/spec/compat.md`).

use crate::fields::Expression;
use crate::modules::Scope;

/// The part that stands for any one part.
const ONE: &str = "*";

/// The part that stands for one part or more.
const ANY: &str = "**";

/// What a source expression and a forbidden one share, whatever modules the
/// tree comes to hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Pair {
    /// No module that one names can overlap one that the other names.
    Apart,
    /// Each pair of modules that they name overlaps.
    Skipped,
    /// The pairs that overlap are those of the sources that are this module
    /// or stand in it, or, where a source holds the forbidden module, of
    /// this source.
    Sources(String),
    /// The same of the forbidden modules.
    Targets(String),
    /// The pairs that overlap are of no one module.
    Tangled,
}

/// Returns whether a module that `one` names can be one that `other` names
/// or, read as packages, hold it or stand in it.
fn meet(one: &[&str], other: &[&str], scope: Scope) -> bool {
    match (one.split_first(), other.split_first()) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => scope == Scope::Package,
        (Some((first, rest)), Some((second, others))) => {
            let wild = |part: &str| part == ONE || part == ANY;
            (first == second || wild(first) || wild(second))
                && (meet(rest, others, scope)
                    || (*first == ANY && meet(one, others, scope))
                    || (*second == ANY && meet(rest, other, scope)))
        }
    }
}

/// Returns which modules of the wild expression `pattern` overlap the
/// module `fixed`, which one of them can: every one, or none that a name
/// tells where the result is an error, or those of the module named. A
/// module that it names has as many parts as it, or more where it holds a
/// `**`, so that none holds a `fixed` of no more parts.
fn overlapping(pattern: &[&str], fixed: &[&str], scope: Scope) -> Result<Option<String>, ()> {
    if scope == Scope::Module {
        return Ok(Some(fixed.join(".")));
    }
    if fixed.len() <= pattern.len() {
        let every = pattern.iter().zip(fixed).all(|(part, held)| part == held);
        return Ok((!every).then(|| fixed.join(".")));
    }
    match fixed.get(..pattern.len()) {
        Some(holding) if !pattern.contains(&ANY) => Ok(Some(holding.join("."))),
        Some(_) | None => Err(()),
    }
}

/// Returns what `source` and `target` share, read in `scope`.
pub(super) fn pair(source: &Expression, target: &Expression, scope: Scope) -> Pair {
    let from: Vec<&str> = source.parts().collect();
    let to: Vec<&str> = target.parts().collect();
    if !meet(&from, &to, scope) {
        return Pair::Apart;
    }
    let (shared, side): (_, fn(String) -> Pair) = match (source.is_wild(), target.is_wild()) {
        (false, false) => return Pair::Skipped,
        (true, true) => return Pair::Tangled,
        (true, false) => (overlapping(&from, &to, scope), Pair::Sources),
        (false, true) => (overlapping(&to, &from, scope), Pair::Targets),
    };
    match shared {
        Ok(Some(name)) => side(name),
        Ok(None) => Pair::Skipped,
        Err(()) => Pair::Tangled,
    }
}

/// Returns whether each module that `inner` can name is one that `outer`
/// names or, read as packages, stands in one.
fn holds(outer: &[&str], inner: &[&str], scope: Scope) -> bool {
    match (outer.split_first(), inner.split_first()) {
        (None, None) => true,
        (None, Some(_)) => scope == Scope::Package,
        (Some(_), None) => false,
        (Some((first, rest)), Some((second, others))) => {
            let takes = first == second || *first == ANY || (*first == ONE && *second != ANY);
            takes && (holds(rest, others, scope) || (*first == ANY && holds(outer, others, scope)))
        }
    }
}

/// Returns whether one of `outer` covers `inner`: whether each module that
/// `inner` can name, now or later, is one that it names or stands in one.
pub(super) fn covered(outer: &[Expression], inner: &Expression, scope: Scope) -> bool {
    let inner: Vec<&str> = inner.parts().collect();
    outer.iter().any(|expression| {
        let outer: Vec<&str> = expression.parts().collect();
        holds(&outer, &inner, scope)
    })
}

#[cfg(test)]
mod tests;
