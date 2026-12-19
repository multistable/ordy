// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask gen`: runs every generator of [`crate::gen::GENERATORS`], one
//! after the other, each writing its files or refusing a change it judges a
//! break; and `cargo xtask gen --check`, which runs each with `--check` and
//! writes nothing. A generator that judges a folder is given, with
//! `--base`, that folder as the commit that the change is measured from
//! holds it, and the formats whose removal the change declares, as the stage
//! `schemas` judges a change ([`crate::gen::before::against`]): so a schema is
//! judged against the base's, and never against a committed file that the
//! branch changed itself. Findings go to standard output, and one note for
//! each generator, with what it judged against and the files it wrote, to
//! standard error.

use std::io::{self, Write};
use std::time::Duration;

use crate::context::Context;
use crate::finding::Outcome;
use crate::r#gen::Generator;
use crate::r#gen::before::{self, Against};
use crate::r#gen::report;
use crate::system::System;

/// Names what `gen` is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Write every generated file: `cargo xtask gen`.
    Write,
    /// Write nothing, and find each stale file: `cargo xtask gen --check`.
    Check,
}

/// Holds what became of one generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The generator, by its name ([`super::Generator::name`]).
    pub generator: String,
    /// How long it ran.
    pub took: Duration,
    /// How many findings it gave.
    pub findings: usize,
    /// How many tools failed in it.
    pub failures: usize,
    /// The files it wrote, from the root.
    pub wrote: Vec<String>,
    /// For a generator that judges a folder, the sentence that says what it
    /// judged the schemas against, or why nothing.
    pub judged: Option<String>,
}

/// Runs every generator of `generators` in `mode`, and returns what they
/// found, settled, and what became of each.
#[must_use]
pub fn run(
    generators: &[Generator],
    context: &Context,
    system: &dyn System,
    mode: Mode,
) -> (Outcome, Vec<Ran>) {
    let mut outcome = Outcome::default();
    let mut ran = Vec::new();
    for generator in generators {
        let started = system.now();
        let mut flags: Vec<String> = match mode {
            Mode::Write => Vec::new(),
            Mode::Check => vec!["--check".to_owned()],
        };
        let against = generator
            .judges
            .map(|folder| before::against(folder, context, system))
            .transpose();
        let judged = match against {
            Ok(Some(Against::Base {
                copy,
                retired,
                said,
            })) => {
                flags.extend(["--base".to_owned(), copy.to_string_lossy().into_owned()]);
                for format in retired {
                    flags.extend(["--retired".to_owned(), format]);
                }
                Some(said)
            }
            Ok(Some(Against::Nothing(why))) => Some(why),
            Ok(None) => None,
            Err(failed) => {
                ran.push(Ran {
                    generator: generator.name(generators),
                    took: system.now().saturating_duration_since(started),
                    findings: 0,
                    failures: 1,
                    wrote: Vec::new(),
                    judged: None,
                });
                outcome.absorb(Outcome::failed(failed));
                continue;
            }
        };
        let words: Vec<&str> = flags.iter().map(String::as_str).collect();
        let invocation = generator.invocation(context, &words);
        let (part, wrote) = match generator.tool().launch(system, &invocation) {
            Ok(output) => {
                let name = generator.name(generators);
                report::outcome(generator, &name, context, &invocation, &output)
            }
            Err(failed) => (failed, Vec::new()),
        };
        ran.push(Ran {
            generator: generator.name(generators),
            took: system.now().saturating_duration_since(started),
            findings: part.findings.len(),
            failures: part.failures.len(),
            wrote,
            judged,
        });
        outcome.absorb(part);
    }
    outcome.settle();
    (outcome, ran)
}

/// Writes to `err` one note for each generator and one for the whole run.
///
/// # Errors
///
/// Returns the error of a stream that cannot be written.
pub fn notes(ran: &[Ran], mode: Mode, took: Duration, err: &mut dyn Write) -> io::Result<()> {
    for one in ran {
        let wrote = match (mode, one.wrote.as_slice()) {
            (Mode::Check, _) => String::new(),
            (Mode::Write, []) if one.findings + one.failures == 0 => {
                " It wrote nothing: every file it generates was already what it writes.".to_owned()
            }
            (Mode::Write, []) => " It wrote nothing.".to_owned(),
            (Mode::Write, files) => format!(
                " It wrote {}.",
                files
                    .iter()
                    .map(|file| format!("`{file}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        let judged = one
            .judged
            .as_ref()
            .map_or_else(String::new, |said| format!(" {said}"));
        writeln!(
            err,
            "note: `{}` ran in {:.2} s, with {} finding(s) and {} failed tool(s).{judged}{wrote}",
            one.generator,
            one.took.as_secs_f64(),
            one.findings,
            one.failures
        )?;
    }
    writeln!(
        err,
        "note: `gen` ran {} generator(s) in {:.2} s.",
        ran.len(),
        took.as_secs_f64()
    )
}

#[cfg(test)]
mod tests {
    use super::{Mode, Ran, notes};
    use std::time::Duration;

    fn ran(findings: usize, wrote: &[&str]) -> Ran {
        Ran {
            generator: "formats".to_owned(),
            took: Duration::from_millis(1500),
            findings,
            failures: 0,
            wrote: wrote.iter().map(|file| (*file).to_owned()).collect(),
            judged: None,
        }
    }

    fn written(ran: &[Ran], mode: Mode) -> String {
        let mut err = Vec::new();
        notes(ran, mode, Duration::from_secs(2), &mut err).unwrap_or_default();
        String::from_utf8_lossy(&err).into_owned()
    }

    /// A note names the files that a generator wrote, or says that it wrote none.
    ///
    /// Scenario: the notes of a run of 2 seconds are written for the one generator `formats`, which ran for 1.5 seconds, four times over: `gen` wrote two files and found nothing; `gen` wrote none and found nothing; `gen` wrote none and gave 2 findings; and `gen --check` gave 1 finding.
    ///
    /// Expected behavior:
    /// - with two files written, the notes are exactly the two lines below: the generator's, with its time, its counts and each file in backticks, then the run's, which counts 1 generator in 2.00 s;
    /// - with none written and nothing found, the generator's note says that every file was already what it writes;
    /// - with none written and 2 findings, the generator's note ends `It wrote nothing.` after its counts;
    /// - under `--check`, the generator's note ends at its counts, and says nothing of writing.
    #[test]
    fn a_note_names_the_files_a_generator_wrote_or_says_it_wrote_none() {
        assert_eq!(
            written(
                &[ran(0, &["crates/formats/a.json", "crates/formats/b.json"])],
                Mode::Write
            ),
            "note: `formats` ran in 1.50 s, with 0 finding(s) and 0 failed tool(s). It wrote `crates/formats/a.json`, `crates/formats/b.json`.\nnote: `gen` ran 1 generator(s) in 2.00 s.\n"
        );
        assert!(
            written(&[ran(0, &[])], Mode::Write)
                .contains("It wrote nothing: every file it generates was already what it writes.")
        );
        assert!(
            written(&[ran(2, &[])], Mode::Write)
                .contains("with 2 finding(s) and 0 failed tool(s). It wrote nothing.\n")
        );
        assert!(
            written(&[ran(1, &[])], Mode::Check).contains("0 failed tool(s).\nnote: `gen` ran")
        );
    }
}
