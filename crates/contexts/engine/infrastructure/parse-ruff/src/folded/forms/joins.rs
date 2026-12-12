// SPDX-License-Identifier: MIT OR Apache-2.0
//! The joins that `.join` makes: the items of a tuple or a list written in
//! place, or that a name binds plainly, or of a slice of one by literal
//! integers, a starred item counted as none or one and more, and each
//! branch of a conditional that `.join` reads a case of its own.

use ruff_python_ast::{Expr, Number};

use super::{Case, DEEPEST, Folder, address};
use crate::folded::anchor::Folding;

/// The most items that a slice of a sequence with a starred item tells
/// apart, by its bounds, before it reads the sequence as any.
const SLICED: usize = 8;

/// One item of a sequence that `.join` reads: a value, or a starred item,
/// by its address, which stands for any number of any strings.
pub(super) enum Item {
    /// One value.
    One(Folding),
    /// A starred item.
    Run(usize),
}

impl<'a> Folder<'a, '_> {
    /// Returns the value of `sep.join(…)`, the separator's value being
    /// `separator`: the items in a row, each two apart by the separator,
    /// where the one argument is a sequence that `sequence` reads, any
    /// number of any strings for a starred item, or either of two such in a
    /// conditional; any string otherwise.
    pub(super) fn joined(
        &mut self,
        separator: Folding,
        arguments: &'a ruff_python_ast::Arguments,
        scope: usize,
        depth: usize,
    ) -> Folding {
        let ([argument], true) = (&*arguments.args, arguments.keywords.is_empty()) else {
            return Folding::any_string();
        };
        let separator = Folding::string(separator.plain(&mut self.fuel));
        self.join_of(&separator, argument, scope, depth)
    }

    /// Returns the items of `argument`, read in the scope at `scope`, in a
    /// row, each two apart by `separator`: those of the branch of a
    /// conditional that the reading under way takes, or of both; and of a
    /// sequence that `sequence` reads; any string otherwise.
    pub(super) fn join_of(
        &mut self,
        separator: &Folding,
        argument: &'a Expr,
        scope: usize,
        depth: usize,
    ) -> Folding {
        if depth > DEEPEST {
            return Folding::any_string();
        }
        if let Expr::If(either) = argument {
            return match self.case(Case::Either(address(argument)), 2) {
                Some(0) => self.join_of(separator, &either.body, scope, depth + 1),
                Some(_) => self.join_of(separator, &either.orelse, scope, depth + 1),
                None => {
                    let body = self.join_of(separator, &either.body, scope, depth + 1);
                    let orelse = self.join_of(separator, &either.orelse, scope, depth + 1);
                    body.or(orelse, &mut self.fuel)
                }
            };
        }
        let Some(items) = self
            .sequence(argument, scope, depth)
            .and_then(|items| self.counted(items, None))
        else {
            return Folding::any_string();
        };
        let mut made = self.empty();
        for (at, item) in items.into_iter().enumerate() {
            if at > 0 {
                made = made.then(separator.clone(), &mut self.fuel);
            }
            made = made.then(item, &mut self.fuel);
        }
        made
    }

    /// Returns the items of `expression`, read in the scope at `scope`, a
    /// sequence that `.join` reads: a tuple or a list written in place, with
    /// one starred item at most; a name that binds one plainly alone, which
    /// the file changes nowhere; or a slice of one by literal integers, or
    /// none. None for any other.
    pub(super) fn sequence(
        &mut self,
        expression: &'a Expr,
        scope: usize,
        depth: usize,
    ) -> Option<Vec<Item>> {
        if depth > DEEPEST || self.fuel.out() {
            return None;
        }
        let depth = depth + 1;
        if let Expr::Name(name) = expression {
            let (value, binder) = self.constant(name.id.as_str(), scope)?;
            return self.sequence(value, binder, depth);
        }
        if let Expr::Subscript(item) = expression {
            let Expr::Slice(slice) = &*item.slice else {
                return None;
            };
            let bound = |part: &Option<Box<Expr>>| {
                part.as_deref()
                    .map_or(Some(None), |part| integer(part).map(Some))
            };
            let (lower, upper) = (bound(&slice.lower)?, bound(&slice.upper)?);
            if slice.step.is_some() {
                return None;
            }
            let items = self.sequence(&item.value, scope, depth)?;
            let cut = lower.map_or(0, i64::unsigned_abs) + upper.map_or(0, i64::unsigned_abs);
            let least = usize::try_from(cut).ok().filter(|cut| *cut < SLICED)? + 1;
            let items = self.counted(items, Some(least))?;
            return Some(
                sliced(items, lower, upper)
                    .into_iter()
                    .map(Item::One)
                    .collect(),
            );
        }
        // A set's items come in no order that the text says.
        if matches!(expression, Expr::Set(_)) {
            return None;
        }
        let written = displayed(expression)?;
        if written.iter().filter(|item| item.is_starred_expr()).count() > 1 {
            return None;
        }
        Some(
            written
                .iter()
                .map(|item| {
                    if let Expr::Starred(starred) = item {
                        Item::Run(address(&starred.value))
                    } else {
                        Item::One(self.fold(item, scope, depth))
                    }
                })
                .collect(),
        )
    }

    /// Returns `items` with its starred item, if any, as the reading under
    /// way counts it, each counted item any string: for `.join`, none or
    /// one, which stands for one or more; for a slice whose bounds cut
    /// `least` items or fewer from it, each count below `least`, or `least`,
    /// which stands for so many or more. None on a reading that counts it in
    /// no way.
    pub(super) fn counted(
        &mut self,
        items: Vec<Item>,
        least: Option<usize>,
    ) -> Option<Vec<Folding>> {
        let mut counted = Vec::with_capacity(items.len());
        for item in items {
            match item {
                Item::One(value) => counted.push(value),
                Item::Run(at) => {
                    let ways = least.unwrap_or(1) + 1;
                    let count = self.case(Case::Run(at, ways), ways)?;
                    counted.extend((0..count).map(|_| Folding::any_string()));
                }
            }
        }
        Some(counted)
    }
}

/// Returns the items of `expression` where it is a tuple, a list or a set
/// written in place.
pub(super) fn displayed(expression: &Expr) -> Option<&[Expr]> {
    if let Expr::Tuple(items) = expression {
        Some(&items.elts)
    } else if let Expr::List(items) = expression {
        Some(&items.elts)
    } else if let Expr::Set(items) = expression {
        Some(&items.elts)
    } else {
        None
    }
}

/// Returns the integer that `expression` writes, a literal or one after a
/// `-`, where it is within 64 bits.
pub(super) fn integer(expression: &Expr) -> Option<i64> {
    if let Expr::NumberLiteral(literal) = expression {
        match &literal.value {
            Number::Int(integer) => integer.as_i64(),
            Number::Float(_) | Number::Complex { .. } => None,
        }
    } else if let Expr::UnaryOp(unary) = expression
        && unary.op == ruff_python_ast::UnaryOp::USub
    {
        integer(&unary.operand)?.checked_neg()
    } else {
        None
    }
}

/// Returns the items of `items` between `lower` and `upper`, as a slice
/// with no step takes them, a negative bound counted from the end.
pub(super) fn sliced<T>(mut items: Vec<T>, lower: Option<i64>, upper: Option<i64>) -> Vec<T> {
    let length = i64::try_from(items.len()).unwrap_or(i64::MAX);
    let place = |bound: i64| {
        let bound = if bound < 0 { length + bound } else { bound };
        usize::try_from(bound.clamp(0, length)).unwrap_or_default()
    };
    let from = lower.map_or(0, place);
    let to = upper.map_or(items.len(), place).max(from);
    items.truncate(to);
    items.drain(..from);
    items
}
