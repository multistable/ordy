// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of compat's own answers: a header that counts the commits, then a line for each commit, its `compatible.v0` result or the reason that it was refused.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;
use serde_json::{Map, Value};

use crate::answers::lines;
use crate::import_linter::ACYCLIC;
use crate::{Answer, Answers, Commit, Judged, Proof, Unread, under};

/// The version of `compatible.v0` that this reader reads, as its `format_version` says.
const VERSION: u64 = 0;

/// What compat answered: each commit's answers, how many imports the ignored imports of each contract left out, and how many pairs each contract about cycles names, by commit and then by contract.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Oracle {
    /// The answers of each commit, each contract read as a rule.
    pub answers: Answers,
    /// How many imports each contract's ignored imports left out, by commit and then by the contract's id.
    pub ignored: BTreeMap<String, BTreeMap<String, u64>>,
    /// How many pairs of siblings each contract about cycles, as its type says, names by its nominated imports, by commit and then by the contract's id: each is compared by its verdict alone.
    pub cycles: BTreeMap<String, BTreeMap<String, u64>>,
}

/// What one contract of a result says.
struct Said {
    /// Its answer.
    answer: Answer,
    /// How many imports its ignored imports left out.
    ignored: u64,
    /// How many pairs of siblings it names, where it is about cycles.
    cycles: Option<u64>,
}

/// Returns the text at `key` of `fields`, which is never empty, or a refusal at `line`.
fn text<'a>(fields: &'a Map<String, Value>, key: &str, line: usize) -> Result<&'a str, Unread> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text),
        Some(_) | None => Err(Unread::at(
            line,
            format!("`{key}` is not a text that is not empty."),
        )),
    }
}

/// Returns the list at `key` of `fields`, or a refusal at `line`.
fn list<'a>(fields: &'a Map<String, Value>, key: &str, line: usize) -> Result<&'a [Value], Unread> {
    match fields.get(key) {
        Some(Value::Array(items)) => Ok(items),
        Some(_) | None => Err(Unread::at(line, format!("`{key}` is not a list."))),
    }
}

/// Returns the proof that `chain`, a chain of modules in order that proves the pair `pair`, is: a direct import for two modules, and a chain by how many imports it holds for more.
fn proof(chain: &Value, pair: &[String], line: usize) -> Result<Proof, Unread> {
    let modules: Option<Vec<String>> = chain.as_array().and_then(|modules| {
        let named = modules.iter().map(|module| {
            module
                .as_str()
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        });
        named.collect()
    });
    let Some(modules) = modules.filter(|modules| modules.len() >= 2) else {
        return Err(Unread::at(
            line,
            "A chain is not a list of two modules or more, each a text that is not empty.",
        ));
    };
    let (Some(first), Some(last)) = (modules.first(), modules.last()) else {
        return Err(Unread::at(line, "A chain holds no module."));
    };
    let ends = vec![first.clone(), last.clone()];
    if !under(&ends, pair) {
        return Err(Unread::at(
            line,
            format!(
                "A chain of the pair {} runs between {}, which do not stand under it.",
                Value::from(pair.to_vec()),
                Value::from(ends)
            ),
        ));
    }
    Ok(match modules.len() {
        2 => Proof::Direct(ends),
        many => Proof::Chain(many - 1),
    })
}

/// Returns what `fields`, one contract of a result at `line`, says.
fn said(fields: &Map<String, Value>, line: usize) -> Result<Said, Unread> {
    let verdict = match text(fields, "verdict", line)? {
        "kept" => Verdict::Kept,
        "broken" => Verdict::Broken,
        "not_judged" => Verdict::NotJudged,
        other => {
            return Err(Unread::at(
                line,
                format!("`verdict` is `{other}`, which no result of compat gives."),
            ));
        }
    };
    let Some(ignored) = fields.get("ignored").and_then(Value::as_u64) else {
        return Err(Unread::at(line, "`ignored` is not a whole number."));
    };
    let acyclic = text(fields, "type", line)? == ACYCLIC;
    let (pairs, cycles) = if acyclic {
        let named = list(fields, "cycles", line)?.len();
        (&[][..], Some(u64::try_from(named).unwrap_or(u64::MAX)))
    } else {
        (list(fields, "pairs", line)?, None)
    };
    let (mut breaches, mut proofs) = (BTreeSet::new(), BTreeMap::new());
    for item in pairs {
        let pair = item
            .as_object()
            .ok_or(Unread::at(line, "A pair is not an object."))?;
        let names = vec![
            text(pair, "importer", line)?.to_owned(),
            text(pair, "imported", line)?.to_owned(),
        ];
        let listed = list(pair, "chains", line)?.iter();
        let listed = listed.map(|chain| proof(chain, &names, line));
        let listed = listed.collect::<Result<BTreeSet<Proof>, Unread>>()?;
        if !listed.is_empty() {
            proofs.insert(names.clone(), listed);
        }
        breaches.insert(names);
    }
    if verdict == Verdict::Kept && !breaches.is_empty() {
        return Err(Unread::at(
            line,
            "A contract is kept, and its result lists a pair.",
        ));
    }
    if verdict == Verdict::Kept && cycles.is_some_and(|named| named > 0) {
        return Err(Unread::at(
            line,
            "A contract is kept, and its result names a cycle.",
        ));
    }
    let judged = Judged {
        verdict,
        breaches,
        proofs,
        units: BTreeSet::new(),
        acyclic,
    };
    Ok(Said {
        answer: Answer::Judged(judged),
        ignored,
        cycles,
    })
}

/// Returns what each contract of `result`, the `compatible.v0` result at `line`, says, by its id.
fn contracts(result: &Map<String, Value>, line: usize) -> Result<BTreeMap<String, Said>, Unread> {
    if result.get("format_version").and_then(Value::as_u64) != Some(VERSION) {
        return Err(Unread::at(
            line,
            format!("The result is not `compatible.v{VERSION}`, which this reader reads."),
        ));
    }
    let mut contracts = BTreeMap::new();
    for item in list(result, "contracts", line)? {
        let contract = item
            .as_object()
            .ok_or(Unread::at(line, "A contract is not an object."))?;
        let id = text(contract, "id", line)?.to_owned();
        if contracts
            .insert(id.clone(), said(contract, line)?)
            .is_some()
        {
            return Err(Unread::at(
                line,
                format!("The contract `{id}` is given twice."),
            ));
        }
    }
    Ok(contracts)
}

/// Reads `text`, compat's answers, into the answers of each commit, each contract read as a rule.
///
/// The first line that holds something is the header, `{"commits": n}`,
/// which counts the commits' lines after it (8.20 of `docs/spec/record.md`).
/// Each line after it names its `commit` and holds either `compatible`, the
/// result of a check in the compatible reading of that commit, or
/// `refused`, the reason why the check was refused there, which is read as
/// the oracle failing at the commit. A contract's verdict is read as the
/// record's, and each pair as a breach's fingerprint, the importer and then
/// the imported. Each chain of a pair is read as 8.13 to 8.17
/// of the page compare it: a chain of two modules as the direct import that
/// it is, and a longer one by how many imports it holds. A contract of the
/// type [`ACYCLIC`] is about cycles: the pairs of siblings that its
/// `cycles` name are counted, and none is read as a breach, since the
/// contract is compared by its verdict alone ([`super::fold`]). A field
/// that the reader does not use is ignored.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not of the form: no header, a
/// header that does not count the commits, a line that is not a JSON
/// object, a commit given twice, a line that holds neither a result nor a
/// reason, a result of another version, a contract given twice or with a
/// field missing, a kept contract with a pair or a cycle, a chain that is not two
/// modules or more or that does not stand under its pair; then at the
/// header, for a file that does not hold the commits that it counts.
pub fn read(text: &str) -> Result<Oracle, Unread> {
    let mut found = lines(text);
    let Some((first, line)) = found.next() else {
        return Err(Unread::at(1, "The file holds no line, and so no header."));
    };
    let Some(counted) = object(line, first)?.get("commits").and_then(Value::as_u64) else {
        return Err(Unread::at(
            first,
            "The first line is not a header that counts the commits after it: `commits` is a whole number.",
        ));
    };
    let mut oracle = Oracle::default();
    for (number, line) in found {
        let fields = object(line, number)?;
        let name = self::text(&fields, "commit", number)?.to_owned();
        let commit = match (fields.get("compatible"), fields.get("refused")) {
            (Some(Value::Object(result)), None) => {
                let (mut rules, mut ignored) = (BTreeMap::new(), BTreeMap::new());
                let mut cycles = BTreeMap::new();
                for (id, said) in contracts(result, number)? {
                    ignored.insert(id.clone(), said.ignored);
                    cycles.extend(said.cycles.map(|named| (id.clone(), named)));
                    rules.insert(id, said.answer);
                }
                oracle.ignored.insert(name.clone(), ignored);
                oracle.cycles.insert(name.clone(), cycles);
                Commit::Answered(rules)
            }
            (None, Some(Value::String(reason))) => {
                Commit::Failed(format!("compat refused the check: {reason}"))
            }
            _ => {
                return Err(Unread::at(
                    number,
                    "The line holds neither a result in `compatible` nor a reason in `refused`.",
                ));
            }
        };
        if oracle.answers.insert(name.clone(), commit).is_some() {
            return Err(Unread::at(
                number,
                format!("The commit `{name}` has a second line."),
            ));
        }
    }
    let holds = u64::try_from(oracle.answers.len()).unwrap_or(u64::MAX);
    if holds != counted {
        return Err(Unread::at(
            first,
            format!(
                "The header counts {counted} commits, and the file holds {holds}, so the file is not whole."
            ),
        ));
    }
    Ok(oracle)
}

/// Returns the JSON object that `line`, at `number`, holds.
fn object(line: &str, number: usize) -> Result<Map<String, Value>, Unread> {
    match serde_json::from_str(line) {
        Ok(Value::Object(fields)) => Ok(fields),
        Ok(_) => Err(Unread::at(number, "The line is not a JSON object.")),
        Err(said) => Err(Unread::at(number, format!("The line is not JSON: {said}."))),
    }
}
