Which tests a change owes: a selection, why each test is in it, and the policy that may only widen it.
A crate of the engine's `domain`. Of what its line names it holds the tests that a change owes by the graph, each with why and its chain, what pulls them, and the touched files that no test reaches; a recording, asked by path, whose uses the stage `recorded` joins to the walk; the grounds as data, the default inputs, the ceiling and how long a recording stays fresh; and a repository's own policy of selection as data, whose stage only widens. It says too how many tests a typical change can affect, and how many once a cut takes some edges away. It depends on `graph` alone, and its tests on the reference model.

## Rules

- **The tests owed are found by one walk, back from the starts on the base's graph, and are those of two whole walks, one on each graph,** so that a change costs one walk and misses no route of either side: before the first start of a route no file's edges differ (2.4 of [`docs/spec/impact.md`](../../../../../docs/spec/impact.md)). Held by `tests/it/drawn.rs`, on changes drawn at random, against the reference model's two walks.
- **A test's chain is the model's witness to the starts, then one hop more to a touched file where an edge that differs goes to one,** so that a chain is the same on every run and ends at what the change touches (2.5, 2.6). Held by `tests/it/drawn.rs` and by `tests/it/ends.rs`, a case for each end.
- **A file that may load any file is asked apart from the starts, after them,** so that a certain chain is never hidden by a file that only may load the change (2.7). Held by `tests/it/ends.rs`.
- **A test owed for a load alone is held by each file that may load any file which it reaches, so what is left once some are settled is counted over them together, never a file alone,** so that no answer promises that settling one frees tests which another holds (3.8). Held by `tests/it/widened.rs`, against a walk from each such test on changes drawn at random.
- **A recording is asked by path in one search, its paths in one text and its places in one list, its parts, and parts that do not hold together are no recording,** so that a recording of a whole suite is a few runs of bytes that a cache keeps as they are. Held by `tests/it/recording.rs`, and by `ordy-cache-disk`'s tests of a recording laid out.
- **Every recorded load of a file, and each other recorded use that the change touches, joins the walk as an edge, after the graph's, a chain mixing the two: a test owes itself, a folder the tests beneath it, a file those that reach it, the run no test, and a test that the recording does not name is owed,** so that a recording adds tests and never takes one away (2.9). Held by `tests/it/recorded.rs` and `tests/it/joined.rs`.
- **The default inputs, the ceiling and the bound of freshness are tables and constants of `src/grounds.rs`,** so that one place states each (3.2, 3.6, 6.6). Held by `tests/it/grounds.rs`, and the `setup.py` that is a module by `crates/contexts/engine/application/run/src/impact/tests/modules.rs`.
- **A stage of policy returns additions alone, folded in by `Selection::staged`, which takes no test away: tests owed by `stage`, and paths explained by an `inert` or by an entry that owes a test of the suite for them,** so that a policy never owes fewer tests save by an entry that says which tests use a path or that none does (7.2, 7.5). Held by `tests/it/policy.rs`.
- **What a cut takes is one `Cut` for each point, of one function of the graph, the two sets and the point: each edge by which a file of the first set loads a file of the second by its name, and each edge to a package loaded on the way where an import that goes named a file under its folder and none that the file keeps does, never where its folder holds the file,** so that a count without the cut is the count of the codebase written without those statements, save where section 7 of [`docs/spec/profile.md`](../../../../../docs/spec/profile.md) does not promise it. Held by `src/taken/tests.rs`, by hand, and by `crates/contexts/engine/application/run/src/engine/tests/taken.rs`, against the text written again.
- **A selection says only what the graphs give: which run is owed, and what a file's bytes are, stay with whoever asks,** so that the crate reads no file and the decision is made in one place. Held by nothing yet.

## Language

Owns:

- **change**: two graphs aligned, the files touched and those that may load any file, `Change`.
- **differing**: a file that the change leaves alone and whose edges differ, a start as a touched one is.
- **owing**: why one test is owed, `Reason`: changed; reached, or recorded, with how surely, in how many hops and from which start; unrecorded; or stage, by an entry's `why`.
- **pulled**: how many tests reach a file that may load any file, which every change that leaves it alone owes, `pulled`.
- **widened**: the tests owed for a load alone and the files that hold them, `Widened`, each file, `Widening`, with how many are left once it and those before it are settled.
- **step**: a hop of a chain with the graph that holds it, `Step`.
- **selected**: the tests that a head owes against its bases, with the causes and the untested files, `Selection`, each chain kept or left as `Chains` says.
- **recording**: what one recorded run of the suite was seen to use, at one revision, asked by path, `Recording`, with what was recorded, `Recorded`.
- **actor**: who made a use that a recording holds: a test, a folder whose tests were being collected, the run as a whole, or a file of the codebase, `Actor`.
- **use**: what an actor did with a path: opened, loaded, listed or checked, `Use`; a path's uses, `Used`.
- **touches**: each path that a change touches, with how, the folders whose entries it touches or that it adds or removes, the paths that are no text, and those at which either tree holds a nested one, another repository's, `Touches`, `Touch`.
- **seen**: what a recording shows of one change against one base, `Seen`: the edges it joins, the paths beyond the base and what the run touched.
- **group**: the group of a default input, `Group`.
- **policy**: a repository's own policy of selection, `Policy`, its entries, `Declared`, `Owes` and `StandsFor`, the paths an entry holds, `Paths`, what a path stands for, `Stand`, and what its stage adds, `Staged`.
- **parts**: the text of a recording's paths and its ends, marks and places, which a cache lays out, `Parts`.
- **typical**: what a profile says of a typical change, `Typical`: the `Quartiles` and the sum of the tests that the last `Changes` of a history can affect and of those that load one of their files as soon as they load, `Affected`, or why that is `Unknown`.
- **taken**: what `--cut A --to B` takes from the graph read up to a point, one `Cut` for each count, `taken`, and how many imports that is, `imports_taken`.
- **assumed**: a typical change asked again, of the same changes and tests, without what is taken, `Changes::assumed`.

Reads from below: graph, base, head, alignment, difference, edge, certain, possible, point, hop word, mechanism, route, witness and test module, as [`graph`](../graph/AGENTS.md) defines them.

Reads from the specification: start, owed, chain, cause, untested, may load any file, ground, default input, ceiling and fresh, as [`docs/spec/impact.md`](../../../../../docs/spec/impact.md) defines them; a change that counts, can affect and the quartiles, as section 13 of [`docs/spec/profile.md`](../../../../../docs/spec/profile.md) does.

Never says: rule, breach, verdict; reads, of a use, which is opened, loaded, listed or checked; a test runner's name.

## Commands

```sh
cargo nextest run -p ordy-impact  # the selection against the model's, a case for each end, and a typical change
cargo test --doc -p ordy-impact  # the doc example
```

## Pointers

- [`docs/spec/impact.md`](../../../../../docs/spec/impact.md): what a change touches, its starts, its chains and what is not promised
- [`tools/ordy-model/AGENTS.md`](../../../../../tools/ordy-model/AGENTS.md), the reference model and its laws
