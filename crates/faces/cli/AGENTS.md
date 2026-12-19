The command tree: its leaves, the reading of a command line, and the rendering for a person. It returns the output, and never prints.
A crate of the row `faces`. It depends on `formats`, `run`, `spelling` and `written` alone of the workspace; its words are the `### cli` block of [`../AGENTS.md`](../AGENTS.md).

## Rules

- **A leaf is one item of `tree()`, in `src/answer/leaves.rs`, and one folder of `src/`,** with the same roles in each: `leaf.rs` for what it declares, `args.rs` for how its words become arguments, `run.rs` for what it returns, `tests.rs`; `why`, `reach` and `dependents` share all but `leaf.rs`, with `next.rs`, in `src/question/`, so the census reads every leaf from one list, and a leaf is found by its name.
- **`line` reads the options of what each command `takes`,** so another leaf's option is refused as unknown. Held by `src/question/tests.rs`.
- **A leaf lists every reason that a line to it can meet, and states a line for each but the current folder's (`Command::meeting_here`),** so that no refusal is declared and never seen. Held by `tests/it/census.rs`, each of whose checks must find a leaf of `tests/it/planted.rs`.
- **`answer` is the one way in:** it reads the command line, runs the leaf and returns an `Answered`, as its doc says. A leaf returns its outcome with the `args` it was given.
- **The folders depend in one direction: `tree`, then `line`, `describe`, `profile`, `check` and `question`, then `why`, `reach`, `dependents` and `impact`, then `answer`; `human` reads `formats` alone,** so no two folders need each other.
- **A golden is written by one test alone, and never by hand or by `cargo xtask verify`:** [`cases-and-goldens.md`](../../../.agents/skills/writing-tests/references/cases-and-goldens.md) states how, and what holds it. The stage `released` of `verify` runs `examples/released.rs`, which judges each golden against the newest release's schemas (`OUT-003`).
- **The census answers each stated line over a stand-in; the host answers each again over the engine that the program composes,** so that an example or a refusing line that only the stand-in can answer fails a test. Held by `../../hosts/ordy/tests/it/lines.rs`, on a tree that `git` made.
- **The census's validator, `jsonschema`, is a dependency of the tests and of that example alone, pinned exactly,** so that no program ships it.

## Commands

```sh
cargo nextest run -p ordy-cli  # the unit tests, the census and the goldens
cargo nextest run -p ordy-cli -E 'binary(it)'  # the census and the goldens alone
GOLDENS=overwrite cargo nextest run -p ordy-cli -E 'test(/golden_in_both_forms/)'  # writes the goldens again
```

## Pointers

- [`tests/it/census.rs`](tests/it/census.rs), each check of the census; [`tests/it/planted.rs`](tests/it/planted.rs), the leaves it must find
- [`tests/it/goldens/`](tests/it/goldens/json/tree.json), the goldens, a folder for each form
