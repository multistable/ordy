The comparers that hold the engine's answers against recorded ones, the verdicts of import-linter first, and the runner of the specification's cases.
A tool, outside the rows: it depends on `formats`, and in its tests on `model`; nothing depends on it.

## Rules

- **The engine's side is read as `docs/spec/record.md` states a record, by `formats::Record::read`, whole (8.23), and the oracle's as import-linter's verdicts are written,** so that the sides meet in the published format alone. Held by `src/records/tests.rs` and `src/import_linter/tests.rs`.
- **The comparison is section 8 of the record page: over the oracle's commits, and a superset is the engine saying more, never less,** so that no explanation hides an engine that answers less. Equal and an explained superset exit `0`, unexplained `1`. Held by `src/compare/tests/`.
- **Nothing that compared nothing, or met a failed side, is a pass:** no verdict of the oracle's compared at a commit both sides answer, an oracle that failed at any commit, an acyclic pair given twice, a unit's finding beside a listed direct import, inputs swapped, and a file that cannot be read or is not of its format each exit `2`. Held by `src/compare/tests/sides.rs` and `src/command/tests/`.
- **A rule's breaches are held at the oracle's grain, as 8.9 to 8.22 of the page state, each name read by `records::module`,** never by which chain a side lists. Held by `src/compare/tests/grain.rs` and `src/command/tests/`.
- **The explanations' reader fails closed: a field that it does not know is refused,** since an explanation widens what passes; the records' reader ignores one. Held by `src/explained/tests.rs`.
- **Every answer is in an ordered map or set,** so that the report is the same in any order of the files. Held by `iter_over_hash_type`.
- **`contract` is the oracles' word, read as a rule in `src/import_linter/`, `src/compatible/`,** so the comparer speaks the specification's words; elsewhere only in made-up lines; no lint holds it.
- **The cases' runner reads a case of `docs/spec/cases/` into its two layers (`src/cases/`), judges the first on the reference model, and hands each command line of the second to the stand-in `words` under bash and zsh,** so that a case holds as the pages read and as a shell hands it over. Held by `tests/it/canonical.rs` and `tests/it/planted/`.

## Map

<!-- begin generated map -->
- [`src/decisions/`](src/decisions/AGENTS.md): the comparer of decisions, as section 10 of `docs/spec/record.md` states it.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p replay  # every test of the tool
cargo run -p replay -- verdicts verdicts.jsonl records.jsonl --explained explained.jsonl --root .  # compares two files of verdicts
```
