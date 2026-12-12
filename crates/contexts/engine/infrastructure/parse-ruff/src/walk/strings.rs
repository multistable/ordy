// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps each string literal whose value reads as a dotted name, wherever
//! it is written: a docstring, an annotation, an argument, the body of a
//! function.
//!
//! A value reads so where it is two or more parts joined by dots, each a
//! name as the parser reads one, by the one rule of `facts::identifier`. The
//! value is the literal's whole, with an implicit concatenation of
//! literals joined. A bytes literal is no string, and neither is a literal
//! part of an f-string or of a t-string: the string is computed, and is
//! folded whole (`folded/`). A literal of one part is not
//! kept here.
//!
//! One string is kept for each text in each innermost enclosure, at the
//! place where it is first written there: how many times a text is written
//! is not kept. Chains are kept once so too (`chains.rs`), by [`Once`], and
//! so are the kept values of computed strings, for each anchor and value,
//! which `folded/` gives before the walk, at the computed string's start.
//!
//! A call that imports, lists or runs modules by their names is kept at
//! each place that one stands, never once, with the value of its argument
//! that names them as `folded/` folded it: any string where it was not
//! folded, or where the call is not given that argument.

use std::collections::HashMap;
use std::collections::hash_map::{Entry, RandomState};
use std::hash::{BuildHasher, BuildHasherDefault, Hasher};

use facts::{Anchor, Call, Chain, Folded, Literal, Values};
use ruff_python_ast::{Expr, ExprCall, ExprStringLiteral};

use super::statements::Walk;
use crate::folded::{Argued, Start, callee, written};

/// A thing that the facts keep once in each innermost enclosure: its text
/// and that enclosure.
pub(super) trait Kept {
    /// Returns the text and the innermost enclosure of the thing.
    fn key(&self) -> (&str, Option<u32>);
}

impl Kept for Literal {
    fn key(&self) -> (&str, Option<u32>) {
        (&self.text, self.within)
    }
}

impl Kept for Chain {
    fn key(&self) -> (&str, Option<u32>) {
        (&self.text, self.within)
    }
}

/// The things kept so far, of one kind, by a hash of their text and
/// enclosure, each to its place among those kept: one hash for each thing
/// met and no copy of its text, so that a thing written often costs little.
/// The hash is keyed at random, by the standard library's hasher, so that
/// no text can be written to make hashes meet; where two meet all the same,
/// the things kept are each compared, and the answer is still exact. That
/// comparison of every thing kept is held by no test: a meeting of two
/// keyed hashes of 64 bits is not one that a test can write.
#[derive(Default)]
pub(super) struct Once {
    /// The keys of the hash.
    keys: RandomState,
    /// The place among the things kept of the first kept with each hash.
    seen: HashMap<u64, usize, BuildHasherDefault<Hashed>>,
}

impl Once {
    /// Returns whether `text` is written in `within` for the first time,
    /// `kept` being what was kept so far, and the thing to be kept next if
    /// it is.
    pub(super) fn first<T: Kept>(&mut self, text: &str, within: Option<u32>, kept: &[T]) -> bool {
        let hash = self.keys.hash_one((within, text));
        self.fresh(hash, kept, |thing: &T| thing.key() == (text, within))
    }

    /// Returns whether `folded`'s anchor and value are written in its
    /// enclosure for the first time, `kept` being the folded strings kept
    /// so far.
    pub(super) fn first_folded(&mut self, folded: &Folded, kept: &[Folded]) -> bool {
        let hash = self
            .keys
            .hash_one((folded.within, folded.start, &folded.value));
        self.fresh(hash, kept, |other: &Folded| {
            (other.within, other.start, &other.value)
                == (folded.within, folded.start, &folded.value)
        })
    }

    /// Returns whether the thing whose hash is `hash` is met for the first
    /// time, `same` saying whether a thing kept is it.
    fn fresh<T>(&mut self, hash: u64, kept: &[T], same: impl Fn(&T) -> bool) -> bool {
        match self.seen.entry(hash) {
            Entry::Vacant(place) => {
                place.insert(kept.len());
                true
            }
            Entry::Occupied(place) => {
                !(kept.get(*place.get()).is_some_and(&same) || kept.iter().any(&same))
            }
        }
    }
}

/// A hasher that passes on the hash that it is given, which is already
/// keyed and spread: the map's keys are such hashes.
#[derive(Default)]
pub(super) struct Hashed(u64);

impl Hasher for Hashed {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(*byte);
        }
    }

    fn write_u64(&mut self, hash: u64) {
        self.0 = hash;
    }
}

/// Returns whether `text` is two or more names joined by dots.
pub(crate) fn dotted(text: &str) -> bool {
    text.contains('.') && text.split('.').all(facts::identifier)
}

impl Walk<'_> {
    /// Keeps `literal` where its value reads as a dotted name and was not
    /// written before in the same innermost enclosure.
    pub(super) fn literal(&mut self, literal: &ExprStringLiteral) {
        let text = literal.value.to_str();
        if !dotted(text) {
            return;
        }
        let within = self.stands();
        if self.kept_strings.first(text, within, &self.found.strings) {
            self.found.strings.push(Literal {
                text: text.to_owned(),
                place: self.lines.place(literal.range.start().to_usize()),
                within,
            });
        }
    }
}

impl Walk<'_> {
    /// Keeps the value of `expression`, a computed string that starts at
    /// `start`, where `folded/` kept it and its anchor and value were not
    /// kept before in the same innermost enclosure.
    pub(super) fn folded(&mut self, expression: &Expr, start: usize) {
        if self.folds.is_empty() {
            return;
        }
        let values = self.folds.of(expression).to_vec();
        if values.is_empty() {
            return;
        }
        let within = self.stands();
        let place = self.lines.place(start);
        for (_, (anchor, value)) in values {
            let folded = Folded {
                // An import is named, until the walk ends, by where its name
                // starts (`anchor_imports`).
                start: anchor.map(anchored),
                value,
                place,
                within,
            };
            if self.kept_folded.first_folded(&folded, &self.found.folded) {
                self.found.folded.push(folded);
            }
        }
    }

    /// Names the import of each folded string's anchor by its index among
    /// the facts' imports, which the walk has all read now: one whose
    /// import is not among them, which `folded/` does not anchor, is not
    /// kept.
    pub(super) fn anchor_imports(&mut self) {
        let aliases = &self.aliases;
        self.found.folded.retain_mut(|folded| {
            let Some(Anchor::Imported(at)) = folded.start else {
                return true;
            };
            let Ok(index) = aliases.binary_search(&at) else {
                return false;
            };
            u32::try_from(index).is_ok_and(|index| {
                folded.start = Some(Anchor::Imported(index));
                true
            })
        });
    }
}

/// Returns the anchor of the facts that `start` names: an import by where
/// its name starts, until the walk ends (`anchor_imports`).
const fn anchored(start: Start) -> Anchor {
    match start {
        Start::Module => Anchor::Module,
        Start::Package => Anchor::Package,
        Start::Imported(at) => Anchor::Imported(at),
    }
}

/// Returns any string, the value of an argument not worked out.
fn any_string() -> Values {
    Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    }
}

impl Walk<'_> {
    /// Keeps `expression`, a list, a tuple, lists and tuples joined by `+`, or
    /// a call that passes them one by one or as a list after the program's
    /// path, where it is a program's arguments that run Python, once for each
    /// value of what the program loads, with nothing called as written.
    pub(super) fn keep_argv(&mut self, expression: &Expr) {
        let Some((callee, values)) = self.folds.of_argv(expression) else {
            return;
        };
        let values = values.to_vec();
        let (start, end) = if let Expr::List(list) = expression {
            (list.range.start(), list.range.end())
        } else if let Expr::Tuple(tuple) = expression {
            (tuple.range.start(), tuple.range.end())
        } else if let Expr::BinOp(joined) = expression {
            (joined.range.start(), joined.range.end())
        } else if let Expr::Call(call) = expression {
            (call.range_start, call.arguments.range.end())
        } else {
            return;
        };
        let last = self.lines.place(end.to_usize().saturating_sub(1)).line;
        let place = self.lines.place(start.to_usize());
        let within = self.stands();
        for (start, value) in values {
            self.found.calls.push(Call {
                callee,
                called: None,
                start: start.map(anchored),
                value,
                place,
                last,
                within,
            });
        }
    }

    /// Keeps `call` where it imports, lists or runs modules by their names,
    /// once for each value of its argument that names them.
    pub(super) fn keep_call(&mut self, call: &ExprCall) {
        let Some(called) = callee(call) else {
            return;
        };
        let values = match self.folds.of_call(call) {
            Argued::Refused => return,
            Argued::Values(values) => values.to_vec(),
            Argued::Unread => vec![(None, any_string())],
        };
        // The call ends with its arguments' closing bracket.
        let end = call.arguments.range.end().to_usize();
        let last = self.lines.place(end.saturating_sub(1)).line;
        let within = self.stands();
        let place = self.lines.place(call.range_start.to_usize());
        let written = written(call);
        for (start, value) in values {
            self.found.calls.push(Call {
                callee: called.callee,
                called: written.clone(),
                // An import is named, until the walk ends, by where its name
                // starts (`anchor_calls`).
                start: start.map(anchored),
                value,
                place,
                last,
                within,
            });
        }
    }

    /// Names the import of each call's anchor by its index among the facts'
    /// imports, which the walk has all read now; a call whose import is not
    /// among them is read as given any string. The calls are put in the
    /// order of where they start.
    pub(super) fn anchor_calls(&mut self) {
        let aliases = &self.aliases;
        for call in &mut self.found.calls {
            let Some(Anchor::Imported(at)) = call.start else {
                continue;
            };
            let index = aliases
                .binary_search(&at)
                .ok()
                .and_then(|index| u32::try_from(index).ok());
            if let Some(index) = index {
                call.start = Some(Anchor::Imported(index));
            } else {
                call.start = None;
                call.value = any_string();
            }
        }
        self.found.calls.sort_by_key(|call| call.place);
    }
}
