// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of what a rule judges: what a file names, it reaches; a rule never judges a file outside its universe, a test file where it says nothing of tests and a file that its set leaves out where it names its universe; a wider universe is stricter or looser as the rule's form says; what of a declaration matches nothing is read from the head and from no edge; a cut leaves out its edges alone; and what a configuration declares is judged in any order, beside the default rules, and a grant of it loosens.

mod configured;
mod cuts;
mod declared;
mod names;
mod universe;
mod wider;

pub use configured::{
    a_grant_of_a_configuration_adds_no_breach, no_answer_depends_on_the_order_of_a_configuration,
    the_default_rules_stay_held_beside_a_configuration,
};
pub use cuts::{a_cut_leaves_out_its_edges_alone, cut};
pub use declared::{
    finds_what_matches_nothing_as_the_model_does,
    what_matches_nothing_is_read_from_the_head_and_no_edge,
};
pub use names::what_a_file_names_it_reaches;
pub use universe::{
    a_rule_judges_no_file_outside_the_universe_that_it_names,
    a_rule_that_says_nothing_never_judges_a_test,
};
pub use wider::a_wider_universe_is_stricter_or_looser_as_the_form_says;
#[cfg(test)]
pub(crate) use wider::held_with_both;
