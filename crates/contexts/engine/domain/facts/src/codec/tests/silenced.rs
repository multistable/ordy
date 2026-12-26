// SPDX-License-Identifier: MIT OR Apache-2.0
//! Facts of a file whose text was not read, which say nothing past their header: how the drawn facts tell them and make them so.

use crate::{Facts, ParseStatus};

/// Returns whether `facts` are of a file whose text was not read.
pub(super) fn not_read(facts: &Facts) -> bool {
    matches!(
        facts.header.parse,
        ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. }
    )
}

/// Leaves `facts` nothing but their header's extractor, content id and
/// parse status.
pub(super) fn silence(facts: &mut Facts) {
    facts.header.caps.clear();
    facts.enclosures.clear();
    facts.definitions.clear();
    facts.imports.clear();
    facts.lazy_modules.clear();
    facts.all.clear();
    facts.strings.clear();
    facts.chains.clear();
    facts.fixtures.clear();
    facts.requests.clear();
    facts.pytest_plugins.clear();
    facts.pragmas.clear();
    facts.folded.clear();
    facts.catching.clear();
    facts.installs = false;
    facts.main_guards.clear();
    facts.calls.clear();
    facts.pragmas_within.clear();
    facts.named_guards.clear();
}

/// Returns whether `facts` hold an enclosure, a definition, an import, a
/// name list, a cap, a string, a chain, a fixture, a request, a pragma, a
/// folded string, a clause that catches, a main guard, a call or a place of
/// a pragma, a named guard, or install names.
pub(super) fn says_something(facts: &Facts) -> bool {
    let held = [
        facts.enclosures.len(),
        facts.definitions.len(),
        facts.imports.len(),
        facts.lazy_modules.len(),
        facts.all.len(),
        facts.header.caps.len(),
        facts.strings.len(),
        facts.chains.len(),
        facts.fixtures.len(),
        facts.requests.len(),
        facts.pytest_plugins.len(),
        facts.pragmas.len(),
        facts.folded.len(),
        facts.catching.len(),
        usize::from(facts.installs),
        facts.main_guards.len(),
        facts.calls.len(),
        facts.pragmas_within.len(),
        facts.named_guards.len(),
    ];
    held.iter().any(|some| *some > 0)
}
