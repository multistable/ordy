// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a refusal: what happened, what it is about, what to do, and the commands that may follow, made from the output alone.

use std::fmt::Write as _;

use formats::{Outcome, Output, plain};

use crate::human::fields::put;

/// Returns the rendering of a refused output, or nothing for a result: its message, each of its details and its fix beneath it, and each command that may follow.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        return None;
    };
    let mut rendering = format!("refused: {}\n", plain(refusal.message()));
    for (key, detail) in refusal.details() {
        put(&mut rendering, &format!("{}:", plain(key)), detail, 2);
    }
    // A `String` takes every write, so none of these can fail.
    let _ = writeln!(rendering, "  fix: {}", plain(refusal.fix()));
    for (place, action) in output.next_actions().iter().enumerate() {
        let lead = if place == 0 { "try" } else { "" };
        let _ = writeln!(rendering, "{lead:<5} {}", plain(&action.command));
    }
    Some(rendering)
}
