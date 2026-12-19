The Python member: the typed package `ordy`, a project of its own.
A member outside the workspace. It holds the package's version, the extension module that it loads, the graph it opens, grimp's graph of modules over it and two plugins of pytest, and no logic that a crate of `crates/` could hold.

## Rules

- **`cargo xtask verify` judges this member as it judges the crates:** its format, its lints, its types, its boundaries and the tests a change affects, each a stage that runs when a change touches `python/`, so that Python is held from its first file. `../tools/xtask/src/stages/python/mod.rs` states the stages.
- **Every tool runs through `uv run --locked`,** so that `uv.lock` is each tool's one pin and `uv` alone is installed: `pyright` brings its own Node runtime through the lock. `uv` is pinned in `../tools/xtask/Cargo.toml`, which `cargo xtask doctor` holds (`PIN-001`), and `required-version` of `pyproject.toml` repeats that pin, so that uv refuses any other.
- **The tests import the package as it would ship, and never from `src/`:** the stage `pytest` builds the package's wheel with maturin, at its pin in `../tools/xtask/Cargo.toml`, which lies inside the range of `[build-system]`, written in the one form that is read, `maturin>=<lower>,<<upper>`; installs it into a folder under cargo's target directory that it empties first, and gives pytest that folder alone, so that a test passes only on what this wheel holds. Nothing that it builds lands in the tree, and a finding's fix names pytest run by hand on that folder. It builds and installs the wheel whenever it runs: for a change that touches `python/`; on every test, for one that touches `../crates/hosts/pymodule/`, a file of the workspace's build, or the manifest that holds maturin's pin; and always in CI's run. One run at a time does all of this in a tree: a second waits for the stage's lock. `../tools/xtask/src/stages/python/wheel.rs` states the steps.
- **uv installs the tools and never this project,** `package = false`, so that no tool waits for a Rust build; and it never resolves the program's distribution, `ordy`, `exclude-dependencies`, so that no package index is asked for it. The wheel states the package's version and requires that distribution at it: held by `test_the_distribution_states_the_package_s_version_and_requires_the_program_at_it`.
- **The package's version is the program's, as Python's index spells it, stated in three places that `cargo xtask release` raises together:** `VERSION` of `src/ordy/version.py`, and the project's own version and the program's that it requires in `pyproject.toml`. Its one home is the workspace's manifest, `../Cargo.toml`, which the tests read and spell for the index with `spelled`, `0.1.0-alpha.1` as `0.1.0a1`: held by `test_the_package_states_the_workspace_s_version`.
- **`src/ordy/native.py` alone loads the extension module, at first need, not at an import, and refuses one built from another version, as the index spells it,** so that a wheel is one build and imports load none. Held by `tests/test_native.py`, `tests/test_graph.py`.
- **The stub `src/ordy/_native.pyi` declares exactly the names that the extension module has,** so that pyright, which reads the stub, judges what ships. Held by `test_the_stub_declares_exactly_the_names_that_the_extension_module_has`.
- **`LICENSE-APACHE`, `LICENSE-MIT` and `NOTICE` here are copies of the files at the top,** since a wheel takes its licence files from its own project's folder alone. Held by `each_licence_text_under_python_is_the_file_at_the_top_byte_for_byte`, in `../tools/xtask/tests/verify/python/licences.rs`; that the wheel carries the three, each as the top holds it, by the test of `tests/test_distribution.py`.
- **What would ship is built by the release's workflow, [`../.github/workflows/release.yml`](../.github/workflows/release.yml), a dry run that publishes nothing unless a run from `main` asks for an alpha and the owner approves it, and this package, `ordy-api`, is never published,** so that a release is proved before one is made: for every target that the versioning page's floors name, it builds this wheel, one more for free-threaded CPython 3.15, and the program's, `ordy`, from [`../pyproject.toml`](../pyproject.toml), each with its source distribution and the third-party notices; holds each wheel to exactly the platform tags of its floor; remaps every path of the build, and is red where an artefact, unpacked to any depth, holds a root that a runner noted, in any form that its step's comment names; leaves out maturin's bill of materials, which names each crate by the folder that it was built in; and installs each wheel on a runner of its system and runs it, the free-threaded one with this member's test of the GIL. The tests here run on the stage's own wheel, a debug build, on the one Python of uv's environment; one that needs another version runs it as a child (`tests/conftest.py`). Held by `../tools/xtask/tests/verify/ci/release/`.
- **The tests of `ordy.grimp` run the tree's program `ordy`,** so that each builds a drawn tree's graph with this build: the stage `pytest` builds it in cargo's target directory and names it in `ORDY_TEST_PROGRAM`, which `tests/grimp/conftest.py` installs as the distribution's program, and fails without. Held by `../tools/xtask/tests/verify/python/wheel.rs`.
- **What the recorder cannot hear widens the answer,** so that `ordy impact` owes more tests, never fewer: it leaves the path or the test out, credits the run, or writes nothing. Held by `tests/test_recording.py` and `tests/test_recorder.py`.
- **The recorder raises nothing into the suite it hears and changes nothing there, save as recorder.md 5 says,** as it runs in it. Held by `tests/test_uses.py`, `tests/test_recorder.py`.
- **`pyproject.toml` is the one configuration of every tool,** so that `verify` and a run by hand judge alike: `verify` gives each tool that file, and a `ruff.toml`, a `pyrightconfig.json`, an `.importlinter`, a `pytest.ini` or the like beside it is a finding of that tool's stage.
- **Every file is laid out by `ruff format` and passes every rule family of ruff,** less the exceptions that `pyproject.toml` lists, each with its reason, so that style is settled by a tool. Held by the stages `ruff-format` and `ruff`.
- **Every file opens with its SPDX line,** so that the licence travels with it. Held by ruff's `CPY001` and the stage `reuse`.
- **A suppression names its code, on the line it applies to:** `# noqa: CODE` for ruff and `# pyright: ignore[rule]` for pyright, so that it is judged where it sits and fails once stale. Held by ruff's `PGH003`, `PGH004` and `RUF100`, and by pyright's `reportUnnecessaryTypeIgnoreComment`. A comment on the line above says why, which `LINTS-002` holds.
- **Every name is typed, and pyright passes in strict mode over `src/` and `tests/`,** so that a caller's editor and the package agree. Held by the stage `pyright`.
- **A module of `ordy` imports only the modules below it,** in the one order that the contract of `pyproject.toml` lists, and every module has its layer of the contract there, so that the package's layering is a fact. Held by the stage `import-linter`.
- **The source file `src/ordy/<folders>/<name>.py` is tested by its mirror, `tests/<folders>/test_<name>.py`,** so that a change finds its tests: `verify` runs the mirror of each source file a change touches and each test file it touches, and every test when any other file of the member changes; `verify --all` runs every test. `../tools/xtask/src/stages/python/selection.rs` states the choice.
- **A test is a free function whose docstring gives one line, a `Scenario:` and an `Expected behavior:` list, and it names the exact value it expects,** so that a failure says what broke. Ruff's `D103` holds that there is a docstring; `TEST-005` holds its three parts and `TEST-017` that the test asserts, both in the stage `source` (`tools/xtask/tests/verify/source/`).
- **A test has 4 seconds:** one that takes 2 is named in the run's list of durations, and one past 4 fails, so that the suite stays fast. Held by `timeout` and `addopts` of `pyproject.toml`, through the stage `pytest`.
- **Every test that the member holds runs,** so that a test kept out of a run never passes for one that ran: none is skipped, deselected or expected to fail, and each test file holds a case of the run's report. Held by the stage `pytest`.

## Language

Owns:

- **mirror**: the test file of one source file, found by its path alone.
- **recorder**: the plugin of pytest that records a run, as [its page](../docs/spec/recorder.md) states.
- **selection**: the plugin of pytest that runs the tests a decision owes, as [its page](../docs/spec/selection.md) states.
- **starter**: whoever the recorder credits with every file, as 3.5 and 4.1 of its page say.
- **start-up file**: `ordy-recorder.pth` or `.start`, which the wheel installs to hear a child (recorder.md 4.9).

Reads from below: the words of the engine, each defined by the crate that holds it under `crates/`. An actor, a use and what explains a path are the impact page's. This member coins none of them.

Reads from import-linter: contract, its own word for one statement in `pyproject.toml` of which modules may import which; and layer, its own word for a module's place in a contract's order, above the modules it may import, written here "a layer of the contract".

Reads from grimp 3.20: the names of `ordy.grimp` and their words, module, squashed module, chain, layer, container, route and the like, each grimp's own, as section 6 of [its page](../docs/spec/python.md) states them.

Reads from Python's packaging: distribution, what an installer installs under one name and one version, and wheel, the built archive of a distribution. Its specifications define both, and this member owns neither.

Never says: crate, `mod` or "depends on", for Python. Here the words are a package, a module and an import.

## Commands

```sh
cargo xtask verify  # this member's stages, when the change touches `python/`
uv run ruff format  # lays every file out
uv run ruff check  # the lints
uv run pyright  # the types
PYTHONPATH=src uv run lint-imports  # the boundaries
PYTHONPATH=../target/xtask/site/python uv run pytest tests/test_version.py  # one file's tests, once the stage installed the wheel
ORDY_TEST_PROGRAM=../target/debug/ordy PYTHONPATH=../target/xtask/site/python uv run pytest tests/grimp  # grimp's tests, with the tree's program
uv lock  # the lock file, after `pyproject.toml` changes
```

## Pointers

- [`pyproject.toml`](pyproject.toml), the configuration of every tool and the exceptions
- [`../tools/xtask/src/stages/python/mod.rs`](../tools/xtask/src/stages/python/mod.rs), the stages that judge this member
- [`../crates/hosts/pymodule/AGENTS.md`](../crates/hosts/pymodule/AGENTS.md), the extension module's crate
- [`../tools/xtask/AGENTS.md`](../tools/xtask/AGENTS.md), the tool's contract
