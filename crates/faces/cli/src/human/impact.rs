// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of the tests that a change can reach: the head and the base, what to run, the files that hold tests owed for a load alone, the decision with its grounds, the files that pull the tests, each test with its sentence and its chain, and the files that no test reaches (section 5 of `docs/spec/impact.md`), made from the output alone.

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

/// Writes how many items `part` holds past those that it names, where it holds more, at the margin of its items.
fn more_at(rendering: &mut String, part: &Value, margin: &str) -> Option<()> {
    let left = number(part, "total")?.saturating_sub(number(part, "count")?);
    if left > 0 {
        // A `String` takes every write, so neither this nor the writes below can fail.
        let _ = writeln!(rendering, "{margin}… and {left} more");
    }
    Some(())
}

/// Writes how many items `part` holds past those that it names, where it holds more, at the margin of a list's items.
fn more(rendering: &mut String, part: &Value) -> Option<()> {
    more_at(rendering, part, "  ")
}

/// Returns whether `result` holds the decision that the tests owed alone are to run.
fn narrowed(result: &Value) -> bool {
    result.get("decision").and_then(Value::as_str) == Some("narrowed")
}

/// Writes what to run: that the change is empty, where it is; else the tests that it surely reaches, the nearest first, a path to a line, and after them every test, or the others owed, with how many.
fn run(rendering: &mut String, result: &Value) -> Option<()> {
    let suite = result.get("suite")?;
    let (total, owed) = (number(suite, "total")?, number(suite, "owed")?);
    if result.get("untouched") == Some(&Value::Bool(true)) {
        let owed = match owed {
            0 => "no test is owed".to_owned(),
            some => format!(
                "{} owed, by the repository's policy alone",
                counted(some, "test is", "tests are")
            ),
        };
        let _ = writeln!(
            rendering,
            "the change touches no file that git lists: {owed}"
        );
        return Some(());
    }
    let first = result.get("first");
    let certain = first.and_then(|first| number(first, "total")).unwrap_or(0);
    if let Some(first) = first {
        let tests = counted(certain, "test", "tests");
        let _ = writeln!(
            rendering,
            "run first: {tests} that the change surely reaches, the nearest first"
        );
        for path in items(first, "tests") {
            let _ = writeln!(rendering, "  {}", plain(path.as_str()?));
        }
        more(rendering, first)?;
    }
    let lead = if certain > 0 { "then" } else { "run" };
    let others = owed.saturating_sub(certain);
    let rest = match (narrowed(result), others) {
        (false, _) => format!("{lead} every test of the {total}, of which the change owes {owed}"),
        (true, 0) if certain > 0 => format!("and no other test of the {total}"),
        (true, 0) => format!("run no test of the {total}: the change owes none"),
        (true, some) => {
            let other = if certain > 0 { "other " } else { "" };
            let tests = if some == 1 { "test" } else { "tests" };
            format!("{lead} the {other}{some} {tests} owed, of the {total}")
        }
    };
    let _ = writeln!(rendering, "{rest}");
    Some(())
}

/// Writes what `part` says of the tests owed only for files that may load any file: each file that it names, with the lines of its calls and how many tests are left after it, and how to settle them.
fn widened(rendering: &mut String, part: &Value) -> Option<()> {
    let _ = writeln!(rendering, "{}", text(part, "says")?);
    for file in items(part, "files") {
        let at = match file.get("calls") {
            None => ", not read whole".to_owned(),
            Some(calls) => {
                let lines: Vec<String> = items(calls, "calls")
                    .filter_map(|call| number(call, "line"))
                    .map(|line| line.to_string())
                    .collect();
                let left = number(calls, "total")?.saturating_sub(number(calls, "count")?);
                let more = if left > 0 {
                    format!(" and {left} more")
                } else {
                    String::new()
                };
                format!(":{}{more}", lines.join(", "))
            }
        };
        let left = number(file, "left")?;
        let _ = writeln!(rendering, "  {}{at}: {left} left", text(file, "path")?);
    }
    more(rendering, part)?;
    let _ = writeln!(rendering, "  fix: {}", text(part, "fix")?);
    Some(())
}

/// Writes the decision, and each ground on which it is everything, with the paths that it names, how many more it holds, and its fix.
fn grounds(rendering: &mut String, result: &Value) -> Option<()> {
    let why = if narrowed(result) {
        "narrowed: no other test is to run"
    } else {
        "everything, since"
    };
    let _ = writeln!(rendering, "{why}");
    for ground in items(result, "grounds") {
        let _ = writeln!(
            rendering,
            "  {}: {}",
            text(ground, "by")?,
            text(ground, "says")?
        );
        if let Some(paths) = ground.get("paths") {
            for path in items(paths, "paths") {
                let _ = writeln!(rendering, "    {}", plain(path.as_str()?));
            }
            more_at(rendering, paths, "    ")?;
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
        let _ = writeln!(rendering, "  {}: {pulled}", text(cause, "end")?);
    }
    more(rendering, part)
}

/// Writes the tests that `part` names, each its sentence, and its chain where it holds one.
fn tests(rendering: &mut String, part: &Value) -> Option<()> {
    if number(part, "total")? > 0 {
        rendering.push_str("owed\n");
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

/// Returns the rendering of `output` when it is a result of `impact`, and `None` for any other output: the head and the base, what to run, the files that hold tests owed for a load alone, the decision with each ground, what pulls the tests, those named, where they alone are to run or one was asked about, the changed files that no test reaches, and the commands that may follow.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { args, result } = output.outcome() else {
        return None;
    };
    if output.command().strip_prefix(PROGRAM)?.trim_start() != "impact" {
        return None;
    }
    let mut rendering = first(result)?;
    run(&mut rendering, result)?;
    if let Some(part) = result.get("widened") {
        widened(&mut rendering, part)?;
    }
    if result.get("untouched").is_none() {
        grounds(&mut rendering, result)?;
        causes(&mut rendering, result.get("causes")?)?;
    }
    if narrowed(result) || args.contains_key("test") {
        tests(&mut rendering, result.get("tests")?)?;
    }
    untested(&mut rendering, result.get("untested")?)?;
    following(&mut rendering, output);
    Some(rendering)
}
