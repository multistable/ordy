// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fold: the engine's records of a migration's rules read back into the contracts that the migration wrote them for, by its provenance, so that compat's answers meet them contract by contract.

use std::collections::{BTreeMap, BTreeSet};

use formats::{Finding, Mode, Place, Record, RuleRecord, Shown, State, Verdict};
use serde_json::{Map, Value};

use super::read::Oracle;
use crate::answers::lines;
use crate::records::{Roots, answered, cut};
use crate::{Answers, Commit, Unread};

/// The word of a finding of the declarations where a child of an exhaustive unit is no layer and holds none (13.9 of `docs/spec/rules.md`).
const NOT_EXHAUSTIVE: &str = "not_exhaustive";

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

/// What one contract's rules mask and accept, and what its ignored imports leave out by compat's answers, over every commit: debt that each side sets aside in its own way, reported and never compared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Masks {
    /// How many imports the exceptions of the contract's rules mask.
    pub masked: u64,
    /// How many breaches of the contract's rules an accept takes on.
    pub accepted: usize,
    /// How many imports the contract's ignored imports left out, by compat's answers.
    pub ignored: u64,
}

/// How much the fold read, left out and read otherwise than as it stands, over every commit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// How many contracts were folded, counted once at each commit.
    pub contracts: usize,
    /// How many contracts the migration left unmigrated, left out of the oracle's answers.
    pub not_migrated: usize,
    /// How many rules of the records stand in no migrated contract, the default rules among them, left out of the engine's answers.
    pub dropped: usize,
    /// How many possible breaches were read as broken, as compat reads every import statement's edge as certain.
    pub possible: usize,
    /// How many breaches an accept takes on, read as compat reads an ignored import.
    pub accepted: usize,
    /// How many breaches a declaration says are the architecture, read as compat reads an ignored import.
    pub design: usize,
    /// How many contracts a child of an exhaustive unit that is no layer breaks.
    pub not_exhaustive: usize,
    /// Each folded contract's masks, by its id.
    pub masks: BTreeMap<String, Masks>,
}

/// Both sides once folded, and the counts of the fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folded {
    /// The oracle's answers, with each contract that the migration left unmigrated left out.
    pub oracle: Answers,
    /// The engine's answers, each contract a rule of the migration's.
    pub engine: Answers,
    /// What the fold counted.
    pub counts: Counts,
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
                Some(rules.ok_or(Unread::at(line, "`rules` is not a list of texts."))?)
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
/// does not name, whose contract has a field missing or is given twice, or
/// that is a second line of a commit.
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

/// Returns `place` as a file and its line, by which two places are compared.
fn spot(place: &Place) -> (&str, u64) {
    (place.file.as_str(), place.line)
}

/// What the fold reads of one contract's rules in a record.
#[derive(Default)]
struct Read<'r> {
    /// Each breach of its rules that is neither accepted nor the architecture, with the contract's id for its code.
    breaches: Vec<Finding>,
    /// Whether a rule of it was not judged.
    not_judged: bool,
    /// Whether a rule of it is broken, or possibly, and names no breach.
    unnamed: bool,
    /// Where its rules are declared, each file with its line.
    declared: BTreeSet<(&'r str, u64)>,
}

/// Each contract of a migration that it migrated, by its id, with the ids of its rules.
type Migrated<'t> = BTreeMap<&'t String, &'t Vec<String>>;

/// Returns what the fold reads of each contract of `migrated` from `rules`, a record's rules by their id, and adds their masked imports to the contract's masks in `counts`.
///
/// # Errors
///
/// Why not: a rule that the migration writes for a contract and that the
/// record does not name.
fn contracts_of<'t, 'r>(
    migrated: &Migrated<'t>,
    rules: &BTreeMap<&str, &'r RuleRecord>,
    counts: &mut Counts,
) -> Result<BTreeMap<&'t String, Read<'r>>, String> {
    let mut read: BTreeMap<&String, Read<'_>> = BTreeMap::new();
    for (contract, ids) in migrated {
        let at = read.entry(contract).or_default();
        for id in *ids {
            let Some(rule) = rules.get(id.as_str()) else {
                return Err(format!(
                    "The record does not name the rule `{id}`, which the migration writes for the contract `{contract}`."
                ));
            };
            let masks = counts.masks.entry((*contract).clone()).or_default();
            masks.masked += rule.masked.unwrap_or(0);
            at.not_judged |= rule.verdict == Verdict::NotJudged;
            at.declared.extend(rule.declared.as_ref().map(spot));
        }
    }
    Ok(read)
}

/// Puts each finding and owed breach of `record` whose rule `of` gives a contract in that contract's `read`, but for those accepted or the architecture, which it counts in `counts` with the possible ones; and returns the ids of the rules that name a breach.
fn breaches_of<'r, 't>(
    record: &'r Record,
    of: &BTreeMap<&str, &'t String>,
    read: &mut BTreeMap<&'t String, Read<'_>>,
    counts: &mut Counts,
) -> BTreeSet<&'r str> {
    let owed = record.owed.as_ref().map_or(&[][..], Shown::items);
    let mut named = BTreeSet::new();
    for finding in record.findings.items().iter().chain(owed) {
        let Some(contract) = of.get(finding.code.as_str()) else {
            continue;
        };
        named.insert(finding.code.as_str());
        match finding.state {
            State::Accepted => {
                counts.accepted += 1;
                let masks = counts.masks.entry((*contract).clone()).or_default();
                masks.accepted += 1;
            }
            State::Design => counts.design += 1,
            State::New | State::Owed => {
                counts.possible += usize::from(finding.verdict == Verdict::PossiblyBroken);
                let breach = Finding {
                    code: (*contract).clone(),
                    ..finding.clone()
                };
                read.entry(*contract).or_default().breaches.push(breach);
            }
        }
    }
    named
}

/// Returns `record`, whose rules a migration wrote for `migrated`'s contracts, folded into a record of those contracts, each as one rule; and adds to `counts` what it reads.
///
/// A contract's verdict is the worst of its rules': not judged where one
/// is not, broken where a breach of one is not accepted or the
/// architecture, where one is broken and names no breach, or where the
/// declarations find a child of its exhaustive unit that is no layer; kept
/// otherwise. Its breaches are its rules' findings and owed breaches, the
/// possible ones among them, each with the contract's id for its code.
///
/// # Errors
///
/// Why the record cannot be folded: a rule that the migration writes for a
/// contract and that the record does not name.
fn folded(record: &Record, migrated: &Migrated<'_>, counts: &mut Counts) -> Result<Record, String> {
    let rules: BTreeMap<&str, &RuleRecord> = record
        .rules
        .items()
        .iter()
        .map(|rule| (rule.id.as_str(), rule))
        .collect();
    let of: BTreeMap<&str, &String> = migrated
        .iter()
        .flat_map(|(contract, ids)| ids.iter().map(move |id| (id.as_str(), *contract)))
        .collect();
    counts.dropped += rules.keys().filter(|id| !of.contains_key(*id)).count();
    let mut read = contracts_of(migrated, &rules, counts)?;
    let named = breaches_of(record, &of, &mut read, counts);
    for (id, contract) in &of {
        let broken = rules
            .get(id)
            .is_some_and(|rule| matches!(rule.verdict, Verdict::Broken | Verdict::PossiblyBroken));
        if broken && !named.contains(id) {
            read.entry(contract).or_default().unnamed = true;
        }
    }
    let unlayered: BTreeSet<(&str, u64)> = record
        .declarations
        .iter()
        .filter(|finding| finding.says == NOT_EXHAUSTIVE)
        .map(|finding| spot(&finding.declared))
        .collect();
    let (mut folded, mut breaches) = (Vec::new(), Vec::new());
    for (contract, at) in read {
        let not_exhaustive = !at.declared.is_disjoint(&unlayered);
        counts.not_exhaustive += usize::from(not_exhaustive);
        let verdict = if at.not_judged {
            Verdict::NotJudged
        } else if !at.breaches.is_empty() || at.unnamed || not_exhaustive {
            Verdict::Broken
        } else {
            Verdict::Kept
        };
        folded.push(rule(contract, verdict));
        breaches.extend(at.breaches);
    }
    counts.contracts += folded.len();
    let total = |items: usize| u64::try_from(items).unwrap_or(u64::MAX);
    Ok(Record {
        declarations: Vec::new(),
        rules: Shown::naming(total(folded.len()), folded),
        findings: Shown::naming(total(breaches.len()), breaches),
        owed: None,
        paid: None,
        ..record.clone()
    })
}

/// Returns the record of the contract `contract` as one rule with the verdict `verdict`.
fn rule(contract: &str, verdict: Verdict) -> RuleRecord {
    RuleRecord {
        id: contract.to_owned(),
        mode: Mode::Hold,
        holds_possible: false,
        declared: None,
        verdict,
        counts: None,
        undecided: None,
        refused: None,
        accepted: None,
        masked: None,
    }
}

/// Returns `oracle`'s answers with each contract that `translation` says was left unmigrated at its commit left out, and adds to `counts` how many, and to each other's masks how many imports its ignored imports left out.
fn compared(oracle: Oracle, translation: &Translation, counts: &mut Counts) -> Answers {
    let Oracle {
        mut answers,
        ignored,
    } = oracle;
    for (commit, answered) in &mut answers {
        let (Commit::Answered(rules), Some(Migration::Migrated(contracts))) =
            (answered, translation.get(commit))
        else {
            continue;
        };
        let before = rules.len();
        rules.retain(|id, _| !matches!(contracts.get(id), Some(None)));
        counts.not_migrated += before - rules.len();
        let left_out = ignored.get(commit).into_iter().flatten();
        for (id, many) in left_out.filter(|(id, _)| rules.contains_key(*id)) {
            counts.masks.entry(id.clone()).or_default().ignored += many;
        }
    }
    answers
}

/// Folds `text`, a file of records of the rules that `translation`'s migrations wrote, into each contract's answers by the migration's provenance, each name read under `roots`, and holds them beside `oracle`'s, compat's answers.
///
/// Each line that holds something is one record, read by
/// [`Record::read`] whole, and folded into a record of each migrated
/// contract as one rule, whose answers are then read as a
/// file of records reads them ([`crate::records::read`]): so a contract's
/// breaches are compared at the oracle's grain, as section 8 of
/// `docs/spec/record.md` states. The default rules and any rule that no
/// migrated contract holds are left out of the fold, and each contract left
/// unmigrated out of the oracle's answers. A commit whose migration was
/// refused, or which no record answers, is one at which the engine failed.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a record of version 1,
/// that names fewer breaches, owed breaches or rules than it counts, whose
/// commit no migration answers or was refused at, that does not name a
/// rule that the migration writes, that holds a name which is not read as
/// one module, or that is a second record of a commit.
pub fn fold(
    text: &str,
    roots: &Roots,
    translation: &Translation,
    oracle: Oracle,
) -> Result<Folded, Unread> {
    let mut counts = Counts::default();
    let mut engine = Answers::new();
    for (number, line) in lines(text) {
        let record =
            Record::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
        let owed_cut = record.owed.as_ref().is_some_and(Shown::truncated);
        if let Some(why) = cut(&record) {
            return Err(Unread::at(number, why.to_owned()));
        }
        if owed_cut {
            return Err(Unread::at(
                number,
                "The record counts owed breaches that it does not name, so it cannot be compared.",
            ));
        }
        let migrated: Migrated<'_> = match translation.get(&record.commit) {
            Some(Migration::Migrated(contracts)) => contracts
                .iter()
                .filter_map(|(id, rules)| Some((id, rules.as_ref()?)))
                .collect(),
            Some(Migration::Refused(_)) | None => {
                return Err(Unread::at(
                    number,
                    format!(
                        "The commit `{}` has no migration that wrote the rules of its record.",
                        record.commit
                    ),
                ));
            }
        };
        let record =
            folded(&record, &migrated, &mut counts).map_err(|why| Unread::at(number, why))?;
        let commit = answered(&record, roots).map_err(|(name, why)| {
            Unread::at(
                number,
                format!("The record names `{name}`, which is not read as a module: {why}."),
            )
        })?;
        if engine.insert(record.commit.clone(), commit).is_some() {
            return Err(Unread::at(
                number,
                format!("The commit `{}` has a second record.", record.commit),
            ));
        }
    }
    for (commit, migration) in translation {
        let failed = match migration {
            Migration::Refused(reason) => format!("the migration was refused: {reason}"),
            Migration::Migrated(_) if !engine.contains_key(commit) => {
                "the records hold no record of the migration's rules".to_owned()
            }
            Migration::Migrated(_) => continue,
        };
        engine.insert(commit.clone(), Commit::Failed(failed));
    }
    let oracle = compared(oracle, translation, &mut counts);
    Ok(Folded {
        oracle,
        engine,
        counts,
    })
}
