# Speed

How code that a run waits on is written fast and kept clean: a loop over files or nodes, a walk of a tree, threads, a hash map, a cache, and a change made for speed. Open this when you write or change such code, and before you make a change for speed.

One principle stands under every rule here: **speed is designed first, and then measured.** The fastest work is the work left undone, a gain is what a measure shows, and code made fast reads as plainly as the code beside it: no rule here lifts another rule of this skill.

## Leave work undone first

**Before you make work faster, leave it undone: read only what a question needs, and keep what does not change,** since no loop made faster beats the loop that never runs.

In Rust:

- Ask what the answer needs before you read anything: a file whose bytes are unchanged needs no second reading, and a folder whose stamp is unchanged no second listing.
- Keep a result by all that it depends on and nothing else, so that the same input finds it again. A cache changes a run's cost and never its answer, as [the cache's hub](../../../../crates/contexts/engine/infrastructure/cache-disk/AGENTS.md) says.
- A fast path answers as the plain way does, and a test compares the two over many drawn inputs, as [`model.rs`](../../../../crates/contexts/engine/domain/graph/tests/it/model.rs) holds the frozen graph to the reference model.

Exemplar: `DiskCaches`, in [`handle.rs`](../../../../crates/contexts/engine/infrastructure/cache-disk/src/cache/handle.rs), keeps facts by content id, since the extractor is a function of a file's bytes alone, as [its hub](../../../../crates/contexts/engine/infrastructure/parse-ruff/AGENTS.md) says, so that bytes once read into facts are not read again.

Held by nothing yet, for the work left undone. A fast path is held equal to the plain way where its crate's hub says, as the frozen graph is by `crates/contexts/engine/domain/graph/tests/it/model.rs`.

Sources: [how uv got so fast](https://nesbitt.io/2025/12/26/how-uv-got-so-fast), and [Talk Python To Me, episode 453](https://talkpython.fm/453), on uv: a port of pip line by line into Rust would not be nearly as fast, since the speed comes from caching, data structures and the design.

## Measure, then profile, then change one thing

**Measure first, find where the time goes with a profiler, then change one thing and measure again,** so that the time is spent where it was found to go, never where it was guessed to go.

In Rust:

- Measure a build with `--release`, on inputs named by their path and revision, after one warm run, and keep the median of several runs.
- A sampling profiler, such as perf or samply, shows where the time goes; Cachegrind counts the instructions of each function; DHAT finds the places that allocate most.
- On a machine that other work loads, compare the CPU time that the program used over all its threads, or its count of instructions, and never the wall time alone, which moves with the load.
- Change one thing at a time: two changes measured together say nothing of either.

Exemplar: the parser's benchmark, [`benches/parse/`](../../../../crates/contexts/engine/infrastructure/parse-ruff/benches/parse/main.rs) of `ordy-parse-ruff`, prints each measure on a line of its own, the extractor beside the bare parse, and [its hub](../../../../crates/contexts/engine/infrastructure/parse-ruff/AGENTS.md) gives its commands.

Held by nothing yet.

Sources: the [Rust Performance Book](https://nnethercote.github.io/perf-book/print.html), its chapters on benchmarking and profiling; [Microsoft's Rust guidelines on performance](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html), on the hot path.

## One pool of worker threads

**Work on many items runs on one pool of worker threads, made once, never on a thread for each item, and an item that needs a deep stack gets it as the pool's stack size,** since a thread's start and its stack are paid again for every item that starts one.

In Rust:

- Start the workers once, as many as `Threads` allows and never more than there are items, each given its stack by `std::thread::Builder::stack_size`; each worker takes the next item from one shared counter until none is left. With rayon, `ThreadPoolBuilder` sets `num_threads` and `stack_size` once, for every worker of the pool.
- Size the stack for the deepest item that the next rule's bound admits. Never start a thread to give one item a stack of its own.

Exemplar: `on_threads`, in [`facts.rs`](../../../../crates/contexts/engine/application/run/src/build/facts.rs), starts its readers once for a build, each with the stack that it is given, and each reader takes the next file from one counter.

Held by nothing yet.

Source: rayon's [`ThreadPoolBuilder`](https://docs.rs/rayon/*/rayon/struct.ThreadPoolBuilder.html).

## Bound depth as input is read

**Depth is bounded as the input is read, before the stack is spent on it,** since a larger stack only moves the depth at which an input ends the process.

In Rust:

- Count how deep the input nests before a recursive reader descends into it, and leave out or refuse what passes the bound, with a cap or a refusal that says so.
- Then size the stack to hold an input at the bound, in every way of nesting, and hold that with a test at the bound and one past it.
- A walk over a tree that the program built goes by a list of steps, a `Vec` used as a stack, wherever its depth is the input's.

Exemplar: [`depth.rs`](../../../../crates/contexts/engine/infrastructure/parse-ruff/src/syntax/depth.rs), of the extractor, counts how deep a text nests before the parser reads it, and [the extractor's hub](../../../../crates/contexts/engine/infrastructure/parse-ruff/AGENTS.md) says what a statement past `DEPTH` gives.

Held by `a_statement_at_the_bound_is_read_and_one_block_more_is_a_cap_at_its_line` and the other tests of [`limits.rs`](../../../../crates/contexts/engine/infrastructure/parse-ruff/tests/it/bounds/limits.rs), for the extractor; nothing yet elsewhere.

Source: [the benchmarks of Ruff's change that bounds its parser's recursion](https://codspeed.io/astral-sh/ruff/branches/parse-recursion-limit).

## A fast hasher for the program's own keys

**A map keyed by the program's own values hashes with a fast hasher, named by one type alias, and a map whose keys an outsider picks keeps the standard one,** since the standard hasher pays on every lookup for a defence that only an outsider's keys need.

In Rust:

- The standard `HashMap` hashes with SipHash 1-3, which resists keys chosen to collide and is slow on short keys such as numbers. FxHash, which rustc uses, and foldhash are fast, and claim no such resistance.
- The program's own keys are those that it made: the ids that it numbered, the numbers of interned names. Text read from a file is its author's, and so is a key built of it.
- One type alias in the crate names the map with its hasher, so that the choice is made in one place and a plain `HashMap` stands out.
- Such a map is looked up and never iterated, as the rule that no answer depends on order asks, in the root [`AGENTS.md`](../../../../AGENTS.md). Where an order is needed, a `BTreeMap` or a sorted `Vec` gives it.
- A hash that is part of a format, as a content id is, is the format's, and no map's hasher stands in for it.

Exemplar: `Interner`, in [`intern.rs`](../../../../crates/contexts/engine/domain/graph/src/build/intern.rs), keys the texts that files give under the standard hasher, and is only looked up, never walked, as its doc says.

Held by `iter_over_hash_type`, for a map that is iterated; nothing yet for the hasher.

Sources: the Rust Performance Book's [chapter on hashing](https://nnethercote.github.io/perf-book/hashing.html); [FxHash, the hash function of rustc](https://nnethercote.github.io/2021/12/08/a-brutally-effective-hash-function-in-rust.html); [foldhash](https://docs.rs/crate/foldhash/latest).

## Walk a tree in parallel, and look again only at what changed

**A tree is walked on several threads, each with a state of its own that is merged once all are done, and only what can have changed is looked at again,** so that a walk costs only what is new, on threads that never wait on one another.

In Rust:

- Each worker gathers what it finds in a state of its own, such as a `Vec`, and the states are joined once the workers end, into one stated order, such as a `BTreeMap` by path. A lock or a channel that every worker shares makes them wait on one another at each item.
- The parallel walk of the crate `ignore` gives each thread a visitor of its own, which needs no lock.
- A stamp that a kept memory or git's index already holds for a file or a folder proves it unchanged: take what was kept, and ask the disk again for the rest alone.

Exemplars: `on_threads`, in [`facts.rs`](../../../../crates/contexts/engine/application/run/src/build/facts.rs), keeps what each reader gives by its path, whichever thread read it; `GitTree`, in [`handle.rs`](../../../../crates/contexts/engine/infrastructure/tree-git/src/tree/handle.rs), takes each folder whose stamp is unchanged from the memory that an earlier run kept.

Held by nothing yet, for the speed. That a tree given the memory of its folders lists what one given none lists is held by the tests of [`tests/it/memory/`](../../../../crates/contexts/engine/infrastructure/tree-git/tests/it/memory/mod.rs), of `ordy-tree-git`.

Source: the crate `ignore`'s [`WalkParallel`](https://docs.rs/ignore/0.4.20/ignore/struct.WalkParallel.html).

## Allocate less in hot loops

**A loop that a run waits on allocates as little as it can: it reuses its buffers, interns its names and keeps its nodes in arenas,** since an allocation in a loop is paid again on every turn.

In Rust:

- Make a buffer once, outside the loop, and `clear` it at each turn, which keeps its capacity.
- Give a collection its capacity where its length is known, with `Vec::with_capacity`.
- Keep each name once, under a number, and pass the number.
- Keep the nodes of a structure in one `Vec`, an arena, and refer to each by its index, never by a `Box` or an `Rc` of its own.
- Borrow where no copy is needed: a `&str`, or a `Cow` that copies only when it must change. DHAT finds a `clone` or a `format!` that a hot loop pays for.

Exemplars: `Interner`, in [`intern.rs`](../../../../crates/contexts/engine/domain/graph/src/build/intern.rs), keeps each text once, under a number; `blanked`, in [`extract.rs`](../../../../crates/contexts/engine/infrastructure/parse-ruff/src/extract.rs), borrows a file's text where it leaves nothing out.

Held by nothing yet.

Sources: the Rust Performance Book's [chapter on heap allocations](https://nnethercote.github.io/perf-book/heap-allocations.html); [Microsoft's Rust guidelines on performance](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html), on reusing allocations.

## A change for speed states its cost

**A change made for speed states, in its pull request, the cost that it expected and the cost that it measured, before and after, on named inputs, with the benchmark that it ran,** so that a reader can repeat the measure and see the gain.

In the pull request:

- A section `## Speed` of its description, beside those of [the template](../../../../.github/pull_request_template.md), states the command, the build, the inputs by name and revision, the measure and how many runs gave it, and the machine's load; then, for each input, the cost expected and the costs measured before and after.
- The benchmark is a program of the tree that anyone can run. The parser's is [`benches/parse/`](../../../../crates/contexts/engine/infrastructure/parse-ruff/benches/parse/main.rs), which `cargo bench -p ordy-parse-ruff --bench parse` runs, and the workflow [`bench.yml`](../../../../.github/workflows/bench.yml) runs it on one of GitHub's hosted runners, when it is started by hand.

Held by nothing yet.

Sources: the [Rust Performance Book](https://nnethercote.github.io/perf-book/print.html), its chapter on benchmarking: inputs that stand for real use, and measures that vary less than wall time; [Ruff's benchmarks on CodSpeed](https://codspeed.io/astral-sh/ruff/branches/parse-recursion-limit), which measure each change to Ruff.
