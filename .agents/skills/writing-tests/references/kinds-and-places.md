# The kinds of test, and where each lives

Open this before you write any test: it says which kind the behaviour needs, and where that kind sits.

## The kinds

| Kind | Where | What it is for | Exemplar |
|---|---|---|---|
| a unit test | in its concept's folder, in `tests.rs`; in `tests/`, a file for each area, once that file would pass 500 lines | one behaviour of one concept, through the function that its caller calls | [`crates/faces/cli/src/line/tests.rs`](../../../../crates/faces/cli/src/line/tests.rs); [`crates/formats/src/output/tests/`](../../../../crates/formats/src/output/tests/mod.rs) |
| an integration test | the crate's one binary, `tests/it/`, a file for each concern under its `main.rs` | the crate through its public surface | [`crates/faces/cli/tests/it/`](../../../../crates/faces/cli/tests/it/main.rs) |
| a host's test | the host's `tests/it/` | the built program as a caller meets it: its two streams and its exit status | [`crates/hosts/ordy/tests/it/process.rs`](../../../../crates/hosts/ordy/tests/it/process.rs) |
| a doc test | the `# Examples` of a public item's doc comment | that the example a reader copies runs | [`crates/formats/src/lib.rs`](../../../../crates/formats/src/lib.rs) |
| a census | the crate's integration binary | every member of one list, held to what it declares | [`crates/faces/cli/tests/it/census.rs`](../../../../crates/faces/cli/tests/it/census.rs) |
| a planted case | beside the check that it proves | that the check finds a fault made on purpose | [`crates/faces/cli/tests/it/planted.rs`](../../../../crates/faces/cli/tests/it/planted.rs) |
| a golden | in a folder beside the test that compares it | the bytes of every answer, in each form | [`crates/faces/cli/tests/it/goldens/`](../../../../crates/faces/cli/tests/it/goldens/json/tree.json) |
| a recorded case | `tools/xtask/tests/verify/cases/` | a tool's real output, replayed on the fake machine | [`tools/xtask/tests/verify/cases/map/`](../../../../tools/xtask/tests/verify/cases/map/map-control.txt) |
| a Python test | `python/tests/`, in the mirror of its source file: `tests/<folders>/test_<name>.py` for `src/ordy/<folders>/<name>.py` | one behaviour of the Python member | [`python/tests/test_version.py`](../../../../python/tests/test_version.py) |

A port's suite is one more kind, which the map states and no crate holds: a crate beside its port, whose word ends `-suite`, that only tests depend on (MAP-012).

The files under [`upstream/`](../../../../upstream/AGENTS.md) are no tests of ours: they are the published tests of two other projects, and none is run here. [`upstream.md`](upstream.md) says how they are read.

## Where a unit test sits

**A concept's unit tests sit in its folder,** so that a change to the concept and the tests that hold it are read together. The folder's `mod.rs` declares them with `#[cfg(test)] mod tests;`. A file of tests is a Rust file like any other: past 500 lines it is `STRUCT-001`, and its tests move to a `tests/` folder, a file for each area. Nothing yet holds where a test sits.

**A unit test goes through the function that the concept's caller calls,** never through a private helper, so that the helper can change and the test still says what the concept does. The tests of [`crates/faces/cli/src/answer/tests.rs`](../../../../crates/faces/cli/src/answer/tests.rs) call `answer`, as the host does.

**A stand-in that only tests use sits beside them, behind `#[cfg(test)]`,** as [`crates/faces/cli/src/tree/stand_in.rs`](../../../../crates/faces/cli/src/tree/stand_in.rs) does.

## One integration binary

**A crate has one integration binary, `tests/it/`,** because each binary costs a link, save a test that must have a process to itself, as the one that counts what a reading allocates has in [`crates/contexts/engine/ports/ports/tests/allocated/`](../../../../crates/contexts/engine/ports/ports/tests/allocated/main.rs), since an allocator's count is its whole process's. A concern is one file under `tests/it/`, declared by a `mod` line of its `main.rs`. A folder holds at most 15 Rust files directly (`STRUCT-006`), so a binary past that groups its concerns in folders, as [`tools/xtask/tests/verify/`](../../../../tools/xtask/tests/verify/main.rs) does. Nothing yet holds that a crate has one binary.

An integration test may read a file that is committed beside it, as the goldens' test does, and a host's test starts the built program. A unit test does neither.

**A host's tests run the built program, and test nothing that a crate below already holds.** What a leaf answers is held by the face's own tests; the host's tests hold the process: what reaches each stream, and the status. The program runs with no variable but those the test sets, so that the caller's own environment never reaches it.

## The tool

The repository's own tool keeps its own layout. Its one binary is [`tools/xtask/tests/verify/`](../../../../tools/xtask/tests/verify/main.rs), which runs the tool's commands end to end on a fake machine, and its `main.rs` says where each kind of lint keeps its case. A unit test of the tool sits at the foot of its file, or in a `tests.rs` under a folder of the file's name, as [`tools/xtask/src/map/place/tests.rs`](../../../../tools/xtask/src/map/place/tests.rs) does.

## What runs them

`cargo xtask verify` runs every test of each crate that the change touches, and of each crate whose source reads a file that it touches: the unit tests, the integration binary and the doc tests. A file of the workspace's build affects every crate, and a file that no crate holds or reads none. The crates that depend on a changed one are run by CI. [`tools/xtask/AGENTS.md`](../../../../tools/xtask/AGENTS.md) states the rule, and [`tools/xtask/src/affected/AGENTS.md`](../../../../tools/xtask/src/affected/AGENTS.md) what a changed file affects.

For the Python member it runs the mirror of each source file that the change touches and each test file that it touches, and every test when any other file of the member changes. A change to the extension module's crate, `crates/hosts/pymodule/`, or to a file of the workspace's build runs every Python test too, since each test loads that module from the wheel. A change to a crate that the module or the program `ordy` is built from runs the tests of the engine, which hold what the two answer: the ports, grimp's own tests and those of the graph. [`python/AGENTS.md`](../../../../python/AGENTS.md) states the rule.

Held by the tests of [`tools/xtask/tests/verify/selection.rs`](../../../../tools/xtask/tests/verify/selection.rs), for the crates; by `a_change_to_source_files_and_test_files_runs_their_test_files_alone` and `a_file_that_every_test_reads_or_that_no_test_file_mirrors_runs_every_test`, in [`tools/xtask/src/stages/python/tests/suite.rs`](../../../../tools/xtask/src/stages/python/tests/suite.rs), for the Python member; and by `a_change_to_a_crate_of_the_engine_wakes_the_stage_and_runs_the_tests_of_the_engine_alone`, in [`tools/xtask/src/stages/python/tests/built.rs`](../../../../tools/xtask/src/stages/python/tests/built.rs), for the tests of the engine.

## Where a Python test sits

**A Python test sits under `python/tests/`, in the mirror of its source file,** so that a change finds its tests by a path alone.

Held by the stage `pytest`, for a test file outside `tests/`: `a_test_file_outside_tests_is_a_finding_of_a_run_of_every_test`, in [`tools/xtask/tests/verify/python/hidden.rs`](../../../../tools/xtask/tests/verify/python/hidden.rs). Nothing yet holds the mirror's name: a source file with no mirror runs every test, and is no finding.
