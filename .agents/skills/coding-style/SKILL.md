---
name: coding-style
description: "How code is written in this repository, family by family, with the mechanics for Rust: lints and suppressions, failure, closed sums, order, the outside world as one value, messages, doc comments, sizes and speed. Use when you plan, write or review Rust here, before you edit any .rs file or a manifest's lints, when Clippy, rustdoc or cargo reports a finding, and when you are unsure how to word a message or a doc comment."
---

# Coding style

How code is written here. This file is an index: what to do before you write, which reference to open, and each rule in one line with what holds it.

A rule states its principle once, in words that hold for any language. The mechanics sit beside it, under "In Rust", and under "In Python" where a stage of the Python member holds the rule.

## Before you write anything

1. **Read the hubs,** from the root [`AGENTS.md`](../../../AGENTS.md) down to the folder you change. A hub's `## Rules` are the invariants of its part, and its `## Language` the words to use.
2. **Place the code first,** with [`architecture`](../architecture/SKILL.md).
3. **Open the reference of each family the change touches,** from the table below, and the exemplar that the rule names. Match the exemplar.
4. **Write the test with the code,** with [`writing-tests`](../writing-tests/SKILL.md).
5. **Run `cargo xtask verify`.** Mend a finding by changing the code. A suppression is for the one place that must do what the lint refuses, and it says why.

## Which reference to open

| You are about to | Open |
|---|---|
| meet a lint's finding; suppress a lint; add a lint to the workspace | [`lints-and-suppressions.md`](references/lints-and-suppressions.md) |
| write code that can fail; return a refusal; add an error type; reach for `unwrap`, an index or `unsafe` | [`failure.md`](references/failure.md) |
| write a finding, a refusal's text, a note or an error's text | [`messages.md`](references/messages.md) |
| write a `///` or a `//!`; add a public item; write a comment | [`documentation.md`](references/documentation.md) |
| change code that a run waits on: a loop over files or nodes, threads, a hash map, a cache; make a change for speed | [`speed.md`](references/speed.md) |
| write a `match` on an enum; add a variant; take a `bool` parameter | [`alternatives-as-a-closed-sum.md`](../../patterns/alternatives-as-a-closed-sum.md) |
| reach a program, a file, a variable or the clock | [`the-outside-world-as-one-value.md`](../../patterns/the-outside-world-as-one-value.md) |
| print, or end the process | [`decide-apart-from-apply.md`](../../patterns/decide-apart-from-apply.md) |
| add a command, an option or a refusal to the program | [`the-command-line-for-agents.md`](../../patterns/the-command-line-for-agents.md) |

## The rules, each in one line

[`lints-and-suppressions.md`](references/lints-and-suppressions.md):

| Rule | Held by |
|---|---|
| The workspace's lints are set once, each is denied, and every crate inherits them | `cargo::missing_lints_inheritance`, for a manifest with no `lints`; `LINTS-001`, for one whose own `lints` do not inherit |
| A suppression names its lint and its reason, in place, in one form | `LINTS-002`, in Rust and in Python; `allow_attributes`, `allow_attributes_without_reason`, `unfulfilled_lint_expectations`; in Python, the stages `ruff` and `pyright` |
| A finding let stand is an entry of `known.toml`, a list that only shrinks | `KNOWN-001`, `[known]` |
| A lint enters with a case that must fail | `every_lint_of_the_table_has_a_case_that_must_fail_and_every_case_a_lint`, for the workspace's lints; `every_lint_of_the_table_has_a_case_that_must_fail`, for the tool's table of lints |

[`failure.md`](references/failure.md):

| Rule | Held by |
|---|---|
| No panic that input can reach | `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `string_slice` |
| A refusal is data, made by its reason's constructor | the census of `crates/faces/cli/tests/it/census.rs`, for each refusal that a leaf lists |
| In a crate of the product, a fault is an error type, each member named for its condition; a reader of the tool returns text | nothing yet |
| A tool that failed is told apart from a finding | the tests of `tools/xtask/tests/verify/contract.rs` |
| Only `main` ends the process | `exit` |
| No `unsafe`, and nothing lifts its refusal | `unsafe_code`, of the workspace's lints, and `UNSAFE-001` |

[`messages.md`](references/messages.md):

| Rule | Held by |
|---|---|
| A message says what happened, and its fix what to do, each in full sentences | `every_text_of_the_registry_is_a_full_sentence_and_no_fix_repeats_its_message`, for the registry; nothing yet for a finding of the tool |
| An identifier stands in backticks, and what varies is named exactly | nothing yet |
| A finding is one line of one shape | `a_finding_prints_in_the_one_format` |

[`documentation.md`](references/documentation.md):

| Rule | Held by |
|---|---|
| Every public item is documented | `missing_docs`, `missing_crate_level_docs` |
| A doc comment's first line is one sentence, in the third person and the present tense | nothing yet |
| A link in a doc comment resolves | `broken_intra_doc_links`, `private_intra_doc_links`, `bare_urls`, `redundant_explicit_links` |
| An example in a doc comment runs | the stage `doctest` |
| A comment says why, and never what | nothing yet |

[`speed.md`](references/speed.md):

| Rule | Held by |
|---|---|
| Before work is made faster, it is left undone where it can be | nothing yet |
| Measure, then profile, then change one thing, by CPU time or instructions where the machine is loaded | nothing yet |
| Many items run on one pool of worker threads, made once, never a thread for each; a deep stack is the pool's stack size | the tests of `crates/contexts/engine/application/run/src/build/tests/spawned.rs`, for an engine's readers; nothing yet elsewhere |
| Depth is bounded as input is read, before the stack | `a_statement_at_the_bound_is_read_and_one_block_more_is_a_cap_at_its_line` and `a_reading_at_the_bound_fits_on_the_stack_that_the_parser_states`, for the extractor; nothing yet elsewhere |
| A map of the program's own keys hashes fast, by one type alias, and is never iterated; an outsider's keys keep the standard hasher | `iter_over_hash_type`, for the iteration; nothing yet for the hasher |
| A tree is walked in parallel, each thread's state merged afterwards, and only what can have changed is looked at again | nothing yet |
| A hot loop allocates less: it reuses buffers, interns names and keeps arenas | nothing yet |
| A change for speed states its expected and measured cost, before and after, on named inputs, with its benchmark | nothing yet |

The families that are one rule each:

| Rule | In Rust | Exemplar | Held by |
|---|---|---|---|
| **A closed sum is matched in full, with no wildcard arm,** so that a member added later fails where it is not handled | every `match` on an enum names each variant, alone or joined with `\|` | [`crates/formats/src/output/code.rs`](../../../crates/formats/src/output/code.rs) | `wildcard_enum_match_arm`, `match_wildcard_for_single_variants` |
| **A choice between two is a sum too, never a `bool` parameter,** so that a call says what it chose | an enum of two variants | `Mode`, in [`tools/xtask/src/gen/command.rs`](../../../tools/xtask/src/gen/command.rs) | `fn_params_excessive_bools` |
| **No answer depends on order,** so that two runs give the same bytes | never iterate a hash container; keep a `Vec` in a stated order, or a `BTreeMap` or a `BTreeSet`; sort what is printed | `Outcome::settle`, in [`tools/xtask/src/finding.rs`](../../../tools/xtask/src/finding.rs) | `iter_over_hash_type` |
| **The outside world arrives as one value,** so that every test runs on a fake of it | a trait that the subject is given, never a call to the system in place | [`tools/xtask/src/system.rs`](../../../tools/xtask/src/system.rs) | `disallowed_methods`, for the clock, sleep and the two standard streams |
| **Nothing prints but the one output** (OUT-001), so that output parses | a function returns its text, and `main` alone writes it | [`crates/hosts/ordy/src/main.rs`](../../../crates/hosts/ordy/src/main.rs) | `print_stdout`, `print_stderr`, `dbg_macro`, `disallowed_methods` |
| **A function holds at most 80 lines,** so that it is read in one sitting | counted without blank lines and comments | | `too_many_lines`, whose threshold is in [`clippy.toml`](../../../clippy.toml) |
| **A Rust file holds at most 500 lines, and a folder 15 Rust files directly,** so that each is read in one sitting | split by concept, as [`inside-a-crate.md`](../architecture/references/inside-a-crate.md) says | | `STRUCT-001`, `STRUCT-006` |

## Pointers

- The root [`Cargo.toml`](../../../Cargo.toml), `[workspace.lints]`: the workspace's lints, each with a comment that says why
- [`clippy.toml`](../../../clippy.toml): the thresholds, and the methods that are disallowed
- [`tools/xtask/AGENTS.md`](../../../tools/xtask/AGENTS.md), the contract of `cargo xtask verify` and the form of a finding
- [`REVIEW.md`](../../../REVIEW.md), what a review reports, and what it leaves to the lints
