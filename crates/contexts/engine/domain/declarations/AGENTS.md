What rule files declare: their keys, closed, and their reading into rules, with no file access.
A crate of the engine's `domain`. It holds the tables of the rule files, `[[forbid]]`, `[[acyclic]]`, `[[units]]`, `[templates.<name>]` (`src/templates/`), a local file's (`src/local/`) and the `[[exceptions]]` and `[[accept]]` that set a rule aside beside it, with the rule that each names, a template's limits, and whether a base holds it (`src/aside/`), the defaults declined, and what they make on a head's paths (`src/resolve.rs`, `src/places.rs`) and on its graph: each grant `unused` or `overridden` (`src/grants.rs`), and each rule that speaks for one unit held to it; a draft's document, written and held (`src/drafted/`); and what a change did to what a base's rule files declare, each rule change, compared place by place in the documents (`src/changes/`). The file's bytes are read into a document, as [the engine](../../AGENTS.md) defines one, by its `project-files`, and its rules are judged by [`rules`](../rules/AGENTS.md). Its tests depend on the reference model.

## Rules

- **A document is read as the reference model reads it: the same rules, or a refusal for its first unknown key, else for a fault of its first faulty line,** so that the engine says what `docs/spec/documents.md` says. Held by `tests/it/held.rs`, on drawn configurations, whole and broken, and by `tests/it/held/units.rs` and `tests/it/held/local.rs`, on drawn `[[units]]`, templates, local files and heads, for what they declare and what they make. What they are on a graph the model does not read: the check's tests in `run` hold it.
- **No key is passed over in silence: a key that its table does not hold is a fault, named by its path with the nearest of that table, and every key is closed before any value is read,** so that a rule whose key is misspelled is never judged without it. `impact` is a key of the top that `run` reads and closes. Held by `an_unknown_key_is_refused_by_its_path_with_the_nearest_key_of_its_table`.
- **A fault's text says what the file holds and what to write, and its line is the file's,** so that an agent mends it without this repository. Held by `tests/it/refused.rs`.
- **A text that a fault's or a selector's words quote is cut by `quoted` alone, to `QUOTED`, 48 characters, or to fewer where the writer asks, and `Why` keeps each quote apart from the words,** so that a refusal's line that gives way cuts the quotes and never the words. Held by `tests/it/why.rs` and the example of `Why`.
- **A rule change is found by comparing the rule files themselves, place by place, every key but those that name or explain a place, each value in its normal form: never the rules that they make, and no direction claimed,** so that a key added later is compared too, a template's place is told once, and writing a text anew to the same meaning changes nothing. Held by `tests/it/changes.rs`.
- **Each table's keys stand once, in `src/keys/`, with what each holds and its meaning,** so that the reading, a refusal and the schema agree. Held by `run`'s tests `rule_file`.

## Commands

```sh
cargo nextest run -p ordy-declarations  # the reading, held to the model, and refusals
cargo test --doc -p ordy-declarations  # the doc example
```
