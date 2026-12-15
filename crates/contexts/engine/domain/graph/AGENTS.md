How code loads: files, module names and the edges between them, how a name resolves, the names of Python's standard library, the frozen graph, its layout and its overlays, two graphs aligned, and the sets and chains asked of a graph.
A crate of the engine's `domain`, holding what its line names; it depends on `facts` and `spelling`, its tests alone on the reference model.

## Rules

- **A graph is built once and then frozen: nothing changes a snapshot, or the graph that reads it,** so every reader of one graph reads the same one. Held by the types and `src/graph/tests.rs`' `a_frozen_graph_is_a_copied_borrow_of_its_bytes_and_reading_it_changes_none`.
- **The same content gives the same bytes whatever its order:** each list stands in one order, as `src/build/freeze.rs` and `src/snapshot/layout.rs` state, files by their paths, so an id compares as its path does. Held by `tests/it/model.rs` and `src/graph/tests.rs`' order tests.
- **The frozen graph answers as the reference model does:** its files, each file's edges in both directions with their manner (graph 2.3), and its units; a selector is read, refused, written and asked of it so, at each sign and point, through its atoms or not. Held by `tests/it/model.rs`, `tests/it/select/`, `src/select/tests/` and `src/algo/tests.rs`.
- **No answer depends on the order edges are read in.** Held by `src/graph/tests/order.rs`.
- **An edge, an edge into an external package and a missing import each keep one line or none, as graph 2.29 to 2.35 say.** Held by `src/build/tests/lines.rs` and `src/graph/tests/lines.rs`; `tests/it/lines.rs`, linking's against the model's.
- **What makes no graph is refused at the freeze, in one order, with the path or the name that comes first,** so the same content is refused alike in any order. Held by `src/build/tests/refusals.rs` and `tests/it/refusals.rs`' `a_freeze_refuses_a_drawn_graph_where_the_model_refuses_it`.
- **An id and its graph carry their role, `Base` or `Head`, as a type parameter, and the snapshot's bytes say none,** so an id of the base is never given to the head's graph, as `Role`'s doc says. Held by the compiler, in that doc's example that does not build, and `an_id_of_a_larger_graph_of_the_same_role_names_nothing_in_a_smaller_one`.
- **A snapshot is one run of bytes, laid out, refused by its major and seal, opened, and read in place through `zerocopy`'s checked casts, as `src/snapshot/mod.rs`'s doc says.** Held by `src/snapshot/tests/`' `golden.rs`, by hand, and `hostile.rs`, its planted cases and marks, `opening_allocates_nothing_but_its_bits_as_its_files_name_no_type_that_owns_memory`, `unsafe_code` and UNSAFE-001.
- **The builder and the frozen graph take what a dotted name gives as given, and so a file's kind and its module name:** neither looks a name up in roots nor reads a path: `link` and `kind` do. A name gives each file that it is said to, by their paths, or a package with no file, and its parent gives something; several files may bear one name, and a file's module name is one of the names that give it. Held by `src/graph/tests/names.rs` and `src/build/tests/wellmade.rs`.
- **An external package is a node that is no file: edges go into it, none leaves it, and no view follows one; a missing import is kept by its file, its name and its hop word.** A package's name gives nothing, of one part or under a first part that gives something; its import root is its first part. A missing import's name from the top stands under a first part that gives something. Held by `src/graph/tests/names.rs`, `src/build/tests/wellmade.rs` and `tests/it/outside.rs`.
- **A view follows its graph's edges up to its point, of the mechanisms named or every one, and lists its components, a file alone among them, in `src/view/components.rs`' order or sinks first, its closure, on sets or on each node alone, a witness and members as graph 3.3, 3.11 to 3.18 say;** what a page counts of them is that page's. Held by `tests/it/components.rs` and `chains.rs`, `src/view/tests.rs` and `src/algo/tests/chain.rs`.
- **A codebase is read from what is given, from no file, clock or setting,** as the docs of `src/link/mod.rs`, `src/roots.rs` and `src/kind.rs` say. Held by `tests/it/`'s `link.rs`, `link/`, `several.rs`, `roots.rs`, `kinds.rs` and `recorded.rs`, and the tests of `src/link/`, `src/roots/`, `src/kind/`.
- **Every change to what `link`, `roots`, `kind` and a freeze give raises `LINKER`,** so a cache keyed by it keeps no other linking's graph. Held by `tests/it/link/pinned.rs`, as its doc says.

## Language

Owns:

- **builder**: what takes a graph's content in any order, `Builder`.
- **freeze**: what puts a builder's content in its order, refuses what makes no graph, `BuildError`, writes the snapshot.
- **snapshot**: a frozen graph as one run of bytes, `Snapshot`.
- **frozen graph**: a snapshot's bytes read in place, `Graph`.
- **role**: which of two compared graphs a graph and its ids are of, `Role`: `Base` or `Head`.
- **linking**: reading a codebase, `Codebase`, of `Written` files into a graph by `link`, numbered `LINKER`, reading `LINKER_READS`; **relinking** some files alone into their **rows**, `Relinking`, `Rows`; a **path change**, `PathChange`, its base's **name layer**, `NameLayer`, the files it **may move**, `may_move`, whole or **beside**, `moves`, the **names moved**, `names_moved`, `Within`, its **head** written from the base, `head_overlay`.
- **names asked**: what each file's lookups asked, how, `AskedBy`, as bytes, `Asks`.
- **id**: a file's, mechanism's, unit's or external package's place in its graph's order, `FileId`, `MechanismId`, `UnitId`, `ExternalId`.
- **edge into an external package**: a file's statement naming one, with its hop word, `External`.
- **manner**: an edge's certainty, hop word and mechanism together, in a 4-byte number.
- **edge row**: a file's edges of one manner and one line.
- **target set**: the two or more files an edge row goes to; a row into one holds it.
- **view**: a graph as followed: certain or possible, to a point, of some mechanisms, in a set or not, with a cut's edges or not, `View`.
- **component**: a largest set of files each reaching every other on a view, `Components`.
- **closure**: what each file of a view reaches, `Closure`.
- **resolution**: what `resolve` finds for a name, `Resolved`.
- **unfound**: why a codebase has no roots, `Unfound`.
- **roots found**: the roots of the whole codebase, `Found`.
- **rooted**: how one project is rooted, `Rooted`, one of three.
- **names borne**: each dotted name several files bear, its files and way, `Borne`, `Way`.
- **statement counts**: counts of statements naming an external package or missing import, `Statements`.
- **twice**: why a codebase is not linked, a path twice with other kinds or facts, `Twice`.
- **signs**: the graph that a selector reads at each sign, and what a reach follows given no point, `Signs`.
- **atoms**: a graph with the files that each path, glob and kind of the selectors asked of it names, found once and kept, `Atoms`.
- **binding**: the member in hand at each sign, `Binding`; none in hand, `Unbound`.
- **walk**: the reach, dependents, imports and importers of files and external packages, `src/algo/`; a question's, `Reached`.
- **signature**: the 12 bytes opening every snapshot.
- **table**: the 32 entries after the header, each a section's start and length.
- **layout**: what each part of a snapshot holds and where, as `src/snapshot/layout.rs` states, at `VERSION`.
- **section**: one list of a snapshot, `Section`.
- **fault**: what a section holds that the layout does not admit, `Fault`; with its section, a reason bytes do not open, `OpenError`.
- **overlay**: imports cut, imports, files, a file's rows given or edges beside, files removed, what a name gives, assumed, `Overlay`.
- **alignment**: two graphs' files paired by path or move, the one bridge between their ids, `Alignment`; packages paired by name, `Packages`.
- **difference**: the edges one of two graphs holds and the other lacks, `Difference`; not selector 2.3's, of two sets.

Reads from below: seal (`seal`), major and minor (`Version`), as [`facts`](../facts/AGENTS.md) defines them; for linking, import, origin, body, guard, clause, enclosure, name list, definition, used while loading, string (`STRING`), folded string, call, callee, anchor and pragma.

Reads from the specification: file, path, kind, test module (`test_module`, 2.63), root, lazy mode (`LazyMode`), module name, bears, gives (`Given`, `Several`, `Gives`), allowed order, regular package, namespace package, portion, extends its path, package with no file, external package (`ExternalId`), import root, missing import (`Missing`, `Missed`), caught, raises (`Raised`), looked up in a module, installed (`Fails`, `installing`), edge, an edge's line (`line`, `external_line`, `missing_line`), certain, possible, hop word, mechanism, label, point, follows, reaches, chain, witness and hop (`Witness`, `Hop`), unit, project, states (`States`), a root's source (`Source`), passed over (`Passed`, `Why`), a root dropped (`Dropped`), judged (`StatedRoot`), open start, declaration and its missing name (`DECLARED`, `Declarations`, `DeclaredLoad`), not the selector's, basedir (`BASEDIR`, 2.77), discovery (`DISCOVERY`), child program (`PROGRAM`), unresolved call (`UnresolvedCall`), each as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) defines it; base, head, position (`Position`), sign (`Sign`), universe and cut (`Cut`), as `docs/spec/rules.md` does; selector (`Selector`), set (`Set`), glob, set to avoid, step, member in hand, home, refused (`Refusal`, `Reason`, `Place`), canonical form, missing name (`Position::Missing`, `Set::missing`) and writes (`writing_from`, `written`, `MissingAt`), as `docs/spec/selector.md` does; of the standard library (`standard_library`), as `docs/spec/profile.md` does.

Never says: rule, breach, selection, contract; a parser's node; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p ordy-graph  # tests
cargo test --doc -p ordy-graph  # doc examples
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), sections 1, 2 and 4: what a graph holds
- [`src/snapshot/tests/sample.rs`](src/snapshot/tests/sample.rs), one small graph
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model
