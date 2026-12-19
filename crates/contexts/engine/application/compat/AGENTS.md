The compatible reading: import-linter 2.15's contracts, read from the file that it reads, translated into native rules and judged on the graph, and answered in import-linter's terms (`docs/spec/compat.md`).
A crate of the engine's `application`, which `run` alone depends on (`crates/map.toml`). It reads a contract file's text or a `pyproject.toml`'s table, makes each contract as import-linter 2.15 makes it, reads it into the rules of `rules` with a cut for its ignored imports, judges them all on one graph, that of grimp's modules, which it builds from the graph's files and edges, and names each breach by the pair of modules that it stands under. It also migrates the contracts (`src/migrate/`): it writes each that it judges as the documents of a configuration over the repository's own paths, read back as a check reads them and judged on the same graph before they are given, so that each keeps its verdict, held by `tests/it/migrated.rs`; and it freezes a configuration's declarations back (`src/freeze/`), as one flat contract file in the INI form, held by `tests/it/frozen.rs`. And it answers grimp 3.20's read-only queries of the module graph (`src/queries/`), held by `tests/it/queries.rs`. It reads no file, makes no thread and spells no line: `run` hands it the file's text and what runs its pieces, and spells its report.

## Rules

- **The page comes before the code: [`docs/spec/compat.md`](../../../../../docs/spec/compat.md) states the reading,** and a statement enters it in the change that makes the code and a test hold it. Its last section names the test of each statement.
- **Every behaviour is import-linter 2.15's on grimp 3.20, never a later version's, save two of a pair's chains that 5.1 of the page states: of equally short chains the first is listed, where import-linter's choice changes from one run to the next, and a `layers` or an `independence` route from one file to one file, where it groups the route's ends;** the two are held by `tests/it/chains.rs`, and the rest by a case that 2.15 answered: `tests/upstream/contracts.cases`, its own tests' inputs, and `tests/corpus/`, four projects' contract files, each recorded outside this tree; and the trees of `crates/hosts/ordy/tests/it/trees/`, each run through the build of its graph. A case file is written by the recorder alone and never by hand; each carries the licence of what it was recorded from (`REUSE.toml`). Held by `tests/it/upstream.rs`, `tests/it/corpus.rs` and `crates/hosts/ordy/tests/it/compatible.rs`.
- **The INI form is read as Python's `configparser` reads it, and its cases are Python 3.15's answers,** so that a file reads here as it reads for import-linter. Held by `src/ini/tests.rs`.
- **A contract is read into native rules and judged; no contract is judged by code of its own,** so that the compatible reading and the native one cannot differ in what a rule means. A contract that cannot be read so is `NotJudged` with its reason, and never kept. Held by `tests/it/upstream.rs`, for each custom contract.
- **An ignored import is a cut that the contract's own rules are judged without, never an edge taken out of the graph,** so that no other contract sees it. Held by `tests/it/upstream.rs` and `tests/it/corpus.rs`.
- **Each module name is split once for a check, into a tree of its parts, on which every contract's module expressions and ignored imports are matched,** so that reading the contracts costs the modules once and not once for each contract. Held by `src/modules/tests.rs`, against the plain reading of 3.6 of the page.
- **What the rules of one contract share is read and made once, and held once by each rule that asks it: a `forbidden` contract's sources, read into one forbid for each forbidden module; each layer's union and the union of a container's elements; a `protected` contract's universe outside its allowed importers; and each side's modules, which name a node by its own module and the packages above it; a pair of a source module and a forbidden module that overlap left out by the rule's `overlapping` scope,** so that a contract of many modules costs them once and not once for each rule. Held by `tests/it/translated.rs`, each pair as that pair alone gives it, by `src/translate/tests.rs` for a side, and by the speed stated in its pull request for what it costs.
- **Each contract is read into rules, and its pairs and nominated imports found, apart from every other, on the `Spread` that `run` hands, and what each gives is kept at its place,** so that no answer depends on which piece runs first or where. Held by `a_report_is_the_same_whichever_order_its_pieces_run_in` of `tests/it/corpus.rs`.
- **Every module of the module table stands in a file that its root packages' folders may hold, `Packages`: beneath a folder that a root package names, its name with `/` for each `.`, wherever it stands, or beside one, as its name with `.py`,** so that a check asks `run` for the facts of those files and of each `__init__.py` alone, or of every file where the tree's place keeps a whole graph (2.11 of the page). Held by `src/table/tests.rs`.
- **The nomination of `acyclic_siblings` is grimp's, and an exhaustive contract's undeclared modules are import-linter's, each ported inside this crate alone,** so that no native rule takes their grain. Held by `tests/it/upstream.rs` and `tests/it/corpus.rs`.
- **grimp's queries are asked of the module graph that a check judges contracts on, built by the same module table and the same reading of imports, and never of a second reading,** so that a query and a contract cannot read one codebase two ways; grimp's own algorithms for its layers and its nomination are ported over that graph's imports, with the chain search of a pair's chains. Held by `tests/it/queries.rs`.

## Language

Owns:

- **contract**: one of import-linter's declarations, `Contract`, with its id, its name, its type and its form; this is the one crate that says contract.
- **compatible reading**: the reading of a contract file into native rules, and of their breaches back into import-linter's terms.
- **pair**: the importer and the imported module that a breach stands under, at import-linter's grain, `Pair`, with its chains as modules, which share no import: each the shortest route left once the imports of those found before it are taken out, listed in the order of their modules (5.1 of the page).
- **nominated**: an import between two children of a package that grimp's nomination would break, `Nominated`.
- **undeclared**: a module one part below a container of an exhaustive `layers` contract that no layer and no `exhaustive_ignores` names.
- **not judged**: a contract that the reading cannot judge, with its reason.
- **module table**: grimp 3.20's modules, found in the graph's files on the path of its roots, `Table`, in `src/table/`; the graph of grimp's imports is built on it.
- **packages' folders**: the folder that each root package names, wherever a root finds it, and the files that may be among its modules, `Packages`.
- **ignored import**: an import expression of a contract, read into a cut of its rules.
- **side**: how the modules at one end of a rule's breaches are named, `Side`: by the module of the file itself, or among modules, `Among`, one list that every rule naming it shares.
- **migration**: the contracts written as native declarations, `Migration`: the documents to write, what each contract became, `Migrated`, and what was left, `Left`, by its `Cause`.
- **label**: the word before `:` that opens the comment above an ignored import, with a note in parentheses, `# debt (owner: billing): …`; `debt` writes it as accepts, any other, or none, as an exception.
- **expanded**: written module by module or unit by unit, `Cause::Expanded`, so that it does not grow as compat's pattern does: a pattern, or an ignored import that one names, that no glob and no match of units names alike on the head.
- **match**: the units of one `[[units]]` whose `match` holds a `*`, `Match`, that the contracts whose containers, independent modules or ancestors it names share.
- **left out**: of the migration, a path beneath the roots that compat's walk does not read, and that a rule's universe leaves out by name, since judging it finds a breach that the contract does not have, `Cause::LeftOut`; of a freezing, a rule that the flat file does not write, `Listing::LeftOut`.
- **freezing**: a configuration's declarations written back as one flat contract file, `Frozen`: the file's text, each contract that it writes, `Flat`, with the rules and units that it was written from, and each rule that it lists, `Listed`, by its `Listing`.
- **widened**: of a freezing, a rule written so that the flat file refuses more than the rule does, `Listing::Widened`.
- **narrowed**: of a freezing, a rule written so that the flat file refuses less than the rule does, `Listing::Narrowed`.
- **normal form**: a contract file read as compat reads it, with each name and each comment dropped, each default made explicit and each set as a set, `Normalized`, on which a round trip compares a file with its migration frozen back.
- **folded**: a contract's native verdict, read from the rules and units that it was migrated to and from every finding that refuses the check, `Folded`.
- **module graph**: grimp 3.20's graph of a codebase's modules, read and never changed, `ModuleGraph`: the module table's modules, a squashed module for each external package where grimp's options ask (`Externals`), and grimp's imports between them, up to the point that they ask (`TypeChecking`); what grimp's read-only queries are asked of (section 7 of the page).
- **unqueried**: why a query of the module graph has no answer, in grimp's terms, `Unqueried`.
- **dependency**: of layers, a module of one layer that depends on one of another where the layers forbid it, `Dependency`, with its routes; grimp's `PackageDependency`.
- **route**: of a dependency, grimp's sense and not a rule's: the chains that share the modules between their ends, `Route`, with the modules that start them, its heads, and those that end them, its tails.

Reads from below: rule, forbid, subject, grain, universe, avoiding, cut, breach, identity, proof, chain, exception, accept, as [`rules`](../../domain/rules/AGENTS.md) defines them; document, unit and local file, as [`declarations`](../../domain/declarations/AGENTS.md) reads them; graph, view, file, external package, edge, point, follows and spread (`Spread`, `InTurn`), as [`graph`](../../domain/graph/AGENTS.md) does; a tool's table, `Tool`, from `ports`.

Reads from the specification: module, module expression, import expression, layer, container, root package, as [`docs/spec/compat.md`](../../../../../docs/spec/compat.md) uses import-linter's words.

Never says: a word of a face, such as command line, option or rendering; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p ordy-compat  # the INI cases, the upstream cases and the corpus
```

## Pointers

- [`docs/spec/compat.md`](../../../../../docs/spec/compat.md), what the reading reads, judges and answers
- [`upstream/ledger.toml`](../../../../../upstream/ledger.toml), each upstream test of a contract type and what holds it
- [`../run/AGENTS.md`](../run/AGENTS.md), the run that reads the file and spells the report
