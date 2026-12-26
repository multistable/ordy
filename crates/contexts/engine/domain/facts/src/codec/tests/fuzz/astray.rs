// SPDX-License-Identifier: MIT OR Apache-2.0
//! What drawn facts say that cannot be, by the tests' own reading, which
//! calls nothing of the codec: the census names each of these that it
//! sees, and the fuzz asks it of each facts that it draws.

use super::super::catching::catches_astray;
use super::super::guarded::guards_astray;
use super::super::placed::places_astray;
use super::super::silenced::says_something;
use crate::{Anchor, Facts, ParseStatus, Values};

/// Returns whether a definition, an import, a string, a chain, a fixture, a
/// request, a folded string, a call or an enclosure of `facts` names an enclosure
/// that the facts do not hold before it, or a fixture's body is none of
/// them.
pub(super) fn stands_nowhere(facts: &Facts) -> bool {
    let past = |within: Option<u32>, below: usize| {
        within.is_some_and(|index| usize::try_from(index).map_or(true, |index| index >= below))
    };
    let all = facts.enclosures.len();
    facts
        .enclosures
        .iter()
        .enumerate()
        .any(|(at, enclosure)| past(enclosure.inside, at))
        || facts.definitions.iter().any(|each| past(each.within, all))
        || facts.imports.iter().any(|each| past(each.within, all))
        || facts.strings.iter().any(|each| past(each.within, all))
        || facts.chains.iter().any(|each| past(each.within, all))
        || facts.requests.iter().any(|each| past(each.within, all))
        || facts.folded.iter().any(|each| past(each.within, all))
        || facts.calls.iter().any(|each| past(each.within, all))
        || facts
            .fixtures
            .iter()
            .any(|each| past(each.within, all) || past(Some(each.body), all))
}

/// Returns whether a folded string or a call of `facts` starts with an
/// import past those that the facts hold.
pub(super) fn anchored_past(facts: &Facts) -> bool {
    let imports = facts.imports.len();
    let past = |start: Option<Anchor>| match start {
        Some(Anchor::Imported(index)) => {
            usize::try_from(index).map_or(true, |index| index >= imports)
        }
        Some(Anchor::Module | Anchor::Package) | None => false,
    };
    facts.folded.iter().any(|each| past(each.start))
        || facts.calls.iter().any(|each| past(each.start))
}

/// Returns whether a folded string or a call of `facts` lists its known
/// strings out of order, or one twice.
pub(super) fn out_of_order(facts: &Facts) -> bool {
    let unordered = |value: &Values| match value {
        Values::Known(strings) => strings.windows(2).any(|pair| pair[0] >= pair[1]),
        Values::Open { .. } => false,
    };
    facts.folded.iter().any(|each| unordered(&each.value))
        || facts.calls.iter().any(|each| unordered(&each.value))
}

/// Returns whether a call of `facts` ends on a line before its first, or
/// the calls are out of the order of where they start.
pub(super) fn calls_astray(facts: &Facts) -> bool {
    let backwards = facts.calls.iter().any(|each| each.last < each.place.line);
    let disordered = facts
        .calls
        .windows(2)
        .any(|pair| pair[0].place > pair[1].place);
    backwards || disordered
}

/// Returns whether `facts` say what cannot be, which the writer and the
/// reader refuse: those of a file whose text was not read that say
/// something, those that name an enclosure that they do not hold, those
/// whose folded string names an import that they do not hold or lists its
/// known strings out of order, those that say a clause catches that is
/// no `try` clause that they hold, those whose main guard is no branch
/// of a top-level `if` that they hold, or whose named guard is none of any, those whose call ends before it
/// starts or whose calls are out of order, and those that give a pragma a
/// place in an enclosure that they do not hold, or more places than
/// pragmas. The tests' own reading, which calls nothing of the codec.
pub(super) fn says_what_cannot_be(facts: &Facts) -> bool {
    let not_read = matches!(
        facts.header.parse,
        ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. }
    );
    (not_read && says_something(facts))
        || stands_nowhere(facts)
        || anchored_past(facts)
        || out_of_order(facts)
        || catches_astray(facts)
        || guards_astray(facts)
        || calls_astray(facts)
        || places_astray(facts)
}
