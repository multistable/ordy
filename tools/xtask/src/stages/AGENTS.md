The stages that `verify` runs over this repository, and what they share: starting a tool, and telling a tool's findings from its failure.
A folder of `xtask`: the stages that run the toolchain's own tools, cargo-deny and `reuse`, and the folders of the stages `guides` and `source` and of the Python member's stages.

## Rules

- **The workspace's lints are set once, in `[workspace.lints]` of the root `Cargo.toml`, and each is denied,** so that `cargo clippy` alone gives `verify`'s answer. Every crate inherits them: `cargo::missing_lints_inheritance` refuses a manifest with no `[lints]`.
- **The stages that run tests start their programs without each variable of `../rewrite.rs`,** a variable that tells a test to write its goldens again, and when one was set and tests ran, the last note says so. The tree's cargo configuration sets none of them: a key for one under `[env]` of `.cargo/config.toml`, of the file of that name with no `.toml`, or of a file that either includes is `[rewrite]`, at its line, and no test is started. Not judged: a `runner` in the tree's cargo configuration can still set such a variable, and so can a test's own code; the configuration that cargo reads outside the tree is the caller's, like the shell. Held by `rewrite.rs` of `../../tests/verify/` and the tests of `../rewrite.rs` and `../system.rs`.

## Map

<!-- begin generated map -->
- [`guides/`](guides/AGENTS.md): the lints on the hubs, the `AGENTS.md` files that an agent reads from the root down to where it works: the stage `guides` of `verify`.
- [`python/`](python/AGENTS.md): the five stages that judge the Python member, `python/`.
- [`source/`](source/AGENTS.md): holds the lints that read the syntax of the tree's own source: a test's oracle and its scenario, the word `unsafe`, and a suppression's form.
<!-- end generated map -->
