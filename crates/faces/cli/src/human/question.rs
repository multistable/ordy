// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a question's answer: a witness as a line of its strength and a line for each hop, or no route; a list of members as its counts and a line for each member; then how many unresolved calls it leaves unchecked, where it leaves some (6.1 of `docs/spec/questions.md`), made from the output alone.

use std::fmt::Write as _;

use formats::{Outcome, Output, PROGRAM, plain};
use serde_json::Value;

use super::check::counted;

/// Returns the text at `key` of `value`, written plain, or nothing.
pub(super) fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(plain)
}

/// Returns the rendering of the witness of `result`, from `from` to `to` up to `when`: no route, avoiding the set to avoid where one was given, or its strength and its hops.
fn witness(result: &Value) -> Option<String> {
    let (from, to, when) = (
        text(result, "from")?,
        text(result, "to")?,
        text(result, "when")?,
    );
    let Some(witness) = result.get("witness") else {
        let avoiding = text(result, "avoiding")
            .map_or_else(String::new, |avoiding| format!(", avoiding {avoiding}"));
        return Some(format!(
            "no route from {from} to {to}, up to {when}{avoiding}\n"
        ));
    };
    let certainty = text(witness, "certainty")?;
    let mut rendering = match text(witness, "weakest") {
        Some(weakest) => format!("a {certainty} chain, its weakest hop {weakest}\n"),
        None => format!(
            "a {certainty} chain of no hop: {} is in both sets\n",
            text(witness, "start")?
        ),
    };
    for hop in items(witness, "hops") {
        rendering.push_str("  ");
        rendering.push_str(&hopped(hop)?);
    }
    Some(rendering)
}

/// Returns the items of the list at `key` of `value`, none where it holds none.
pub(super) fn items<'v>(value: &'v Value, key: &str) -> impl Iterator<Item = &'v Value> {
    let list = value.get(key).and_then(Value::as_array);
    list.into_iter().flatten()
}

/// Returns the line of one hop of a chain: the file that it leaves with its line, what it reaches, and how surely, when and by which mechanism.
pub(super) fn hopped(hop: &Value) -> Option<String> {
    let at = hop
        .get("line")
        .and_then(Value::as_u64)
        .map_or_else(String::new, |line| format!(":{line}"));
    // A hop that no edge of a graph gives, as a use that a recording shows, has no hop word.
    let when = hop
        .get("when")
        .and_then(Value::as_str)
        .map_or_else(String::new, |when| format!(", {when}"));
    Some(format!(
        "{}{at} -> {} ({}{when}, {})\n",
        text(hop, "file")?,
        text(hop, "imports")?,
        text(hop, "edge")?,
        text(hop, "mechanism")?,
    ))
}

/// Writes the list of members `listed`, each under `key`, to `rendering`: its counts, of what `what` names, one and many, then a line for each member that it names, the possible ones marked, then how many more it counts.
fn members(rendering: &mut String, what: (&str, &str), listed: &Value, key: &str) -> Option<()> {
    let count = |field: &str| listed.get(field).and_then(Value::as_u64);
    let (total, certain, named) = (count("total")?, count("certain")?, count("count")?);
    let what = if total == 1 { what.0 } else { what.1 };
    // A `String` takes every write, so neither this nor the writes below can fail.
    let _ = writeln!(rendering, "{total} {what}, {certain} of them certain");
    for member in items(listed, "members") {
        let mark = if text(member, "certainty")? == "possible" {
            " (possible)"
        } else {
            ""
        };
        let _ = writeln!(rendering, "  {}{mark}", text(member, key)?);
    }
    if total > named {
        let _ = writeln!(rendering, "  … and {} more", total - named);
    }
    Some(())
}

/// Returns the line that says how many unresolved calls an answer leaves unchecked, `unresolved`, its `calls` and its `files`, or nothing where it leaves none or holds no such part (2.86 of `docs/spec/graph.md`).
pub(super) fn unchecked(unresolved: Option<&Value>) -> Option<String> {
    let count = |key: &str| unresolved?.get(key)?.as_u64();
    let (calls, files) = (count("calls")?, count("files")?);
    if calls == 0 {
        return None;
    }
    let load = if calls == 1 { "loads" } else { "load" };
    Some(format!(
        "  not checked: {} in {} {load} a module whose name ordy can't work out; `ordy profile` lists them\n",
        counted(calls, "call", "calls"),
        counted(files, "file", "files"),
    ))
}

/// Returns the rendering of the output of a question that is answered, or nothing for any other output.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    let unchecked = unchecked(result.get("unresolved")).unwrap_or_default();
    match output.command().strip_prefix(PROGRAM)?.trim_start() {
        "why" => witness(result).map(|rendering| rendering + &unchecked),
        "reach" | "dependents" | "query" => {
            let mut rendering = format!("{}\n", text(result, "selector")?);
            members(
                &mut rendering,
                ("file", "files"),
                result.get("files")?,
                "path",
            )?;
            let packages = result.get("packages")?;
            members(&mut rendering, ("package", "packages"), packages, "name")?;
            Some(rendering + &unchecked)
        }
        _ => None,
    }
}
