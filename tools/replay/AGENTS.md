The comparers that hold the engine's answers against recorded ones, and the runner of the specification's cases.
A tool, outside the rows: it depends on `formats`, and in its tests on `model`; nothing depends on it.

## Rules

- **The engine's side is read as `docs/spec/record.md` states a record, by `formats::Record::read`, whole (8.23); the oracle's as import-linter writes its verdicts, or in the tool's lines of compat: `{"commits":n}`, then `{"commit","compatible"|"refused"}`; migrations `{"commit","migration"|"refused"}`,** so the sides meet in published formats. Held by tests of `src/records/`, `src/import_linter/` and `src/command/`.
- **The comparison is section 8 of the record page: over the oracle's commits, and a superset is the engine saying more, never less,** so no explanation hides an engine that answers less. Equal and an explained superset exit `0`, unexplained `1`. Held by `src/compare/tests/`.
- **Nothing that compared nothing, or met a failed side, is a pass:** no verdict of the oracle's compared at a commit both sides answer, an oracle that failed at any commit, an acyclic pair given twice, a unit's finding beside a listed direct import, inputs swapped, and an unreadable or malformed file each exit `2`. Held by `src/compare/tests/sides.rs` and `src/command/tests/`.
- **A rule's breaches are held at the oracle's grain, as 8.9 to 8.22 of the page state, each name read by `records::module`,** never by which chain a side lists. Held by `src/compare/tests/grain.rs` and `src/command/tests/`.
- **The explanations' reader fails closed: an unknown field is refused,** since an explanation widens what passes; the records' reader ignores one. Held by `src/explained/tests.rs`.
- **Every answer is in an ordered map or set,** so the report is the same in any file order; `iter_over_hash_type` holds it.
- **`contract` is the oracles' word, read as a rule in `src/import_linter/`, `src/compatible/`,** so the comparer speaks the specification's words; elsewhere only in made-up lines, held by no lint.
- **The cases' runner reads a case of `docs/spec/cases/` into its two layers (`src/cases/`), judges the first on the reference model, and hands each command line of the second to the stand-in `words` under bash and zsh,** so a case holds as the pages read and as a shell hands it over. Held by `tests/it/canonical.rs` and `tests/it/planted/`.

## Map

<!-- begin generated map -->
- [`src/decisions/`](src/decisions/AGENTS.md): the comparer of decisions, as section 10 of `docs/spec/record.md` states it.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p replay  # every test of the tool
cargo run -p replay -- verdicts verdicts.jsonl records.jsonl  # compares two files of verdicts
```
