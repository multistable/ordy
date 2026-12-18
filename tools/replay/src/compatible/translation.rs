// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the migrations that the fold reads the records by: for each commit, each contract that the migration read, with the ids of the rules that it migrated the contract to, or the reason that it was refused.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::Unread;
use crate::answers::lines;

/// What a migration wrote of one commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Migration {
    /// Each contract that it read, by its id: the ids of the rules that it migrated the contract to, or none where it left the contract unmigrated.
    Migrated(BTreeMap<String, Option<Vec<String>>>),
    /// The migration was refused, for the reason given.
    Refused(String),
}

/// The migrations of each commit, by its name.
pub type Translation = BTreeMap<String, Migration>;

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

/// Returns each contract of `migration`, the `migration.v0` result at `line`, by its id: the ids of its rules where it is migrated, or none.
fn contracts(
    migration: &Map<String, Value>,
    line: usize,
) -> Result<BTreeMap<String, Option<Vec<String>>>, Unread> {
    let part = migration.get("contracts").and_then(Value::as_object);
    let listed = part
        .and_then(|part| part.get("contracts"))
        .and_then(Value::as_array);
    let (Some(part), Some(listed)) = (part, listed) else {
        return Err(Unread::at(line, "`contracts` is not a list of contracts."));
    };
    if part.get("truncated").and_then(Value::as_bool) != Some(false) {
        return Err(Unread::at(
            line,
            "The migration counts contracts that it does not name, so it cannot be folded by.",
        ));
    }
    let mut read = BTreeMap::new();
    let mut whose: BTreeMap<String, String> = BTreeMap::new();
    for item in listed {
        let contract = item
            .as_object()
            .ok_or(Unread::at(line, "A contract is not an object."))?;
        let id = text(contract, "id", line)?.to_owned();
        let rules = match text(contract, "state", line)? {
            "migrated" => {
                let rules = contract.get("rules").and_then(Value::as_array);
                let rules = rules.and_then(|rules| {
                    let ids = rules.iter().map(|rule| rule.as_str().map(str::to_owned));
                    ids.collect::<Option<Vec<String>>>()
                });
                let rules = rules.ok_or(Unread::at(line, "`rules` is not a list of texts."))?;
                for rule in &rules {
                    if let Some(first) = whose.insert(rule.clone(), id.clone()) {
                        let why = if first == id {
                            format!("The contract `{id}` lists the rule `{rule}` twice.")
                        } else {
                            format!(
                                "The rule `{rule}` is listed under the contracts `{first}` and `{id}`, so its breaches belong to neither alone."
                            )
                        };
                        return Err(Unread::at(line, why));
                    }
                }
                Some(rules)
            }
            "not_migrated" => None,
            other => {
                return Err(Unread::at(
                    line,
                    format!("`state` is `{other}`, which no migration gives."),
                ));
            }
        };
        if read.insert(id.clone(), rules).is_some() {
            return Err(Unread::at(
                line,
                format!("The contract `{id}` is given twice."),
            ));
        }
    }
    Ok(read)
}

/// Reads `text`, the migrations, into what the migration wrote of each commit.
///
/// Each line that holds something names its `commit` and holds either
/// `migration`, the whole `migration.v0` result of that commit, or
/// `refused`, the reason why the migration was refused there. Of a result
/// the reader reads each contract's id, its state and, where it is
/// migrated, the ids of its rules. A field that it does not use is ignored.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a JSON object, that holds
/// neither a result nor a reason, whose result counts contracts that it
/// does not name, whose contract has a field missing or is given twice,
/// that lists a rule under two contracts or twice under one, or that is a
/// second line of a commit.
pub fn translation(text: &str) -> Result<Translation, Unread> {
    let mut read = Translation::new();
    for (number, line) in lines(text) {
        let fields: Map<String, Value> = match serde_json::from_str(line) {
            Ok(Value::Object(fields)) => fields,
            Ok(_) => return Err(Unread::at(number, "The line is not a JSON object.")),
            Err(said) => {
                return Err(Unread::at(number, format!("The line is not JSON: {said}.")));
            }
        };
        let name = self::text(&fields, "commit", number)?.to_owned();
        let migration = match (fields.get("migration"), fields.get("refused")) {
            (Some(Value::Object(result)), None) => Migration::Migrated(contracts(result, number)?),
            (None, Some(Value::String(reason))) => Migration::Refused(reason.clone()),
            _ => {
                return Err(Unread::at(
                    number,
                    "The line holds neither a result in `migration` nor a reason in `refused`.",
                ));
            }
        };
        if read.insert(name.clone(), migration).is_some() {
            return Err(Unread::at(
                number,
                format!("The commit `{name}` has a second line."),
            ));
        }
    }
    Ok(read)
}
