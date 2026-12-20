// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `released` of `verify`: every golden JSON output of the command
//! line's tests is judged against the schemas that the newest release
//! published, so that a writer that leaves a schema which a release
//! published is `OUT-003`, whatever the committed schemas say. The goldens
//! are each file of the command line's crate whose name ends in `.json`, as
//! git lists them, tracked or new: so a folder of goldens that moves within
//! the crate is judged where it went, and the note says how many were
//! judged. A crate that holds none is `OUT-003`, never a pass. The stage
//! `schemas` judges a change to a committed schema against the one before
//! it; a writer that leaves its schema leaves it in no committed file, and
//! only its output shows it, which the goldens hold.
//!
//! The newest release is that of the newest entry under `releases/` whose
//! tag, `v` and its version, stands in the clone: an entry that a branch
//! adds is tagged once it is published, so the release before it is the
//! one judged against until then. The stage reads the folder of schemas as
//! that tag holds it, from git, writes each file under the target
//! directory, and runs the example `released` of the command line's crate
//! with the copy and the goldens. The example judges each golden's line against the
//! release's schema of an output, and the result of a command that answered
//! against the release's schema of the format that the command's leaf names
//! for it (`released` of the crate of the formats), each schema read by the
//! rule of what may grow that the stage `schemas` holds a change to; each
//! part that leaves its schema is `OUT-003` at the golden. A format that the release does not publish, as
//! one whose version has moved since, is judged against nothing, never
//! refused, since a new version is not the older reader's
//! (`docs/versioning.md`), and the stage's note names each such format.
//!
//! Before the first release, where the tree holds no release entry, no
//! reader of a format exists and the stage judges nothing; its note says
//! so. Entries of which no tag stands in the clone, as in a clone that
//! fetched no tag, are a failed tool, never a pass. The crate is run as
//! any program of the workspace is, so that the tool depends on nothing of
//! it; an example that does not build judges nothing, and is a failed tool
//! beside the compiler's findings.

use std::path::Path;
use std::sync::OnceLock;

use crate::changed::git;
use crate::changelog::release::held;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::r#gen::before::{self, Held};
use crate::r#gen::stage::unbuilt;
use crate::r#gen::{Generator, LINT};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::at_file;
use crate::stages::cargo_messages::{Levels, compiler_findings};
use crate::system::System;

/// The folders whose change concerns the stage: the command line's crate,
/// whose goldens and leaves it reads, and the crate of the formats, whose
/// judging it runs.
pub const WATCHED: [&str; 2] = ["crates/faces/cli/", "crates/formats/"];

/// The folder of the schemas that a release published, as its tag holds it.
const SCHEMAS: &str = "crates/formats/schemas/";

/// The folder whose JSON files are the goldens of the command line's tests.
const GOLDENS: &str = "crates/faces/cli/";

/// What is listed from git to find the goldens, as a failure of git names it.
const LISTED: &str = "the golden outputs of the command line's tests";

/// What is listed from git to find the newest release, as a failure of git
/// names it.
const TAGS: &str = "the tags of the releases";

/// The example that judges the goldens, run as a generator is.
pub const JUDGE: Generator = Generator {
    package: "ordy-cli",
    example: "released",
    mend: "Write the output as the release's schema of its format reads it, or give the format its next version, beside the one before, as `docs/versioning.md` asks of a change that breaks",
    judges: None,
};

/// The stage that judges the goldens against the newest release's schemas.
#[derive(Debug, Default)]
pub struct Released {
    /// What the note adds once a run has said what it judged against.
    said: OnceLock<String>,
}

impl Stage for Released {
    fn name(&self) -> &'static str {
        "released"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if WATCHED.iter().any(|folder| context.change.touches(folder)) {
            Decision::Run
        } else {
            Decision::Skip(
                context
                    .change
                    .untouched("neither the command line's crate nor that of the formats"),
            )
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let (outcome, said) = run(context, system);
        if let Some(said) = said {
            self.said.get_or_init(|| said);
        }
        outcome
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.said.get().cloned()
    }
}

/// Judges every golden against the newest release's schemas, and returns
/// what it found with the sentence that the note adds.
#[must_use]
pub fn run(context: &Context, system: &dyn System) -> (Outcome, Option<String>) {
    let tag = match newest(context, system) {
        Ok(Some(tag)) => tag,
        Ok(None) => {
            return (
                Outcome::default(),
                Some("It judged no golden: the tree holds no release entry, and before the first release no reader of a format exists.".to_owned()),
            );
        }
        Err(failed) => return (Outcome::failed(failed), None),
    };
    let copied = before::copied(
        SCHEMAS,
        &tag,
        &context.scratch("released"),
        &Held::Every,
        context,
        system,
    );
    let copy = match copied.map(|copied| copied.at) {
        Ok(Some(copy)) => copy,
        Ok(None) => {
            return (
                Outcome::default(),
                Some(format!(
                    "It judged no golden: the tag `{tag}` holds no file under `{}`.",
                    SCHEMAS.trim_end_matches('/')
                )),
            );
        }
        Err(failed) => return (Outcome::failed(failed), None),
    };
    let goldens = match goldens(context, system) {
        Ok(goldens) => goldens,
        Err(failed) => return (Outcome::failed(failed), None),
    };
    if goldens.is_empty() {
        let folder = GOLDENS.trim_end_matches('/');
        let none = at_file(
            LINT,
            folder,
            &format!(
                "No golden output of the command line's tests was judged against the schemas of `{tag}`: `{folder}` holds no JSON file"
            ),
            &format!(
                "Keep each golden output of the command line's tests as a `.json` file under `{folder}`, where the stage reads them"
            ),
        );
        return (
            Outcome::found(vec![none]),
            Some(format!(
                "It judged no golden against the schemas of `{tag}`."
            )),
        );
    }
    let copy = copy.to_string_lossy();
    let mut words = vec![copy.as_ref()];
    words.extend(goldens.iter().map(String::as_str));
    let invocation = JUDGE.invocation(context, &words);
    let output = match JUDGE.tool().launch(system, &invocation) {
        Ok(output) => output,
        Err(failed) => return (failed, None),
    };
    let (mut findings, unjudged) = read(&output.stdout, &tag);
    findings.extend(compiler_findings(
        &output.stdout,
        &context.root,
        Levels::Errors,
        "rustc",
    ));
    let mut outcome = JUDGE.tool().judge(&invocation, &output, findings);
    if unbuilt(&output.stdout) {
        outcome.absorb(Outcome::failed(ToolFailure::new(
            JUDGE.package,
            &format!("The example `{}` of `{}` could not be built, so no golden was judged against `{tag}`", JUDGE.example, JUDGE.package),
            "Mend what the compiler's findings name, and run `cargo xtask verify` again.",
        )));
    }
    outcome.settle();
    (outcome, Some(said(&tag, goldens.len(), &unjudged)))
}

/// Returns each golden of the command line's tests, by its path from the
/// root, in their order: each file under [`GOLDENS`] whose name ends in
/// `.json`, that git tracks or that is new and not ignored.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the files.
fn goldens(context: &Context, system: &dyn System) -> Result<Vec<String>, ToolFailure> {
    let listed = git(
        system,
        &context.root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            GOLDENS,
        ],
        LISTED,
    )?;
    let mut goldens: Vec<String> = listed
        .stdout
        .split('\0')
        .filter(|path| {
            Path::new(path)
                .extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(str::to_owned)
        .collect();
    goldens.sort();
    goldens.dedup();
    Ok(goldens)
}

/// Returns what the example's report in `stdout` holds, judged against
/// `tag`: a finding for each part that leaves its schema, and each format
/// judged against nothing, once, in the order first named.
fn read<'a>(stdout: &'a str, tag: &str) -> (Vec<Finding>, Vec<&'a str>) {
    let mut findings = Vec::new();
    let mut unjudged = Vec::new();
    for line in stdout.lines() {
        let Some((word, rest)) = line.split_once(' ') else {
            continue;
        };
        let Some((path, said)) = rest.split_once(": ") else {
            continue;
        };
        match word {
            "leaves" => {
                let (format, why) = said
                    .split_once(": ")
                    .unwrap_or((said, "it does not meet it"));
                findings.push(at_file(
                    LINT,
                    path,
                    &format!("The output no longer meets the schema of `{format}` that `{tag}` published: {why}"),
                    JUDGE.mend,
                ));
            }
            "unjudged" if !unjudged.contains(&said) => unjudged.push(said),
            _ => {}
        }
    }
    (findings, unjudged)
}

/// Returns the sentence that the note adds: how many goldens were judged,
/// the tag judged against, and each format of `unjudged`, which the release
/// does not publish.
fn said(tag: &str, judged: usize, unjudged: &[&str]) -> String {
    let goldens = if judged == 1 {
        "the one golden output".to_owned()
    } else {
        format!("the {judged} golden outputs")
    };
    let judged =
        format!("It judged {goldens} of the command line's tests against the schemas of `{tag}`.");
    if unjudged.is_empty() {
        return judged;
    }
    let formats: Vec<String> = unjudged
        .iter()
        .map(|format| format!("`{format}`"))
        .collect();
    format!(
        "{judged} It judged against nothing each part of the format {}, which `{tag}` does not publish: a new version is not the older reader's.",
        formats.join(", ")
    )
}

/// Returns the tag of the newest release entry under `releases/` whose tag
/// stands in the clone; none where the tree holds no entry.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the tags, and one where no
/// entry's tag stands, so that a clone without tags never passes unjudged.
fn newest(context: &Context, system: &dyn System) -> Result<Option<String>, ToolFailure> {
    let (entries, _) = held::gathered(&context.root, system);
    let mut versions: Vec<_> = entries.iter().map(|entry| entry.version).collect();
    versions.sort_by(|one, other| other.cmp(one));
    let Some(latest) = versions.first() else {
        return Ok(None);
    };
    let listed = git(system, &context.root, &["tag", "--list", "v*"], TAGS)?;
    let tags: Vec<&str> = listed.stdout.lines().map(str::trim).collect();
    versions
        .iter()
        .map(|version| format!("v{version}"))
        .find(|tag| tags.contains(&tag.as_str()))
        .map(Some)
        .ok_or_else(|| {
            ToolFailure::new(
                "git",
                &format!("No release entry under `releases/` has its tag in this clone, `v{latest}` among them, so the schemas that a release published cannot be read"),
                "Fetch the repository's tags, with `git fetch --tags`, and run `cargo xtask verify` again.",
            )
        })
}
