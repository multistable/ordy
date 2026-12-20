// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a generator prints, read into findings: a stale file is `[gen]`, and
//! a break `OUT-003`, whether of a reader of what ordy prints or of a file
//! that a person wrote and ordy reads, each in its own words and with its
//! own mend. A build of the generator that fails is the compiler's finding,
//! as `clippy` gives it.

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::r#gen::{Generator, LINT, MEND_KEYS, OWN};
use crate::stages::at_file;
use crate::stages::cargo_messages::{Levels, compiler_findings};
use crate::system::{Invocation, Output};

/// Names one line of a generator's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// It wrote the file at this path.
    Wrote(String),
    /// The file at this path is not what it writes.
    Stale(String),
    /// The file at this path breaks an older reader, as the sentence says.
    Break {
        /// The file, from the root.
        path: String,
        /// How it breaks an older reader, in the generator's words.
        how: String,
    },
    /// The file at this path, the schema of a file that a person writes, may
    /// refuse a file that was read, as the sentence says.
    Refuse {
        /// The schema, from the root.
        path: String,
        /// What it takes no more, in the generator's words.
        how: String,
    },
}

/// Returns the lines of a generator's report that `stdout` holds; cargo's
/// messages, and any line of another form, are none.
#[must_use]
pub fn lines(stdout: &str) -> Vec<Line> {
    stdout
        .lines()
        .filter_map(|line| {
            let (word, rest) = line.split_once(' ')?;
            match word {
                "wrote" => Some(Line::Wrote(rest.to_owned())),
                "stale" => Some(Line::Stale(rest.to_owned())),
                "break" => rest.split_once(": ").map(|(path, how)| Line::Break {
                    path: path.to_owned(),
                    how: how.to_owned(),
                }),
                "refuse" => rest.split_once(": ").map(|(path, how)| Line::Refuse {
                    path: path.to_owned(),
                    how: how.to_owned(),
                }),
                _ => None,
            }
        })
        .collect()
}

/// Returns the finding of one line of the generator that notes call `name`,
/// or `None` for a file that was written.
#[must_use]
pub fn finding(generator: &Generator, name: &str, line: &Line) -> Option<Finding> {
    match line {
        Line::Wrote(_) => None,
        Line::Stale(path) => Some(at_file(
            OWN,
            path,
            &format!(
                "The file is not what the generator `{name}` writes from the sources as they stand"
            ),
            "Run `cargo xtask gen`, and commit what it writes",
        )),
        Line::Break { path, how } => Some(at_file(
            LINT,
            path,
            &format!(
                "The sources now give a file that breaks a reader written against the committed one: {how}"
            ),
            generator.mend,
        )),
        Line::Refuse { path, how } => Some(at_file(
            LINT,
            path,
            &format!("An `ordy.toml` that meets the committed schema may now be refused: {how}"),
            MEND_KEYS,
        )),
    }
}

/// Returns what one run of `generator`, which notes call `name`, found, and
/// the files it wrote.
#[must_use]
pub fn outcome(
    generator: &Generator,
    name: &str,
    context: &Context,
    invocation: &Invocation,
    output: &Output,
) -> (Outcome, Vec<String>) {
    let read = lines(&output.stdout);
    let mut findings = compiler_findings(&output.stdout, &context.root, Levels::Errors, "rustc");
    findings.extend(
        read.iter()
            .filter_map(|line| finding(generator, name, line)),
    );
    let wrote = read
        .into_iter()
        .filter_map(|line| match line {
            Line::Wrote(path) => Some(path),
            Line::Stale(_) | Line::Break { .. } | Line::Refuse { .. } => None,
        })
        .collect();
    (generator.tool().judge(invocation, output, findings), wrote)
}

#[cfg(test)]
mod tests {
    use super::{Line, finding, lines};
    use crate::r#gen::Generator;

    const FORMATS: Generator = Generator {
        package: "formats",
        example: "schemas",
        mend: "Undo the change to the types that an older reader cannot read, then run `cargo xtask gen`",
        judges: None,
    };

    /// Each line of a report is read, and cargo's messages are not.
    ///
    /// Scenario: the lines of a generator's report are read from a standard output of eight lines: one of cargo's JSON messages; `wrote crates/w/a.json`; `stale crates/w/b.json`; a `break` of `crates/w/c.json` with its sentence; a `break` with no sentence; a `refuse` of `crates/w/d.json` with its sentence; a `refuse` with none; and the one word `noise`.
    ///
    /// Expected behavior:
    /// - four lines are read, in their order: the file written, the stale file, the break, with its path and its sentence, ``the property `x` of `#/$defs/Result` is removed``, and what is refused, with its own;
    /// - cargo's message, the break and the refusal with no sentence and the word `noise` give no line.
    #[test]
    fn each_line_of_a_report_is_read_and_cargo_s_messages_are_not() {
        let stdout = "{\"reason\":\"build-finished\",\"success\":true}\nwrote crates/w/a.json\nstale crates/w/b.json\nbreak crates/w/c.json: the property `x` of `#/$defs/Result` is removed\nbreak no-sentence\nrefuse crates/w/d.json: `#` requires `id`\nrefuse no-sentence\nnoise\n";

        assert_eq!(
            lines(stdout),
            [
                Line::Wrote("crates/w/a.json".to_owned()),
                Line::Stale("crates/w/b.json".to_owned()),
                Line::Break {
                    path: "crates/w/c.json".to_owned(),
                    how: "the property `x` of `#/$defs/Result` is removed".to_owned()
                },
                Line::Refuse {
                    path: "crates/w/d.json".to_owned(),
                    how: "`#` requires `id`".to_owned()
                },
            ]
        );
    }

    /// A stale file is `[gen]`, and a break is `OUT-003` with the generator's mend.
    ///
    /// Scenario: the finding is asked, for the generator that notes call `formats`, of three lines of its report: a stale file, a break whose sentence says that the property `note` of the result is removed, and a file that it wrote.
    ///
    /// Expected behavior:
    /// - the stale file is exactly the first line below: `[gen]` at line 1 of the file, with the fix to run `cargo xtask gen` and commit what it writes;
    /// - the break is exactly the second line below: `[OUT-003]` at line 1 of the file, with the generator's sentence in its message and the generator's own mend as its fix;
    /// - the file that it wrote gives no finding.
    #[test]
    fn a_stale_file_is_gen_and_a_break_is_out_003_with_the_generator_s_mend() {
        let stale = Line::Stale("crates/formats/schemas/a.json".to_owned());
        let broken = Line::Break {
            path: "crates/formats/schemas/b.json".to_owned(),
            how: "the property `note` of `#/$defs/Result` is removed".to_owned(),
        };
        let shown = |line: &Line| finding(&FORMATS, "formats", line).map(|f| f.to_string());

        assert_eq!(
            shown(&stale).as_deref(),
            Some(
                "[gen] crates/formats/schemas/a.json:1: The file is not what the generator `formats` writes from the sources as they stand. — fix: Run `cargo xtask gen`, and commit what it writes."
            )
        );
        assert_eq!(
            shown(&broken).as_deref(),
            Some(
                "[OUT-003] crates/formats/schemas/b.json:1: The sources now give a file that breaks a reader written against the committed one: the property `note` of `#/$defs/Result` is removed. — fix: Undo the change to the types that an older reader cannot read, then run `cargo xtask gen`."
            )
        );
        assert_eq!(shown(&Line::Wrote("a".to_owned())), None);
    }
}
