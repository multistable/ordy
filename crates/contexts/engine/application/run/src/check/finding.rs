// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach of a check built as a finding: where the author acts, its chain with its cause, the rule's own words, the accept that takes it on, and the ignored path of a possible missing name (section 4 of `docs/spec/record.md`).

use std::num::NonZeroU32;

use graph::{Certainty, Graph, Head, Hop as Hopped};
use rules::{Built, Changes, Declaration, Handle, State};

use super::answer::{Accepting, Finding, IgnoredPath};
use super::aside::SetAside;
use super::message::{imports, message, straight};
use crate::build::IgnoredAt;
use crate::question::{Hop, Sure, hop, word};

/// Returns how surely a breach of `certainty` holds.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns where the author acts on `built`, whose finding on `head` is
/// `finding`: at the import that it is named for; for a new breach named
/// for none, at the first hop of its cause that keeps a line, or else its
/// cause's first; where it has no cause, at its chain's first; and where
/// its chain has no hop, at the finding's own span, the member's file of
/// the second set (4.2 of `docs/spec/record.md`, 1.5 of
/// `docs/spec/rules.md`).
fn span(
    head: &Graph<'_, Head>,
    built: &Built,
    finding: &rules::Finding<'_, Head>,
) -> (String, Option<u32>) {
    let lined = |each: &&Hopped<Head>| hop(head, each).line.is_some();
    let first = built
        .import
        .as_ref()
        .or_else(|| built.cause.iter().find(lined))
        .or_else(|| built.cause.first())
        .or_else(|| finding.chain.first());
    first.map_or_else(
        || {
            let file = head.path(finding.span.file).unwrap_or_default();
            (file.to_owned(), finding.span.line.map(NonZeroU32::get))
        },
        |first| {
            let first = hop(head, first);
            (first.file, first.line)
        },
    )
}

/// Returns the finding of `built`, a breach of `rule` on `head` in
/// `state`, its line saying so where a straight import alone or its rule by
/// imports makes it new; none where its chain starts at no file.
pub(super) fn found(
    head: &Graph<'_, Head>,
    rule: &Declaration,
    (built, state, accepted): (&Built, State, Option<&Accepting>),
) -> Option<Finding> {
    let finding = rules::finding(head, &built.breach)?;
    let cause = (state == State::New).then(|| {
        let hops = finding.chain.iter().enumerate();
        hops.filter(|(_, hop)| built.cause.contains(hop))
            .map(|(place, _)| place)
            .collect()
    });
    let span = span(head, built, &finding);
    let message = if built.straight {
        straight(rule, &built.breach.identity, &span.0)
    } else if built.imports {
        imports(rule, &built.breach.identity)
    } else {
        message(rule, (&built.breach.identity, &finding.passed), state)
    };
    Some(Finding {
        code: rule.rule.id.clone(),
        mode: rule.mode,
        place: rule.place.clone(),
        sure: sure(built.breach.certainty),
        new: state == State::New,
        message,
        span,
        chain: finding.chain.iter().map(|each| hop(head, each)).collect(),
        cause,
        why: rule.why.clone(),
        fix: rule.fix.clone(),
        fingerprint: finding.fingerprint.map(str::to_owned),
        ignored: None,
        accepted: accepted.cloned(),
    })
}

/// Returns `finding` with the path at which the file of its missing part
/// would stand and the rule that ignores it, where it is a possible breach
/// of a missing name whose missing import `ignored` holds (2.68 of
/// `docs/spec/graph.md`), and, where its rule is a default rule, with the
/// fix that the program says of such a breach; of a default rule, with the
/// fix said of a missing import whose stub `graph` leaves (2.90 there); as
/// it is otherwise.
pub(super) fn at_an_ignored_path(
    mut finding: Finding,
    (graph, ignored): (&Graph<'_, Head>, &[IgnoredAt]),
) -> Finding {
    let [hop] = finding.chain.as_slice() else {
        return finding;
    };
    let Some(name) = hop.imports.strip_prefix("missing:") else {
        return finding;
    };
    if finding.sure != Sure::Possible {
        return finding;
    }
    let held = ignored
        .iter()
        .find(|each| each.file == hop.file && each.name == name && word(each.loads) == hop.when);
    if let Some(each) = held {
        if finding.place.is_none() {
            finding.fix = Some(rules::AT_AN_IGNORED_PATH.to_owned());
        }
        finding.ignored = Some(IgnoredPath {
            path: each.at.clone(),
            file: each.by.file.clone(),
            line: each.by.line.get(),
        });
    } else if finding.place.is_none() && left(graph, hop, name) {
        finding.fix = Some(rules::A_STUB_LEFT.to_owned());
    }
    finding
}

/// Returns whether `hop`, into the missing name `name`, is written by a
/// missing import whose stub `head` leaves (2.90 of `docs/spec/graph.md`).
fn left(head: &Graph<'_, Head>, hop: &Hop, name: &str) -> bool {
    let missing = head
        .file(&hop.file)
        .into_iter()
        .flat_map(|file| head.missing_from(file));
    let mut written = missing.filter(|each| each.name == name && word(each.loads) == hop.when);
    written.any(|each| head.stub_left(each))
}

/// Returns the accept of the rule at `place` among those of `set` that
/// `changes` says takes on the breach of `handle`, where it is accepted:
/// the first whose ends name it and that may take it on, a standing one
/// only where the base owes it (16.6 of `docs/spec/rules.md`, 4 of
/// `docs/spec/record.md`).
pub(super) fn accepting<'s>(
    set: &'s SetAside,
    place: usize,
    (changes, handle): (&Changes<'_>, &Handle),
) -> Option<&'s Accepting> {
    set.accepts.get(place)?.get(changes.accept(handle)?)
}
