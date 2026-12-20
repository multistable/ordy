The Python member, `python/`: the five stages that judge it, and what they share.

## Rules

- **Each tool starts through `uv run --locked`, in the member's folder,** so that the member's lock file is its pin; what a run writes is kept under the target directory, never in the tree. Held by `../../../tests/verify/python.rs`.
- **The tests run on the package's wheel, built by the pinned maturin and installed under the target directory, beside the tree's program `ordy`, built in a target directory of its own so that no stage running at once replaces it, named in `ORDY_TEST_PROGRAM` for the tests of `ordy.grimp`, which `../../../../../python/tests/grimp/conftest.py` installs and fails without,** so that they judge what ships, and a change to what it is built from runs them all; see `wheel.rs`. Held by `../../../tests/verify/python/wheel.rs`.
- **The tests run on the newest Python that uv has, and again on the oldest that `requires-python` states where the change touches the member or is unknown, as in CI,** so that code that an older Python refuses is red before it is released; `floor.rs` reads that version, which no other file states for it. Held by `../../../tests/verify/python/floor.rs`.
- **Each tool is given the member's `pyproject.toml` as its one configuration,** so that no file beside it changes an answer; such a file is a finding of its tool, one row of `OTHERS` in `configuration.rs`. Held by `../../../tests/verify/python/pinned.rs`.
- **A stage starts its tool without each variable that would choose what runs:** pytest without `PYTEST_ADDOPTS`, `PYTEST_PLUGINS` and the variables of `../../rewrite.rs`, pyright without the four of `UNSET` in `types.rs`, so that the caller's shell hides no test and moves no version. Held by `../../../tests/verify/python/hidden.rs`, and `pinned.rs` beside it.
- **A change's tests are the mirrors of the source files it touches and the test files it touches; any other file of the member runs every test,** so that a narrow run is never narrower than the change. `selection.rs` states it. Held by the tests of `tests/suite.rs`.
- **Each test file that a run was asked for is owed a case of the run's report, and no test is skipped, deselected or expected to fail,** so that a test kept out never passes for one that ran. Not judged: one test that a hook drops from a file whose other tests ran. Held by that `hidden.rs`.
- **A tool that ends with a failure and reports nothing has failed, and so has a passing run of pytest with no count or no report,** so that what cannot be read never passes. Held by those three.
- **A stage of the member enters with a change that real runs judged,** recorded under `../../../tests/verify/cases/python/` with each tool's command, and a replay must start each command as recorded.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/python/)'  # the stages' tests and the recorded cases
```
