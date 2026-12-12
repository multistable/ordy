// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the facts keep of a folded value: only what may name a module or a
//! package under which one stands.
//!
//! With no anchor: the known strings that read as dotted names, as
//! `walk/strings.rs` reads a literal; or an open value whose prefix holds a
//! dot and reads as the start of a dotted name. After an anchor: the known
//! strings, or the prefix, that are empty or start with a dot that the
//! rest of a dotted name follows. Any other value is not kept: any string,
//! an open value with no such prefix, and known strings none of which
//! reads so.

use facts::{Values, identifier};
use fold::Shape;

use super::anchor::{Folding, Start};
use crate::walk::dotted;

/// Returns what the facts keep of `folding`, if anything: its start and
/// the values kept.
pub(super) fn kept(folding: &Folding) -> Option<(Option<Start>, Values)> {
    let anchored = folding.start.is_some();
    let values = match folding.rest.shape() {
        Shape::Exact(text) => known([text].into_iter(), folding.start)?,
        Shape::Several(strings) => known(strings.iter().map(String::as_str), folding.start)?,
        Shape::Open { prefix, suffix } => {
            let starts = if anchored {
                prefix.is_empty() || prefix.strip_prefix('.').is_some_and(begins)
            } else {
                prefix.contains('.') && begins(prefix)
            };
            if !starts {
                return None;
            }
            Values::Open {
                prefix: prefix.to_owned(),
                suffix: suffix.to_owned(),
            }
        }
        Shape::Anything if anchored => Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        },
        Shape::Nothing | Shape::Anything => return None,
    };
    Some((folding.start, values))
}

/// Returns whether the facts may leave `folding` out of the values of an
/// expression that may be it or another: it is known strings with no
/// anchor, or none, of which those that `kept` does not keep name no module
/// as a known string does. After an anchor, a string that is not kept, such
/// as `b` after `__package__`, may still name one.
pub(super) fn droppable(folding: &Folding) -> bool {
    folding.start.is_none()
        && matches!(
            folding.rest.shape(),
            Shape::Nothing | Shape::Exact(_) | Shape::Several(_)
        )
}

/// Returns the known strings of `strings`, in order, that read as dotted
/// names, or after an anchor, `start`, that are empty or go on with one;
/// none where no string reads so.
fn known<'t>(strings: impl Iterator<Item = &'t str>, start: Option<Start>) -> Option<Values> {
    let kept: Vec<String> = strings
        .filter(|text| {
            if start.is_some() {
                text.is_empty()
                    || text
                        .strip_prefix('.')
                        .is_some_and(|rest| rest.split('.').all(identifier))
            } else {
                dotted(text)
            }
        })
        .map(str::to_owned)
        .collect();
    (!kept.is_empty()).then_some(Values::Known(kept))
}

/// Returns whether `text` reads as the start of a dotted name: names joined
/// by dots, the last of which may be cut short or empty.
pub(super) fn begins(text: &str) -> bool {
    let mut parts = text.split('.');
    let last = parts.next_back().unwrap_or_default();
    parts.all(identifier) && (last.is_empty() || identifier(last))
}
