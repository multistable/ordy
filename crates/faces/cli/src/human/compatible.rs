// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a check in the compatible reading: import-linter's own report, its contracts each `KEPT`, `BROKEN` or `NOT JUDGED`, its counts, the files that import-linter does not see, each contract's warnings, and each broken contract's pairs with their chains and the children that it leaves undeclared (5.3 of `docs/spec/compat.md`), made from the output alone.

use std::fmt::Write as _;

use formats::{Outcome, Output, PROGRAM, plain};
use serde_json::Value;

/// Returns the text at `key` of `value`, written plain, or nothing.
fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(plain)
}

/// How many of the folders that lack an `__init__.py` are listed.
const FOLDERS: usize = 10;

/// Returns the count at `key` of `value`, or nothing.
fn count(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64)
}

/// Returns the items of the list at `key` of `value`, none where there is none.
fn items<'v>(value: &'v Value, key: &str) -> impl Iterator<Item = &'v Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// Returns `word`, and its plural where `many` is not one.
fn counted(many: u64, word: &str) -> String {
    let plural = if many == 1 { "" } else { "s" };
    format!("{many} {word}{plural}")
}

/// Writes the line of one contract to `rendering`: its name, its verdict, and how many imports its ignored imports left out and how many warnings it gives.
fn contract(rendering: &mut String, contract: &Value) -> Option<()> {
    let mut notes: Vec<String> = Vec::new();
    let ignored = count(contract, "ignored")?;
    if ignored > 0 {
        notes.push(counted(ignored, "ignored import"));
    }
    let warnings = items(contract, "warnings").count() as u64;
    if warnings > 0 {
        notes.push(counted(warnings, "warning"));
    }
    let notes = if notes.is_empty() {
        String::new()
    } else {
        format!(" ({})", notes.join(", "))
    };
    let verdict = match text(contract, "verdict")?.as_str() {
        "kept" => "KEPT".to_owned(),
        "broken" => "BROKEN".to_owned(),
        _ => format!("NOT JUDGED: {}", text(contract, "why")?),
    };
    // A `String` takes every write, so neither this nor the writes below can fail.
    let _ = writeln!(rendering, "{} {verdict}{notes}", text(contract, "name")?);
    Some(())
}

/// Writes `name`, a contract's, to `rendering`, underlined, as a heading.
fn named(rendering: &mut String, name: &str) {
    let line = "-".repeat(name.chars().count());
    let _ = write!(rendering, "\n{name}\n{line}\n\n");
}

/// Writes what breaks one broken contract to `rendering`: its name, underlined, then each pair with its chains, the children that no layer declares, in import-linter's words, and each nominated import between a package's children.
fn broken(rendering: &mut String, contract: &Value) -> Option<()> {
    named(rendering, &text(contract, "name")?);
    for pair in items(contract, "pairs") {
        let (from, to) = (text(pair, "importer")?, text(pair, "imported")?);
        let _ = writeln!(rendering, "{from} is not allowed to import {to}:\n");
        for chain in items(pair, "chains") {
            let modules: Vec<String> = chain
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .map(plain)
                .collect();
            let _ = writeln!(rendering, "- {}", modules.join(" -> "));
        }
        rendering.push('\n');
    }
    let undeclared: Vec<String> = items(contract, "undeclared")
        .filter_map(Value::as_str)
        .map(plain)
        .collect();
    if !undeclared.is_empty() {
        rendering.push_str("The following modules are not listed as layers:\n\n");
        for module in undeclared {
            let _ = writeln!(rendering, "- {module}");
        }
        rendering.push_str("\n(Since this contract is marked as 'exhaustive', every child of every container must be declared as a layer.)\n\n");
    }
    for cycle in items(contract, "cycles") {
        let imports: Vec<&Value> = items(cycle, "imports").collect();
        let _ = writeln!(
            rendering,
            "{} imports {} ({}), within {}:",
            text(cycle, "importer")?,
            text(cycle, "imported")?,
            counted(imports.len() as u64, "import"),
            text(cycle, "package")?,
        );
        for import in imports {
            let (from, to) = (import.get(0)?.as_str()?, import.get(1)?.as_str()?);
            let _ = writeln!(rendering, "- {} -> {}", plain(from), plain(to));
        }
        rendering.push('\n');
    }
    Some(())
}

/// Returns the line that stands above and below the heading `word`.
fn rule(word: &str) -> String {
    "-".repeat(word.len())
}

/// Writes to `rendering` how many files of the packages import-linter does not see, what that means and what to do about it, then the first [`FOLDERS`] folders to do it in; nothing where it sees them all.
fn unseen(rendering: &mut String, result: &Value) -> Option<()> {
    let unseen = result.get("unseen")?;
    let files = count(unseen, "files")?;
    if files == 0 {
        return Some(());
    }
    let folders = items(unseen, "folders").count();
    let (import, read) = if files == 1 {
        ("it imports", "the file")
    } else {
        ("they import", "them")
    };
    let (have, each) = if folders == 1 {
        ("has", "there")
    } else {
        ("have", "to each")
    };
    let _ = writeln!(
        rendering,
        "\nimport-linter does not see {} of your packages, so no contract checks what {import}: {} {have} no `__init__.py`. Add an empty one {each} and it reads {read}. A contract may then break, and an ignored import may match nothing, for which import-linter stops before it judges any contract.\n",
        counted(files, "file"),
        counted(folders as u64, "folder"),
    );
    for folder in items(unseen, "folders").take(FOLDERS) {
        let _ = writeln!(rendering, "- {}", plain(folder.as_str()?));
    }
    let more = folders.saturating_sub(FOLDERS);
    if more > 0 {
        let _ = writeln!(
            rendering,
            "  and {more} more; without --human each is listed"
        );
    }
    Some(())
}

/// Writes to `rendering` the warnings of each contract of a check's `result` that gives some, each below its contract's name, as import-linter lists them; nothing where none does.
fn warned(rendering: &mut String, result: &Value) -> Option<()> {
    let warns = |contract: &&Value| items(contract, "warnings").next().is_some();
    let mut warned = items(result, "contracts").filter(warns).peekable();
    if warned.peek().is_some() {
        let heading = "Warnings";
        let _ = write!(rendering, "\n{0}\n{heading}\n{0}\n", rule(heading));
    }
    for contract in warned {
        named(rendering, &text(contract, "name")?);
        for warning in items(contract, "warnings").filter_map(Value::as_str) {
            let _ = writeln!(rendering, "- {}", plain(warning));
        }
    }
    Some(())
}

/// Returns import-linter's report of a check's result.
fn report(result: &Value) -> Option<String> {
    let mut rendering = format!(
        "=============\nImport Linter\n=============\n\n{0}\nContracts\n{0}\n\nAnalyzed {1} files, {2} dependencies.\n{3}\n\n",
        rule("Contracts"),
        count(result, "files")?,
        count(result, "dependencies")?,
        "-".repeat(37),
    );
    for each in items(result, "contracts") {
        contract(&mut rendering, each)?;
    }
    for id in items(result, "twice").filter_map(Value::as_str) {
        let _ = writeln!(
            rendering,
            "The id `{}` is given to more than one contract.",
            plain(id)
        );
    }
    let (kept, broken_count) = (count(result, "kept")?, count(result, "broken")?);
    let not_judged = match count(result, "not_judged")? {
        0 => String::new(),
        many => format!(", {many} not judged"),
    };
    let _ = writeln!(
        rendering,
        "\nContracts: {kept} kept, {broken_count} broken{not_judged}."
    );
    unseen(&mut rendering, result)?;
    warned(&mut rendering, result)?;
    let broken_ones: Vec<&Value> = items(result, "contracts")
        .filter(|each| text(each, "verdict").as_deref() == Some("broken"))
        .collect();
    if !broken_ones.is_empty() {
        let heading = "Broken contracts";
        let _ = write!(rendering, "\n\n{0}\n{heading}\n{0}\n", rule(heading));
    }
    for each in broken_ones {
        broken(&mut rendering, each)?;
    }
    Some(rendering)
}

/// Returns the rendering of the output of a check that is answered, or nothing for any other output.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    match output.command().strip_prefix(PROGRAM)?.trim_start() {
        "check" => report(result),
        _ => None,
    }
}
