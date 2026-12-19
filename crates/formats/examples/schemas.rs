// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes each file that the crate generates, `schemas/<shape>.v1.json` and `registry.v1.json`, from the code: the generator that `cargo xtask gen` runs.
//!
//! Given `--base <folder>`, the schemas before the change as the base holds
//! them, it first judges the schemas that the code states against that
//! folder's, each format by its `$id`, as [`ordy_formats::owed`] decides: a
//! change that an older reader could not read is a break, and the committed
//! files, which a branch may have changed itself, are compared as text
//! alone. Each `--retired <format>` after the folder names a format whose
//! removal the change declares. With no `--base` it judges no schema. With
//! no mode it then writes each file that is not yet what the code states,
//! or, when a schema breaks, writes nothing. With `--check` it writes
//! nothing, and names each file that it would write. With `--against
//! <committed> <changed>` it writes nothing either, and judges the formats
//! that the schemas of the folder `changed` publish against those of the
//! folder `committed`, each by its `$id`, as `cargo xtask verify` asks it of
//! a change against its base; each `--retired <format>` after them names a
//! format whose removal the change declares. It prints on standard output
//! one line for each file, `wrote <path>` or `stale <path>`, or one line for
//! each break, `break <path>: <how>`, each path from the folder it runs in,
//! or as `--against` was given it, and exits 1 when it printed `stale` or
//! `break`. A command line that it does not take, a word that is not Unicode
//! among them, a file that it cannot read or write, or a schema that is not
//! JSON in a folder that it is given, is one line on standard error and
//! exit 2.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use ordy_formats::Owed;

/// What the command line asks for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Write each stale file.
    Write,
    /// Write nothing, and name each stale file.
    Check,
}

/// Returns each schema that the folder at `folder` holds, by its file's
/// name, in the order of the names: each file of it that ends in `.json`.
fn schemas(folder: &str) -> Result<Vec<(String, serde_json::Value)>, Box<dyn std::error::Error>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        let schema = serde_json::from_str(&text).map_err(|error| {
            format!("the file `{folder}/{name}` is not JSON ({error}), so a change to it cannot be judged")
        })?;
        found.push((name.to_owned(), schema));
    }
    found.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(found)
}

/// Judges the formats that the schemas of the folder `changed` publish
/// against those of the folder `committed`, each format of `retired` one
/// whose removal the change declares, puts a `break <changed>/<name>:
/// <how>` line in `lines` for each break, and returns the exit.
fn against(
    (committed, changed): (&str, &str),
    retired: &[String],
    lines: &mut Vec<String>,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let breaks = ordy_formats::published(&schemas(committed)?, &schemas(changed)?, retired);
    lines.extend(
        breaks
            .iter()
            .map(|(name, how)| format!("break {changed}/{name}: {how}")),
    );
    Ok(if breaks.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Names what the words after the mode ask the schemas to be judged against.
enum Judged {
    /// Nothing: no word was given.
    Nothing,
    /// The schemas of the folder that `--base` names, with the formats that
    /// `--retired` names after it.
    Against(String, Vec<String>),
    /// Words that are not so, or not in Unicode.
    Unread,
}

/// Returns what the words after the mode ask the schemas to be judged against.
fn before(words: &[std::ffi::OsString]) -> Judged {
    match words {
        [] => Judged::Nothing,
        [flag, folder, rest @ ..] if flag.to_str() == Some("--base") => {
            match (folder.to_str(), retired(rest)) {
                (Some(folder), Some(gone)) => Judged::Against(folder.to_owned(), gone),
                _ => Judged::Unread,
            }
        }
        _ => Judged::Unread,
    }
}

/// Returns the formats that `--retired` names, each given after the word, or
/// none when the words are not pairs of `--retired` and a format.
fn retired(words: &[std::ffi::OsString]) -> Option<Vec<String>> {
    words
        .chunks(2)
        .map(|pair| match pair {
            [flag, format] if flag.to_str() == Some("--retired") => {
                format.to_str().map(str::to_owned)
            }
            _ => None,
        })
        .collect()
}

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
    let (mode, rest) = match args.as_slice() {
        [flag, committed, changed, rest @ ..] if flag.to_str() == Some("--against") => {
            if let (Some(committed), Some(changed), Some(gone)) =
                (committed.to_str(), changed.to_str(), retired(rest))
            {
                return against((committed, changed), &gone, lines);
            }
            return Err("the words that `--against` is given are not two paths and pairs of `--retired` and a format, in Unicode".into());
        }
        [flag, rest @ ..] if flag.to_str() == Some("--check") => (Mode::Check, rest),
        rest => (Mode::Write, rest),
    };
    let before = match before(rest) {
        Judged::Nothing => None,
        Judged::Against(folder, retired) => Some((folder, retired)),
        Judged::Unread => {
            let given: Vec<String> = args
                .iter()
                .map(|word| word.to_string_lossy().into_owned())
                .collect();
            return Err(format!(
            "the command line `{}` is not one this command takes: give nothing or `--check`, either with `--base <folder> [--retired <format>]...` or without, or `--against <committed> <changed> [--retired <format>]...`, each in Unicode",
            given.join(" ")
        )
        .into());
        }
    };
    let base = match &before {
        Some((folder, _)) => schemas(folder)?,
        None => Vec::new(),
    };
    // The crate's own folder, named by a step of its own: the files below
    // are read from and written to two folders of it, its root, where the
    // registry lies, and `schemas/`.
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".")
        .canonicalize()?;
    let here = std::env::current_dir()?.canonicalize()?;
    let shown_folder = crate_folder.strip_prefix(&here).unwrap_or(&crate_folder);
    let mut files = Vec::new();
    for file in ordy_formats::generated() {
        let committed = match std::fs::read_to_string(crate_folder.join(&file.path)) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        files.push((file, committed));
    }
    let shown = |path: &str| shown_folder.join(path).to_string_lossy().replace('\\', "/");
    let mut found = false;
    let judged = before.as_ref().map(|(_, retired)| ordy_formats::Before {
        schemas: &base,
        retired,
    });
    for owed in ordy_formats::owed(files, judged) {
        match (owed, mode) {
            (Owed::Break { path, how }, _) => {
                found = true;
                lines.push(format!("break {}: {how}", shown(&path)));
            }
            (Owed::Changed(file), Mode::Write) => {
                std::fs::write(crate_folder.join(&file.path), &file.text)?;
                lines.push(format!("wrote {}", shown(&file.path)));
            }
            (Owed::Changed(file), Mode::Check) => {
                found = true;
                lines.push(format!("stale {}", shown(&file.path)));
            }
        }
    }
    Ok(if found {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
