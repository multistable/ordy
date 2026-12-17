// SPDX-License-Identifier: MIT OR Apache-2.0
//! The grants that a forbid with `direct = true` is drawn with, from a stream of their own.

use crate::graph::Graph;
use crate::rules::{Forbids, Form, Grant, Universe};

use super::{Hand, missing, selector};

/// Returns the grants of `form` judged on `universe` of `graph`, drawn
/// from a stream of their own: of a forbid with `direct = true`, once in
/// two, one or two, each a path and a `to` that name no member; of another
/// rule, none.
pub(super) fn grants(form: &Form, universe: &Universe, graph: &Graph) -> Vec<Grant> {
    let Form::Forbid {
        forbids: Forbids::Naming,
        ..
    } = form
    else {
        return Vec::new();
    };
    let random = &mut missing::stream_of(&(form, universe, graph, "granted"));
    let many = if random.one_in(2) {
        0
    } else {
        1 + random.below(2)
    };
    (0..many)
        .map(|_| Grant {
            path: selector(random, graph, 1, Hand::Nothing),
            to: selector(random, graph, 1, Hand::Nothing),
        })
        .collect()
}
