What Python meets: a frozen graph, opened again from the bytes of its snapshot and read, never changed (`docs/spec/python.md`).
A crate of the row `faces`, which the extension module of `crates/hosts/pymodule` links. It depends on `run` alone of the workspace; its words are the `### python` block of [`../AGENTS.md`](../AGENTS.md).

## Rules

- **A class that Python meets is frozen, and no method of it changes what it holds,** so that a graph opened is read as the program wrote it, as long as Python holds it. `Graph` holds `run`'s `Opened`, and gives its files. Held by `../../../python/tests/test_graph.py`.
- **The face adapts and reads nothing of the process: the module reads the file, and the face is handed its bytes,** so that what opens a graph is `run`'s `Opened::read` alone. Bytes that open none are a `ValueError` whose first argument is the word that the package names in its refusal, `foreign`, `other_layout` or `damaged`. Held by `../../../python/tests/test_graph.py` and `../../contexts/engine/application/run/src/opened/tests.rs`.
- **PyO3 enters the workspace through this crate and the extension module alone,** as the module's hub says (MAP-006).
- **The crate has no test in Rust,** as the module has none: a test's program would need Python's own library to link. What it adapts is tested in `run`, and its classes from Python, on the wheel that the stage `pytest` builds.

## Commands

```sh
cargo check -p ordy-python  # the crate alone
```

## Pointers

- [`../../hosts/pymodule/AGENTS.md`](../../hosts/pymodule/AGENTS.md), the module that links it
- [`../../../docs/spec/python.md`](../../../docs/spec/python.md), what the package states
