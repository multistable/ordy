// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check names where it is asked to name every rule and every breach that it counts, as a program that compares its answer whole asks (2.2 of `docs/spec/record.md`).

use super::{File, file, line, naming};
use crate::check::Named;

/// A check asked to name every one names each breach that it counts, new and owed: what a program asks that compares a check's answer whole (2.2 of `docs/spec/record.md`).
///
/// Scenario: a change that adds 30 missing imports, each in a file of its own; and a head that keeps its base's cycle of 8 files; each checked naming every one.
///
/// Expected behavior:
/// - the first names the 30 new breaches that it counts;
/// - the second names the 28 owed pairs that it counts.
#[test]
fn a_check_asked_to_name_every_one_names_each_breach_that_it_counts() {
    let missing = |written: bool| -> Vec<File> {
        let each = (0..30).map(|at| {
            let gone = format!("gone{at:02}");
            let imports: &[&str] = if written { &[&gone] } else { &[] };
            file(&format!("z{at:02}"), imports)
        });
        each.collect()
    };
    let cycle = line(8, &["m000"]);

    let added = naming(&missing(false), &missing(true), Named::Every);
    let kept = naming(&cycle, &cycle, Named::Every);

    assert_eq!((added.new.len(), added.totals.new), (30, 30));
    assert_eq!((kept.owed.len(), kept.totals.owed), (28, 28));
}
