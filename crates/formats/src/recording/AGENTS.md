A recording of a run (section 6 of `docs/spec/impact.md`).

## Rules

- **Every recording's first line carries `format_version` 1, the one constant `RECORDING_VERSION` and the number in its schema's name, `recording.v1`, a format of its own; the reader reads version 0 too, `DEPRECATED_RECORDING_VERSION`, whose schema differs in its version alone,** so that a recording is versioned apart from what reads it, and one written before the format moved still reads. Held by `tests/schema.rs`, `tests/read.rs`.
- **`Recording::read` reads a line's depth first, then the first line's version, then each field, line by line, and refuses the first thing that it cannot read, at its line,** so that no caller reads a recording that it would misread, and an unknown version is told apart from bytes that do not read. Held by `tests/refused.rs`.
- **A field that the reader does not know is ignored on every line, and the paths and each use's places are returned in their order and once each,** so that a maker may add a field, and no answer depends on the order that a recording gave. Held by `tests/read.rs`.
- **The committed schema is the schema of one line, closes no object and gives each path the pattern of 6.3; meeting it is necessary and not sufficient,** so that a validator reads a recording line by line, and a line's depth, what holds across lines, an actor's one key and a version's and a place's plain spelling are the reader's alone. Held by `tests/schema.rs`.
