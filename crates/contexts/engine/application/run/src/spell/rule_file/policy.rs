// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of the table `impact`, the policy that the engine reads, in the published language.

use formats::{RuleKey, RuleValue};
use impact::Group;

use super::keys::texts;
use crate::impact::{DAY, HOUR, LONGEST, PolicyRow, SHARE, STANDS, Takes};

/// The form of a text that holds a character which is no white space, each
/// that Unicode says is one named: readers of a schema differ on `\S`.
const WRITTEN: &str = r"[^\t-\r \u0085\u00A0\u1680\u2000-\u200A\u2028\u2029\u202F\u205F\u3000]";

/// Returns the keys of the policy, or of an entry of one of its lists, that
/// `rows` gives.
pub(super) fn policy(rows: &[PolicyRow]) -> Vec<RuleKey> {
    rows.iter()
        .map(|row| RuleKey {
            name: row.name,
            required: row.required,
            says: row.says,
            holds: taken(row.holds),
        })
        .collect()
}

/// Returns what `takes` is.
fn taken(takes: Takes) -> RuleValue {
    match takes {
        Takes::Text => RuleValue::Text,
        Takes::Why => RuleValue::Formed(WRITTEN.to_owned(), Vec::new()),
        Takes::Share => RuleValue::Share(SHARE),
        Takes::Span => RuleValue::Formed(span(LONGEST), Vec::new()),
        Takes::Groups => {
            let groups = Group::ALL.map(Group::name).to_vec();
            RuleValue::List(Box::new(RuleValue::OneOf(groups)))
        }
        Takes::Paths => texts(),
        Takes::Stands => RuleValue::OneOf(STANDS.to_vec()),
        Takes::Up => RuleValue::From(1),
        Takes::Entries(rows) => RuleValue::List(Box::new(RuleValue::Table(policy(rows)))),
    }
}

/// Returns the form of a text of whole hours or days, as `24h` or `3d`, of
/// `most` seconds at most, its digits after any number of zeros.
fn span(most: i64) -> String {
    let upto = |each: i64| {
        let counts: Vec<String> = (0..=most / each).map(|count| count.to_string()).collect();
        counts.join("|")
    };
    format!("^0*(({})h|({})d)$", upto(HOUR), upto(DAY))
}
