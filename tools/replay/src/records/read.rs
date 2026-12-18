// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a file of records: one record on each line, each read by the reader of the published format.

use std::collections::{BTreeMap, BTreeSet};

use formats::{Finding, Record};

use super::{Roots, is_file, module};
use crate::answers::{lines, within};
use crate::{Answer, Answers, Commit, Judged, Proof, Unread};

/// How a finding names its member.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    /// By a file's path, one that ends `.py` or `.pyi`: the member is that file.
    File,
    /// By a unit's name, or a dotted name: the member may hold several files.
    Unit,
}

/// A finding as a comparison reads it: the names of its fingerprint and the two files of each hop of its chain, each as the module that it names.
struct Named {
    /// The names of the fingerprint, each as its module.
    names: Vec<String>,
    /// Each hop of the chain: the module of the file that it goes from, then the module of the file that it goes to.
    hops: Vec<[String; 2]>,
}

/// A name that is not read as one module, with why.
pub(crate) type Unnamed<'r> = (&'r str, &'static str);

/// Returns `finding` with each name of its fingerprint and of its hops read as its module under `roots`, or the first of those names that names none, with why.
fn named<'r>(finding: &'r Finding, roots: &Roots) -> Result<Named, Unnamed<'r>> {
    let read = |name: &'r String| module(name, roots).map_err(|why| (name.as_str(), why));
    let names = finding.fingerprint.iter().map(read);
    let names = names.collect::<Result<Vec<String>, Unnamed<'r>>>()?;
    let hops = finding
        .chain
        .iter()
        .map(|hop| Ok([read(&hop.file)?, read(&hop.imports)?]));
    let hops = hops.collect::<Result<Vec<[String; 2]>, Unnamed<'r>>>()?;
    Ok(Named { names, hops })
}

/// Returns the proof that `hops`, a finding's chain, is of the breach `names`, whose member is named as `member` says, or none for a finding with no hop.
///
/// A chain is valid, as 8.15 of `docs/spec/record.md` states, when each
/// hop's `imports` is the next hop's `file`, its first hop's `file` is the
/// finding's first name, or a file beneath it where that name is a unit's,
/// and its last hop's `imports` is the finding's second name, each read as
/// its module. A valid chain of one hop is a direct import, a longer one a
/// chain by its length, and one that is not valid is broken.
fn proof(names: &[String], member: Member, hops: &[[String; 2]]) -> Option<Proof> {
    let ([from, _], [_, to]) = (hops.first()?, hops.last()?);
    let joins = hops
        .iter()
        .zip(hops.iter().skip(1))
        .all(|([_, imported], [next, _])| imported == next);
    let starts = |name: &String| match member {
        Member::File => name == from,
        Member::Unit => within(from, name),
    };
    let runs = matches!(names, [name, reached] if starts(name) && reached == to);
    Some(if !joins || !runs {
        Proof::Broken
    } else if hops.len() == 1 {
        Proof::Direct(vec![from.clone(), to.clone()])
    } else {
        Proof::Chain(hops.len())
    })
}

/// Returns the answers that `record` gives at its commit: each rule's verdict, with the fingerprint of each finding of it, each name read as its module under `roots`, and the proof that each finding's chain is; findings that name one pair of modules are one breach, whose proofs are theirs together.
///
/// # Errors
///
/// The first name of the record, of a finding's fingerprint or of a hop's
/// two files, that is not read as one module, with why.
pub(crate) fn answered<'r>(record: &'r Record, roots: &Roots) -> Result<Commit, Unnamed<'r>> {
    let findings = record.findings.items().iter();
    let read = findings.map(|finding| named(finding, roots));
    let read = read.collect::<Result<Vec<Named>, Unnamed<'r>>>()?;
    let mut rules = BTreeMap::new();
    for rule in record.rules.items() {
        let (mut breaches, mut units) = (BTreeSet::new(), BTreeSet::new());
        let mut proofs: BTreeMap<Vec<String>, BTreeSet<Proof>> = BTreeMap::new();
        let of_rule = record.findings.items().iter().zip(&read);
        for (finding, Named { names, hops }) in
            of_rule.filter(|(finding, _)| finding.code == rule.id)
        {
            let member = match finding.fingerprint.first() {
                Some(name) if !is_file(name) => Member::Unit,
                Some(_) | None => Member::File,
            };
            if let Some(proof) = proof(names, member, hops) {
                proofs.entry(names.clone()).or_default().insert(proof);
            }
            if member == Member::Unit {
                units.insert(names.clone());
            }
            breaches.insert(names.clone());
        }
        let judged = Judged {
            verdict: rule.verdict,
            breaches,
            proofs,
            units,
            acyclic: false,
        };
        rules.insert(rule.id.clone(), Answer::Judged(judged));
    }
    Ok(Commit::Answered(rules))
}

/// Returns why `record` cannot be compared, where it names fewer breaches or rules than it counts (8.23 of `docs/spec/record.md`); none where it names them all.
pub(crate) fn cut(record: &Record) -> Option<&'static str> {
    if record.findings.truncated() {
        Some("The record counts breaches that it does not name, so it cannot be compared.")
    } else if record.rules.truncated() {
        Some("The record counts rules that it does not name, so it cannot be compared.")
    } else {
        None
    }
}

/// Reads `text`, a file of records, into the answers of each commit, each name read under `roots`, the codebase's roots.
///
/// Each line that holds something is one record, read by
/// [`Record::read`], which refuses a record of another version or one
/// that does not hold together; a line that holds nothing is no record.
/// Each name of a fingerprint is read as the module that it names
/// ([`module`]), so that two findings that name one pair of modules, as a
/// file and its stub do, are one breach. A finding's chain is read as the
/// proof that it is: a direct import, a chain by its length, or hops that
/// are no chain between the finding's two names. A finding whose first
/// name is no file's path names its member by a unit's name.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not a record of version 1,
/// that names fewer breaches or rules than it counts, that holds a name
/// which is not read as one module, or that is a second record of a
/// commit.
pub fn read(text: &str, roots: &Roots) -> Result<Answers, Unread> {
    let mut answers = Answers::new();
    for (number, line) in lines(text) {
        let record =
            Record::read(line).map_err(|refused| Unread::at(number, refused.to_string()))?;
        if let Some(why) = cut(&record) {
            return Err(Unread::at(number, why.to_owned()));
        }
        let commit = answered(&record, roots).map_err(|(name, why)| {
            Unread::at(
                number,
                format!("The record names `{name}`, which is not read as a module: {why}."),
            )
        })?;
        if answers.insert(record.commit.clone(), commit).is_some() {
            return Err(Unread::at(
                number,
                format!("The commit `{}` has a second record.", record.commit),
            ));
        }
    }
    Ok(answers)
}
