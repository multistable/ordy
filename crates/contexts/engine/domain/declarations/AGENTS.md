What a root file declares: its keys, closed, and their reading into rules, with no file access.
A crate of the engine's `domain`. Of what its line names it holds the root file's `[[forbid]]`, `[[acyclic]]`, `[[units]]` and `[templates.<name>]`, the default rules that it declines, each `[[units]]` with what its template gives it (`src/templates/`), and the units, structural rules, rules that templates give and grants that its `[[units]]` make on a head's paths (`src/resolve.rs`, `src/places.rs`), and what those grants are on a head's graph, `unused` or `overridden` (`src/grants.rs`). The file's bytes are read into a document, as [the engine](../../AGENTS.md) defines one, by its `project-files`, and its rules are judged by [`rules`](../rules/AGENTS.md). It depends on those rules, on the selectors of `graph` and on `spelling`, and its tests on the reference model.

## Rules

- **A document is read as the reference model reads it: the same rules, or a refusal for its first unknown key, else for a fault of its first faulty line,** so that the engine says what `docs/spec/documents.md` says. Held by `tests/it/held.rs`, on drawn configurations, whole and broken, and by `tests/it/held/units.rs`, on drawn `[[units]]`, templates and heads, for what they declare and what they make, each entry's grant and each rule that a template gives among it. What the grants are on a graph the model does not read: it is held by the check's tests in `run`, and what weighing the grants of many units costs, each path and glob found once on the head, by `tests/it/units/weighed.rs`.
- **No key is passed over in silence: a key that its table does not hold is a fault, named by its path with the nearest of that table, and every key is closed before any value is read,** so that a rule whose key is misspelled is never judged without it. `impact` is a key of the top that `run` reads and closes. Held by `an_unknown_key_is_refused_by_its_path_with_the_nearest_key_of_its_table`.
- **A fault's text says what the file holds and what to write, and its line is the file's,** so that an agent mends it without this repository. Held by `tests/it/refused.rs`.
- **A text that a fault's or a selector's words quote is cut by `quoted` alone, to `QUOTED`, 48 characters, or to fewer where the writer asks, and `Why` keeps each quote apart from the words,** so that a refusal's line that gives way cuts the quotes and never the words. Held by `tests/it/why.rs` and the example of `Why`.
- **The keys of each table stand once, in `src/keys.rs`, in the order of the page,** so that what a refusal names is what the reading reads. Held by nothing yet.

## Commands

```sh
cargo nextest run -p ordy-declarations  # the reading, held to the model, and each refusal's words
cargo test --doc -p ordy-declarations  # the doc example
```
