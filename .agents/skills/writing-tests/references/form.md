# The form of a test

Open this before you write a test's name, its doc or its body, and before you state an expected value.

One test in full, from [`crates/faces/cli/src/answer/tests.rs`](../../../../crates/faces/cli/src/answer/tests.rs):

```rust
/// A setting that is not understood is refused before the leaf's own refusal.
///
/// Scenario: `describe nope`, which the leaf would refuse `unknown_name`, is answered under `ORDY_OUTPUT=loud`.
///
/// Expected behavior:
/// - the line is exactly the one below: the refusal `invalid_setting`, with the arguments that the leaf read and no next action;
/// - the exit is `2`, the class of `usage`, and not the `3` of `unknown_name`.
#[test]
fn a_setting_that_is_not_understood_is_refused_before_the_leaf_s_own_refusal() {
    let both = answered("describe nope", Some("loud"));

    assert_eq!(
        both.output().line(),
        r#"{"format_version":1,"ok":false,"command":"ordy describe","args":{"name":"nope"},"error":{"code":"usage","reason":"invalid_setting","message":"A setting's value is not one that the setting takes.","details":{"setting":"ORDY_OUTPUT","value":"loud","expected":"`json` or `human`"}},"fix":"Set the setting to one of the values that `expected` gives, or unset it.","next_actions":[]}"#
    );
    assert_eq!(both.exit(), 2);
}
```

## A free function, named for the behaviour

**A test is a free function, named for the behaviour and its condition,** so that a failing test's name alone says what broke.

The name is a sentence in snake case: what holds, and when. `a_reader_refuses_a_format_version_that_it_does_not_know`, and never a name that says only which function is called. **A name claims no more than its body shows,** so that a passing test means what its name says: `each` and `every` are for a body that holds every member, and a name states nothing that its test has no way to observe. No type groups tests, and no test relies on another having run. A function that builds an input is a plain function beside the tests, with its own `///`, as `answered` is in the file above.

Held by nothing yet.

## The doc has three parts

**Every test, in Rust and in Python, carries its doc in three parts, in this order: one sentence that says what holds, `Scenario:` with one paragraph, `Expected behavior:` with a list,** so that a reader knows what is tested and what must hold before reading a line of code.

In Rust the doc is the `///` above `#[test]`; in Python it is the docstring of `def test_…`. One blank line stands between the parts. `Scenario:` opens its paragraph, on the same line; `Expected behavior:` stands alone on its line, the list under it. The two labels are written exactly so, letter for letter, the second with `behavior` and no `u`, so that one search finds every doc. A doc's lines are wrapped as the docs around it are, or not at all: what is held is the three parts in their order, and that the third is a list, never where a line breaks.

```rust
/// <What holds, as one sentence.>
///
/// Scenario: <what is given and what is done, as one paragraph>.
///
/// Expected behavior:
/// - <an outcome that the body asserts>;
/// - <the last outcome>.
#[test]
fn <the_behaviour_and_its_condition>() {
```

```python
def test_<the_behaviour_and_its_condition>() -> None:
    """<What holds, as one sentence.>

    Scenario: <what is given and what is done, as one paragraph>.

    Expected behavior:
    - <an outcome that the body asserts>;
    - <the last outcome>.
    """
```

**No test is exempt,** so that a test without its doc is a fault to mend and never a case to argue: not an old test, not a short one, not a test of the tool. Two things are not tests in this sense. A doc test is an example: its words are the doc comment that it sits in. A helper beside the tests is a plain function, with an ordinary `///` of one line.

- **The first line** says what holds, as one sentence in the present tense. It says what the name says.
- **`Scenario:`** says what is given and what is done, in one paragraph.
  - A test that replays a recorded case says what the case plants: the fault, or the control that it stands beside. The body names the case's file, and the doc does not say it again, since a path said in two places goes stale in silence when the case is renamed.
  - A test that loops over members, or is given them as parameters, says what the members are and where the list comes from.
  - A property says what is generated, and from which strategy.
- **`Expected behavior:`** lists what a caller could observe: one outcome to an item, each item opened with `- ` and closed with `;`, the last with a full stop. It speaks the words of the layer under test: a face's test speaks of lines, refusals and exits, never of vectors. Where the test asserts an exact value, the outcome states it; a line too long to say twice is pointed at, "exactly the line below", with what it holds. An outcome that wraps keeps its later lines under its own text.

**Every outcome listed is asserted in the body, and every assertion in the body stands under a listed outcome,** so that the list is checked against the body, by its writer and then by a reviewer. An assertion that guards the scenario, that a planted line is there or that a list was read, is listed like any other. A listed outcome may be checked by a call in the body to a helper whose name opens with `assert_` and that checks it, and every check of a helper so named that the body calls stands under a listed outcome, as an assertion of the body does: a guard that several tests share is held so.

**Four things are no part of a test's doc,** since none of them tells a reader what to check: the name said three times; the steps of the implementation; a promise that something "works" or is "correct"; an outcome that the body does not assert. This doc holds all four: each part says the name again, the scenario gives the calls in place of what is given, the first outcome promises, and the body asserts nothing of an order.

```rust
/// A finding outranks a failed tool.
///
/// Scenario: a finding outranks a failed tool: `failed` is called, then `absorb`, then `exit`.
///
/// Expected behavior:
/// - a finding correctly outranks a failed tool;
/// - the findings are sorted.
```

Its mended form, above the body that it is read against, from [`tools/xtask/src/finding.rs`](../../../../tools/xtask/src/finding.rs):

```rust
/// A finding outranks a failed tool.
///
/// Scenario: an outcome that holds one tool's failure absorbs an outcome that holds one finding, and its exit is asked.
///
/// Expected behavior:
/// - the outcome's exit is that of findings;
/// - the outcome holds both, 1 finding and 1 failure.
#[test]
fn a_finding_outranks_a_failed_tool() {
    let mut outcome = Outcome::failed(failure());
    outcome.absorb(Outcome::found(vec![finding("a.rs")]));

    assert_eq!(outcome.exit(), Exit::Findings);
    assert_eq!((outcome.findings.len(), outcome.failures.len()), (1, 1));
}
```

Four more, each a test of the tree, the doc quoted with the first lines of its body:

**A unit test of a product crate** is the test at the head of this page.

**A replay of a recorded case,** from [`tools/xtask/tests/verify/weakened.rs`](../../../../tools/xtask/tests/verify/weakened.rs). The scenario says what the case plants, and the body alone names its file:

```rust
/// A test removed without a trailer is `TEST-016`.
///
/// Scenario: a branch deletes one test function of a file of the tool, and
/// its commit carries no trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding at the file's first line.
#[test]
fn a_test_removed_without_a_trailer_is_test_016() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}
```

**A test that loops over members,** from [`tools/xtask/tests/verify/lints.rs`](../../../../tools/xtask/tests/verify/lints.rs). The scenario says what the members are and that they are read from `clippy.toml` itself, and the list holds the guard on their count:

```rust
/// Every disallowed method has a case that must fail.
///
/// Scenario: the members are the methods that `clippy.toml` lists, read from the file itself by each `path`; each is looked up among the findings of `CASES`, in this file.
///
/// Expected behavior:
/// - `clippy.toml` lists 5 methods;
/// - for each method, the finding of some case of `CASES` says ``Use of a disallowed method `<method>`.``.
#[test]
fn every_disallowed_method_has_a_case_that_must_fail() {
    let methods: Vec<&str> = CLIPPY_TOML
        .lines()
        .filter_map(|line| line.split_once("path = \"")?.1.split_once('"'))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(methods.len(), 5);
```

**A Python test,** from [`python/tests/test_version.py`](../../../../python/tests/test_version.py):

```python
def test_a_version_gives_its_three_numbers(workspace_version: str) -> None:
    """A version gives its major, minor and patch numbers.

    Scenario: the numbers are asked of `12.0.345`, and of no version at all,
    beside the three numbers that the workspace's manifest states.

    Expected behavior:
    - `12.0.345` gives 12, 0 and 345;
    - with no version given, the numbers are those of the workspace's version.
    """
    major, minor, patch = (int(part) for part in workspace_version.split("."))

    assert numbers("12.0.345") == (12, 0, 345)
    assert numbers() == (major, minor, patch)
```

Held by `TEST-005`, in the stage `source`, for the form: a test with no doc, or whose doc lacks one of the three parts or holds its two labels out of order, is a finding at its line, and `tools/xtask/src/stages/source/scenario.rs` says what it reads. A test that asserts nothing is `TEST-017`, in the same stage. No more of this rule is held by a stage: that a list and its body agree is found by reading the two together; the rule `TEST-005.outcomes` of the semantic tier holds it as advice, and [`REVIEW.md`](../../../../REVIEW.md) reports it.

## The exact value, from the page

**A test names the exact value it expects, and the value comes from the page, never from a run of the code under test,** so that the test fails when the code and the page differ.

- **Write the value out,** whole: the whole line, the whole table, the whole finding. The test above compares the entire line; `the_seven_exit_classes_have_the_page_s_numbers_names_and_meanings` writes out all seven rows of the page's table.
- **Take it from the page of `docs/spec/`** that states the behaviour. A value that no page gives is not asserted until a page gives it.
- **Never compute the expected value with the code under test,** and never paste what the code printed without reading it against the page. A test whose expected value is the code's own answer cannot fail, and a constant of the code under test is the code's own answer too: the test writes the text out.
- **For the tool,** whose behaviour no page of `docs/spec/` states, the value is the contract of [`tools/xtask/AGENTS.md`](../../../../tools/xtask/AGENTS.md) and the recorded output of a real run: [`cases-and-goldens.md`](cases-and-goldens.md).

A golden is the one place where a run's text is committed, and it has rules of its own in the same reference.

Held by [`REVIEW.md`](../../../../REVIEW.md), which reports a test that cannot fail, and whose seventh check reports an expected value that changes together with the code it tests, with no page and no rule of a hub that says why. Nothing mechanical holds it.

## The body

**The body reads in three blocks, with a blank line between them:** what is given, the one call under test, what must hold.

- **An assertion in a loop names its case,** as the last argument of the assertion, so that a failure says which member failed: `assert_eq!(keys, declared, "{reason:?}");`.
- **A test may panic,** since its failure is the panic: `unwrap`, `expect`, `panic!` and indexing are admitted in tests by `clippy.toml`.
- **A test asserts what a caller observes,** never a private field.

## Nothing from outside

**A unit test does no input or output, reads no clock and never sleeps,** so that a failure repeats. The clock is a value that the test passes, and a wait is an event that the test gives.

Held by `disallowed_methods`, whose list is in [`clippy.toml`](../../../../clippy.toml): the clock, sleep and the two standard streams. Nothing yet holds a unit test off a file.

## Inside its time

**A test runs 4 seconds at most,** so that the suite stays fast, and a slow test is found in the change that brings it.

In Rust and in Python, a test past 4 seconds is timed again alone before it is a finding, so that a busy machine fails none; one that does not pass alone is a finding too, since a test leans on no other; and one that runs a minute is ended, and found as one that does not end, save a Python test that failed first: pytest-timeout's timer stops at a test's first failure, so nothing ends one that then waits, as in a fixture's stop. Held by `TEST-027`, which the stage `nextest` applies to a test of Rust and the stage `pytest` to one of Python: `four_seconds_fit_and_a_millisecond_more_does_not`, in [`tools/xtask/src/rules/time.rs`](../../../../tools/xtask/src/rules/time.rs), `a_test_past_its_allowance_alone_too_is_found_at_its_function` and `a_slow_test_that_does_not_pass_alone_is_found_however_soon_it_ended_there`, in [`tools/xtask/tests/verify/rules/time.rs`](../../../../tools/xtask/tests/verify/rules/time.rs), and `a_python_test_past_its_allowance_alone_too_is_found_at_its_function`, in [`tools/xtask/tests/verify/python/timed.rs`](../../../../tools/xtask/tests/verify/python/timed.rs).

## The same cases on each Python

**A Python test runs on the environment's Python and on the oldest that the package supports, and both hold the same cases,** so that what an older Python refuses is red before its release.

- **A test that is for one version asks for that Python** by the fixture `python` of [`python/tests/conftest.py`](../../../../python/tests/conftest.py); it does not stand under a condition on `sys.version_info`.
- **A case with parameters has an id that every run spells alike:** none that holds the version of its Python, or an address, as the text of a plain object does.

Held by the stage `pytest`, which compares the two runs: `a_test_that_one_python_alone_holds_is_a_finding_that_names_it`, in [`tools/xtask/tests/verify/python/both.rs`](../../../../tools/xtask/tests/verify/python/both.rs).

## Seen to fail

**A test is seen to fail before it is trusted.** Write it before the code that makes it pass, or break that code in one line and run it. For a fix, the test fails on the code as it was, and the pull request says so under Verification.

Held by nothing yet. [`proving-a-check.md`](proving-a-check.md) gives the breaks that a change owes before it is handed over.
