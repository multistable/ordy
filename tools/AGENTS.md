The repository's own tools: `xtask` judges changes, `model` reads pages, `replay` compares answers.
Members outside the rows: a tool is no part of the product, and each stands in `tools/<name>`.

## Rules

- **A tool sits in `tools/<name>`, is named for its folder, and depends on a crate of the workspace only where `crates/map.toml` lists it; nothing depends on a tool, save in tests on one that the map says so of,** so that no change to the product rebuilds the tool that judges it: `xtask` is given none. Held by MAP-002. Each tool's manifest also states `publish = false`, so that a tool is never published; no lint holds that.

## Map

<!-- begin generated map -->
- [`ordy-model/`](ordy-model/AGENTS.md): the reference model: the plainest reading of the specification, which every fast path is tested against.
- [`replay/`](replay/AGENTS.md): the comparers that hold the engine's answers against recorded ones, and the runner of the specification's cases.
- [`xtask/`](xtask/AGENTS.md): judges a change to the repository, writes the generated files, checks the pinned tools, and answers the hooks, the workflows and a maintainer.
<!-- end generated map -->
- `compare/`: a script, its table of cases and a lock for each tool, and no crate: `compare.py` times ordy beside import-linter, grimp and Tach on public projects, and the workflow `bench.yml` runs it.
