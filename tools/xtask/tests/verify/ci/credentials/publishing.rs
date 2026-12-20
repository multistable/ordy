// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one job of a workflow that may publish, and what the holder of
//! `hold.rs` holds of it beside what it holds of any job: its environment,
//! its condition and its concurrency; the form of `with` that it gives an
//! action of its own; the one condition of each of its steps, and no status
//! function in any but the one step that the code names; the order of its
//! steps; and what it keeps with the run before it uploads.

use serde_json::{Map, Value};

use super::actions::{ATTEST, PUBLISH, UPLOAD, fits};
use super::hold::{named, shown};

/// The one job of a workflow that may publish, and what it alone may hold.
pub(crate) struct Publishing {
    /// The job's id.
    pub(crate) job: &'static str,
    /// The environment that it runs in, byte for byte: the one whose
    /// approval it waits for.
    pub(crate) environment: &'static str,
    /// The one condition that it runs on, byte for byte.
    pub(crate) condition: &'static str,
    /// Its `concurrency`, as JSON, exactly: the group that keeps two runs
    /// from publishing at once.
    pub(crate) concurrency: &'static str,
    /// What it is granted, each scope with its access, and nothing more.
    pub(crate) permissions: &'static [(&'static str, &'static str)],
    /// The actions that its steps alone use, beside the workflow's.
    pub(crate) actions: &'static [&'static str],
    /// The actions that it gives a form of `with` of its own, each with
    /// that form as JSON, exactly: a step of it that uses one takes that
    /// form and no other, and no other job takes it.
    pub(crate) forms: &'static [(&'static str, &'static str)],
    /// The expressions that it alone holds, beside the workflow's, its
    /// condition and its steps' conditions, byte for byte.
    pub(crate) expressions: &'static [&'static str],
    /// Each of its steps that runs on a condition, by its name, or by its
    /// action where it has no name, with that condition, byte for byte:
    /// every other step of it runs on none, and so only where every step
    /// before it passed.
    pub(crate) conditions: &'static [(&'static str, &'static str)],
    /// The path that it keeps with the run, by the action that keeps an
    /// artefact, after its step that attests and before its step that
    /// uploads to Python's package index: what a person finishes a release
    /// from by hand, once the index holds a file of it.
    pub(crate) keeps: &'static str,
    /// The variables that a step of it alone sets, beside the workflow's.
    pub(crate) env_keys: &'static [&'static str],
    /// Its steps, by their names, in the order that they run: the step that
    /// refuses another commit before those that write, attest, keep and
    /// upload what is published.
    pub(crate) order: &'static [&'static str],
}

/// The status functions of an expression, each by its name, which an
/// expression may spell in any case: a condition that calls one runs its
/// step on how the steps before it ended, and not only where they passed.
const STATUS: [&str; 4] = ["always", "cancelled", "success", "failure"];

/// The one step of the job that publishes that may run on a status
/// function, with the one condition that it runs on: the step that says how
/// to finish an upload that stopped, once the upload failed. It stands in
/// the code and not in the lists, so that no edit of the lists beside the
/// workflow admits another.
const ON_A_STOPPED_UPLOAD: (&str, &str) = (
    "Say how to finish an upload that stopped",
    "${{ failure() && (steps.upload.outcome == 'failure' || steps.upload-api.outcome == 'failure') }}",
);

/// Returns whether `condition` calls a status function, in any case, with
/// any space before its parenthesis.
fn calls_a_status(condition: &str) -> bool {
    let folded: String = condition
        .chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    STATUS
        .iter()
        .any(|status| folded.contains(&format!("{status}(")))
}

/// What the job that publishes, `id`, holds beside a job's: its one
/// environment, its one condition and its one concurrency, each byte for
/// byte.
pub(super) fn publishing_head(
    id: &str,
    job: &Map<String, Value>,
    publishing: &Publishing,
    found: &mut Vec<String>,
) {
    if job.get("environment") != Some(&Value::from(publishing.environment)) {
        found.push(format!(
            "the job `{id}` runs in the environment {}, where it runs in `{}` alone",
            shown(job.get("environment")),
            publishing.environment
        ));
    }
    if job.get("if") != Some(&Value::from(publishing.condition)) {
        found.push(format!(
            "the job `{id}` runs on the condition {}, where it runs on `{}` alone",
            shown(job.get("if")),
            publishing.condition
        ));
    }
    let concurrency = serde_json::from_str::<Value>(publishing.concurrency).ok();
    if job.get("concurrency") != concurrency.as_ref() {
        found.push(format!(
            "the job `{id}` waits in the concurrency {}, where it waits in `{}` alone",
            shown(job.get("concurrency")),
            publishing.concurrency
        ));
    }
}

/// The job that publishes, `id`, keeps what its list names with the run,
/// by the action that keeps an artefact, between its step that attests and
/// its step that uploads to Python's package index.
pub(super) fn kept(id: &str, steps: &[Value], publishing: &Publishing, found: &mut Vec<String>) {
    let using = |action: &str| {
        steps
            .iter()
            .position(|step| step.get("uses").and_then(Value::as_str) == Some(action))
    };
    let keeping = steps.iter().position(|step| {
        step.get("uses").and_then(Value::as_str) == Some(UPLOAD)
            && step.pointer("/with/path").and_then(Value::as_str) == Some(publishing.keeps)
    });
    let between = matches!(
        (using(ATTEST), keeping, using(PUBLISH)),
        (Some(attest), Some(keep), Some(upload)) if attest < keep && keep < upload
    );
    if !between {
        found.push(format!(
            "the job `{id}` keeps no `{}` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
            publishing.keeps
        ));
    }
}

/// Returns whether `with` is the form that the lists give `action`: in the
/// job that publishes, `publishing`, the form of its own where it gives
/// the action one, exactly; and else the one form of the workflow's.
pub(super) fn fitting(action: &str, with: Option<&Value>, publishing: Option<&Publishing>) -> bool {
    publishing
        .and_then(|publishing| publishing.forms.iter().find(|(own, _)| *own == action))
        .map_or_else(
            || fits(action, with),
            |(_, form)| with == serde_json::from_str::<Value>(form).ok().as_ref(),
        )
}

/// The condition of one step of the job that publishes, `id`: the one that
/// its list gives the step, byte for byte, or none where it gives none; and
/// none that calls a status function, but on the one step that the code
/// names, with its one condition.
pub(super) fn condition(
    id: &str,
    step: &Map<String, Value>,
    publishing: &Publishing,
    found: &mut Vec<String>,
) {
    let name = named(step);
    let given = publishing
        .conditions
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, condition)| Value::from(*condition));
    let stated = step.get("if");
    if stated != given.as_ref() {
        let alone = given.as_ref().map_or_else(
            || "on none, and so only where every step before it passed".to_owned(),
            |given| format!("on {given} alone"),
        );
        found.push(format!(
            "the step \"{name}\" of `{id}` runs on the condition {}, where it runs {alone}",
            shown(stated)
        ));
    }
    if let Some(stated) = stated.and_then(Value::as_str)
        && calls_a_status(stated)
        && (name, stated) != ON_A_STOPPED_UPLOAD
    {
        let (alone, on) = ON_A_STOPPED_UPLOAD;
        found.push(format!(
            "the step \"{name}\" of `{id}` runs on `{stated}`, which calls a status function, as the step \"{alone}\" alone may, on `{on}`"
        ));
    }
}

/// The steps that the list of the job that publishes, `id`, orders stand in
/// that order, each before the next.
pub(super) fn ordered(id: &str, steps: &[Value], publishing: &Publishing, found: &mut Vec<String>) {
    let at = |name: &str| {
        steps
            .iter()
            .position(|step| step.as_object().map(named) == Some(name))
    };
    for pair in publishing.order.windows(2) {
        let [before, after] = pair else {
            continue;
        };
        let in_order = matches!(
            (at(before), at(after)),
            (Some(first), Some(then)) if first < then
        );
        if !in_order {
            found.push(format!(
                "the job `{id}` does not run the step \"{before}\" before the step \"{after}\", as its list orders them"
            ));
        }
    }
}
