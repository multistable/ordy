The Python member, `python/`: the five stages that judge it, and what they share.

## Rules

- **Each tool starts through `uv run --locked`, in the member's folder,** so that the member's lock file is its pin; what a run writes is kept under the target directory. Held by `../../../tests/verify/python.rs`.
- **The tests run on the package's wheel, built by the pinned maturin and installed under the target directory, beside the tree's program `ordy`, built in a target directory of its own so that no stage replaces it, named in `ORDY_TEST_PROGRAM` for the tests that run it, which `../../../../../python/tests/conftest.py` installs and fails without,** so that they judge what ships, and a change to its build runs them all; see `wheel.rs`. Held by `../../../tests/verify/python/wheel.rs`.
- **The tests run on the environment's Python, and on the oldest that `requires-python` states where the change touches the member or is unknown, as in CI, the same tests on both, each run proving its Python,** so that what an older Python refuses is red before its release; see `floor.rs`. Held by `../../../tests/verify/python/floor.rs` and `both.rs` there.
- **Each tool is given the member's `pyproject.toml` as its one configuration,** so that no file beside it changes an answer; such a file is a finding of its tool, a row of `configuration.rs`. Held by `../../../tests/verify/python/pinned.rs`.
- **A stage starts its tool without each variable that would choose what runs:** uv without those of `uv.rs`, pytest without `PYTEST_ADDOPTS`, `PYTEST_PLUGINS` and the variables of `../../rewrite.rs`, pyright without those of `types.rs`, so that the caller's shell hides no test and moves no version. Held by `hidden.rs` and `pinned.rs` there.
- **A change's tests are the mirrors of the source files it touches and the test files it touches; any other file of the member runs every test,** so that a narrow run is never narrower than the change. See `selection.rs`. Held by `tests/suite.rs`.
- **Each test file that a run was asked for is owed a case of its report, and no test is skipped, deselected or expected to fail,** so that a test kept out never passes for one that ran. Not judged: one test that a hook drops from a file whose others ran. Held by `hidden.rs`.
- **A tool that fails and reports nothing has failed, and so has a passing run of pytest with no count, Python or report,** so that what cannot be read never passes. Held by those three.
- **A stage of the member enters with a change that real runs judged,** recorded under `../../../tests/verify/cases/python/`, and a replay starts each command as recorded.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/python/)'  # the stages' tests and the recorded cases
```
