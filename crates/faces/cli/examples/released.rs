// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges golden JSON outputs of the command line's tests against the
//! schemas that a release published, as the stage `released` of `cargo
//! xtask verify` asks it: the folder of the release's schemas, then each
//! golden, are its arguments. So a writer that leaves the schema that a
//! release published fails, whatever the schema committed today says.
//!
//! Each golden is one output, judged by [`formats::released`]: its line
//! against the release's schema of an output, and the result of a command
//! that answered against the release's schema of the format that the
//! command's leaf names for it, each schema read by the rule of what may
//! grow, so that a value added to a set that may grow is no break. The
//! leaves are the program's own, read from its tree with an engine that
//! answers nothing, since only their schemas are read. It prints one line
//! for each part that leaves its schema, `leaves <path>: <format>: <why>`,
//! and one for each part judged against nothing, `unjudged <path>:
//! <format>`, each path as it was given, and exits 1 when it printed
//! `leaves`. A command line that it does not take, a file that it cannot
//! read, or a golden or a schema that is not JSON, is one line on standard
//! error that names the file, and exit 2.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use formats::Released;
use jsonschema::ValidationError;
use jsonschema::error::ValidationErrorKind;
use run::InMemory;
use serde_json::Value;

/// Returns what the golden at `path` holds as JSON, or why it does not, naming it.
fn json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("the golden `{}` cannot be read ({error})", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("the golden `{}` is not JSON ({error})", path.display()))
}

/// Returns whether `instance` meets `schema`, and why not where it does
/// not: a value outside a closed set in the words of [`formats::outside`],
/// else the validator's first reason, with no value of the instance in it.
fn meets(schema: &Value, instance: &Value) -> Result<(), String> {
    let validator = jsonschema::validator_for(schema)
        .map_err(|error| format!("the release's schema does not read ({error})"))?;
    validator.validate(instance).map_err(|error| {
        let at = error.instance_path().to_string();
        outside(&error).unwrap_or_else(|| {
            if at.is_empty() {
                error.masked().to_string()
            } else {
                format!("{} at `{at}`", error.masked())
            }
        })
    })
}

/// Returns the words of the first value outside a closed set that `error`
/// tells, itself or beneath an alternative that it judged; none where it
/// tells none. The schemas are read as [`formats::opened`] reads them, so an
/// `enum` that still stands lists a closed set.
fn outside(error: &ValidationError<'_>) -> Option<String> {
    let kind = error.kind();
    if let ValidationErrorKind::Enum { .. } = kind {
        return Some(formats::outside(
            &error.instance_path().to_string(),
            error.instance(),
        ));
    }
    if let ValidationErrorKind::OneOfNotValid { context } | ValidationErrorKind::AnyOf { context } =
        kind
    {
        return context.iter().flatten().find_map(outside);
    }
    None
}

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's report is read by `cargo xtask verify` and by a person, and its failure is one line on standard error"
)]
fn main() -> ExitCode {
    let mut lines = Vec::new();
    let code = match run(&mut lines) {
        Ok(code) => code,
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            return match writeln!(stderr, "error: {failed}") {
                Ok(()) | Err(_) => ExitCode::from(2),
            };
        }
    };
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        if writeln!(stdout, "{line}").is_err() {
            return ExitCode::from(2);
        }
    }
    code
}

/// Judges each golden that the command line names against the release
/// whose schemas it names first, puts each line to print in `lines`, and
/// returns the exit.
fn run(lines: &mut Vec<String>) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let Some((folder, goldens)) = args.split_first() else {
        return Err("give the folder of the schemas that a release published, then each golden output to judge".into());
    };
    let release = formats::schemas(Path::new(folder)).map_err(|error| {
        format!(
            "the release's schemas in `{}` cannot be read ({error})",
            Path::new(folder).display()
        )
    })?;
    let tree = ordy_cli::tree(Arc::new(InMemory::new()));
    let mut left = false;
    for golden in goldens {
        let path = Path::new(golden);
        let line = json(path)?;
        let shown = path.display();
        let declared = line
            .get("command")
            .and_then(Value::as_str)
            .and_then(|command| command.strip_prefix("ordy "))
            .and_then(|words| {
                tree.commands()
                    .iter()
                    .find(|command| command.leaf().path == words)
            })
            .map(|command| Value::Object(command.leaf().result.clone()));
        for judged in formats::released(&line, declared.as_ref(), &release, &meets) {
            match judged {
                Released::Meets { .. } => {}
                Released::Leaves { format, why } => {
                    left = true;
                    lines.push(format!("leaves {shown}: {format}: {why}"));
                }
                Released::Unjudged { format } => {
                    lines.push(format!("unjudged {shown}: {format}"));
                }
            }
        }
    }
    Ok(if left {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
