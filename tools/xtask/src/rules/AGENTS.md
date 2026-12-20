Holds the sizes and names of a crate's files and folders, its inheritance of the workspace's lints, and a test's time allowance.
A folder of `xtask`, named for the rules of a crate's shape: the stages `sizes`, `inheritance` and `tracked`, and the allowance that the stages `nextest` and `pytest` apply.

## Rules

- **A Rust file holds at most 500 lines, and a folder at most 15 Rust files directly,** so that each is read in one sitting (`STRUCT-001`, `STRUCT-006`). A finding states its size as the number after `holds `. Held by the tests of `size.rs`.
- **No Rust file and no folder of a crate is named `utils`, `helpers`, `common`, `misc`, `models` or `handlers`,** so that a path says what it holds (`NAME-004`). A crate's own folder and the rows above it are not judged. Held by the tests of `name.rs`.
- **No folder holds a `mod.rs` and nothing else,** so that a folder exists because something lives in it (`STRUCT-009`). Held by the tests of `lone.rs`.
- **A crate's own `lints` inherit the workspace's,** so that no crate escapes them (`LINTS-001`); a manifest with no `lints` is cargo's `missing_lints_inheritance`, and one that cannot be read is cargo's to refuse. Held by the tests of `inherit.rs`, and by `../../tests/verify/rules/inheritance.rs` for a manifest that cannot be read.
- **A test of Rust or of Python runs 4 seconds at most, and is timed again alone before it is a finding,** so that a busy machine fails none (`TEST-027`): `time.rs` says what runs. Held by the tests of `time.rs`, and by `../../tests/verify/rules/time.rs` and `../../tests/verify/python/timed.rs` for what each stage starts.
- **`sizes` and `inheritance` read the names, line counts and manifests of the crates that a change affects, never syntax,** so that they cost a listing. Each lint has a stand-in recorded under `../../tests/verify/cases/rules/`, replayed by `../../tests/verify/rules/`.
- **Git ignores no tracked file, by the tree's own `.gitignore` files alone,** so that each tool reads what the others read (`TREE-001`). Held by `../../tests/verify/rules/tracked.rs`.
- **No part of a tracked path opens with `-`,** so that no program takes a name for an option (`TREE-002`). Held by the tests of `tracked.rs`, and by `../../tests/verify/rules/tracked.rs` for the whole tree, judged on any change.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^rules::/)'  # this folder's tests and its recorded cases
```
