Recordings of what tests read, read from files in their published form.
An adapter of the engine's `infrastructure`, and the one crate that reads a recording's file. It holds `RecordingFiles`, which implements the trait `Recordings` of `ports`: a file's stamp as the system says it, and the file read whole and read as `recording.v1` by the published reader of `formats`, into the impact's own recording. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **A file is read by the published reader alone, and its version told apart from bytes that do not read,** so that a recording reads the same here as for any other reader of the format, and a run says which it was. Held by [`tests/it/read.rs`](tests/it/read.rs).
- **Only a regular file is opened, and a path where nothing stands is told apart from one that the system refuses,** so that a read never waits on a pipe, and a run says why a recording was not read. Held by [`tests/it/read.rs`](tests/it/read.rs).
- **A file is read as it stands: the same file the same each time, and a file rewritten under another stamp,** so that a run may keep what it read by the file's stamp. Held by [`tests/it/suite.rs`](tests/it/suite.rs), the suite of a reader of recordings.
- **A change to what the reader gives of a file raises `READER`,** so that no run reads a recording kept by another reader. That a change raises it is held by nothing yet; that a run reads the file again where a reader of another number kept it is held by [`crates/contexts/engine/application/run/src/impact/tests/recorded.rs`](../../application/run/src/impact/tests/recorded.rs).

## Commands

```sh
cargo nextest run -p ordy-recordings-files  # the reader held to the suite, and each reason that a file is not read
```

## Pointers

- [`../../ports/ports/AGENTS.md`](../../ports/ports/AGENTS.md), the trait that it implements
- [`docs/spec/impact.md`](../../../../../docs/spec/impact.md), section 6: the format that it reads
