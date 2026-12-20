// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` of `verify`: a change that touches the folder of a
//! generator that judges one ([`Generator::judges`]) is judged against the
//! folder before the change, by that generator itself, so that a break
//! written into the sources and the committed file alike is `OUT-003`,
//! wherever the file stands. The folder before the change is the folder as
//! the commit that the change is measured from holds it: where the branch
//! parted from its base, which is the base's tip for a branch that holds
//! it, as every change that lands does.
//!
//! The stage reads every file of that folder from git, writes under the
//! target directory each whose format the newest release publishes
//! (`before::held`), and runs the generator as `gen` does, with
//! `--against <the folder before the change> <the folder>`. A format is
//! held from the release that publishes it: one that the newest release
//! does not publish, as a next version that no release has published yet,
//! has no reader, may change in any way, and the stage's note names it.
//! The newest release is that of the newest entry under `releases/`; where
//! the tree holds none, or that entry's tag does not stand in the clone at
//! a commit that holds it, as before its release is published, every file
//! is written, and the note says why. The generator pairs the schemas of the two folders by the
//! format that each states, its `$id`, wherever it stands, and each `break`
//! line that it prints is `OUT-003` at the file, with the generator's
//! mend, and each `refuse` line one with that of the keys of `ordy.toml`:
//! a format held before the change that the change no longer publishes is
//! one too, at the file that stated it; a format that only the change publishes, as a
//! next version beside the one before, is held to nothing. A format whose
//! removal the change declares, with a waiting file of the kind `removed`
//! that it adds under `changes/`, that breaks and names the format's
//! surface, is given to the generator with `--retired`, and its loss is no
//! break: the stage reads the waiting file, never the change's words. Two
//! files of the folder that state one format are the stage's own finding,
//! `[schemas]`, at the second. A generator that does not build judges
//! nothing, and is a failed tool beside the compiler's findings.
//!
//! The crate that holds the schemas is run as any program of the workspace
//! is, so that the tool depends on nothing of it. Where no base is known,
//! as outside a git repository, the stage judges nothing. Where the base
//! holds no release, and where the commit that the change is measured from
//! holds no file in the folder that is held, the stage compares no schema,
//! and still judges the folder's own files for `[schemas]`, which neither
//! has a say in.
//!
//! A format is promised from the first release on: before it no reader of a
//! format exists, so no change to a committed schema breaks one. Whether a
//! reader exists is a fact of the base as it is named, at its tip, and not
//! of the commit that the change is measured from: a branch that parted
//! before the first release is judged once its base is released. So the
//! stage lists what the base holds at `releases` before it compares a
//! folder, in one listing that reads no file, and compares nothing where
//! the base holds no release; its note says which of two it met. One is a
//! base that holds nothing there, no file of that name and no folder. The
//! other is a folder whose every name is one that the changelog calls no
//! entry, since it opens with `.`
//! ([`crate::changelog::release::history::is_entry`]), as a file that
//! keeps an empty folder does: the lints of the changelog let a tree stand
//! so, and the two parts agree by the one predicate. Anything else there
//! is taken for a release, a file named `releases` too, so that what is
//! not known is never read as no release: what a file there is, is for the
//! lints of the changelog to judge (`CHANGE-003`). A base that git cannot
//! list is a failed tool.
//!
//! On a branch that parted before its base was released, a finding is of
//! the branch's own change: the stage compares with the schema where the
//! branch parted, so it reports no break that the branch did not make. A
//! break that only merging the base would make is seen once the branch
//! holds the base's tip, which is what lands.

use std::sync::OnceLock;

use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::r#gen::before;
use crate::r#gen::report;
use crate::r#gen::{GENERATORS, Generator};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;

/// The id of a fault of the folder itself: two files that state one format.
pub const OWN: &str = "schemas";

/// The stage that judges a change to a committed schema against the one
/// before the change.
#[derive(Debug, Default)]
pub struct Schemas {
    /// What the note adds once a run has said it: that no schema was
    /// compared, since the base holds no release, or which formats were
    /// held to nothing, since the newest release does not publish them.
    said: OnceLock<String>,
}

impl Stage for Schemas {
    fn name(&self) -> &'static str {
        "schemas"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if judged(GENERATORS).any(|(_, folder)| context.change.touches(folder)) {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched("no committed schema"))
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let (outcome, said) = run(GENERATORS, context, system);
        if let Some(said) = said {
            self.said.get_or_init(|| said);
        }
        outcome
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.said.get().cloned()
    }
}

/// Returns each generator of `generators` that judges a folder, with it.
fn judged(generators: &[Generator]) -> impl Iterator<Item = (&Generator, &'static str)> {
    generators
        .iter()
        .filter_map(|generator| generator.judges.map(|folder| (generator, folder)))
}

/// Judges each folder of each generator of `generators` that judges one,
/// where the change touches it: the folder's own files, and, once the base
/// holds what may be a release, the folder against the one that the commit
/// measured from holds, each schema of it whose format the newest release
/// publishes. A change that touches such a folder asks the base first.
///
/// Returns what it found, and the sentence that the note adds where no
/// schema was compared, since the base holds no release, or where a format
/// of the base was held to nothing, since the newest release does not
/// publish it.
#[must_use]
pub fn run(
    generators: &[Generator],
    context: &Context,
    system: &dyn System,
) -> (Outcome, Option<String>) {
    let Change::Known { base, from, paths } = context.against() else {
        return (Outcome::default(), None);
    };
    let touched = |folder: &str| paths.iter().any(|changed| changed.path.starts_with(folder));
    let mut uncompared = None;
    if judged(generators).any(|(_, folder)| touched(folder)) {
        match before::stands(base, context, system) {
            Ok(stands) => uncompared = stands.uncompared(base),
            Err(failed) => return (Outcome::failed(failed), None),
        }
    }
    let mut said: Vec<String> = uncompared.iter().cloned().collect();
    let retired = match before::retired(paths, from, context, system) {
        Ok(retired) => retired,
        Err(failed) => return (Outcome::failed(failed), None),
    };
    let mut outcome = Outcome::default();
    for (generator, folder) in judged(generators) {
        if touched(folder) {
            if uncompared.is_none() {
                let (judged, left) = judge(
                    generator,
                    generators,
                    (folder, from, &retired),
                    context,
                    system,
                );
                outcome.absorb(judged);
                said.extend(left);
            }
            outcome.absorb(Outcome::found(claimed_twice(folder, context, system)));
        }
    }
    outcome.settle();
    (outcome, (!said.is_empty()).then(|| said.join(" ")))
}

/// Returns the stage's own finding for each schema of `folder`, in the order
/// of their names, that states a format which an earlier one states too.
fn claimed_twice(folder: &str, context: &Context, system: &dyn System) -> Vec<Finding> {
    let shown = folder.trim_end_matches('/');
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut found = Vec::new();
    for file in system.list(&context.root.join(shown)) {
        let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let path = format!("{shown}/{name}");
        // A schema that is not JSON is the generator's to refuse, and states
        // no format here.
        let Some(format) = system
            .read(&file)
            .ok()
            .and_then(|text| before::format(&path, &text))
        else {
            continue;
        };
        match seen.iter().find(|(claimed, _)| *claimed == format) {
            Some((_, first)) => found.push(Finding::new(
                OWN,
                &path,
                1,
                &format!("The file states the format `{format}`, which `{first}` states too, and a format has one schema"),
                "Give the file the `$id` of the format that it states, or remove one of the two",
            )),
            None => seen.push((format, path)),
        }
    }
    found
}

/// Judges one folder, `(folder, the commit measured from, the formats whose
/// removal the change declares)`, by `generator` among `generators`, against
/// the copy of it that the commit measured from holds, each schema of a
/// format that the newest release publishes; returns what it found, and the
/// sentence that names each format held to nothing.
fn judge(
    generator: &Generator,
    generators: &[Generator],
    (folder, from, retired): (&str, &str, &[String]),
    context: &Context,
    system: &dyn System,
) -> (Outcome, Option<String>) {
    let held = match before::held(folder, context, system) {
        Ok(held) => held,
        Err(failed) => return (Outcome::failed(failed), None),
    };
    let copied = match before::copied(
        folder,
        from,
        &context.scratch("schemas"),
        &held,
        context,
        system,
    ) {
        Ok(copied) => copied,
        Err(failed) => return (Outcome::failed(failed), None),
    };
    let left = held.said(&copied.left);
    let Some(copy) = copied.at else {
        return (Outcome::default(), left);
    };
    let shown = folder.trim_end_matches('/');
    let copy = copy.to_string_lossy();
    let mut args = vec!["--against", copy.as_ref(), shown];
    for format in retired {
        args.extend(["--retired", format.as_str()]);
    }
    let invocation = generator.invocation(context, &args);
    let output = match generator.tool().launch(system, &invocation) {
        Ok(output) => output,
        Err(failed) => return (failed, left),
    };
    let name = generator.name(generators);
    let mut judged = report::outcome(generator, &name, context, &invocation, &output).0;
    if unbuilt(&output.stdout) {
        judged.absorb(Outcome::failed(ToolFailure::new(
            &name,
            &format!(
                "The generator `{name}` could not be built, so nothing under `{shown}` was judged against the base"
            ),
            "Mend what the compiler's findings name, and run `cargo xtask verify` again.",
        )));
    }
    (judged, left)
}

/// Returns whether cargo's messages in `stdout` say that the build failed,
/// so that the generator never ran.
pub(crate) fn unbuilt(stdout: &str) -> bool {
    // The generator's own lines are no JSON, and are passed over here.
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .any(|message| {
            message.get("reason").and_then(serde_json::Value::as_str) == Some("build-finished")
                && message.get("success").and_then(serde_json::Value::as_bool) == Some(false)
        })
}
