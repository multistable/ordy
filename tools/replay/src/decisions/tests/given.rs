// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of the comparison of decisions start from: four made-up decisions, the two sides' files written from them, and the command run on those files.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::command::{Ran, run};

/// Returns the base of a decision against `origin/main`, the remote's default branch, whose one merge base is `commit`.
pub(super) fn base(commit: &str) -> Value {
    json!({"asked": "origin/main", "from": "default", "commits": [commit], "shallow": false})
}

/// Returns the recording `name`, of a run of the suite at `commit`, as a decision names it.
pub(super) fn recording(name: &str, commit: &str) -> Value {
    json!({"name": name, "commit": commit})
}

/// Returns the four made-up decisions that both sides make unless a test plants a fault: `b1 c1` decides everything; `b2 c2`, given the recording `r1` of `c0`, narrows to two tests; `b3 c3`, given `r1` of `c0`, narrows to one; `b4 c4` owes no test.
pub(super) fn store() -> Vec<Value> {
    let r1 = recording("r1", "c0");
    vec![
        json!({"format_version": 1, "producer": "oracle 1", "base": base("b1"), "commit": "c1", "changed": ["uv.lock"], "decision": "everything", "grounds": [{"by": "input", "says": "`uv.lock` is an input of every test."}]}),
        json!({"format_version": 1, "producer": "oracle 1", "base": base("b2"), "commit": "c2", "changed": ["shop/a.py", "tests/test_b.py"], "recording": r1, "decision": "narrowed", "tests": [{"path": "tests/test_a.py", "by": "reached", "says": "It may reach `shop/a.py`."}, {"path": "tests/test_b.py", "by": "changed", "says": "The change touches it."}]}),
        json!({"format_version": 1, "producer": "oracle 1", "base": base("b3"), "commit": "c3", "changed": ["shop/c.py"], "recording": r1, "decision": "narrowed", "tests": [{"path": "tests/test_c.py", "by": "stage", "says": "Always run."}]}),
        json!({"format_version": 1, "producer": "oracle 1", "base": base("b4"), "commit": "c4", "changed": ["docs/a.md"], "decision": "narrowed", "tests": []}),
    ]
}

/// Returns the store with the decision at `index` changed by `plant`.
pub(super) fn changed(index: usize, plant: impl FnOnce(&mut Value)) -> Vec<Value> {
    let mut decisions = store();
    plant(&mut decisions[index]);
    decisions
}

/// Returns the first line of the oracle's decisions, which says that `count` lines follow it.
pub(super) fn header(count: usize) -> String {
    format!(r#"{{"format": "oracle.decisions", "version": 0, "decisions": {count}}}"#)
}

/// Returns `decisions` as lines of a file, each ended by a line feed.
pub(super) fn records(decisions: &[Value]) -> String {
    let mut text = String::new();
    for decision in decisions {
        text.push_str(&decision.to_string());
        text.push('\n');
    }
    text
}

/// Returns the oracle's file of `decisions`: its first line, which counts them, then each.
pub(super) fn oracle(decisions: &[Value]) -> String {
    format!("{}\n{}", header(decisions.len()), records(decisions))
}

/// Returns what the command gives for the words `words`, each file read from `files` by its path, and any other path not read.
pub(super) fn ran(words: &str, files: &[(&str, String)]) -> Ran {
    let files: BTreeMap<&str, &str> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let words: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
    run(&words, &|path| {
        files
            .get(path)
            .map(|text| (*text).to_owned())
            .ok_or_else(|| "No such file or directory (os error 2)".to_owned())
    })
}

/// Returns what `replay decisions oracle.jsonl records.jsonl` gives for the oracle's file `oracle` and the records `records`, with `--explained why.jsonl` and the lines of `explained` where given.
pub(super) fn compared(oracle: &str, records: &str, explained: Option<&[Value]>) -> Ran {
    let mut files = vec![
        ("oracle.jsonl", oracle.to_owned()),
        ("records.jsonl", records.to_owned()),
    ];
    let words = match explained {
        None => "decisions oracle.jsonl records.jsonl",
        Some(lines) => {
            files.push(("why.jsonl", self::records(lines)));
            "decisions oracle.jsonl records.jsonl --explained why.jsonl"
        }
    };
    ran(words, &files)
}

/// Returns the last line of a comparison: its outcome `name`, how many decisions were compared and how many of them were `[equal, explained supersets, unexplained]`, how many stand alone on `[the oracle's side, the records']`, and how many of the oracle's tests were compared.
pub(super) fn outcome(
    name: &str,
    compared: usize,
    [equal, supersets, unexplained]: [usize; 3],
    [oracle, records]: [usize; 2],
    tests: usize,
) -> String {
    format!(
        "{name}: {compared} decisions compared: {equal} equal, {supersets} explained supersets, {unexplained} unexplained; {oracle} of the oracle's and {records} of the records' stand alone; {tests} of the oracle's tests compared."
    )
}

/// The last line of the comparison of the store with itself: 4 decisions, each equal, and the 3 tests of the oracle's narrowed decisions.
pub(super) fn equal() -> String {
    outcome("equal", 4, [4, 0, 0], [0, 0], 3)
}

/// The last line where one of the store's 4 decisions is unexplained, the 3 others equal, and the oracle's 3 tests compared.
pub(super) fn one_unexplained() -> String {
    outcome("unexplained", 4, [3, 0, 1], [0, 0], 3)
}
