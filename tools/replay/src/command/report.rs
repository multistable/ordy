// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the comparer prints: a line for each difference and each explained extra, then the outcome; or why it gives none.

use crate::compare::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side};
use crate::compatible::{Counts, Cycles, Fault, Folded, Masks, NOT_EXHAUSTIVE, Unmigrated};
use crate::explained::Explanation;

/// Returns `fingerprint` as the report shows it: a JSON list of texts, or `as a whole` for none.
fn shown(fingerprint: Option<&Vec<String>>) -> String {
    fingerprint.map_or_else(
        || "as a whole".to_owned(),
        |names| serde_json::Value::from(names.clone()).to_string(),
    )
}

/// Returns where `given` explains: its rule and its fingerprint, or the rule as a whole, at its commit or at every commit.
fn named(given: &Explanation) -> String {
    let at = given
        .commit
        .as_ref()
        .map_or_else(String::new, |commit| format!(" at {commit}"));
    format!("{} {}{at}", given.rule, shown(given.fingerprint.as_ref()))
}

/// Returns what is said of `found` when it is a difference of two sides' commits, rules, breaches or verdicts, or an explanation, and none for a difference of the proofs of a rule's breaches.
fn of_sides(found: &Difference) -> Option<String> {
    Some(match found {
        Difference::MissingCommit { commit } => {
            format!("{commit}: the oracle answers the commit, and the records do not.")
        }
        Difference::MissingRule { commit, rule } => {
            format!("{commit} {rule}: the oracle judges the rule, and the records do not.")
        }
        Difference::ExtraRule { commit, rule } => {
            format!("{commit} {rule}: the records answer the rule, and the oracle does not.")
        }
        Difference::NotJudged {
            commit,
            rule,
            oracle,
            engine,
        } => format!(
            "{commit} {rule}: the oracle's verdict is `{}` and the records' `{}`, and one side judged the rule where the other did not.",
            oracle.name(),
            engine.name()
        ),
        Difference::Verdict {
            commit,
            rule,
            oracle,
            engine,
        } => format!(
            "{commit} {rule}: the oracle's verdict is `{}` and the records' `{}`, and no breach that the records add accounts for it.",
            oracle.name(),
            engine.name()
        ),
        Difference::Unused(given) => format!(
            "the explanation of {} covers nothing that the records find beyond the oracle.",
            named(given)
        ),
        Difference::Overreach(given) => format!(
            "the explanation of {} names where the records say less than the oracle, which no explanation covers.",
            named(given)
        ),
        Difference::MissingBreach {
            commit,
            rule,
            fingerprint,
        } => format!(
            "{commit} {rule}: the oracle finds the breach {}, and the records do not.",
            shown(Some(fingerprint))
        ),
        Difference::ExtraBreach {
            commit,
            rule,
            fingerprint,
        } => format!(
            "{commit} {rule}: the records find the breach {}, and the oracle does not.",
            shown(Some(fingerprint))
        ),
        Difference::MissingImport { .. }
        | Difference::BrokenChain { .. }
        | Difference::Length { .. }
        | Difference::ExtraImport { .. } => return None,
    })
}

/// Returns what is said of `found` when it is a difference of the proofs of a rule's breaches, after its commit and its rule, and none for any other difference.
fn of_proofs(found: &Difference) -> Option<String> {
    let (at, said) = match found {
        Difference::MissingImport {
            commit,
            rule,
            pair,
            import,
        } => (
            (commit, rule),
            format!(
                "the oracle proves the breach {} by the import {}, and no finding of the records has that one import as its chain.",
                shown(Some(pair)),
                shown(Some(import))
            ),
        ),
        Difference::BrokenChain {
            commit,
            rule,
            fingerprint,
        } => (
            (commit, rule),
            format!(
                "the chain of the records' finding {} is no chain between its two names, and proves nothing.",
                shown(Some(fingerprint))
            ),
        ),
        Difference::Length {
            commit,
            rule,
            pair,
            oracle,
            engine,
        } => {
            let found = engine.map_or_else(
                || "the findings of the records under it carry no valid chain".to_owned(),
                |hops| format!("the records' shortest holds {hops}"),
            );
            (
                (commit, rule),
                format!(
                    "the oracle's shortest proof of the breach {} holds {oracle} imports, and {found}.",
                    shown(Some(pair))
                ),
            )
        }
        Difference::ExtraImport {
            commit,
            rule,
            fingerprint,
            import,
        } => (
            (commit, rule),
            format!(
                "the records' finding {} is proved by the one import {}, which the oracle does not list.",
                shown(Some(fingerprint)),
                shown(Some(import))
            ),
        ),
        Difference::MissingCommit { .. }
        | Difference::MissingRule { .. }
        | Difference::ExtraRule { .. }
        | Difference::NotJudged { .. }
        | Difference::MissingBreach { .. }
        | Difference::ExtraBreach { .. }
        | Difference::Verdict { .. }
        | Difference::Unused(_)
        | Difference::Overreach(_) => return None,
    };
    Some(format!("{} {}: {said}", at.0, at.1))
}

/// Returns the line of one difference that no explanation covers.
fn difference(found: &Difference) -> String {
    let said = of_sides(found).or_else(|| of_proofs(found));
    format!("unexplained: {}", said.unwrap_or_default())
}

/// Returns the line of one extra that an explanation covers.
fn explained(extra: &Explained) -> String {
    format!(
        "explained: {} {} {}: {}",
        extra.commit,
        extra.rule,
        shown(extra.fingerprint.as_ref()),
        extra.reason
    )
}

/// Returns the lines that the comparer prints of `comparison`, on standard output: each difference, each explained extra, then the outcome with what was compared: the commits, the rules, the oracle's breaches and the records' findings.
#[must_use]
pub fn lines(comparison: &Comparison) -> Vec<String> {
    let mut lines = Vec::new();
    match &comparison.outcome {
        Outcome::Equal => {}
        Outcome::ExplainedSuperset { explained: extras } => {
            lines.extend(extras.iter().map(explained));
        }
        Outcome::Unexplained {
            differences,
            explained: extras,
        } => {
            lines.extend(differences.iter().map(difference));
            lines.extend(extras.iter().map(explained));
        }
    }
    lines.push(format!(
        "{}: {} commits and {} rules compared, {} breaches of the oracle against {} findings of the records; {} commits of the oracle and {} of the records stand in one side alone.",
        comparison.outcome.name(),
        comparison.commits,
        comparison.rules,
        comparison.breaches,
        comparison.findings,
        comparison.oracle_alone,
        comparison.engine_alone
    ));
    lines
}

/// Returns the lines that the comparer prints of `failure`, on standard error.
#[must_use]
pub fn failed(failure: &Failure) -> Vec<String> {
    match failure {
        Failure::NothingCompared => {
            vec!["error: the oracle judges no rule at a commit that both sides answer, so nothing is compared.".to_owned()]
        }
        Failure::ExplainedTwice { commit, given } => vec![format!(
            "error: the explanation of {} explains at {commit}, where the rule is acyclic, a pair that an explanation above explains in the other order: one breach explained twice.",
            named(given)
        )],
        Failure::Failed(each) => each
            .iter()
            .map(
                |Failed {
                     side,
                     commit,
                     rule,
                     said,
                 }| {
                    let side = match side {
                        Side::Oracle => "the oracle",
                        Side::Engine => "the records",
                    };
                    let on = rule
                        .as_ref()
                        .map_or_else(String::new, |rule| format!(" on {rule}"));
                    format!("error: {side} failed at {commit}{on}: {said}")
                },
            )
            .collect(),
    }
}

/// Returns the lines that say what a fold of the records, `fold`, counted: what it compared, what it left out of each side, and what it read otherwise than as it stands; then, for each contract that sets debt aside on either side, what each side sets aside, by the contract's id; then, for each contract about cycles of which a side names a pair, how many each names; then each contract left unmigrated, by commit, with the oracle's verdict; then each fault of the migration's output.
pub(super) fn folded(fold: &Folded) -> Vec<String> {
    let Counts {
        contracts,
        not_migrated,
        dropped,
        possible,
        accepted,
        design,
        not_exhaustive,
        masks,
        cycles,
    } = &fold.counts;
    let total = format!(
        "folded: {contracts} rules folded from the migration's; {not_migrated} left unmigrated, out of the oracle; {dropped} rules of the records in none, out of the records; {possible} possible breaches read as broken; {accepted} accepted and {design} design breaches read as ignored; {not_exhaustive} rules broken by a child that is no layer."
    );
    let each = masks
        .iter()
        .filter(|(_, masks)| **masks != Masks::default())
        .map(|(id, Masks { masked, accepted, ignored })| {
            format!(
                "masks of {id}: {masked} imports masked and {accepted} breaches accepted by the records; {ignored} imports left out by the oracle's ignored imports."
            )
        });
    let pairs = cycles
        .iter()
        .filter(|(_, pairs)| **pairs != Cycles::default())
        .map(|(id, Cycles { found, named })| {
            format!("cycles of {id}: {found} pairs found by the records and {named} named by the oracle; its verdict alone is compared.")
        });
    let left = fold.unmigrated.iter().map(|Unmigrated { commit, contract, verdict }| {
        format!("not migrated: {commit} {contract}: the oracle's verdict is `{verdict}`, and it is not compared.")
    });
    let faults = fold.faults.iter().map(|fault| match fault {
        Fault::Declared {
            commit,
            code,
            says,
            name,
        } => {
            let about = name.as_ref().map_or_default(|name| format!(" for `{name}`"));
            let why = if says == NOT_EXHAUSTIVE {
                "no rule that its unit declares is of a contract, so "
            } else {
                ""
            };
            format!("unexplained: {commit} {code}: the records' declarations find `{says}`{about}, and {why}the comparison does not account for it.")
        }
        Fault::Refuses { commit } => format!(
            "unexplained: {commit}: the record refuses the change, and no finding of its declarations says why."
        ),
    });
    std::iter::once(total)
        .chain(each)
        .chain(pairs)
        .chain(left)
        .chain(faults)
        .collect()
}
