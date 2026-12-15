// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the command's tests start from: the oracle's file and the records that they are compared with, a made-up oracle and record of one rule, and the command run on made-up files.

use std::collections::BTreeMap;

use super::super::{Ran, run};
use crate::written::whole;

/// A made-up file of import-linter's verdicts, whose header counts its 2 commits and its 4 lines: `c1` keeps `no-client`, and `c2` breaks it by one pair.
pub(super) const ORACLE: &str = concat!(
    r#"{"format": "import-linter.verdicts", "version": 1, "seed": "0", "commits": 2, "lines": 4}"#,
    "\n",
    r#"{"kind": "commit", "commit": "c1", "error": null, "process_exit": 0, "verdicts": {"kept": 1}}"#,
    "\n",
    r#"{"kind": "contract", "commit": "c1", "id": "no-client", "type": "forbidden", "verdict": "kept", "breaches": []}"#,
    "\n",
    r#"{"kind": "commit", "commit": "c2", "error": null, "process_exit": 0, "verdicts": {"broken": 1}}"#,
    "\n",
    r#"{"kind": "contract", "commit": "c2", "id": "no-client", "type": "forbidden", "verdict": "broken", "breaches": [{"importer": "app.a", "imported": "app.client", "direct": [], "chains": []}]}"#,
    "\n",
);

/// The record of `c1` that answers as the oracle does.
pub(super) const KEPT: &str = r#"{"format_version":1,"producer":"ordy 0.1.0","commit":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"kept"}],"findings":[]}"#;

/// Returns the record of `c2`, its rule `verdict`, with a finding of each pair of `pairs`.
pub(super) fn broken(verdict: &str, pairs: &[[&str; 2]]) -> String {
    let findings: Vec<String> = pairs
        .iter()
        .map(|[importer, imported]| format!(r#"{{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"A file can now load the client.","span":{{"file":"app/a.py","line":3}},"chain":[],"fingerprint":["{importer}","{imported}"]}}"#))
        .collect();
    format!(
        r#"{{"format_version":1,"producer":"ordy 0.1.0","commit":"c2","rules":[{{"id":"no-client","mode":"hold","verdict":"{verdict}"}}],"findings":[{}]}}"#,
        findings.join(",")
    )
}

/// Returns what the command gives for the words `words`, each file read from `files` by its path, the records as `whole` gives them, and any other path not read.
pub(super) fn ran(words: &str, files: &[(&str, String)]) -> Ran {
    let files: BTreeMap<&str, String> = files
        .iter()
        .map(|(path, text)| match *path {
            "records.jsonl" => (*path, whole(text)),
            _ => (*path, text.clone()),
        })
        .collect();
    let words: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
    run(&words, &|path| {
        files
            .get(path)
            .cloned()
            .ok_or_else(|| "No such file or directory (os error 2)".to_owned())
    })
}

/// Returns the oracle's file, and the records of `c1` as kept and of `c2` as `c2` gives, by their paths.
pub(super) fn sides(c2: &str) -> Vec<(&'static str, String)> {
    vec![
        ("oracle.jsonl", ORACLE.to_owned()),
        ("records.jsonl", format!("{KEPT}\n{c2}\n")),
    ]
}

/// A finding of `no-clients`: its two names, and each hop of its chain as the file that the hop goes from and the file that it goes to.
pub(super) type Finding<'a> = ([&'a str; 2], &'a [[&'a str; 2]]);

/// Returns a file of import-linter's verdicts: one commit `c1` whose one rule `no-clients`, of the type `kind`, is broken by `breaches`, each a breach as a JSON object.
pub(super) fn oracle(kind: &str, breaches: &[&str]) -> String {
    format!(
        concat!(
            r#"{{"format": "import-linter.verdicts", "version": 1, "commits": 1, "lines": 2}}"#,
            "\n",
            r#"{{"kind": "commit", "commit": "c1", "error": null, "verdicts": {{"broken": 1}}}}"#,
            "\n",
            r#"{{"kind": "contract", "commit": "c1", "id": "no-clients", "type": "{}", "verdict": "broken", "breaches": [{}]}}"#,
            "\n",
        ),
        kind,
        breaches.join(", ")
    )
}

/// Returns the record of `c1` whose rule `no-clients` is broken by `findings`.
pub(super) fn record(findings: &[Finding<'_>]) -> String {
    let findings: Vec<String> = findings
        .iter()
        .map(|([member, reached], hops)| {
            let chain: Vec<String> = hops
                .iter()
                .map(|[file, imports]| {
                    format!(r#"{{"file":"{file}","line":1,"imports":"{imports}","edge":"certain","when":"at import","mechanism":"import statement"}}"#)
                })
                .collect();
            format!(
                r#"{{"code":"no-clients","mode":"hold","verdict":"broken","state":"new","message":"A file can load a client.","span":{{"file":"shop/a.py","line":1}},"chain":[{}],"fingerprint":["{member}","{reached}"]}}"#,
                chain.join(",")
            )
        })
        .collect();
    format!(
        r#"{{"format_version":1,"producer":"ordy 0.1.0","commit":"c1","rules":[{{"id":"no-clients","mode":"hold","verdict":"broken"}}],"findings":[{}]}}"#,
        findings.join(",")
    )
}

/// Returns what the command gives for the oracle's file `oracle` and the records `records`, with the explanations `explained` when given.
pub(super) fn compared(oracle: &str, records: &str, explained: Option<&str>) -> Ran {
    let mut files = vec![
        ("oracle.jsonl", oracle.to_owned()),
        ("records.jsonl", format!("{records}\n")),
    ];
    let words = match explained {
        None => "verdicts oracle.jsonl records.jsonl",
        Some(text) => {
            files.push(("why.jsonl", format!("{text}\n")));
            "verdicts oracle.jsonl records.jsonl --explained why.jsonl"
        }
    };
    ran(words, &files)
}

/// Returns the line of the outcome `name` of a comparison of 1 commit and 1 rule, with `breaches` breaches of the oracle and `findings` findings of the records, and no commit in one side alone.
pub(super) fn outcome(name: &str, breaches: usize, findings: usize) -> String {
    format!(
        "{name}: 1 commits and 1 rules compared, {breaches} breaches of the oracle against {findings} findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone."
    )
}
