The laws of the three pages, each a property of any `Implementation` on random graphs and rules, and the harness that runs one.
A folder of `model`: they hold each fast path to the model.

## Rules

- **A law is a property of an `Implementation`, and holds its lists against the model's, never its own,** so that a fault in its answers is seen: the model's own lists are held to the pages read by brute force, which faults the model is made to carry turn red, in `tests/caught.rs` and `tests/apart.rs`. Each law fails on an implementation wrong for it, in `tests/wrong.rs` and `tests/planted.rs`.
- **Only a law that held on enough cases that could have failed passes,** so that an empty or reversed range of seeds, a run that met no premise or fewer than one in `SHARE` met cases able to fail, a case able to fail that met none, or a crash never reads as a pass. Held by `tests/harness.rs`.
- **Each law is one property, named for what it says,** so that statement and property find each other: `verdicts_are_three_valued`, rules section 5; `a_rule_holds_where_its_sign_says` and `a_rule_of_wider_sets_holds_where_its_sign_says`, rules 4.5; `selectors_are_an_algebra`, selector sections 2 and 3; `sets_that_hold_packages_are_an_algebra`, the two sections, 3.18; `a_route_passes_nothing_of_the_set_that_it_avoids`, selector 3.21 to 3.25; `units_and_files_go_there_and_back`, selector 2.5, 2.6, section 7; `a_set_depends_on_no_order`, selector 1.5; `the_written_form_reads_back`, selector 8.25, 8.27, 8.28; `the_unit_graph_proves_kept_alone`, rules section 6; `no_answer_depends_on_order`, rules 8.1, graph 3.5 to 3.7; `a_head_is_compared_with_its_base_by_identity` and `paid_and_caused_breaches_balance`, rules section 7; `lists_every_breach_as_the_model_does`, rules 1.23, 1.24, 3.2, 5.6, section 7; `names_each_breach_in_its_canonical_form`, rules 2.1; `a_later_point_never_follows_fewer_edges`, graph 2.10, selector 3.8, 3.16, rules 4.8; `what_a_file_names_it_reaches`, graph 2.14, selector 3.15, rules 1.15; `a_rule_that_says_nothing_never_judges_a_test`, rules 1.12, 6.5; `a_rule_judges_no_file_outside_the_universe_that_it_names`, rules 1.21, 6.5; `a_wider_universe_is_stricter_or_looser_as_the_form_says`, rules 4.11, 4.12; `what_matches_nothing_is_read_from_the_head_and_no_edge`, rules 1.25, 7.5; `judged/configured.rs`'s three, rules 12.8 to 12.10; `a_witness_is_a_route_of_its_view`, graph 3.11, 3.16; `a_chain_is_as_weak_as_its_weakest_hop`, graph 3.13; `a_witness_is_the_first_of_the_shortest`, graph 3.14, 3.18; `a_witness_depends_on_no_order`, graph 3.5, 3.15; `a_question_misses_nothing_that_the_code_could_load`, questions 3.1, 3.2.

## Commands

```sh
cargo nextest run -p ordy-model -E 'test(/^laws::/)'  # each law
```
