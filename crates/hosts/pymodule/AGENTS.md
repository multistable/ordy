The extension module that the Python package loads: it composes what Python may call, and holds no logic.
A crate of the row `hosts`, whose caller is Python. It depends on the face `python` alone of the workspace.

## Rules

- **The module composes and decides nothing,** so that every behaviour is tested in the crate that owns it. It exposes `version`; `graph`, which reads a snapshot's file whole and hands its bytes to the face; `decision`, which hands a decision's line to the face; and the face's classes `Graph` and `Decision`.
- **Python finds it as `ordy._native`:** the name is stated here, in `module-name` of [`python/pyproject.toml`](../../../python/pyproject.toml), and by the package's stub, which a Python test holds to the names that this module has.
- **Its version is the workspace's, and the package refuses a module built from another as it loads it.** Held by [`python/tests/test_native.py`](../../../python/tests/test_native.py).
- **It is built on Python's stable ABI from 3.11, and its build reads no Python of the machine:** [`pyo3-config.txt`](pyo3-config.txt), named by `PYO3_CONFIG_FILE` in [`.cargo/config.toml`](../../../.cargo/config.toml), gives PyO3 its configuration, and `build.rs` the link arguments. A caller that sets the variable replaces the file, as maturin does.
- **A build that is not on the stable ABI sets `PYO3_CONFIG_FILE` to a file of its own,** since it would read the tree's in silence, and build as for 3.11. `PYO3_PRINT_CONFIG=1` shows what a build read.
- **`cargo xtask` starts maturin without the tree's `[env]`,** which cargo gives to a program that `cargo run` starts too, so that the wheel is built as maturin builds it by hand. Held by [`wheel.rs`](../../../tools/xtask/tests/verify/python/wheel.rs).
- **Each crate of PyO3 enters the workspace through this crate and the face `python` alone:** `pyo3`, and the four that it brings. Held by `MAP-006`, from the row of each in [`deny.toml`](../../../deny.toml).
- **The crate lifts `unsafe_code` nowhere, and has no test in Rust:** it is tested from Python, on the wheel that the stage `pytest` builds and installs whenever it runs: for a change that touches the Python package, this crate, a crate that this one or the program `ordy` is built from, a file of the workspace's build or the manifest that pins maturin, and always in CI.

## Commands

```sh
cargo build -p ordy-pymodule  # the library alone
```

## Pointers

- [`../AGENTS.md`](../AGENTS.md), the row's rules
- [`../../../python/AGENTS.md`](../../../python/AGENTS.md), the package that loads it
