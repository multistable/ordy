The programs: each composes, and holds no logic.
The row `hosts`, at the top: a host may depend on every row below it, and nothing depends on a host. A host is what somebody runs or loads: a program, or the extension module that Python loads.

## Rules

- **A host composes and holds no logic,** so that every behaviour is tested in the crate that owns it: it hands what its caller gave, the process's command line and variables or Python's values, to the crates below, and returns what they return. A program of the tree's own may hold the logic of its check: [`ordy/examples/history.rs`](ordy/examples/history.rs) asks each range of a history of two engines, one writing heads from their base and one linking them whole, and compares their answers byte for byte; [`migrated.rs`](ordy/examples/migrated.rs) answers each commit in both readings, for `tools/replay`.
- **Only a program reads the process's arguments and variables, and a host passes each down as a value,** so that a test of a crate below gives its own. The product's other programs, the generator [`../formats/examples/schemas.rs`](../formats/examples/schemas.rs), the benchmark of `ordy-parse-ruff` and the tree's programs, each read their own command line.
- **A host's `main` is the one place of the product that writes to standard output and standard error** (OUT-001): the text that the face returns, to the stream that the face names, and one note, with exit `1`, when the system refuses that write. A stream that was closed, or that cannot be written to, when the program started is not detected. Held by `disallowed_methods`, lifted there with its reason; the generator's `main`, the benchmark's and the tree's programs lift it the same way, each for its report.
- **A host's tests meet it as its caller does, and test nothing that a crate below already holds:** a program's run the built program, its two streams and its exit status; the extension module's are the Python tests, on the wheel that holds it.

## Map

<!-- begin generated map -->
- [`ordy/`](ordy/AGENTS.md): the program `ordy`: it composes the command tree with the process's command line and variables, writes the one output, and holds no logic.
- [`pymodule/`](pymodule/AGENTS.md): the extension module that the Python package loads: it composes what Python may call, and holds no logic.
<!-- end generated map -->

## Commands

```sh
cargo build -p ordy  # the program, at <target>/debug/ordy
cargo run -q -p ordy -- describe  # the command tree, as one line
cargo nextest run -p ordy  # the process: its streams and its exit status
```

## Pointers

- [`../faces/AGENTS.md`](../faces/AGENTS.md), what the program composes
- [`docs/spec/output.md`](../../docs/spec/output.md), what it prints
