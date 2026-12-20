// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes the schema of each rule file that a person writes, the configuration at the top and a local file, from the keys that the engine reads: the generator that `cargo xtask gen` runs.
//!
//! The schemas stand with the others, in `crates/formats/schemas/`. With no
//! argument it writes each that is not yet what the code states; with
//! `--check` it writes nothing. It prints on standard output one line for
//! each, `wrote <path>` or `stale <path>`, the path from the folder that it
//! runs in, and exits 1 when it printed `stale`. A command line that it does
//! not take, a word that is not Unicode among them, and a file that it
//! cannot read or write, is one line on standard error and exit 2.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use formats::{Generated, Owed};

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's report is read by `cargo xtask gen` and by a person, and its failure is one line on standard error"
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

/// Does what the command line asks, puts each line to print in `lines`, and returns the exit.
fn run(lines: &mut Vec<String>) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let check = match args.as_slice() {
        [] => false,
        [flag] if flag.to_str() == Some("--check") => true,
        _ => {
            let given: Vec<String> = args
                .iter()
                .map(|word| word.to_string_lossy().into_owned())
                .collect();
            return Err(format!(
                "the command line `{}` is not one this command takes: give nothing, or `--check`",
                given.join(" ")
            )
            .into());
        }
    };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../formats")
        .canonicalize()?;
    let here = std::env::current_dir()?.canonicalize()?;
    let shown = folder.strip_prefix(&here).unwrap_or(&folder);
    let mut files: Vec<(Generated, Option<String>)> = Vec::new();
    for file in run::rule_files() {
        let file = file.generated();
        let committed = match std::fs::read_to_string(folder.join(&file.path)) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        files.push((file, committed));
    }
    let mut stale = false;
    for owed in formats::owed(files, None) {
        // With nothing to judge against, no change is a break.
        let Owed::Changed(file) = owed else {
            continue;
        };
        let path = shown.join(&file.path).to_string_lossy().replace('\\', "/");
        if check {
            stale = true;
            lines.push(format!("stale {path}"));
        } else {
            std::fs::write(folder.join(&file.path), &file.text)?;
            lines.push(format!("wrote {path}"));
        }
    }
    Ok(if stale {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
