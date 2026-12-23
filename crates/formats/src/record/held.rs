// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a record holds together, section 6 of `docs/spec/record.md`: a reader refuses a record that does not hold each statement, the first in their order.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    ACCEPT_MATCHES_NOTHING, BENEATH_THE_TOP, DeclarationFinding, EXCEPTION_MATCHES_NOTHING,
    Finding, MATCHES_NOTHING, Mode, NOT_A_UNIT, NOT_EXHAUSTIVE, OUTSIDE, OVER_LIMIT, Place, Record,
    RecordError, Related, RuleRecord, SAME_NAME, Shown, Split, State, UNIMPORTABLE, UNITS_NEST,
    Verdict,
};

/// Returns the refusal of statement `statement` at `name`.
fn unheld(statement: &'static str, name: &str) -> RecordError {
    RecordError::Unheld {
        statement,
        name: name.to_owned(),
    }
}

/// Returns every finding that `record` names: those of `findings`, then those of `owed`.
fn named(record: &Record) -> impl Iterator<Item = &Finding> {
    let owed = record.owed.iter().flat_map(Shown::items);
    record.findings.items().iter().chain(owed)
}

/// Returns whether `rule`'s verdict fits its breaches (6.3): the findings that `record` names of it; where `findings` or `owed` names fewer than it counts, the rule's counts too; and where it has no counts then, any verdict that those findings do not refute.
fn fits(record: &Record, rule: &RuleRecord) -> bool {
    let found = |verdict: Verdict| {
        named(record).any(|finding| finding.code == rule.id && finding.verdict == verdict)
    };
    let counted = |pick: fn(Split) -> u64| {
        rule.counts
            .is_some_and(|counts| pick(counts.new) > 0 || pick(counts.owed) > 0)
    };
    let cut = record.findings.truncated() || record.owed.as_ref().is_some_and(Shown::truncated);
    let unnamed = |pick: fn(Split) -> u64| cut && (rule.counts.is_none() || counted(pick));
    let certain = found(Verdict::Broken);
    let possible = found(Verdict::PossiblyBroken);
    match rule.verdict {
        Verdict::Kept | Verdict::NotJudged => !certain && !possible && !counted(Split::total),
        Verdict::Broken => certain || unnamed(|split| split.certain),
        Verdict::PossiblyBroken => {
            let surely = certain || counted(|split| split.certain);
            !surely && (possible || unnamed(|split| split.possible))
        }
    }
}

/// Returns the split of `findings`, certain and possible.
fn tally<'f>(findings: impl Iterator<Item = &'f Finding>) -> Split {
    let mut split = Split::default();
    for finding in findings {
        match finding.verdict {
            Verdict::Broken => split.certain += 1,
            Verdict::PossiblyBroken | Verdict::Kept | Verdict::NotJudged => split.possible += 1,
        }
    }
    split
}

/// Returns the split of `findings` that are of `code` and in one of `states`, certain and possible.
fn split_of<'f>(
    findings: impl Iterator<Item = &'f Finding>,
    code: &str,
    states: &[State],
) -> Split {
    tally(findings.filter(|finding| finding.code == code && states.contains(&finding.state)))
}

/// Returns whether a rule's breaches of one standing, `counted`, fit those that the part `shown` names of it, `named`: as many of each certainty where the part names every one, and no fewer where it does not (6.7).
fn counts_fit<T>(named: Split, counted: Split, shown: &Shown<T>) -> bool {
    if shown.truncated() {
        named.certain <= counted.certain && named.possible <= counted.possible
    } else {
        named == counted
    }
}

/// Returns whether the rules' counts add up to what `record` names and counts (6.7): each rule's new and owed breaches fit those that `findings` and `owed` name of it, and the totals of `findings`, `owed` and `paid` are the rules' new, owed and paid breaches together, or more where `rules` names fewer rules than there are.
fn adds_up(record: &Record) -> Result<(), RecordError> {
    let (Some(owed), Some(paid)) = (&record.owed, &record.paid) else {
        return Ok(());
    };
    let mut all = [0_u64; 3];
    for rule in record.rules.items() {
        let Some(counts) = rule.counts else {
            continue;
        };
        let new = split_of(record.findings.items().iter(), &rule.id, &[State::New]);
        let held = split_of(
            owed.items().iter(),
            &rule.id,
            &[State::Owed, State::Accepted],
        );
        if !counts_fit(new, counts.new, &record.findings) || !counts_fit(held, counts.owed, owed) {
            return Err(unheld("6.7", &rule.id));
        }
        let taken = split_of(owed.items().iter(), &rule.id, &[State::Accepted]);
        let accepted = rule.accepted.unwrap_or_default();
        let within =
            accepted.certain <= counts.owed.certain && accepted.possible <= counts.owed.possible;
        if !counts_fit(taken, accepted, owed) || !within {
            return Err(unheld("6.10", &rule.id));
        }
        for (all, counted) in all.iter_mut().zip([counts.new, counts.owed, counts.paid]) {
            *all = all.saturating_add(counted.total());
        }
    }
    let totals = [
        ("findings", record.findings.total()),
        ("owed", owed.total()),
        ("paid", paid.total()),
    ];
    let more = record.rules.truncated();
    for ((part, total), all) in totals.into_iter().zip(all) {
        if total != all && !(more && total > all) {
            return Err(unheld("6.7", part));
        }
    }
    Ok(())
}

/// Returns whether `record`'s count of the owed breaches that no accept takes on holds with what it names and counts (6.11): it stands with a base alone; of each certainty, it is the named rules' owed breaches less their accepted ones, together, where `rules` names every rule, and no fewer where it does not; it is the findings of `owed` whose state is `owed`, where `owed` names every one, and no fewer where it does not; and it is no more than `owed` counts.
fn unaccepted_adds_up(record: &Record) -> Result<(), RecordError> {
    let Some(unaccepted) = record.unaccepted else {
        return Ok(());
    };
    let (Some(_), Some(owed)) = (&record.base, &record.owed) else {
        return Err(unheld("6.11", "unaccepted"));
    };
    let mut ruled = Split::default();
    for rule in record.rules.items() {
        let (Some(counts), accepted) = (rule.counts, rule.accepted.unwrap_or_default()) else {
            continue;
        };
        let less = |owed: u64, accepted: u64| owed.saturating_sub(accepted);
        ruled.certain = ruled
            .certain
            .saturating_add(less(counts.owed.certain, accepted.certain));
        ruled.possible = ruled
            .possible
            .saturating_add(less(counts.owed.possible, accepted.possible));
    }
    let named = tally(
        owed.items()
            .iter()
            .filter(|finding| finding.state == State::Owed),
    );
    let fits = |least: Split, whole: bool| {
        if whole {
            unaccepted == least
        } else {
            unaccepted.certain >= least.certain && unaccepted.possible >= least.possible
        }
    };
    let within = unaccepted.total() <= owed.total();
    if !fits(ruled, !record.rules.truncated()) || !fits(named, !owed.truncated()) || !within {
        return Err(unheld("6.11", "unaccepted"));
    }
    Ok(())
}

/// Returns whether each finding that `record` names is of a rule's record, with that rule's mode (6.2), or the refusal at the first that is not: a finding of `owed` whose rule `rules` does not name is excused where `rules` names fewer than it counts, whatever its state, `owed` or `accepted`.
fn of_rules_named(record: &Record) -> Result<(), RecordError> {
    let rules = record.rules.items();
    let cut = record.rules.truncated();
    let found = record
        .findings
        .items()
        .iter()
        .map(|finding| (finding, false));
    let owed = record.owed.iter().flat_map(Shown::items);
    for (finding, excused) in found.chain(owed.map(|finding| (finding, cut))) {
        let rule = rules.iter().find(|rule| rule.id == finding.code);
        if rule.map_or(!excused, |rule| rule.mode != finding.mode) {
            return Err(unheld("6.2", &finding.code));
        }
    }
    Ok(())
}

/// Returns whether `record` holds each statement of section 6 of the page, or the refusal of the first that it does not, at the first name that shows it.
pub(super) fn held(record: &Record) -> Result<(), RecordError> {
    let mut ids = BTreeSet::new();
    let rules = record.rules.items();
    if let Some(twice) = rules.iter().find(|rule| !ids.insert(rule.id.as_str())) {
        return Err(unheld("6.1", &twice.id));
    }
    of_rules_named(record)?;
    if let Some(rule) = rules.iter().find(|rule| !fits(record, rule)) {
        return Err(unheld("6.3", &rule.id));
    }
    let mut breaches = BTreeSet::new();
    if let Some(twice) =
        named(record).find(|finding| !breaches.insert((&finding.code, &finding.fingerprint)))
    {
        return Err(unheld("6.4", &twice.code));
    }
    let based = record.base.is_some();
    if let Some(owed) = record
        .findings
        .items()
        .iter()
        .find(|finding| matches!(finding.state, State::Owed | State::Accepted))
    {
        return Err(unheld("6.5", &owed.code));
    }
    let parts = [record.owed.is_some(), record.paid.is_some()];
    let counted = rules.iter().find(|rule| rule.counts.is_some() != based);
    if parts != [based, based] || counted.is_some() {
        let name = counted.map_or("base", |rule| rule.id.as_str());
        return Err(unheld("6.5", name));
    }
    let debt = |state: State| matches!(state, State::Owed | State::Accepted);
    if let Some(owed) = record
        .owed
        .iter()
        .flat_map(Shown::items)
        .find(|finding| !debt(finding.state) || finding.cause.is_some())
    {
        return Err(unheld("6.5", &owed.code));
    }
    if let Some(finding) =
        named(record).find(|finding| (finding.state == State::Accepted) != finding.accept.is_some())
    {
        return Err(unheld("6.10", &finding.code));
    }
    if let Some(rule) = rules
        .iter()
        .find(|rule| rule.accepted.is_some() && rule.counts.is_none())
    {
        return Err(unheld("6.10", &rule.id));
    }
    for finding in record.findings.items() {
        let places = finding.cause.as_deref().unwrap_or_default();
        let rising = places.windows(2).all(|pair| pair.first() < pair.last());
        let within = places
            .iter()
            .all(|place| usize::try_from(*place).is_ok_and(|place| place < finding.chain.len()));
        let given = finding.cause.is_some();
        if given != (based && finding.state == State::New) || !rising || !within {
            return Err(unheld("6.6", &finding.code));
        }
    }
    adds_up(record)?;
    if let Some(rule) = rules
        .iter()
        .find(|rule| rule.refused.is_some() && rule.verdict != Verdict::NotJudged)
    {
        return Err(unheld("6.8", &rule.id));
    }
    declared_once(record)?;
    unaccepted_adds_up(record)?;
    changes_hold(record)
}

/// Holds 6.12: `rule_changes` stands only in a record with a `base`, and,
/// where it is `unread`, counts no rule change.
fn changes_hold(record: &Record) -> Result<(), RecordError> {
    match &record.rule_changes {
        Some(_) if record.base.is_none() => Err(unheld("6.12", "rule_changes")),
        Some(changes) if changes.unread && changes.changes.total() > 0 => {
            Err(unheld("6.12", "rule_changes.unread"))
        }
        Some(_) | None => Ok(()),
    }
}

/// Returns whether `found`, a finding of the declarations, stands where its
/// rule, declared at `declared`, lets it: where the rule is, as a finding
/// of the rule itself does, `outside` among them; of an exception or an
/// accept, where it is written, in the configuration's file or in a file
/// that `listed`, the record's `declarations.files`, says; or, of a word
/// that tells of an entry, `unused` or `overridden`, or one that this
/// reader does not know, in the rule's file at its line or below it, at the
/// line of the entry, or in a file that `listed` says (6.9).
fn holds_its_place(
    declared: Option<&Place>,
    found: &DeclarationFinding,
    (root, listed): (Option<&str>, &impl Fn(&str) -> bool),
) -> bool {
    let place = &found.declared;
    let aside = [
        EXCEPTION_MATCHES_NOTHING,
        OVER_LIMIT,
        ACCEPT_MATCHES_NOTHING,
    ];
    if aside.contains(&found.says.as_str()) {
        return root == Some(place.file.as_str()) || listed(&place.file);
    }
    let known = [
        MATCHES_NOTHING,
        UNIMPORTABLE,
        NOT_EXHAUSTIVE,
        SAME_NAME,
        UNITS_NEST,
        OUTSIDE,
        NOT_A_UNIT,
        BENEATH_THE_TOP,
    ];
    let of_an_entry = !known.contains(&found.says.as_str());
    declared.is_some_and(|declared| {
        declared == place
            || (of_an_entry
                && ((declared.file == place.file && declared.line <= place.line)
                    || listed(&place.file)))
    })
}

/// Refuses `record` where a rule that refuses possible breaches is not held, or where a finding, or a finding of the declarations, is declared elsewhere than the rule of its code, which `rules` names unless it names fewer than it counts; a finding of the declarations whose code is a match from the top, `//` and its path, which no rule's id can be, is about a `[[units]]` and no rule; and where a place that a finding of the declarations relates stands in a file that is neither the configuration's nor one of `declarations.files` (6.9).
fn declared_once(record: &Record) -> Result<(), RecordError> {
    let rules = record.rules.items();
    if let Some(rule) = rules
        .iter()
        .find(|rule| rule.holds_possible && rule.mode != Mode::Hold)
    {
        return Err(unheld("6.9", &rule.id));
    }
    let places: BTreeMap<&str, Option<&Place>> = rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.declared.as_ref()))
        .collect();
    let cut = record.rules.truncated();
    let of_findings = named(record).map(|found| (found.code.as_str(), found.declared.as_ref()));
    let unheld_finding = of_findings
        .into_iter()
        .find(|(code, place)| places.get(code).map_or(!cut, |declared| declared != place));
    let local = |file: &str| record.local_files.iter().any(|local| local.file == file);
    let root = record.configuration.as_ref().map(|root| root.file.as_str());
    let unheld_declaration = record
        .declarations
        .iter()
        .filter(|found| !found.code.starts_with("//"))
        .find(|found| {
            let declared = places.get(found.code.as_str());
            declared.map_or(!cut, |declared| {
                !holds_its_place(*declared, found, (root, &local))
            })
        })
        .map(|found| (found.code.as_str(), Some(&found.declared)));
    let unheld_related = record.declarations.iter().find_map(|found| {
        let elsewhere = |related: &&Related| {
            let file = related.declared.file.as_str();
            root != Some(file) && !local(file)
        };
        found
            .related
            .iter()
            .find(elsewhere)
            .map(|related| (related.code.as_str(), Some(&related.declared)))
    });
    match unheld_finding.or(unheld_declaration).or(unheld_related) {
        Some((code, _)) => Err(unheld("6.9", code)),
        None => Ok(()),
    }
}
