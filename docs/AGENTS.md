The one copy of the public prose: the specification and the project's policies.
A member outside the workspace. It holds Markdown alone, and no code depends on it but the tests that hold a page or a case to the code.

## Rules

- **The page comes before the code:** a page of `spec/` states an area in public words, and the code and the tests of that area follow it, so that a reader of the repository needs nothing outside it.
- **Every statement of a page of `spec/` is one that the code and a test hold,** and the page's last section names the test, so that a page never promises what nothing checks. A statement stops promising in the change that stops holding it, and keeps its number unless it is its section's last, as `writing-the-specification` says. The versioning page is a page too: its statements are what its section "What holds this page" answers for, and that section says which a test holds.
- **A page cites only what is in this repository,** so that every citation resolves.
- **A word of the product enters a page first,** and the hub and the code that use it follow in the same change, so that a word has one definition.
- **An example line in a page is a golden,** so that an example cannot go stale. Held by `crates/faces/cli/tests/it/goldens.rs`, the check page's by `crates/faces/cli/tests/it/check.rs`, and the impact page's by `crates/faces/cli/tests/it/impact.rs`.
- **A page says what is promised and what is not,** so that a reader knows what a release may change.
- **Every case of `spec/cases/` holds its first layer on the reference model, its second layer waits only for sections that the pages give, and each of its command lines hands the words it states under bash and under zsh,** so that a case shows only what the pages and the model hold, and a line a reader copies runs in either shell. What no page states yet is a sketch, written in bold in one form, `**Sketch, <page> <number>:**`, with the section of the page that is silent on it, and a case's sketches are exactly the sections that its second layer waits for; a second layer that waits for none states its answers, and the program runs its lines over the tree and the history that it gives; a case holds no raw HTML. Held by `tools/replay/tests/it/canonical.rs`, and the runner by `tools/replay/tests/it/planted/`; the first minute's second layer by `crates/hosts/ordy/tests/it/checked/first_hour.rs`.

## Map

- `spec/`: the specification, a page for each area. [`spec/output.md`](spec/output.md) states the one line that every command prints; [`spec/graph.md`](spec/graph.md) the tree that a codebase is read from, a graph's files and their kinds, its roots and how they are found, each file's module name, edges, each edge's hop word and mechanism, what an import statement names, the orders of the roots that are allowed for a statement and the names that several files bear, the line of its statement that each edge keeps, the edges that a rule or a question follows, what a file names, reach, components and units, and the reading of a tree through its links; [`spec/selector.md`](spec/selector.md) the sets, each operator's law and the written form; [`spec/rules.md`](spec/rules.md) the three forms, the files that a rule judges, their breaches, signs and verdicts, a head compared with several bases, the two default rules, and what a declared rule says; [`spec/documents.md`](spec/documents.md) the configuration that declares rules: where it stands, its tables and their keys, how a set is written, and what is refused of it; [`spec/questions.md`](spec/questions.md) what `why`, `reach`, `dependents` and `query` answer: the witness from one set to another with each hop, and a set or its reach or dependents with each member's certainty; [`spec/record.md`](spec/record.md) a run's record, its rules and its findings, and a decision's record; [`spec/check.md`](spec/check.md) what `check` answers of a change in its native reading: its head and its base, the merge bases of the two, the configuration it looks for, the default rules and the declared ones it holds, the files of the change not read whole, and its exits; [`spec/migrate.md`](spec/migrate.md) what `rules migrate` writes of import-linter's contracts, in which files, and what it leaves, what `rules freeze` writes back as one file of contracts, and how far the two undo each other; [`spec/init.md`](spec/init.md) what `init` drafts for a repository that declares no rule: its units, what each reads and publishes, and the file that declares them; [`spec/impact.md`](spec/impact.md) what `impact` answers: what a change touches, the tests that it can reach with the chain of each, and why every test is to run; [`spec/profile.md`](spec/profile.md) what `profile` answers: a graph's files of each kind, the roots it was read under with those dropped, the projects passed over and each project with its own roots, what its statements name outside it and how much of that is of the standard library, its cycles at import and what was not read whole.
- `spec/cases/`: the specification's cases, one for each canonical use of the product, read by the tests of `tools/replay`.
- [`versioning.md`](versioning.md): the versioning page: what a version promises, and how each change is recorded.
- [`from-import-linter.md`](from-import-linter.md): the quickstart for a team on import-linter, each output a real one of the release that it names.
- [`writing-rules.md`](writing-rules.md): each kind of rule in its smallest form, with an import that it refuses and what is printed. Held by `crates/hosts/ordy/tests/it/checked/written.rs`, which runs each example.
- [`coding-agents.md`](coding-agents.md): keeping a coding agent's changes inside the rules: the lines for its instructions, a commit hook, CI as the backstop, Claude Code's stop hooks, and three measures of whether it helps, each script and setting run as written with the release that it names.

## Language

Owns:

- **specification**: the pages of `spec/`, which state what the product does in public words.
- **page**: one file of `docs/` that states what is public: a file of the specification, on one area, or the versioning page.
- **statement**: one numbered sentence of a page of `spec/`, or one row of its tables, which the code and a test hold.
- **surface**: a part of what the versioning page covers that a committed file states, with its tier, as its table of surfaces lists it.
- **waiting file**: a file of `changes/` that records a change of a surface until a release gathers it.
- **release entry**: the file of `releases/` into which a release gathers its waiting files, from which `CHANGELOG.md` is written.
- **case**: one file of `spec/cases/`: who it is for and what they want; its first layer, a graph, its rules and the verdicts and breaches expected; and its second, a tree, where its lines run in one the history beneath it, its command lines, the words each hands to the program and the answers expected, with the sections of the pages that the answers wait for.
- **datasheet**: at the head of what states a record's format, its owner, grain, caveats and freshness, each naming the statements that it rests on.
- **sketch**: a part of a case that no page states yet, marked in bold, `**Sketch, <page> <number>:**`, with the section of the page that is silent on it.

Reads from below: the words of the area that a page states, each defined in that page: of the graph page, the hop words, a point and what follows the edges, for which the model's `Followed` is named, a file's kind, source or test, what a file names (2.12), the verb keeping its plain sense elsewhere, a tree, a nested tree and an entry left out, the reading of a tree through its links, a link's target, where it leads, inside the tree, outside, to nothing or nowhere, a folder of a tree, a link read through or left out where it stands, a path through a link, what a link adds, a loop, the bound, and a reading cut at the bound, a project, its build backend, a file of it invalid or of a form not read, a project passed over, the path judged for a stated root, a stated root dropped, a root and its source, given, stated or inferred, a component, a chain's witness, a hop's edge, a step of a route, a chain's weakest hop word, a file's module name and its package, the name that a file bears, the orders of the roots allowed and those that count, an outcome, a statement that fails, open or closed, a regular package, a namespace package and its portions, an `__init__.py` that extends its path, a package with no file, an external package with its import root, and a missing import, kept beside the statements that write it, and an environment; of the rules page, a bound's count (1.7), the set it counts, the verb keeping its plain sense, a rule's universe, a pattern, what matches nothing, a head, a finding of the declarations, the word finding keeping the record page's sense elsewhere, and a default rule; of the check page, the native reading, a head's commit, a merge base, a remote's default branch and a configuration; of the record page, a bounded part and a missing import left undecided; of the questions page, a question's home, a member's certainty, and a name of a set and one that names nothing; of the profile page, a cycle, which is a set of files where the cycle of the rules page is a route, its size, a cap, and a name of the standard library; of the impact page, a file touched, a start, an empty change, a test owed, one surely reached, a cause and an untested file.

Never says: a name, a path or a title that is not in this repository.

## Commands

```sh
cargo nextest run -p ordy-cli -E 'test(the_two_example_lines_of_the_page_are_the_goldens_of_their_cases)'  # the page's examples against the goldens
cargo nextest run -p replay -E 'binary(it)'  # each case's first layer on the model, and its command lines under bash and zsh
```

## Pointers

- [`spec/output.md`](spec/output.md), the output
- [`spec/record.md`](spec/record.md), the record
- [`spec/profile.md`](spec/profile.md), the profile
- [`spec/check.md`](spec/check.md), the check
- [`spec/impact.md`](spec/impact.md), the impact
- [`spec/recorder.md`](spec/recorder.md), the recorder
- [`spec/selection.md`](spec/selection.md), the selection
- [`spec/python.md`](spec/python.md), the Python package
- [`../crates/formats/AGENTS.md`](../crates/formats/AGENTS.md), the crate that holds them
