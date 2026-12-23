What each build backend's keys state of a project's roots (1.23 to 1.31 of `docs/spec/graph.md`).
A folder of `project-files`; the doc of `mod.rs` says what each file holds.

## Rules

- **What a build backend's keys and files mean is said in this folder alone:** `backend.rs` names each backend, with the one key of a backend that names one folder, and `setuptools.rs`, `hatchling.rs`, `flit.rs`, `poetry.rs` and `maturin.rs` hold a backend's reading each, so that a backend is added, or read otherwise, in one place. Held by nothing yet.
