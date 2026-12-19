// SPDX-License-Identifier: MIT OR Apache-2.0
//! A key given twice in one object of a record, read as its last value (5.7 of `docs/spec/record.md`).

use super::example::{EXAMPLE, edited, example};
use crate::{Record, RecordError};

/// The example's finding's `message`, as its line writes it.
const MESSAGE: &str = r#""message":"billing/ledger can now load billing/client.""#;

/// Returns [`EXAMPLE`] with `field`, a key and its value, given before every key of the record.
fn first(field: &str) -> String {
    EXAMPLE.replacen('{', &format!("{{{field},"), 1)
}

/// Returns [`EXAMPLE`] with `field`, a key and its value, given after every key of the record.
fn last(field: &str) -> String {
    let open = EXAMPLE
        .strip_suffix('}')
        .expect("the example is one object");
    format!("{open},{field}}}")
}

/// A key of the record given twice reads as its last value, whichever value comes first.
///
/// Scenario: the example record is read with `producer` given again, as `ordy 9.9.9`, once before its own and once after it.
///
/// Expected behavior:
/// - given before, the record is the example, whose own `producer` comes last;
/// - given after, the record is the example with the producer `ordy 9.9.9`.
#[test]
fn a_key_of_the_record_given_twice_reads_as_its_last_value() {
    let given = r#""producer":"ordy 9.9.9""#;
    let mut later = example();
    later.producer = "ordy 9.9.9".to_owned();

    assert_eq!(Record::read(&first(given)), Ok(example()));
    assert_eq!(Record::read(&last(given)), Ok(later));
}

/// A key of a finding given twice reads as its last value, whichever value comes first.
///
/// Scenario: the example record is read with its finding's `message` given again, once before its own and once after it.
///
/// Expected behavior:
/// - given before, the record is the example, whose own message comes last;
/// - given after, the finding's message is the one given after.
#[test]
fn a_key_of_a_finding_given_twice_reads_as_its_last_value() {
    let before = EXAMPLE.replacen(
        MESSAGE,
        &format!(r#""message":"Given first.",{MESSAGE}"#),
        1,
    );
    let after = EXAMPLE.replacen(MESSAGE, &format!(r#"{MESSAGE},"message":"Given last.""#), 1);
    let mut later = example();
    edited(&mut later.findings, 0, |finding| {
        finding.message = "Given last.".to_owned();
    });

    assert_eq!(Record::read(&before), Ok(example()));
    assert_eq!(Record::read(&after), Ok(later));
}

/// `format_version` given twice reads as its last value: the version that comes last is the one known or refused.
///
/// Scenario: the example record, of version 1, is read with `format_version` given again as 2, once before its own and once after it.
///
/// Expected behavior:
/// - given before, the record is the example, of version 1;
/// - given after, the record is refused as of version 2.
#[test]
fn a_format_version_given_twice_reads_as_its_last_value() {
    let given = r#""format_version":2"#;

    assert_eq!(Record::read(&first(given)), Ok(example()));
    assert_eq!(
        Record::read(&last(given)),
        Err(RecordError::UnknownVersion("2".to_owned()))
    );
}
