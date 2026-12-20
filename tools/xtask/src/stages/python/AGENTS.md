The five stages that judge the Python member, `python/`.

## Rules

- **Each tool starts through `uv run --locked`, in the member's folder,** so that the member's lock file is its pin; what a run writes is kept under the target directory. Held by `../../../tests/verify/python.rs`.
- **The tests run on the package's wheel, built by the pinned maturin, beside the tree's program `ordy`, built where no other stage replaces it and named in `ORDY_TEST_PROGRAM` for the tests that run it, which `../../../../../python/tests/conftest.py` installs and fails without,** so that they judge what ships; see `wheel.rs`. Held by `../../../tests/verify/python/wheel.rs`.
- **The tests run on the environment's Python, and for a change of the member or an unknown one, as CI's, the same tests on the oldest of `requires-python`, each run proving its Python,** so that what an older Python refuses is red before its release; see `floor.rs`. Held by `floor.rs` and `both.rs` of `../../../tests/verify/python/`.
- **Each tool is given the member's `pyproject.toml` as its one configuration,** so that no file beside it changes an answer; such a file is a finding (`OTHERS`). Held by `../../../tests/verify/python/pinned.rs`.
- **A stage starts its tool without each variable that would choose what runs:** those of `uv.rs`, pytest's `UNSET` and those of `../../rewrite.rs`, pyright's of `types.rs`, so that the caller's shell hides no test and moves no version. Held by `hidden.rs` and `pinned.rs` there.
- **A change's tests are the test files it touches, the mirrors of the source files it touches and, for a crate that the wheel or the program is built from, those of the engine; any other file of the member or of the build runs every test,** so that a narrow run is never narrower than the change; see `selection.rs`. Held by `tests/built.rs`, `tests/suite.rs`.
- **A test's time is judged by `../../rules/time.rs`, as that of a test of Rust is,** so that a busy machine fails none; see `timed.rs`. Held by `../../../tests/verify/python/timed.rs`.
- **Each test file that a run was asked for is owed a case of its report, and no test is skipped, deselected or expected to fail,** so that a test kept out never passes for one that ran. See `held.rs`. Held by `hidden.rs`.
- **A tool that fails and reports nothing has failed, and so has a passing run of pytest with no count, Python or report,** so that what cannot be read never passes. Held by those three.
- **A stage of the member enters with a change that real runs judged,** recorded under `../../../tests/verify/cases/python/`, and a replay starts each command as recorded.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/python/)'  # the recorded cases among them
```
