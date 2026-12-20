---
name: writing-tests
description: "How a test is written in this repository: the kinds of test and where each lives, the form of a test and where its expected values come from, recorded cases, goldens and fakes, how a check is proved to bite, and how the upstream tests of grimp and import-linter are read. Use when you plan or write a test, change code that owes one, add a lint, a stage or a check, record a case, write a golden again, move a row of the upstream ledger, or when a test fails and you believe the test is wrong."
---

# Writing tests

How a test is written, and how it is shown to bite. This file is an index: what to do before you write a test, which reference to open, each rule in one line with what holds it, and the way out when a test and the specification disagree.

## Before you write a test

1. **Read the hub of the crate under test, and the page of [`docs/spec/`](../../../docs/spec/output.md) that states the behaviour.** The page comes before the code: a behaviour that no page states gains its statement first, as [`writing-the-specification`](../writing-the-specification/SKILL.md) says.
2. **Choose the kind and the place** from [`kinds-and-places.md`](references/kinds-and-places.md). A concept's unit tests sit in its folder, and a crate has one integration binary.
3. **Take each expected value from the page,** never from a run of the code under test, and write it out in the test: [`form.md`](references/form.md).
4. **See the test fail** before the code that makes it pass exists, or with that code broken on purpose. A test that has never failed has shown nothing.
5. **Write it in the form:** a free function, named for the behaviour and its condition, under its doc in three parts: one sentence, `Scenario:`, `Expected behavior:`. The body asserts every outcome that the doc lists, and the doc lists every outcome that the body asserts.
6. **Prove what you added.** For each branch, each member of a list, each end of a range and each step of an order that the change judges, break the code in one line and see a named test fail: [`proving-a-check.md`](references/proving-a-check.md).
7. **Run `cargo xtask verify`.** It runs every test of each crate that the change touches.

## Which reference to open

| You are about to | Open |
|---|---|
| write any test; choose where it lives | [`kinds-and-places.md`](references/kinds-and-places.md) |
| write a test's name, its doc or its body; state an expected value | [`form.md`](references/form.md) |
| record a case for a lint or a stage of the tool; describe a stand-in workspace | [`cases-and-goldens.md`](references/cases-and-goldens.md) |
| add a golden, or write one again | [`cases-and-goldens.md`](references/cases-and-goldens.md#a-golden) |
| give a test something that stands for the machine, the process or the tree | [`cases-and-goldens.md`](references/cases-and-goldens.md#a-fake) |
| add a lint, a stage, a check of a census, a member of a list, a range or an order; hand a change over | [`proving-a-check.md`](references/proving-a-check.md) |
| build an area of function that grimp or import-linter has; move a row of the upstream ledger | [`upstream.md`](references/upstream.md) |

## The rules, each in one line

[`kinds-and-places.md`](references/kinds-and-places.md):

| Rule | Held by |
|---|---|
| A concept's unit tests sit in its folder, in `tests.rs`, or in `tests/` once that file would pass 500 lines | `STRUCT-001`, for a file of tests past 500 lines; nothing yet for where it sits |
| A crate has one integration binary, `tests/it/` | nothing yet |
| A host's tests run the built program, and test nothing that a crate below holds | nothing yet |
| An example in a doc comment runs | the stage `doctest` |
| A Python test sits under `python/tests/`, in the mirror of its source file | the stage `pytest`, for a test file outside `tests/`; nothing yet for the mirror's name |

[`form.md`](references/form.md):

| Rule | Held by |
|---|---|
| A test is a free function, named for the behaviour and its condition | nothing yet |
| Every test, in Rust and in Python, carries its doc in three parts, one sentence, `Scenario:` and `Expected behavior:`, and the list and the body's assertions agree | `TEST-005` for the three parts and their order, and `TEST-017` for a test that asserts nothing, both in the stage `source`; a review for the agreement of the list and the body |
| It names the exact value it expects, and the value comes from the page, never from a run | [`REVIEW.md`](../../../REVIEW.md): a test that cannot fail, and its seventh check, an expected value moved with the code |
| A unit test does no input or output, reads no clock and never sleeps | `disallowed_methods`, for the clock, sleep and the two standard streams; nothing yet for a file |
| A test runs 4 seconds at most | `TEST-027`, in the stage `nextest` for a test of Rust and in `pytest` for one of Python |
| A Python test is the same cases on each Python that `verify` runs it on | the stage `pytest`, which compares the two runs |
| A test is seen to fail before it is trusted | nothing yet |

[`cases-and-goldens.md`](references/cases-and-goldens.md):

| Rule | Held by |
|---|---|
| A lint enters with a case that must fail, recorded from a real run and replayed | `every_lint_of_the_table_has_a_case_that_must_fail_and_every_case_a_lint` and `every_disallowed_method_has_a_case_that_must_fail`, for the workspace's lints; `every_lint_of_the_table_has_a_case_that_must_fail`, the census, for each row of the tool's table of lints; nothing yet for a finding of a stage's own, which is no row |
| A stand-in workspace is a workspace by every stage's rules | the stages that judge it |
| A golden is written by one test, on purpose, and never by hand | nothing yet |
| `cargo xtask verify` never writes a golden | `[rewrite]`, and the tests of `tools/xtask/tests/verify/rewrite.rs` |
| An example line of a page is a golden | `the_two_example_lines_of_the_page_are_the_goldens_of_their_cases` |
| A fake is passed in as a value, and the subject is never faked | nothing yet |

[`proving-a-check.md`](references/proving-a-check.md):

| Rule | Held by |
|---|---|
| A check enters with a planted case for each of its branches, and a control that it passes | nothing yet |
| A list is tested member by member, and a range at both its ends and just outside them | nothing yet |
| A stated order is tested through its last step | nothing yet |
| A statement that names the test that holds it is checked by opening the test | nothing yet |
| No setting of the environment lets a test pass | `[rewrite]`, for the variables of `tools/xtask/src/rewrite.rs`; the stage `pytest`, which starts pytest without the caller's options and refuses a second configuration |
| Before a change is handed over, each judgment it adds is broken on purpose, and a named test fails | nothing yet |

[`upstream.md`](references/upstream.md):

| Rule | Held by |
|---|---|
| The upstream tests of an area are read before ours are written | nothing yet |
| A test of ours is written in this repository's form, from what the upstream test shows | nothing yet |
| What a test of ours carries of a copy keeps its project's licence and its notice | the stage `reuse`, for a file with no licence; nothing yet for the right one |
| A row leaves `not yet covered` in the change that adds the test that covers it, and names that test | `UPSTREAM-001`, for a covered row that names no test of the repository, and for a row that goes back; nothing yet for a row left behind when its test arrives |
| The pull request says what each upstream test taught | nothing yet |
| An area closes with what ordy holds that its upstream tests do not | nothing yet |

## The way out

**A test that conflicts with the specification is reported, and the work stops there.**

When a test fails and you believe the test is wrong, or a test and its page say two different things, do not change the test so that it passes, do not loosen what it asserts, and do not skip it. Report it: which test, which statement of which page, and what each says. Then stop that part of the work. The page and the test change together, in a change that says why, or neither changes.

The same holds for a golden that differs. Read the difference first: a golden is written again only when the difference is the change you meant.

A test that must go, or must assert less, goes in the open: its commit carries `Test-Change: <path>::<test> <reason>`, which names the one test and says why.

Held by `TEST-016`, for a test of Rust that a change removes, renames, skips or loosens with no such trailer, as far as a reader of syntax sees: [`tools/xtask/src/known/facts.rs`](../../../tools/xtask/src/known/facts.rs) says what it reads, and what it does not. `a_test_removed_without_a_trailer_is_test_016`, `a_renamed_test_is_a_removal`, `a_test_marked_to_be_skipped_is_test_016` and `a_test_with_an_assertion_removed_is_test_016`, in [`tools/xtask/tests/verify/weakened.rs`](../../../tools/xtask/tests/verify/weakened.rs), prove it.

Held by the stage `pytest`, for a Python test that a run skips, deselects or expects to fail: `a_run_that_left_a_test_out_is_a_finding_at_the_project`, in [`tools/xtask/src/stages/python/tests/suite.rs`](../../../tools/xtask/src/stages/python/tests/suite.rs). No lint holds an assertion that is made weaker while the count of assertions stays: the seventh check of [`REVIEW.md`](../../../REVIEW.md) reports an expected value that moves with its code.

## Running tests

```sh
cargo xtask verify  # the lints, then every test of each crate the change touches
cargo xtask verify --tests  # the tests alone
cargo nextest run -p ordy-cli  # one crate's unit tests and its integration binary
cargo nextest run -p ordy-cli -E 'binary(it)'  # its integration binary alone
cargo test --doc -p ordy-formats  # one crate's examples in the documentation
cargo nextest run -p xtask -E 'test(/^lints::/)'  # the tool's cases of the planted faults
```

## Pointers

- [`crates/AGENTS.md`](../../../crates/AGENTS.md), the workspace's hub, whose two rules on tests point at the references above
- [`tools/xtask/tests/verify/main.rs`](../../../tools/xtask/tests/verify/main.rs), where each kind of lint keeps its case
- [`docs/spec/output.md`](../../../docs/spec/output.md), a page whose last section names the test of each statement
- [`REVIEW.md`](../../../REVIEW.md), what a review reports of a test
- [`upstream/AGENTS.md`](../../../upstream/AGENTS.md), the rules of the copies, the pins and the ledger
- [`python/AGENTS.md`](../../../python/AGENTS.md), the Python member's rules on its tests
- [`the-outside-world-as-one-value.md`](../../patterns/the-outside-world-as-one-value.md), why a fake is a value
- [`coding-style`](../coding-style/SKILL.md), how the code under test is written
