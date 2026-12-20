// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of the tests that a change can reach: the head and the base, the decision with its grounds, how many tests are owed, the files that pull them, each test with its sentence and its chain, and the files that no test reaches (section 5 of `docs/spec/impact.md`), made from the output alone.

use std::fmt::Write as _;

use formats::{BaseFrom, Outcome, Output, PROGRAM, plain};
use serde_json::Value;

use super::check::{CUT, OVER, against, counted, following, short};
use super::question::{hopped, items, text};

/// Returns the number at `key` of `value`.
fn number(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64)
}

/// Returns the first line: the head, and the base that it is asked against.
fn first(result: &Value) -> Option<String> {
    let flag = |value: &Value, key: &str| value.get(key).and_then(Value::as_bool);
    let base = result.get("base")?;
    let commits: Vec<&str> = items(base, "commits").filter_map(Value::as_str).collect();
    let from = match base.get("from")?.as_str()? {
        "default" => BaseFrom::Default,
        _ => BaseFrom::Option,
    };
    let over = if result.get("working") == Some(&Value::Bool(true)) {
        OVER
    } else {
        ""
    };
    let cut = if flag(base, "shallow")? { CUT } else { "" };
    Some(format!(
        "impact of {over}{} {}{cut}\n",
        short(result.get("commit")?.as_str()?),
        against(base.get("asked")?.as_str()?, from, &commits)
    ))
}

/// Writes how many items `part` holds past those that it names, where it holds more.
fn more(rendering: &mut String, part: &Value) -> Option<()> {
    let left = number(part, "total")?.saturating_sub(number(part, "count")?);
    if left > 0 {
        // A `String` takes every write, so neither this nor the writes below can fail.
        let _ = writeln!(rendering, "  … and {left} more");
    }
    Some(())
}

/// Writes the decision, and each ground on which it is everything, with its fix.
fn grounds(rendering: &mut String, result: &Value) -> Option<()> {
    let decision = text(result, "decision")?;
    let run = match decision.as_str() {
        "narrowed" => "the tests owed are to run",
        _ => "every test is to run",
    };
    let _ = writeln!(rendering, "{decision}: {run}");
    for ground in items(result, "grounds") {
        let _ = writeln!(
            rendering,
            "  {}: {}",
            text(ground, "by")?,
            text(ground, "says")?
        );
        for path in ground
            .get("paths")
            .into_iter()
            .flat_map(|paths| items(paths, "paths"))
        {
            let _ = writeln!(rendering, "    {}", plain(path.as_str()?));
        }
        let _ = writeln!(rendering, "    fix: {}", text(ground, "fix")?);
    }
    Some(())
}

/// Writes the causes that `part` names, under what they are.
fn causes(rendering: &mut String, part: &Value) -> Option<()> {
    if number(part, "total")? > 0 {
        rendering.push_str("pulled by\n");
    }
    for cause in items(part, "causes") {
        let pulled = counted(number(cause, "tests")?, "test", "tests");
        let _ = writeln!(rendering, "  {}: {pulled}", text(cause, "start")?);
    }
    more(rendering, part)
}

/// Writes the tests that `part` names, each its sentence, and its chain where it holds one.
fn tests(rendering: &mut String, part: &Value) -> Option<()> {
    if number(part, "total")? > 0 {
        rendering.push_str("reached\n");
    }
    for test in items(part, "tests") {
        let _ = writeln!(rendering, "  {}", text(test, "says")?);
        for hop in items(test, "chain") {
            rendering.push_str("    ");
            rendering.push_str(&hopped(hop)?);
        }
    }
    more(rendering, part)
}

/// Writes the changed files that no test reaches, which `part` names.
fn untested(rendering: &mut String, part: &Value) -> Option<()> {
    if number(part, "total")? > 0 {
        rendering.push_str("no test reaches\n");
    }
    for file in items(part, "files") {
        let _ = writeln!(rendering, "  {}", plain(file.as_str()?));
    }
    more(rendering, part)
}

/// Returns the rendering of `output` when it is a result of `impact`, and `None` for any other output: the head and the base, the decision with each ground, how many tests of the suite are owed, what pulls them, the tests named, the changed files that no test reaches, and the commands that may follow.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    if output.command().strip_prefix(PROGRAM)?.trim_start() != "impact" {
        return None;
    }
    let mut rendering = first(result)?;
    grounds(&mut rendering, result)?;
    let suite = result.get("suite")?;
    let _ = writeln!(
        rendering,
        "{} of {} can be reached by the change",
        number(suite, "owed")?,
        counted(number(suite, "total")?, "test", "tests")
    );
    causes(&mut rendering, result.get("causes")?)?;
    tests(&mut rendering, result.get("tests")?)?;
    untested(&mut rendering, result.get("untested")?)?;
    following(&mut rendering, output);
    Some(rendering)
}
