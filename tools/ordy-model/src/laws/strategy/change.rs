// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change of a base into a head: files added, removed and edited, and files left alone whose edges differ (section 2 of `docs/spec/impact.md`).

use crate::graph::{File, Files, Kind};
use crate::impact::Change;

use super::super::random::Random;
use super::derived::{changed, lacking, renamed, rewired, smaller};
use super::moving::at;
use super::{Mix, graph};

/// Returns a change, drawn so that a head is mostly its base: a graph of
/// [`graph`], its edges halved once in two, each of its test files named as
/// a test module; a base and a head that each lack a file of it once in
/// four, as a change removes and adds files; each file of both edited once
/// in five, its edges and those into it redrawn as [`rewired`] draws them;
/// once in six, any edge of the head changed, as a root that moves changes
/// what an untouched file loads; and once in six, its external packages
/// renamed. The files touched are those that one side lacks and those
/// edited. Each other file that both hold may load any file once in eight.
#[must_use]
pub fn change(random: &mut Random) -> Change {
    let drawn = graph(random, Mix::Mixed);
    let drawn = if random.one_in(2) {
        smaller(random, &drawn)
    } else {
        drawn
    };
    let whole = at(&drawn, &|file: &File| match drawn.kind(file) {
        Kind::Test => format!("test_{file}"),
        Kind::Source => file.clone(),
    });
    let base = lacking(random, &whole);
    let head = lacking(random, &whole);
    let (before, after) = (base.file_set(), head.file_set());
    let both: Files = before.intersection(&after).cloned().collect();
    let edited: Files = both.iter().filter(|_| random.one_in(5)).cloned().collect();
    let mut head = rewired(random, &head, &edited);
    if random.one_in(6) {
        head = changed(random, &head);
    }
    if random.one_in(6) {
        head = renamed(random, &head);
    }
    let touched: Files = before
        .symmetric_difference(&after)
        .chain(&edited)
        .cloned()
        .collect();
    let loads_any = both
        .difference(&touched)
        .filter(|_| random.one_in(8))
        .cloned()
        .collect();
    Change {
        base,
        head,
        touched,
        loads_any,
    }
}
