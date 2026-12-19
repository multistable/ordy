// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fold: the engine's records of a migration's rules read back into the contracts that the migration wrote them for, by its provenance, so that compat's answers meet them contract by contract.

use std::collections::{BTreeMap, BTreeSet};

use formats::{Finding, Mode, Place, Record, RuleRecord, Shown, State, Verdict};

use super::read::Oracle;
use super::translation::{Migration, Translation};
use crate::answers::lines;
use crate::records::{Roots, answered, cut};
use crate::{Answer, Answers, Commit, Unread};

/// The word of a finding of the declarations where a child of an exhaustive unit is no layer and holds none (13.9 of `docs/spec/rules.md`).
pub(crate) const NOT_EXHAUSTIVE: &str = "not_exhaustive";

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

/// How many pairs each side names of one contract about cycles, over every commit: each side names its members in its own way, so they are reported and never compared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cycles {
    /// How many pairs the contract's rules find, accepted or the architecture apart.
    pub found: usize,
    /// How many pairs of siblings compat's nominated imports stand between.
    pub named: u64,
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
    /// The pairs of each folded contract about cycles, by its id.
    pub cycles: BTreeMap<String, Cycles>,
}

/// What a record of the migration's own output gives that it must never give, at a commit: a fault of the migration, which no comparison can call equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A finding of the declarations that the comparison does not account for: its code, its word, and the name that it is about, where it names one.
    Declared {
        /// The commit.
        commit: String,
        /// The finding's code: the rule or the unit that it is about.
        code: String,
        /// The finding's word.
        says: String,
        /// The name that it is about.
        name: Option<String>,
    },
    /// The record refuses the change, and no finding of its declarations says why.
    Refuses {
        /// The commit.
        commit: String,
    },
}

/// A contract that the migration left unmigrated at a commit, with the oracle's verdict of it there: listed, and never compared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unmigrated {
    /// The commit.
    pub commit: String,
    /// The contract's id.
    pub contract: String,
    /// The oracle's verdict, by its word, or `failed`.
    pub verdict: String,
}

/// Both sides once folded, and what the fold counted, listed and found at fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folded {
    /// The oracle's answers, with each contract that the migration left unmigrated left out.
    pub oracle: Answers,
    /// The engine's answers, each contract a rule of the migration's.
    pub engine: Answers,
    /// What the fold counted.
    pub counts: Counts,
    /// Each contract left unmigrated, by commit, in the order of the commits and the ids.
    pub unmigrated: Vec<Unmigrated>,
    /// Each fault of the migration's output, in the order of the records.
    pub faults: Vec<Fault>,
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

/// Returns `record`, whose rules a migration wrote for `migrated`'s contracts, folded into a record of those contracts, each as one rule; and adds to `counts` what it reads. `cycles` holds the contracts about cycles of compat's answer at the record's commit.
///
/// A contract's verdict is the worst of its rules': not judged where one
/// is not, broken where a breach of one is not accepted or the
/// architecture, where one is broken and names no breach, or where the
/// declarations find a child of its exhaustive unit that is no layer; kept
/// otherwise. Its breaches are its rules' findings and owed breaches, the
/// possible ones among them, each with the contract's id for its code. Those
/// of a contract about cycles are counted and left out of the fold, so that
/// its verdict alone is compared: its rules find pairs of units, whose names
/// are no modules', where compat names siblings.
///
/// # Errors
///
/// Why the record cannot be folded: a rule that the migration writes for a
/// contract and that the record does not name.
fn folded(
    record: &Record,
    migrated: &Migrated<'_>,
    cycles: &BTreeMap<String, u64>,
    counts: &mut Counts,
) -> Result<Record, String> {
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
        if cycles.contains_key(contract) {
            let pairs = counts.cycles.entry(contract.clone()).or_default();
            pairs.found += at.breaches.len();
        } else {
            breaches.extend(at.breaches);
        }
    }
    counts.contracts += folded.len();
    let total = |items: usize| u64::try_from(items).unwrap_or(u64::MAX);
    Ok(Record {
        declarations: Vec::new(),
        rules: Shown::naming(total(folded.len()), folded),
        findings: Shown::naming(total(breaches.len()), breaches),
        owed: None,
        unaccepted: None,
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

/// Returns `oracle`'s answers with each contract that `translation` says was left unmigrated at its commit left out, each listed with its verdict, and adds to `counts` how many, and to each other's masks how many imports its ignored imports left out, and to the pairs of each other about cycles how many it names.
fn compared(
    oracle: Oracle,
    translation: &Translation,
    counts: &mut Counts,
) -> (Answers, Vec<Unmigrated>) {
    let Oracle {
        mut answers,
        ignored,
        cycles,
    } = oracle;
    let mut unmigrated = Vec::new();
    for (commit, answered) in &mut answers {
        let (Commit::Answered(rules), Some(Migration::Migrated(contracts))) =
            (answered, translation.get(commit))
        else {
            continue;
        };
        let left = contracts.iter().filter(|(_, rules)| rules.is_none());
        for (id, _) in left {
            let Some(answer) = rules.remove(id) else {
                continue;
            };
            counts.not_migrated += 1;
            let verdict = match answer {
                Answer::Judged(judged) => judged.verdict.name().to_owned(),
                Answer::Failed(_) => "failed".to_owned(),
            };
            unmigrated.push(Unmigrated {
                commit: commit.clone(),
                contract: id.clone(),
                verdict,
            });
        }
        let left_out = ignored.get(commit).into_iter().flatten();
        for (id, many) in left_out.filter(|(id, _)| rules.contains_key(*id)) {
            counts.masks.entry(id.clone()).or_default().ignored += many;
        }
        let pairs = cycles.get(commit).into_iter().flatten();
        for (id, many) in pairs.filter(|(id, _)| rules.contains_key(*id)) {
            counts.cycles.entry(id.clone()).or_default().named += many;
        }
    }
    (answers, unmigrated)
}

/// Returns what `record`, of the rules that a migration wrote for `migrated`'s contracts, gives that such output must never give: each finding of its declarations that the comparison does not account for, and its refusal of the change, where no finding of its declarations refuses it.
///
/// A child that is no layer is accounted for where the unit that the
/// finding names declares a rule of a contract, which [`folded`] then reads
/// as broken. Where no rule that the unit declares is of a contract, it is a
/// fault, as each other finding of the declarations is. That is the safe
/// side, and an alarm over a child that compat may find undeclared too in
/// two cases that a migration can write (2.4 of `docs/spec/migrate.md`): a
/// container whose layers would judge otherwise than the contract, whose
/// rules are forbids declared elsewhere and whose unit holds the exhaustive
/// set alone; and a container that holds one layer alone, which makes no
/// rule.
fn faults(record: &Record, migrated: &Migrated<'_>) -> Vec<Fault> {
    let written: BTreeSet<&str> = migrated
        .values()
        .flat_map(|ids| ids.iter().map(String::as_str))
        .collect();
    let declared: BTreeSet<(&str, u64)> = record
        .rules
        .items()
        .iter()
        .filter(|rule| written.contains(rule.id.as_str()))
        .filter_map(|rule| rule.declared.as_ref().map(spot))
        .collect();
    let mut faults: Vec<Fault> = record
        .declarations
        .iter()
        .filter(|finding| {
            finding.says != NOT_EXHAUSTIVE || !declared.contains(&spot(&finding.declared))
        })
        .map(|finding| Fault::Declared {
            commit: record.commit.clone(),
            code: finding.code.clone(),
            says: finding.says.clone(),
            name: finding.name.clone(),
        })
        .collect();
    if record.refuses && !record.declarations.iter().any(|finding| finding.refuses) {
        faults.push(Fault::Refuses {
            commit: record.commit.clone(),
        });
    }
    faults
}

/// Folds `text`, a file of records of the rules that `translation`'s migrations wrote, into each contract's answers by the migration's provenance, each name read under `roots`, and holds them beside `oracle`'s, compat's answers.
///
/// Each line that holds something is one record, read by
/// [`Record::read`] whole, and folded into a record of each migrated
/// contract as one rule, whose answers are then read as a
/// file of records reads them ([`crate::records::read`]): so a contract's
/// breaches are compared at the oracle's grain, as section 8 of
/// `docs/spec/record.md` states, and a contract that compat's answer says is
/// about cycles by its verdict alone. The default rules and any rule that no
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
    let no_cycles = BTreeMap::new();
    let mut engine = Answers::new();
    let mut at_fault = Vec::new();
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
        at_fault.extend(faults(&record, &migrated));
        let cycles = oracle.cycles.get(&record.commit).unwrap_or(&no_cycles);
        let record = folded(&record, &migrated, cycles, &mut counts)
            .map_err(|why| Unread::at(number, why))?;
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
    let (oracle, unmigrated) = compared(oracle, translation, &mut counts);
    Ok(Folded {
        oracle,
        engine,
        counts,
        unmigrated,
        faults: at_fault,
    })
}
