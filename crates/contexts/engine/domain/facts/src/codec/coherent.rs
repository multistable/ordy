// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether facts hold together, as no type of theirs can say: the one check
//! that the writer and the reader share, so that the writer refuses exactly
//! what the reader would.

use crate::file::{Anchor, Clause, Enclosure, Facts, Guard, ParseStatus, Values, Within};

/// What is said of facts of a file whose text was not read that say
/// something.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What is said of facts that name an enclosure that they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import, a string, a chain, a fixture, a request, a folded string, a call or an enclosure stands in an enclosure that the facts do not hold before it, or a fixture's body is none of them";

/// What is said of a folded string that names an import that the facts do
/// not hold, or whose known strings are not each once, in order.
const MISREAD: &str = "a folded string or a call starts with an import that the facts do not hold, or its known strings are not each once and in order";

/// What is said of calls that end on a line before the one that they start
/// on, or that are not in the order of where they start.
const NO_CALL: &str = "a call ends on a line before the one that it starts on, or the calls are not in the order of where they start";

/// What is said of a clause that catches which is not a `try` clause that
/// the facts hold, or of clauses that are not each once and in order.
const NO_CLAUSE: &str = "a clause said to catch an import's failure is not a `try` clause that the facts hold, or the clauses are not each once and in order";

/// What is said of a main guard that is no branch of an `if` at the
/// module's top level that the facts hold, of a named guard that is no branch
/// of any, or of either that are not each once and in order.
const NO_MAIN: &str = "a main guard is not a branch of an `if` at the module's top level that the facts hold, a named guard is not one at any depth, or either are not each once and in order";

/// What is said of a pragma given a place in an enclosure that the facts do
/// not hold, or of places that are not one for each pragma.
const NO_PLACE: &str = "a pragma stands in an enclosure that the facts do not hold, or the places of pragmas are not one for each pragma";

/// Returns what `facts` say that cannot be, and nothing where they hold
/// together: a file whose text was not read says nothing; whatever stands
/// in an enclosure names one that the facts hold, an enclosure one before
/// itself, as a fixture's body is one that they hold; and a folded string
/// names an import that they hold, and lists its known strings each once,
/// in order, as a call does; each clause that catches is a `try` clause
/// that they hold, each once and in order; each main guard is a branch of
/// an `if` at the module's top level that they hold, and each named guard
/// of any, each once and in order; each pragma has one place, in an enclosure that they hold; and
/// each call ends on its first line or after it, in the order of where the
/// calls start.
pub(super) fn incoherent(facts: &Facts) -> Option<&'static str> {
    let read_nothing = match facts.header.parse {
        ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. } => true,
        ParseStatus::Valid | ParseStatus::Invalid(_) => false,
    };
    if read_nothing && says_anything(facts) {
        return Some(SAYS_NOTHING);
    }
    let held = |index: Option<u32>, below: usize| {
        index.is_none_or(|index| usize::try_from(index).is_ok_and(|index| index < below))
    };
    let enclosures = facts
        .enclosures
        .iter()
        .enumerate()
        .all(|(at, enclosure)| held(enclosure.inside, at));
    let all = facts.enclosures.len();
    let definitions = facts.definitions.iter().all(|each| held(each.within, all));
    let imports = facts.imports.iter().all(|each| held(each.within, all));
    let strings = facts.strings.iter().all(|each| held(each.within, all));
    let chains = facts.chains.iter().all(|each| held(each.within, all));
    let fixtures = facts
        .fixtures
        .iter()
        .all(|each| held(each.within, all) && held(Some(each.body), all));
    let requests = facts.requests.iter().all(|each| held(each.within, all));
    let folded = facts.folded.iter().all(|each| held(each.within, all));
    let calls = facts.calls.iter().all(|each| held(each.within, all));
    let stands = enclosures
        && definitions
        && imports
        && strings
        && chains
        && fixtures
        && requests
        && folded
        && calls;
    if !stands {
        return Some(STANDS_NOWHERE);
    }
    let imported = facts.imports.len();
    let read = facts
        .folded
        .iter()
        .map(|each| (each.start, &each.value))
        .chain(facts.calls.iter().map(|each| (each.start, &each.value)))
        .all(|(start, value)| reads(start, value, imported));
    if !read {
        return Some(MISREAD);
    }
    if !clauses_hold(facts) {
        return Some(NO_CLAUSE);
    }
    if !guards_hold(facts) {
        return Some(NO_MAIN);
    }
    if !places_hold(facts) {
        return Some(NO_PLACE);
    }
    (!calls_hold(facts)).then_some(NO_CALL)
}

/// Returns whether each main guard of `facts` is a branch of an `if` at the
/// module's top level that they hold, and each named guard of any, each once and in order.
fn guards_hold(facts: &Facts) -> bool {
    let branches = |guards: &[u32], stands: fn(&Enclosure) -> bool| {
        guards.is_sorted_by(|one, next| one < next)
            && guards.iter().all(|guard| {
                let held = usize::try_from(*guard).ok();
                let held = held.and_then(|index| facts.enclosures.get(index));
                held.is_some_and(|held| held.within == Within::Guard(Guard::If) && stands(held))
            })
    };
    branches(&facts.main_guards, |held| held.inside.is_none())
        && branches(&facts.named_guards, |_| true)
}

/// Returns whether each pragma of `facts` has one place, in an enclosure
/// that they hold.
fn places_hold(facts: &Facts) -> bool {
    let all = facts.enclosures.len();
    let held = |within: Option<u32>| {
        within.is_none_or(|index| usize::try_from(index).is_ok_and(|index| index < all))
    };
    facts.pragmas_within.len() == facts.pragmas.len()
        && facts.pragmas_within.iter().all(|within| held(*within))
}

/// Returns whether a folded string's or a call's value, after `start`,
/// names an import among the first `imports`, if it names one, and lists
/// its known strings each once, in order.
fn reads(start: Option<Anchor>, value: &Values, imports: usize) -> bool {
    let named = match start {
        Some(Anchor::Imported(index)) => usize::try_from(index).is_ok_and(|index| index < imports),
        Some(Anchor::Module | Anchor::Package) | None => true,
    };
    let ordered = match value {
        Values::Known(strings) => strings.is_sorted_by(|one, next| one < next),
        Values::Open { .. } => true,
    };
    named && ordered
}

/// Returns whether `facts` say anything beyond their header's parse
/// status: whether they hold an enclosure, a definition, an import, a name
/// list, a cap, a string, a chain, a fixture, a request, a pragma, a
/// folded string, a clause that catches, a main guard or a call, or
/// install names, or hold a named guard.
fn says_anything(facts: &Facts) -> bool {
    !(facts.enclosures.is_empty()
        && facts.definitions.is_empty()
        && facts.imports.is_empty()
        && facts.lazy_modules.is_empty()
        && facts.all.is_empty()
        && facts.header.caps.is_empty()
        && facts.strings.is_empty()
        && facts.chains.is_empty()
        && facts.fixtures.is_empty()
        && facts.requests.is_empty()
        && facts.pytest_plugins.is_empty()
        && facts.pragmas.is_empty()
        && facts.folded.is_empty()
        && facts.catching.is_empty()
        && !facts.installs
        && facts.main_guards.is_empty()
        && facts.calls.is_empty()
        && facts.pragmas_within.is_empty()
        && facts.named_guards.is_empty())
}

/// Returns whether each clause that `facts` say catches is a `try` clause
/// that they hold, each once and in order.
fn clauses_hold(facts: &Facts) -> bool {
    let clauses = facts.catching.iter().all(|catching| {
        let held = usize::try_from(catching.clause)
            .ok()
            .and_then(|index| facts.enclosures.get(index));
        held.is_some_and(|enclosure| {
            matches!(
                enclosure.within,
                Within::Guard(Guard::Try(Clause::Try { .. }))
            )
        })
    });
    let ordered = facts
        .catching
        .is_sorted_by(|one, next| one.clause < next.clause);
    clauses && ordered
}

/// Returns whether each call of `facts` ends on its first line or after
/// it, the calls in the order of where they start.
fn calls_hold(facts: &Facts) -> bool {
    let ends = facts.calls.iter().all(|call| call.last >= call.place.line);
    let ordered = facts
        .calls
        .is_sorted_by(|one, next| one.place <= next.place);
    ends && ordered
}
