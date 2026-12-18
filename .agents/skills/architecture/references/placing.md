# Placing

Where a behaviour goes, and what a crate, a context or a row shows before it exists. Open this when a change brings a concept that has no place yet.

## Name the change first

**Before you choose a folder, list the concepts of the change, each with its owner and its word,** so that a concept is placed by what it knows, and never by what kind of code it is.

1. Write each concept as a noun: a refusal, a leaf, a rendering, a pin.
2. Find the hub whose `## Language` lists it under Owns. That hub's part is where it is decided.
3. Use that hub's word, spelled as the hub spells it. A word that the hub lists under Never says or Synonyms to avoid is not used there.
4. A concept that no hub owns gains its word in its owner's `## Language` in the same change. A word of the product enters its page of `docs/spec/` first, as [`docs/AGENTS.md`](../../../../docs/AGENTS.md) says: [`writing-the-specification`](../../writing-the-specification/SKILL.md) is how.

Exemplar: [`crates/formats/AGENTS.md`](../../../../crates/formats/AGENTS.md) owns refusal, reason and code; [`crates/faces/AGENTS.md`](../../../../crates/faces/AGENTS.md) owns command, command line and rendering, and reads output and refusal from below. So the text of a refusal is decided in `formats`, and the reading of the command line that provokes it in the face.

Held by the fifth check of [`REVIEW.md`](../../../../REVIEW.md), a name with no home, for a public name. Nothing holds the rest.

## Stop at the first yes

**Go down these questions in order, and place the concept at the first yes,** so that two people place one concept alike.

1. Is it a program that somebody runs? `hosts`.
2. Is it what Python's own machinery calls: a hook of pytest, or the Python side of a handle? The member [`python/`](../../../../python/AGENTS.md), which applies the engine's answers and holds no decision that a crate could hold.
3. Is it what a caller meets: the reading of a caller's words, or a rendering? `faces`.
4. Does it speak a context's language? That context, `engine` or `session`. What both speak of is the engine's, since the session reads the engine. Then its layer, below.
5. Is it closed formal machinery that knows no word of ordy? `mechanisms`.
6. Is it a published spelling, which a reader outside the repository relies on? `formats`.
7. Is it plumbing with no policy, which two crates use? `utils`.

Inside a context, the layer is the first yes of these:

1. Does it implement a trait of `ports`, as the driven side does: an adapter for a supplier's crate, or what reaches a file, the clock, a thread or the environment? `infrastructure`.
2. Is it a trait that `application` calls and `infrastructure` implements, the in-memory form of one, or what every adapter of one must do? `ports`.
3. Does it decide, in the context's own words alone, and need none of those? `domain`.
4. Does it apply the domain's decisions, talk to ports or spell an answer, or translate a foreign document while it reaches nothing outside the process? `application`.

**Then the crate: it is the one whose line says that it holds the concept.** A crate or a tool that [`crates/map.toml`](../../../../crates/map.toml) names has its line there; a crate that exists has the first line of its hub. Where no line does, the concept is a `mod` of a crate that exists, or a crate that passes the test to enter.

Each question starts from the `says` line of its row or its layer in [`crates/map.toml`](../../../../crates/map.toml); where a layer's question says more, it is where the map's own crates stand. The repository's own tool is none of these: it stands outside the rows, in `tools/`, and [`tools/AGENTS.md`](../../../../tools/AGENTS.md) states its rules.

Exemplar: the six codes and the registry of reasons are a published spelling, so they are in [`crates/formats/src/output/`](../../../../crates/formats/src/output/code.rs); how a command line's words name a leaf is what a caller meets, so it is in [`crates/faces/cli/src/line/`](../../../../crates/faces/cli/src/line/read.rs); the writing of the line to a stream is the program's, so it is in [`crates/hosts/ordy/src/main.rs`](../../../../crates/hosts/ordy/src/main.rs).

Held by nothing yet, save that every crate and tool that the map names says what it holds: a map in which one does not is a `[map]` finding. Once a crate exists, the stage `map` holds what it depends on: [`the-map.md`](the-map.md).

## Worked examples

These are behaviours of the design, each placed by the questions above: the first column is the behaviour, the second where it is decided, and the third what else takes part. An example places a behaviour and defines no word: a word of the product is defined by its page of `docs/spec/`, as [`docs/AGENTS.md`](../../../../docs/AGENTS.md) says.

| Behaviour | Decided in | What else takes part |
|---|---|---|
| Importing `a.b.c` also loads `a` and `a.b`. | `graph`: an edge to each parent package is part of how code loads | |
| An import inside a function loads later, and not at import. | `graph` derives when the target loads | `facts` keeps the import's scope as the file states it, and `parse-ruff` reads it from the syntax |
| A dotted string handed to `importlib.import_module` becomes a possible edge. | `graph` knows that the call loads, and makes the edge possible | `fold` gives the values the string may take; `parse-ruff` records the call's shape and those values in the file's facts |
| A conftest's fixtures reach every test below its directory. | `graph`: how pytest loads test code is part of how code loads, so it is the domain's and no adapter's | |
| A relative import resolves against the importing file's package. | `graph` | `run` reads the roots through a trait of `ports`, and hands them over as data |
| What a file reaches, of what loads, avoiding a given set. | `graph`, where the sets are asked | every fast path is tested against the reference model |
| Of two chains of equal length, every run shows the same one. | `graph`: files are numbered in the order of their sorted paths, and a search takes the lowest first | |
| A forbid rule is possibly broken when only a possible edge joins its ends. | `rules` | |
| A grant that an ancestor's constraint overrides is reported. | `rules` | `run` reads the rule files through a trait of `ports` and hands them over as declarations |
| The breaches that are new since the base, and the one import that caused many of them. | `rules`, over `graph`'s alignment of two graphs | `run` builds both graphs |
| A test is selected because a recording says it opened a changed data file. | `impact` | `recordings-files` reads the recording, whose form `formats` owns |
| Propagation cost, and a bound on it held as a ratchet. | `measures` computes it; `rules` holds the bound | `run` supplies the base's value |
| A snapshot of the graph at a git commit, built with no checkout and kept by commit. | `run` decides the steps and what each is keyed by | one adapter reads git's objects, and another keeps the bytes |
| A snapshot file is mapped into memory and read. | `graph` owns the layout, and reads it from any bytes, holding no file | the cache's adapter maps the file and hands over the bytes |
| Whether an edit that a coding harness reports breaks a rule, answered in that harness's own form. | `rules`, for the answer | the face `cli` translates the harness's event, and the answer into its reply; `run` answers |
| A rule that an adopter wrote in Python crashes in its worker. | `rules` says what a rule that crashes means for the answer | an adapter starts the interpreter, behind a trait of `ports`; `run` hands the result on; the Python face wraps `run`'s answer in a read-only handle; the host of the extension module composes |
| A first rule file is drafted, and every rule in it holds today. | `rules` decides which units to propose, each with what it reads and publishes; `declarations` spells them as a document, and holds that a check keeps every rule of it | `run` builds the graph, asks, and puts the document after what stood; an adapter writes its text, and the face `cli` the file, never over one that exists |

## The test to enter

**A row, a context and a crate each exist for a reason that a `mod` cannot give,** so that the tree grows only where a boundary needs holding. What does not pass is a `mod` of a crate that exists.

| It is | It needs |
|---|---|
| a row | a direction of dependency that no row has |
| a context | a word that means one thing in it, and another in a context that exists |
| a crate | a boundary that a `mod` cannot hold, such as a layer's purity or one supplier's confinement; or a second program |
| a crate of `utils` | besides: two crates that use it, and no policy |

State the reason in the pull request, under Scope, so that it is read with the change.

Exemplar: `formats` is a crate, and a row of its own, because nothing that prints the published language may shape it. Its row's list in the map is empty, which MAP-005 holds.

Held by nothing yet. [`crates/AGENTS.md`](../../../../crates/AGENTS.md) carries the rule in one line; this is its long form.

## When no place fits

**When no place fits, the map is wrong, and the map changes: never a list of exceptions.**

Stop that part of the work, and report it: which concept, which questions it failed, and the direction of dependency that it needs. A change to the map is a change of its own, with its reason in the pull request. A crate's own section of the map is for a crate held more strictly than its place, or for an exception that the map's comments state; it is never a way to pass.

Held by nothing yet.
