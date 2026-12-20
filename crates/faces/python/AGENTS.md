What Python meets: a frozen graph, opened again from the bytes of its snapshot and read, never changed, the questions asked of it, and grimp's graph of its modules (`docs/spec/python.md`); and a decision's record, which the selection reads (`docs/spec/selection.md`).
A crate of the row `faces`, which the extension module of `crates/hosts/pymodule` links. It depends on `run` and `formats` alone of the workspace; its words are the `### python` block of [`../AGENTS.md`](../AGENTS.md).

## Rules

- **A class that Python meets is frozen, and no method of it changes what it holds,** so that a graph opened is read as the program wrote it, as long as Python holds it. `Graph` holds `run`'s `Opened`, and gives its files. Held by `../../../python/tests/test_graph.py`.
- **A question is asked through `Opened::select`, `why`, `reach` and `dependents` alone, and its answer handed as tuples of the published language's own words,** so that Python answers as the commands do and the package only names the fields. A question refused is a `ValueError` whose arguments are the published refusal's reason, code, message, details and fix, and the nearest sets; an argument that is no text raises Python's own error. Held by `../../../python/tests/test_graph.py`.
- **`ModuleGraph` holds compat's module graph, built by `Opened::modules`, and answers its queries as compat answers them,** so that the package only names them as grimp does. A query refused is a `ValueError` whose arguments are the refusal's word, `absent`, `squashed`, `shared`, `no_container`, `two_layers` or `invalid_expression`, and what it names, and so is a graph not built, `not_a_package`, `unknown_package`, `inside_package` or `unbuilt_module_graph`; the package maps each to grimp's exceptions. Held by `../../../python/tests/grimp/`.
- **The face adapts and reads nothing of the process: the module reads the file, and the face is handed its bytes,** so that what opens a graph is `run`'s `Opened::read` alone. Bytes that open none are a `ValueError` whose first argument is the word that the package names in its refusal, `foreign`, `other_layout` or `damaged`. Held by `../../../python/tests/test_graph.py` and `../../contexts/engine/application/run/src/opened/tests.rs`.
- **A decision's record is read by `formats`' `Decision::read` alone, and held frozen,** so that the selection reads it as the program writes it. A line that it refuses is a `ValueError` whose argument is the reader's statement. Held by `../../../python/tests/test_selection.py`.
- **PyO3 enters the workspace through this crate and the extension module alone,** as the module's hub says (MAP-006).
- **The crate has no test in Rust,** as the module has none: a test's program would need Python's own library to link. What it adapts is tested in `run`, and its classes from Python, on the wheel that the stage `pytest` builds.

## Commands

```sh
cargo check -p ordy-python  # the crate alone
```

## Pointers

- [`../../hosts/pymodule/AGENTS.md`](../../hosts/pymodule/AGENTS.md), the module that links it
- [`../../../docs/spec/python.md`](../../../docs/spec/python.md), what the package states
