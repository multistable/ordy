// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the benchmark, held whole by equality with the
//! tables of `table.rs`, as the first workflow is by its own.

use xtask::ci::LISTED;

use super::table::{REST, STEPS};
use crate::ci::workflow::{Held, stated_in};

/// The workflow's path from the root.
pub(super) const FILE: &str = ".github/workflows/bench.yml";

/// The workflow, as committed.
pub(super) const WORKFLOW: &str = include_str!("../../../../../../.github/workflows/bench.yml");

/// Every step of the workflow of the benchmark is the table's, with its script whole.
///
/// Scenario: the committed workflow is parsed, and the steps of each of its
/// two jobs are set beside that job's in the table, in order: a step's name,
/// or its action where it has no name; each key it states beside its name
/// and its script; and its script.
///
/// Expected behavior:
/// - the workflow is the first that the tool lists, `bench.yml`;
/// - its jobs are `parse` and `compare`, and the table holds steps of no
///   other job;
/// - `parse` states seven steps and `compare` three, and they are the
///   table's, each in its place with the same name, the same keys with the
///   same values, and the same script, line for line.
#[test]
fn every_step_of_the_workflow_of_the_benchmark_is_the_table_s() {
    let stated = stated_in(FILE, WORKFLOW).expect("the text is read");
    let jobs = stated.jobs();

    assert_eq!(LISTED.first(), Some(&"bench.yml"));
    assert_eq!(jobs, ["parse", "compare"]);
    assert!(
        STEPS
            .iter()
            .all(|step| ["parse", "compare"].contains(&step.job))
    );
    for (job, count) in [("parse", 7), ("compare", 3)] {
        let tabled: Vec<Held> = STEPS
            .iter()
            .filter(|step| step.job == job)
            .map(|step| {
                let keys = step
                    .keys
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                    .collect();
                (step.name.to_owned(), keys, step.run.map(str::to_owned))
            })
            .collect();
        let stated = stated.steps(job);
        assert_eq!(stated.len(), count, "the job `{job}`");
        assert_eq!(stated, tabled, "the job `{job}`");
    }
}

/// Every other key of the workflow of the benchmark is the table's.
///
/// Scenario: the committed workflow is parsed, its jobs' steps are left out,
/// and every key that remains is flattened: the name, the one event, which
/// is a start by hand, the permissions and the environment at the top, and
/// each job's runner, time limit and permissions.
///
/// Expected behavior:
/// - the keys and their values are the table's: no key more, none less, and
///   no value another, so that the workflow starts on no other event, has no
///   permission at its top, and reads the repository's contents alone.
#[test]
fn every_other_key_of_the_workflow_of_the_benchmark_is_the_table_s() {
    let stated = stated_in(FILE, WORKFLOW).map(|stated| stated.rest);
    let mut tabled: Vec<(String, String)> = REST
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    tabled.sort();

    assert_eq!(stated, Ok(tabled));
}
