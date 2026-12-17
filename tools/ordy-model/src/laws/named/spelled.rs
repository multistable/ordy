// SPDX-License-Identifier: MIT OR Apache-2.0
//! The written form reads back (8.25, 8.27 and 8.28 of `docs/spec/selector.md`).

use super::super::harness::Case;
use super::super::held::{law, met};
use super::super::implementation::Implementation;
use super::super::random::Random;
use super::super::strategy::{self, Hand, Mix};

/// The folders of a tree of [`strategy::tree`] that a text is read from.
const HOMES: [&str; 4] = ["", "app", "app/web", "lib"];

/// Holds, on one case, the canonical form of the selector page: of a selector
/// of [`strategy::set`] on a tree of [`strategy::tree`], with a member in
/// hand, the canonical form reads, from any home, as a selector that has it
/// (8.27) and names the same set (8.28); and a text of [`strategy::spelled`],
/// which writes the selector otherwise, reads as one of the same canonical
/// form (8.25). A case meets the premise where a text writes the selector,
/// and could fail where the two texts differ.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn the_written_form_reads_back(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::tree(random, Mix::Mixed);
    let hand = if random.one_in(2) {
        Hand::Member
    } else {
        Hand::Nothing
    };
    let selector = strategy::set(random, &graph, 3, hand);
    let home = random.pick(&HOMES).copied().unwrap_or_default();
    let Some(text) = implementation.canonical(&selector) else {
        return Ok(Case::VACUOUS);
    };
    let case = (&graph, &selector, &text, home);
    let read = |text: &str, statement: &str| {
        implementation
            .read(text, home)
            .map_err(|refused| format!("{statement} does not hold: {text}: {refused:?}: {case:?}"))
    };
    let back = read(&text, "selector 8.27")?;
    law(
        implementation.canonical(&back).as_ref() == Some(&text),
        "selector 8.27",
        &(&case, &back),
    )?;
    law(
        implementation.set(&graph, &back) == implementation.set(&graph, &selector),
        "selector 8.28",
        &(&case, &back),
    )?;
    let Some(other) = strategy::spelled(random, &selector, home) else {
        return Ok(met(false));
    };
    let again = read(&other, "selector 8.25")?;
    law(
        implementation.canonical(&again).as_ref() == Some(&text),
        "selector 8.25",
        &(&case, &other, &again),
    )?;
    Ok(met(other != text))
}
