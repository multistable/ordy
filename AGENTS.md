ordy makes a Python codebase's dependency graph a fact that tools and agents can ask: which imports are allowed, which tests a change owes, what the structure costs.
This is the root hub. Read it first; the hub nearest the file you change adds to it.

## Rules

- **Every file states its licence:** an SPDX line where a file can carry a comment, `REUSE.toml` for the rest; all `MIT OR Apache-2.0`, save the copies under `upstream/`, which keep their projects' own, and text or data that a file of ours carries from an upstream test, which states its project's licence on a line of its own or as an item of `REUSE.toml`; so that the licence travels with each file. The stage `reuse` holds that each file states a licence; nothing holds that what was taken states its project's own.
- **Cite only what is in this repository.** Code, hubs and pull requests cite the repository's own files, so that every citation resolves.
- **A suppression names its lint and its reason, in place:** `#[expect(lint, reason = "…")]`, so that it is judged where it sits and fails once stale; a finding let stand is an entry of `known.toml`, a list that only shrinks, which holds a file or a folder past its size and nothing else. Held by Clippy's lints, LINTS-002, KNOWN-001 and `[known]`.
- **A closed sum is matched in full, with no wildcard arm,** so that an alternative added later fails where it is not handled. Held by `wildcard_enum_match_arm` and `match_wildcard_for_single_variants`.
- **No panic that input can reach, and no `unsafe`,** so that a failure is a value its caller sees. `unsafe_code` is denied and UNSAFE-001 holds the word, and `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` are denied outside tests.
- **No answer depends on order:** a hash container is never iterated, so that two runs give the same bytes. Held by `iter_over_hash_type`.
- **A function holds at most 80 lines, a Rust file 500 and a folder 15 Rust files,** so that each is read in one sitting. Held by `too_many_lines`, `STRUCT-001` and `STRUCT-006`.
- **Every public item is documented, and nothing is `pub` that its crate does not publish,** so that a crate's surface is what its docs show. Held by `missing_docs` and `unreachable_pub`.
- **A unit test does no input or output and is deterministic:** the clock is a parameter and nothing sleeps, so that a failure repeats. Held by `disallowed_methods`, whose list is in `clippy.toml`, for the clock, sleep and the two streams; nothing yet for a file.
- **No test is removed, skipped or loosened without a trailer, and every test asserts something,** so that coverage never falls in silence. TEST-016 holds the first, and TEST-017 the second.
- **Nothing prints but the one output** (OUT-001), so that output parses. Held by `print_stdout`, `print_stderr`, `dbg_macro`, `exit` and `disallowed_methods`.
- **Every crate, every folder between a crate and the top, and every member has a hub, an `AGENTS.md`: a header, then `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`, each left out where it does not apply; and no `CLAUDE.md` sits beside one,** because Claude Code then stops reading the hub. Held by GUIDE-001 to GUIDE-003 and GUIDE-009.
- **Change this file in the change that adds or drops a member, or an invariant that is true of every file.**
- **Load the skill that the card `.claude/rules/skills.md` names for the work, before you plan or write,** so that a change starts from the rules as written, never from memory.
- **At a stop an agent is told what `verify --fast` found, and is refused what goes around `verify`:** [the hooks' hub](tools/xtask/src/hook/AGENTS.md).

## Map

<!-- begin generated map -->
- [`crates/`](crates/AGENTS.md): the Rust workspace: every crate of the product, in the folder of its row.
- [`docs/`](docs/AGENTS.md): the one copy of the public prose: the specification and the project's policies.
- [`python/`](python/AGENTS.md): the Python member: the typed package `ordy` and its `ordy.grimp`, a project of its own.
- [`tools/`](tools/AGENTS.md): the repository's own tools: `xtask` judges changes, `model` reads pages, `replay` compares answers.
- [`upstream/`](upstream/AGENTS.md): the published tests of grimp and import-linter, each at a pinned commit, and the ledger that accounts for every one of their test functions.
<!-- end generated map -->

## Commands

```sh
cargo xtask verify  # judges a change: exit 0 clean, 1 findings, 2 a tool failed
```

## Pointers

- [The tool's contract](tools/xtask/AGENTS.md)
- [What ordy is](README.md), [how to run `verify`](CONTRIBUTING.md)
- [What a review reports](REVIEW.md)
- [How to send a change](CONTRIBUTING.md)
- [The skills, one for each kind of work](.agents/skills/)
