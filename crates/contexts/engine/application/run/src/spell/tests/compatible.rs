// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a check in the compatible reading: the revision that it names.

use compat::{Report, Unseen};
use formats::Revision;

use super::AT;
use crate::compatible::Checked;
use crate::engine::{Asked, InMemory};
use crate::spell::compatible::check;

/// A check in the compatible reading names the revision that it was asked of, and the working tree where it was asked of none.
///
/// Scenario: an engine answers the check of `.` with a report of no contract; it is asked once at the commit `c0ffee` and once of the working tree, as the face always asks.
///
/// Expected behavior:
/// - the check asked at the commit names the revision fixed at `c0ffee`;
/// - the check asked of the working tree names the working tree.
#[test]
fn a_compatible_check_names_the_revision_that_it_was_asked_of_or_the_working_tree() {
    let report = Report {
        files: 1,
        dependencies: 0,
        contracts: Vec::new(),
        twice: Vec::new(),
        unseen: Unseen::default(),
    };
    let checked = Checked {
        file: ".importlinter".to_owned(),
        report,
    };
    let engine = InMemory::new().with_check(".", None, Ok(checked));

    let fixed = check(&engine, &Asked::at(".").at_revision("c0ffee"), None, AT).unwrap();
    let working = check(&engine, &Asked::at("."), None, AT).unwrap();

    let expected = (
        Revision::Fixed {
            id: "c0ffee".to_owned(),
        },
        Revision::Working,
    );
    assert_eq!((fixed.revision, working.revision), expected);
}
