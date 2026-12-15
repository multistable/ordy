# ordy

[![ci](https://github.com/multistable/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/multistable/ordy/actions/workflows/ci.yml)

ordy makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs.

It is an alpha: it promises what its [reference pages](https://github.com/multistable/ordy/tree/main/docs/spec/) state, and nothing more ([`docs/versioning.md`](https://github.com/multistable/ordy/blob/main/docs/versioning.md#pre-releases)).

## What it does today

- `ordy check` judges a change in a git repository against its default branch by two rules of its own: no two source files load each other at import, and no source file imports a name that does not exist ([`docs/spec/check.md`](https://github.com/multistable/ordy/blob/main/docs/spec/check.md)). It answers which breaches the change adds and which the base already held, and fails only on a new breach that certain imports make: one that needs an import which may not happen is reported, and passes.
- `ordy check --compat` reads a repository's import-linter contracts instead, and judges each as import-linter 2.15 judges it, save where the page states otherwise, with import-linter's verdicts and exit and a report in its form ([`docs/spec/compat.md`](https://github.com/multistable/ordy/blob/main/docs/spec/compat.md)). It leaves out the files that git ignores, where import-linter reads every file on disk: run it before any step that writes such a file, as an install that writes `_version.py` does, or the two may differ (3.5 of that page).
- A repository declares rules of its own in an `ordy.toml`, or in `[tool.ordy]` of its `pyproject.toml`: which files may not load, or name, which others, and which files load each other in no cycle ([`docs/spec/documents.md`](docs/spec/documents.md)). `ordy check` judges them beside its own two.
- `ordy why`, `ordy reach` and `ordy dependents` prove by which chain one set of files can load another, and list what a set can load or what can load it ([`docs/spec/questions.md`](https://github.com/multistable/ordy/blob/main/docs/spec/questions.md)).
- `ordy impact` decides which tests a change owes, with the chain that says why, which files pull the most, and which changed files no test reaches ([`docs/spec/impact.md`](https://github.com/multistable/ordy/blob/main/docs/spec/impact.md)). Given a fresh recording of a run of the suite, `--recording`, it narrows the run to those tests where the recording explains every path that the change touches; else it runs every test, and says why. `--out` writes the decision and the list of tests to run.
- `ordy profile` counts what the import graph of a repository's working tree holds ([`docs/spec/profile.md`](https://github.com/multistable/ordy/blob/main/docs/spec/profile.md)).
- `ordy describe` prints the program's own command tree.

Each command prints one JSON line, or text with `--human` ([`docs/spec/output.md`](https://github.com/multistable/ordy/blob/main/docs/spec/output.md)).

Not built yet: named parts of a codebase that a rule may speak of, exceptions to a rule, and a run narrowed to the tests that a change owes.

## Try it

At the top of a git repository that holds Python, with [uv](https://docs.astral.sh/uv/):

```sh
uvx --prerelease allow ordy profile --human
uvx --prerelease allow ordy check --human
uvx --prerelease allow ordy check --compat --human  # where the repository holds import-linter contracts
```

To install it, `uv tool install --prerelease allow ordy`, or `pip install --pre ordy` in an environment. The package carries the program alone, built for Linux, macOS and Windows; each [release](https://github.com/multistable/ordy/releases) attaches it as archives too, with their checksums. ordy runs no Python and needs no environment of the repository's.

## Verify a change

```sh
cargo xtask doctor  # every pinned tool against the version in use
cargo xtask verify  # judges a change: exit 0 clean, 1 findings, 2 a tool failed
```

`verify` runs the Rust toolchain that `rust-toolchain.toml` pins, and each tool at the version that `tools/xtask/Cargo.toml` pins; `doctor` names the one that is missing. A finding is one line, `[LINT-ID] path:line: what — fix: how`. [`AGENTS.md`](https://github.com/multistable/ordy/blob/main/AGENTS.md) holds what is true of every file, and [`tools/xtask/AGENTS.md`](https://github.com/multistable/ordy/blob/main/tools/xtask/AGENTS.md) the tool's contract. [`CONTRIBUTING.md`](https://github.com/multistable/ordy/blob/main/CONTRIBUTING.md) says how to send a change.

## How changes are reviewed

Agents write and review most changes, each review held to [`REVIEW.md`](https://github.com/multistable/ordy/blob/main/REVIEW.md), and a change of theirs merges on a green `ci-ok`. One maintainer approves each release and reads every pull request from outside the project before it merges; a change to the files that judge a change waits for two whole reads by agents that did not write it. [`GOVERNANCE.md`](https://github.com/multistable/ordy/blob/main/GOVERNANCE.md) says who decides what.

## Licence

`MIT OR Apache-2.0`, at your option: [`LICENSE-MIT`](https://github.com/multistable/ordy/blob/main/LICENSE-MIT) and [`LICENSE-APACHE`](https://github.com/multistable/ordy/blob/main/LICENSE-APACHE).
