# Recorded cases, goldens and fakes

What a test compares with, and what it runs on. Open this before you record a case for the tool, describe a stand-in workspace, add or change a golden, or pass a fake.

## A recorded case

**A lint or a stage of the tool enters with a case that must fail, recorded from a real run and replayed on the fake machine,** so that it is known to bite on what its tool really prints.

How a case is made:

1. **Make the fault for real,** in a folder outside the tree: a crate with the planted line, or a stand-in workspace with the planted dependency.
2. **Run the real tool there,** and keep what it printed: its standard output, its standard error and its exit.
3. **Commit that text** under [`tools/xtask/tests/verify/cases/`](../../../../tools/xtask/tests/verify/cases/planted.txt), under a first comment that says what the case is and how it was recorded.
4. **Write the test.** The fake machine answers the tool's command line with the recorded text, and the test names the exact finding that `verify` prints for it, with its fix.
5. **Add a control:** a case with no fault, which gives no finding, so that the lint is shown to pass what is right.

A case is never typed from memory of what a tool prints. A later version of the tool changes its words, and a typed case goes on passing.

Exemplars:

- [`tools/xtask/tests/verify/lints.rs`](../../../../tools/xtask/tests/verify/lints.rs): one planted line for each of the workspace's lints, with what Clippy, rustdoc and cargo printed for the planted crate, and the finding that each becomes.
- [`tools/xtask/tests/verify/map.rs`](../../../../tools/xtask/tests/verify/map.rs): a stand-in workspace for each `MAP-` id, each file holding what cargo printed there, what `verify --fast` printed there, and its manifests; `replayed` returns the run on the fake machine and what the recording holds, and each test asserts both in its own body: that the run printed what the real run printed, and the exit that earns.
- `the_clean_stand_in_with_every_exception_gives_no_finding`, in the same file: the control.

[`tools/xtask/tests/verify/main.rs`](../../../../tools/xtask/tests/verify/main.rs) says where each kind of lint keeps its case.

Held by `every_lint_of_the_table_has_a_case_that_must_fail_and_every_case_a_lint` and `every_disallowed_method_has_a_case_that_must_fail`, for each of the workspace's lints, in the root `Cargo.toml`, and a method of `clippy.toml`: each fails until the entry has its case. For a row of the tool's table of lints, held by `every_lint_of_the_table_has_a_case_that_must_fail`, the census of [`tools/xtask/tests/verify/table/census.rs`](../../../../tools/xtask/tests/verify/table/census.rs): it fails for a row with no recorded case that a test includes, and no test that writes its finding out. Nothing yet holds it for a finding of a stage's own, which is no row of that table.

## A stand-in workspace

**A stand-in workspace is a workspace by every stage's rules,** because every stage judges it, the stages that other changes add among them.

- Its crates are named for their folders, `ordy-<folder>`.
- They sit in folders of the map's form.
- They depend only as the map allows, save for the planted fault.
- Every file carries its SPDX line.
- Its files, its folders and its manifests meet the sizes, the names and the inheritance of lints, as any crate's do.
- A description of it, the `cargo metadata` text that the fake machine answers with, holds every key that the real one prints for what the tool reads, `dependencies` among them.

Exemplar: `stand_ins` in [`tools/xtask/tests/verify/selection.rs`](../../../../tools/xtask/tests/verify/selection.rs) describes a chain, `ordy-program` on `ordy-graph` on `ordy-facts`, each in a folder of the map's form.

Held by the stages that judge it. `a_description_without_dependencies_is_cargo_s_failure`, in [`tools/xtask/tests/verify/map/stage.rs`](../../../../tools/xtask/tests/verify/map/stage.rs), shows what a description that lacks a key becomes.

## A golden

**A golden is the committed text of one answer in one form. It is written by one test, on purpose, and never by hand,** so that the bytes a caller reads change only in a change that was read.

A golden is a run's text. The rule that an expected value never comes from a run is for the values that a test states, so the test beside the goldens states what the page gives each case: its exit, and its stream. The goldens hold the bytes.

To add a case:

1. Add its row to `cases` in [`crates/faces/cli/tests/it/goldens.rs`](../../../../crates/faces/cli/tests/it/goldens.rs), with the exit that the page gives it.
2. Write the files: `GOLDENS=overwrite cargo nextest run -p ordy-cli -E 'test(every_answer_is_its_golden_in_both_forms)'`.
3. Read each file that it wrote against the page, field by field. This reading is what ties a golden to the page: the test only compares it with the next run.
4. Commit the files with the change.

To change one: make the change, run the crate's tests, and read which goldens differ and how. Write them again only when the difference is the change you meant.

**`cargo xtask verify` never writes a golden.** The stages that run tests start them without each variable of `VARIABLES`, in [`tools/xtask/src/rewrite.rs`](../../../../tools/xtask/src/rewrite.rs), whatever the environment holds; an entry for one in the tree's cargo configuration is the finding `[rewrite]`, and no test starts. A test that reads another such variable adds its name to that list in the same change.

**An example line of a page is a golden,** so that an example cannot go stale: `the_two_example_lines_of_the_page_are_the_goldens_of_their_cases`.

**A JSON golden reads under the newest release's schemas,** so that a writer that leaves a schema that a release published fails: the stage `released` of `cargo xtask verify` runs [`crates/faces/cli/examples/released.rs`](../../../../crates/faces/cli/examples/released.rs), which judges each golden, every `.json` file of the command line's crate, against the schemas at the newest release's tag, read by the rule of what may grow, and a format that the tag does not publish against none (`OUT-003`); a crate that holds none is a finding. Held by [`tools/xtask/tests/verify/gen/released.rs`](../../../../tools/xtask/tests/verify/gen/released.rs).

Held by the tests of [`tools/xtask/tests/verify/rewrite.rs`](../../../../tools/xtask/tests/verify/rewrite.rs), for what `verify` starts and finds; by `every_answer_is_its_golden_in_both_forms`, for the bytes, the exit and the stream. Nothing yet holds that a golden was not edited by hand.

## A fake

**A fake is passed in as a value, and the subject is never faked,** so that a test sees everything that its subject reaches, and tests the code that ships.

- **The tool.** Every stage is given the one `System`. A test passes `Fake`, from [`tools/xtask/tests/verify/fake.rs`](../../../../tools/xtask/tests/verify/fake.rs): it starts from `Fake::clean()`, the machine on which every tool is as pinned and finds nothing, and changes one answer at a time with `answering`, `with_file`, `in_git` and `with_var`. So a test reads as the one thing that differs from clean.
- **The face.** `answer` takes the tree, the words and the setting as values. A test passes its own words and its own setting, and a tree with a planted leaf where it needs one: `with`, in [`crates/faces/cli/tests/it/sample.rs`](../../../../crates/faces/cli/tests/it/sample.rs).
- **Nothing is installed.** No test sets a variable of its own process, replaces a function or writes to a shared slot. What a subject needs from outside is a parameter of the subject.

Held by `disallowed_methods`, for the clock and the two standard streams. Nothing yet holds the rest. The long form is [`the-outside-world-as-one-value.md`](../../../patterns/the-outside-world-as-one-value.md).
