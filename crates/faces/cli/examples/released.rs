// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges every golden JSON output of the command line's tests against the
//! schemas that a release published, the folder given as its one argument,
//! as the stage `released` of `cargo xtask verify` asks it: so a writer that
//! leaves the schema that a release published fails, whatever the schema
//! committed today says.
//!
//! Each golden is one output, judged by [`formats::released`]: its line
//! against the release's schema of an output, and the result of a command
//! that answered against the release's schema of the format that the
//! command's leaf names for it. The leaves are the program's own, read from
//! its tree with an engine that answers nothing, since only their schemas
//! are read. It prints one line for each part that leaves its schema,
//! `leaves <path>: <format>: <why>`, and one for each part judged against
//! nothing, `unjudged <path>: <format>`, each path from the folder it runs
//! in, and exits 1 when it printed `leaves`. A command line that it does not
//! take, a file that it cannot read, or a golden or a schema that is not
//! JSON, is one line on standard error and exit 2.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use formats::Released;
use run::InMemory;
use serde_json::Value;

/// Returns what a file holds as JSON, or why it does not.
fn json(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    serde_json::from_str(&text)
        .map_err(|error| format!("the file `{}` is not JSON ({error})", path.display()).into())
}

/// Returns each schema of the folder at `folder`, by its file's name, in the
/// order of the names: each file of it that ends in `.json`.
fn schemas(folder: &Path) -> Result<Vec<(String, Value)>, Box<dyn std::error::Error>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.extension().and_then(|extension| extension.to_str()) == Some("json") {
            found.push((name.to_owned(), json(&path)?));
        }
    }
    found.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(found)
}

/// Puts in `found` each file under `folder`, at any depth, that ends in
/// `.json`.
fn goldens(folder: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            goldens(&path, found)?;
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("json") {
            found.push(path);
        }
    }
    Ok(())
}

/// Returns whether `instance` meets `schema`, and the validator's first
/// reason, with no value of the instance in it, where it does not.
fn meets(schema: &Value, instance: &Value) -> Result<(), String> {
    let validator = jsonschema::validator_for(schema)
        .map_err(|error| format!("the release's schema does not read ({error})"))?;
    validator.validate(instance).map_err(|error| {
        let at = error.instance_path().to_string();
        if at.is_empty() {
            error.masked().to_string()
        } else {
            format!("{} at `{at}`", error.masked())
        }
    })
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

/// Judges every golden against the release whose schemas the command line
/// names, puts each line to print in `lines`, and returns the exit.
fn run(lines: &mut Vec<String>) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let [folder] = args.as_slice() else {
        return Err("give one argument, the folder of the schemas that a release published".into());
    };
    let release = schemas(Path::new(folder))?;
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".")
        .canonicalize()?;
    let here = std::env::current_dir()?.canonicalize()?;
    let mut found = Vec::new();
    goldens(&crate_folder.join("tests/it/goldens"), &mut found)?;
    found.sort();
    let tree = ordy_cli::tree(Arc::new(InMemory::new()));
    let mut left = false;
    for path in found {
        let line = json(&path)?;
        let shown = path
            .strip_prefix(&here)
            .unwrap_or(&path)
            .display()
            .to_string();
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
