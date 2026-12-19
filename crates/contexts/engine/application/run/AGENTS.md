A run: it builds the graph asked, applies the domain's decisions, and spells the answers in the published language.
A crate of the engine's `application`, whose manifest names what it depends on. It holds four questions, `check` and `impact`, with the engines `Building`, from the outside, and `InMemory`, for tests.

## Rules

- **A face asks through one function for each question, `check` and `impact`, and is handed the published value or the refusal, with what a next action may name,** so that no face spells a word of the engine's own. Held by `src/spell/tests.rs` and `src/spell/tests/questions.rs`, for what is handed; by MAP-003, for what a face may depend on.
- **The engine's own words meet the published language in `src/spell/` alone,** so that one place changes when either does: an `Engine` answers a `Profile`, a `Chain` or `Members`, or says why it is `Unanswered` or `Unasked`, and the spelling makes the `formats` value or the refusal by its reason's constructor. Held by nothing yet.
- **A profile's external packages are marked by `Imports::new` alone, each where `graph` says that its import root is of the standard library,** so that no engine and no test states a mark that the name does not give, and the spelling copies it. Held by `src/profile/tests.rs` and `src/engine/tests/marked.rs`.
- **An answer in the engine's own words holds its own order: a cycle's files each once and by path, a profile's cycles the largest first and then by their files' paths, and each list of what was not read by path,** so that no answer depends on the order it was made in. Held by `src/profile/tests.rs`.
- **A refusal names the folder as it was asked, cut by `echo` of `formats`, and never a path that an engine answers with; what the engine says beside it stands under a key of its own, cut the same way,** so that a refusal's line stays bounded for any face, and `folder` holds no path but the caller's. Held by `src/spell/tests.rs` and `src/check/tests/unread.rs`.
- **A face meets `run`'s own types alone, and never one of `ports` or of the domain:** a profile holds the context's `Revision`, and is made by `Profile::working` or `Profile::fixed`, which name it not; a refusal's why is `Because`. Held by MAP-003 for a dependency; nothing yet for a signature.
- **`Building` reads the outside through `Outside` alone and links the codebase under the roots asked, else those its projects' files state or the graph infers from its projects; a stated root is dropped where the codebase holds no file at the path judged for it, and a project whose file is invalid or of a form not read is passed over, each named in the profile and refusing nothing; a codebase with no roots, which only a root given or a project given twice makes, or one that links into no graph, is `Unbuilt`, a fault of its own,** so that the engine's tests run it over `ports`' in-memory forms, the host chooses the adapters, and no input of this version is refused for what only the engine can get wrong. Held by `src/engine/tests.rs`, `src/engine/tests/refused.rs` and `src/build/tests/`.
- **The build hands the reader of projects' files the paths of the files that stand and what stands beside each project's file, a link left out as a link, and names no build tool and no file of one,** so that what a tool's keys and files mean stays in the adapter that reads them. Held by `src/build/tests.rs`, for what is handed; nothing yet for the names.
- **The build reads each file of the codebase ahead, its bytes and its facts, on the engine's `Readers`, its pool of `Outside`'s threads, never the one that asked, and keeps what each gives by its path,** so that the codebase, and the refusal where a file's bytes cannot be read, the first such file by path, a project's file among them, are the ones that one thread reads; a reader refused leaves one, none an unreadable question. Held by `src/build/tests/threads.rs` and `spawned.rs`, and by the host's `threads.rs`.
- **The answer is the same whatever the tree's cache holds, and whether it can be read or written,** so a cache changes a run's cost alone; a fixed revision is built as any tree, its graph kept by the id of its files, and a written head never kept. Held by `src/build/tests/cache.rs`, `src/engine/tests/kept.rs`, `revisions.rs`, `src/impact/tests/written.rs`, `whole.rs` and the host's `cache.rs`, `cache/`.
- **The build reads a tree as `read_listed` says: through its links by `read_through` alone, each file's bytes once, or as hashed for the key, let go once its facts are made, and what is left out in `Said`,** so that what was not read is named and never counted as nothing. Held by `src/build/tests.rs`, `src/build/tests/through.rs` and `a_run_lets_each_file_s_bytes_go_once_its_facts_are_made`.
- **The key's reading ends at the first file whose bytes are not its row's, and the build reads the rest once,** as `key::contents` says, so that no changed file is held. Held by `src/build/kept/tests/hashed.rs`.
- **The parser that the host composes, `parse_ruff::Ruff`, is held to the suite's check that a parser reads by content alone from these tests, and its stack by its own unit test,** since `parse-ruff`'s own tests may not take `ports-suite` while it holds a bench (MAP-012). Held by `tests/it/parser.rs` and `the_parser_states_the_stack_that_it_parses_on`.
- **`InMemory` answers what a test gave it and composes nothing,** so that a face's tests state what the engine answers: a folder given no answer is not there. Held by `src/engine/tests.rs`.
- **A question is answered as `docs/spec/questions.md` states, over the possible graph: a name that names nothing is refused with the nearest names (4.5), its words read from the home of the folder's repository, the refusals in the order of 4.7.** Held by `src/question/tests.rs` and `src/engine/tests/questions.rs`.
- **A native check is judged as `docs/spec/check.md` states, and an impact as `docs/spec/impact.md` does, each change resolved in `src/resolve/`.** Held by `src/check/tests/`, `src/impact/tests/` and the host's `checked.rs` and `stated/`.
- **A graph's snapshot is handed beside its profile by `snapshot` alone, the bytes as the build froze them, and is read again by `Opened::read` alone, which refuses bytes that are no snapshot, of another major or damaged, each by its own `Unopened`,** so that a reader outside a run, as the Python package, reads the graph that a run profiled and nothing else. Held by `src/opened/tests.rs` and the host's `profile/snapshot.rs`.
- **The modules depend in one direction: `because`, then `opened`, `profile`, `question` and `compatible`, then `build`, then `resolve`, then `check` and `impact`, then `engine`, then `spell`.** Held by nothing yet.

## Language

Owns:

- **run**: one question answered: the graph asked, what an engine answers of it, and its spelling.
- **asked**: the graph that a question is asked of, `Asked`: of the files under a folder, the current one where none is named, now or at a revision.
- **engine**: what answers a question in the engine's own words, `Engine`.
- **unanswered**: why the folder asked of gives no graph, `Unanswered`.
- **question**: what `why`, `reach` and `dependents` ask, in the engine's own words, `Question`, each of its sets named by `Part`.
- **checked**: `Checked` and `Judged`, a check's answer in each reading; `Unchecked` and `Unjudged`, why none.
- **impacted**: `Impacted`, what `impact` answers, or `Unimpacted`; `Reaching` and `Written`, what a face is handed.
- **unresolved**: why a change has no head or no base, `Unresolved`.
- **unasked**: why a question has no answer, `Unasked`: its folder's `Unanswered`, a word that reads as nothing, or a name that names nothing.
- **witness**: the chain that `why` answers, `Witness`, of `Hop`s, and how surely, `Sure`.
- **members**: what `reach` and `dependents` answer, `Members`, each with how surely.
- **refused**: a question that is not answered, as a face is handed it, `Refused`: the refusal, and the folder that a next action may name.
- **found**: what a next action may name, no word of the caller's: `found` of `Refused`, a repository's top as the system gives it, every link resolved; and the one file or package that a question's set names, `Found`.
- **counted**: the members of one sort that an answer lists, `Counted`: how many, how many certain, and the first 100 by name.
- **posed**: a question as the program wrote it, `Posed`: its sets' canonical forms and its other parts, `Given`, which an action asking it again carries.
- **building**: the engine that builds the graph asked from the outside, `Building`.
- **written head**: a revision's head written from its one merge base where its **layer of names**, its names asked sealed (`Layer`), answers the change; else **linked whole**. `heads_had` counts `written`, `taken`, `linked whole`, `not one base`, `change unread` or a `Whole`.
- **outside**: what the engine reads through, `Outside`.
- **threads**: how many threads read, link or check a codebase's files at once, `Threads`: the machine's or fewer.
- **engine in memory**: the engine that answers what a test gave it, `InMemory`, none of `ports`' in-memory forms.
- **spelling**: an engine's answer written in the published language.
- **opened**: a frozen graph read again from the bytes of its snapshot, to be read and never changed, `Opened`.
- **unopened**: why bytes open no graph, `Unopened`: they are foreign, of another layout, or damaged.
- **build**: the reading of a tree into what its codebase says, by `listed` and `read_listed`: the codebase as read, `AsRead`, and `Said`.

Reads from below: the report, from `compat`; refusal, reason and the published results, from `formats`; draft, from `rules`; distance, from `spelling`; tree, working tree, entry, parser, reader of projects' files, reading and beside, from `ports`; parse status and cap, from `facts`; linking, spread, kind, root, project, roots found, statement counts, unresolved call, view, component, selector, sign, witness and reached, from `graph`.

Reads from the specification: profile, cycle, size, not admitted, cap, capped and of the standard library, each as `docs/spec/profile.md` defines it; file, kind, nested tree, environment, left out, a path through a link, cut at the bound, invalid, passed over, dropped, judged and missing import, as `docs/spec/graph.md` does.

Reads from the context: revision and working tree, from [`../../AGENTS.md`](../../AGENTS.md).

Never says: a supplier's name; a word of a face, such as command line, option or rendering.

## Commands

```sh
cargo nextest run -p ordy-run  # the crate's tests
cargo test --doc -p ordy-run  # the example in the documentation
```

## Pointers

- [`formats`](../../../../formats/AGENTS.md), the published language
- [`cli`](../../../../faces/cli/AGENTS.md), the face that asks
- [`python`](../../../../faces/python/AGENTS.md), the face that reads a graph opened again
