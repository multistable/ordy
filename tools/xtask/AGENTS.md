Judges a change to the repository, writes the generated files, checks the pinned tools, and answers the hooks, the workflows and a maintainer.
A tool, outside the rows: it depends on nothing of the workspace, and nothing depends on it.

## Rules

- **`cargo xtask verify` is the one way a change is judged,** on a laptop and in CI, so that each place gives the same answer. Held by `tests/verify/`.
- **Exit `0` is clean, `1` findings, `2` a tool itself failed, `3` the far side of `semantic` silent, and a finding outranks a failed tool,** so that a caller reads one number: `src/lib.rs` states the contract. Held by `tests/verify/contract.rs`, and `tests/verify/semantic/exits.rs` for `3`.
- **A finding is one line, `[LINT-ID] path:line: what — fix: how`,** so that people, agents and tools read one shape. A tool's own code is its id (`E0425`, cargo's lint as its note names it); `--format json` and `--format github` render the same fields. Held by the tests of `src/finding.rs` and `src/render.rs`.
- **On a laptop `verify` runs what the change affects and no more, and `verify --all` is for the run that must judge everything,** so that a change is judged in seconds; CI runs the rest. What a change affects, and so which tests run: [the hub of `src/affected/`](src/affected/AGENTS.md). `src/lib.rs` says what `--all` runs, and each stage's file when it runs. Held by `changes.rs` and `selection.rs` of `tests/verify/`.
- **The crates that depend on a changed one are CI's,** for the reason `src/stages/standard.rs` gives.
- **A stage that did not run says so, with why, in its note,** so that a skipped stage is never taken for a passed one; a stage that ran adds what it chose and why, where it chose. `src/changed.rs` says the base, and what runs outside git.
- **A stage only decides, and `verify` alone prints and exits,** so that every stage is tested on a fake machine. `verify` rewrites no file: what it writes lives under cargo's target directory. How the stages that run tests keep to it: [the stages' hub](src/stages/AGENTS.md). Held by `rewrite.rs` of `tests/verify/` and the tests of `src/rewrite.rs` and `src/system.rs`.
- **Every stage is reached from `stages::standard`, and from nowhere else,** so that one list is what `verify` runs.
- **A stage reaches programs, files and the clock only through the one `System` value,** so that no test of the crate starts a program, touches a file or reads the time, save the tests that `src/hook/AGENTS.md` and `tests/verify/main.rs` name. Held by the fake of `tests/verify/` and `clippy::disallowed_methods`.
- **A lint enters with a case that must fail,** replayed from a real run by `tests/verify/`, so that it is known to bite; `tests/verify/main.rs` states where each kind keeps its case.
- **Each tool that `verify` runs has one pin, in one home,** so that a laptop and CI run one version: the compiler's, `channel` of the root `rust-toolchain.toml`; the rest, `[package.metadata.pins]` of this crate's `Cargo.toml`. Held by `cargo xtask doctor` (`PIN-001`).
- **`cargo xtask gen` writes the generated files,** so that one command mends a stale one (`[gen]`), an output only grows (`OUT-003`), judged against the base's schemas where the newest release publishes their format and, by the stage `released`, the goldens against the newest release's, and a format has one schema (`[schemas]`): `src/gen/mod.rs` states the contract; `release` writes `CHANGELOG.md` too. Held by `tests/verify/gen.rs`.
- **A message says what happened, and its fix what to do, each in full sentences with identifiers in backticks,** so that a finding needs nothing beside it. No "please", "sorry", "illegal", "bad", "soon", "new" or "currently".

## Map

<!-- begin generated map -->
- [`src/affected/`](src/affected/AGENTS.md): what a change affects in the Rust workspace: which crates, and so which tests.
- [`src/changelog/`](src/changelog/AGENTS.md): holds the changelog as data: the files of `changes/`, the table of surfaces and what a change owes.
- [`src/ci/`](src/ci/AGENTS.md): what the workflows under `.github/workflows/` ask of the tool, so that each of their decisions is code with tests and no YAML.
- [`src/hook/`](src/hook/AGENTS.md): the hooks of a coding harness, as one command of the tool.
- [`src/known/`](src/known/AGENTS.md): known findings and the two trailers: `known.toml` only shrinks, and a change that grows it, or removes, skips or loosens a test, names what it admits.
- [`src/land/`](src/land/AGENTS.md): judges a pull request and lands it on `main`, squashed at the head that was judged: `cargo xtask land`.
- [`src/map/`](src/map/AGENTS.md): the map lint: holds every crate to `crates/map.toml`, by what its manifest declares and never by its source.
- [`src/rules/`](src/rules/AGENTS.md): holds the sizes and names of a crate's files and folders, its inheritance of the workspace's lints, and a test's time allowance.
- [`src/semantic/`](src/semantic/AGENTS.md): asks a model, through `perch`, what no lint can answer about a change, with `cargo xtask semantic`.
- [`src/stages/`](src/stages/AGENTS.md): the stages that `verify` runs over this repository, and what they share: starting a tool, and telling a tool's findings from its failure.
- [`src/syntax/`](src/syntax/AGENTS.md): reads the syntax of Rust and Python texts with ast-grep, for every part that judges source.
- [`src/upstream/`](src/upstream/AGENTS.md): the upstream lint, `UPSTREAM-001`: holds the ledger, the copies and their pins to each other and to the base of a change.
<!-- end generated map -->

## Language

Owns:

- **lint**: an invariant that a tool holds over a change, named by the id its findings carry.
- **finding**: one thing wrong with a change: a lint's id, a path and a line, what happened, and the fix.
- **own finding**: a finding of a stage, a command or the tests of the tool that no lint holds, under its own word, as `[map]`.
- **tool failure**: a tool that could not do its work, which is never the change's fault.
- **stage**: one part of `verify`: it holds lints, or it runs tests.
- **outcome**: what a stage or a run found, and which tools failed.
- **note**: a line on standard error that moves no exit code.
- **verdict**: the answer of `ci-ok`, from a run's list of jobs.
- **pin**: the exact version of an outside thing that the tree fixes: a tool's release, as its one home states it, or a copy's repository, tag, commit and omitted files.
- **changed set**: every path that differs from the base, committed or not, and every untracked file that git does not ignore.
- **generator**: a crate's example that writes files the repository commits, one item of `GENERATORS`.
- **generated file**: what a generator writes, never edited by hand.
- **map**: `crates/map.toml`, which says what each row, context and layer of the workspace may depend on.
- **hub**: an `AGENTS.md`, which says what its part is and what holds there.
- **part**: what a hub describes: the repository, a member, a row, a context, a layer, a crate, or a folder of a crate.
- **class**: one of the five kinds of hub, which sets its allowance and whether it carries `## Language`.
- **allowance**: the most that a thing may hold or take: a hub's lines and tokens, a token being four characters, or a test's seconds.
- **chain of hubs**: what an agent reads on its way to a file: the root hub, each hub above, and the hub itself.
- **known finding**: a finding that `known.toml` records with its reason; `verify` does not report it.
- **entry**: one item of `known.toml`: a lint, a key and a reason.
- **trailer**: a `Key: value` line in the last paragraph of a commit's message, as git reads it.
- **oracle**: what a test asserts with, as `src/stages/source/oracle.rs` lists: an assertion, an expected panic, or a call whose name opens with `assert`.
- **skip**: an attribute that keeps a test from running or from being compiled, known by its text.
- **held path**: a file, a folder or a pattern whose change lands only on a whole read, `first` or `second`, and a last record line of its head.

Reads from [`../../upstream/AGENTS.md`](../../upstream/AGENTS.md): copy and ledger; from [`../../docs/AGENTS.md`](../../docs/AGENTS.md): surface, waiting file and release entry.

Translates at: each file under `src/stages/`, and `src/gen/report.rs`, where a tool's own report becomes findings; `src/map/workspace.rs`, where cargo's description of the workspace becomes its members.

Never says: door, for `verify`; rule, for a lint; check, for a stage; debt, for a finding that is let stand; budget, for an allowance; error, for a finding; gate, for a stage.

Synonyms to avoid: problem and violation, for finding.

## Commands

```sh
cargo xtask verify  # what the change affects
cargo xtask verify --base main  # the change measured against a commit
cargo xtask verify --fast  # the stages that hold lints
cargo xtask verify --tests  # the stages that run tests
cargo xtask verify --format json  # the same findings as JSON, one a line; or `github`
cargo xtask gen  # every generated file; `--check` writes none
cargo xtask doctor  # every pinned tool against the version in use
cargo xtask explain MAP-001  # a lint's row of the table, or an own finding's hub
cargo nextest run -p xtask  # this crate's tests alone
cargo nextest run -p xtask -E 'binary(verify) & test(/^lints::/)'  # the planted faults' cases
uvx --from 'reuse[charset-normalizer]==PIN' reuse lint --lines  # every file's licence, PIN being `reuse` of the pins
```

## Pointers

- [`src/lib.rs`](src/lib.rs), the contract
- [`ORIGIN.md`](ORIGIN.md), where the tool began
