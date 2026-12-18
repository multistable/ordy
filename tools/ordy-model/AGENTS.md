The reference model: the plainest reading of the specification, which every fast path is tested against.
A tool, outside the rows: it depends on nothing of the workspace, and a crate or a tool depends on it in its tests alone.

## Rules

- **The pages come first:** [`graph.md`](../../docs/spec/graph.md), [`selector.md`](../../docs/spec/selector.md), [`rules.md`](../../docs/spec/rules.md), [`documents.md`](../../docs/spec/documents.md), sections 2 and 3 of [`init.md`](../../docs/spec/init.md), section 3 of [`questions.md`](../../docs/spec/questions.md) and section 2 of [`impact.md`](../../docs/spec/impact.md) state what the model reads, and each page's last section names the test of each statement, so that the model never answers what no page states.
- **Every answer is a set or a sorted list,** so that no answer depends on the order in which anything was given. Held by `no_answer_depends_on_order`.

## Map

<!-- begin generated map -->
- [`src/laws/`](src/laws/AGENTS.md): the laws of the three pages, each a property of any `Implementation` on random graphs and rules, and the harness that runs one.
- [`src/recorded/`](src/recorded/AGENTS.md): the answers of Python itself, recorded as cases: what Python loads for one import statement of one file of a small tree, on one order of the tree's roots, read from the committed text of `tools/ordy-model/tests/python/`.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p ordy-model  # the model's tests, and every law on it and on its wrong implementations
cargo run -p ordy-model --example record -- <python> --check  # a maintainer's: records again with the interpreter at that path, and compares each file of `tests/python/` byte for byte; without `--check` it writes them
```
