// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of the three pages, each a property of any `Implementation` on random graphs and rules, and the harness that runs one.
//!
//! `implementation.rs` holds what an implementation answers, and the
//! [`Model`]'s answers; `harness.rs` runs a property over a range of seeds
//! and gives an [`Outcome`]; `random.rs` and `strategy.rs` make the cases,
//! `strategy/judged.rs` draws only the rules that an implementation judges,
//! `strategy/derived.rs` the graphs that a law compares with a case's own,
//! `strategy/moving.rs` a head whose files moved, with the moves,
//! `strategy/change.rs` a change of a base into a head,
//! `strategy/universes.rs` the universes of a rule, `strategy/sets.rs`
//! trees, and selectors and rules of the whole selector page, and
//! `strategy/spelled.rs` the texts that write a selector, and broken ones,
//! and `strategy/documents.rs` the configurations, in order and out of it,
//! and broken ones;
//! `held.rs` says what broke a law, and what a case that held met.
//! Each other file is one law, named for what it says, and holds statements
//! of the pages: `verdicts.rs` the three verdicts (section 5 of the rules
//! page), `signs.rs` a rule's sign (4.5 of the rules page), `units.rs`
//! what the unit graph proves (section 6 of the rules page), `order.rs` that
//! no answer depends on order (8.1 of the rules page, 3.5 to 3.7 of the
//! graph page), with the strategy that gives a rule in another order, `comparison.rs` two graphs compared (section 7 of the
//! rules page), and its `paid.rs` that a head pays what it no longer owes
//! and causes what it adds (7.6 to 7.10 of the rules page), `identity.rs`
//! that each breach is named in its canonical form (2.1 of the rules page),
//! `listing.rs` that an implementation lists every breach,
//! its certainty, its proof and each state as the model does (3.2, 5.2,
//! 5.3, 5.6 and section 7 of the rules page), `points.rs` that a later
//! point never follows fewer edges (2.10 of the graph page, 3.8 and 3.16 of
//! the selector page, 4.8 of the rules page); the folder `named/` holds the laws of
//! what a selector names; and the folder `judged/` holds
//! the laws of what a rule judges: `names.rs`, that what a file names it
//! reaches (2.14 of the graph page, 3.15 of the selector page, 1.15 of the
//! rules page); `universe.rs`, that a rule that says nothing of tests never
//! judges a test file (1.12 and 6.5 of the rules page), and that a rule
//! judges no file outside the universe that it names (1.21 and 6.5);
//! `wider.rs`, that a wider universe is stricter or looser as the rule's
//! form says (4.11 and 4.12 of the rules page); `declared.rs`, that
//! what of a declaration matches nothing is read from the head and from no
//! edge (1.25 and 7.5 of the rules page); `cuts.rs`, that a rule judged
//! with a cut is judged as the model judges it (1.35 and 1.36 of the rules
//! page); and `configured.rs`, what holds of the rules that a configuration
//! declares (12.8 to 12.10 of the rules page). `chains.rs` holds the laws of
//! the chain that proves an answer and of what a question reaches (3.5,
//! 3.6 and 3.11 to 3.18 of the graph page, section 3 of the questions
//! page).

mod chains;
mod comparison;
mod harness;
mod held;
mod identity;
mod implementation;
mod judged;
mod listing;
mod named;
mod order;
mod points;
mod random;
mod signs;
mod strategy;
mod units;
mod verdicts;

#[cfg(test)]
mod tests;

pub use chains::{
    a_chain_is_as_weak_as_its_weakest_hop, a_question_misses_nothing_that_the_code_could_load,
    a_witness_depends_on_no_order, a_witness_is_a_route_of_its_view,
    a_witness_is_the_first_of_the_shortest,
};
pub use comparison::{
    a_head_is_compared_with_its_base_by_identity, paid_and_caused_breaches_balance,
};
pub use harness::{Case, Outcome, SHARE, check};
pub use identity::names_each_breach_in_its_canonical_form;
pub use implementation::{Implementation, Model};
pub use judged::{
    a_cut_leaves_out_its_edges_alone, a_grant_of_a_configuration_adds_no_breach,
    a_rule_judges_no_file_outside_the_universe_that_it_names,
    a_rule_that_says_nothing_never_judges_a_test,
    a_wider_universe_is_stricter_or_looser_as_the_form_says, cut,
    finds_what_matches_nothing_as_the_model_does,
    no_answer_depends_on_the_order_of_a_configuration,
    the_default_rules_stay_held_beside_a_configuration, what_a_file_names_it_reaches,
    what_matches_nothing_is_read_from_the_head_and_no_edge,
};
pub use listing::lists_every_breach_as_the_model_does;
pub use named::{
    a_route_passes_nothing_of_the_set_that_it_avoids, a_set_depends_on_no_order,
    selectors_are_an_algebra, sets_that_hold_packages_are_an_algebra, the_written_form_reads_back,
    units_and_files_go_there_and_back,
};
pub use order::{no_answer_depends_on_order, shuffled_rule};
pub use points::a_later_point_never_follows_fewer_edges;
pub use random::Random;
pub use signs::{a_rule_holds_where_its_sign_says, a_rule_of_wider_sets_holds_where_its_sign_says};
pub use strategy::{
    Beside, Hand, MECHANISMS, Mix, at_a_negative_place, beside, beside_outside, between, broken,
    change, changed, document, edge, followed, graph, grown, judged, lacking, larger, later,
    learnt, lined, locals, misdeclared, moved, named, nested, paths, renamed, reordered, rewired,
    rule, selector, set, shuffled, smaller, spelled, subject, tree, units_document, universe,
    until, wide_rule,
};
pub use units::the_unit_graph_proves_kept_alone;
pub use verdicts::verdicts_are_three_valued;
