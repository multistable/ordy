// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the comparer prints of a comparison of decisions: a line for each difference and each explained extra, then the outcome; or why it gives none.

use formats::RecordingGiven;

use super::explained::Explanation;
use super::outcome::{Comparison, Difference, Explained, Failure, Outcome, Recordings};

/// Returns where `given` explains: a test at a decision, a test at every decision, or a decision as a whole.
fn named(given: &Explanation) -> String {
    match (&given.change, &given.test) {
        (Some(change), Some(test)) => format!("the test `{test}` at {change}"),
        (None, Some(test)) => format!("the test `{test}` at every decision"),
        (Some(change), None) => format!("the decision {change}"),
        (None, None) => "nothing".to_owned(),
    }
}

/// Returns the line of one difference that no explanation covers.
fn difference(found: &Difference) -> String {
    let said = match found {
        Difference::Missing(change) => {
            format!("{change}: the oracle decides the change, and no record does.")
        }
        Difference::Changed(change) => format!(
            "{change}: the records' `changed` is not the oracle's, so the two sides decided other changes."
        ),
        Difference::Narrowed(change) => {
            format!("{change}: the oracle decides everything, and the records narrow.")
        }
        Difference::Lacks { change, test } => {
            format!("{change}: the oracle owes the test `{test}`, and the records do not.")
        }
        Difference::Everything(change) => {
            format!("{change}: the records decide everything, and the oracle narrows.")
        }
        Difference::Extra { change, test } => {
            format!("{change}: the records owe the test `{test}`, and the oracle does not.")
        }
        Difference::Unused(given) => format!(
            "the explanation of {} covers nothing that the records select beyond the oracle.",
            named(given)
        ),
        Difference::Overreach(given) => format!(
            "the explanation of {} names where the records select less than the oracle, which no explanation covers.",
            named(given)
        ),
    };
    format!("unexplained: {said}")
}

/// Returns the line of one extra that an explanation covers.
fn explained(extra: &Explained) -> String {
    let what = extra
        .test
        .as_ref()
        .map_or_else(|| "everything".to_owned(), |test| format!("`{test}`"));
    format!("explained: {} {what}: {}", extra.change, extra.reason)
}

/// Returns the lines that the comparer prints of `comparison`, on standard output: each difference, each explained extra, then the outcome with what was compared.
#[must_use]
pub fn lines(comparison: &Comparison) -> Vec<String> {
    let mut lines = Vec::new();
    match &comparison.outcome {
        Outcome::Equal => {}
        Outcome::ExplainedSuperset { explained: extras } => {
            lines.extend(extras.iter().map(explained));
        }
        Outcome::Unexplained {
            differences,
            explained: extras,
        } => {
            lines.extend(differences.iter().map(difference));
            lines.extend(extras.iter().map(explained));
        }
    }
    lines.push(format!(
        "{}: {} decisions compared: {} equal, {} explained supersets, {} unexplained; {} of the oracle's and {} of the records' stand alone; {} of the oracle's tests compared.",
        comparison.outcome.name(),
        comparison.compared,
        comparison.equal,
        comparison.supersets,
        comparison.unexplained,
        comparison.oracle_alone,
        comparison.records_alone,
        comparison.tests
    ));
    lines
}

/// Returns the recording that one side was given, as the report shows it: its name and the commit that it names.
fn given(recording: Option<&RecordingGiven>) -> String {
    recording.map_or_else(
        || "none".to_owned(),
        |RecordingGiven { name, commit }| format!("`{name}` of `{commit}`"),
    )
}

/// Returns the lines that the comparer prints of `failure`, on standard error.
#[must_use]
pub fn failed(failure: &Failure) -> Vec<String> {
    match failure {
        Failure::Unmade(each) => each
            .iter()
            .map(|(change, said)| {
                format!("error: the oracle could not make the decision of {change}: {said}")
            })
            .collect(),
        Failure::Recordings(each) => each
            .iter()
            .map(|Recordings { change, oracle, records }| {
                format!(
                    "error: {change}: the oracle was given the recording {} and the records {}, so the two sides answer other questions.",
                    given(oracle.as_ref()),
                    given(records.as_ref())
                )
            })
            .collect(),
        Failure::Working(each) => each
            .iter()
            .map(|change| {
                format!(
                    "error: {change}: a side decided the working tree over the commit, and a decision of a working tree is never compared as a commit's."
                )
            })
            .collect(),
        Failure::NothingCompared => vec![
            "error: no decision of the oracle's is answered by a record, so nothing is compared."
                .to_owned(),
        ],
    }
}
