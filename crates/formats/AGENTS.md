The published language: the one output of a command, its refusals, the registry of codes and reasons, the tree's description, a profile and a run's record, with their schemas.
The row `formats`, which is this one crate. It depends on nothing of the workspace.

## Rules

- **The page comes before the code:** [`docs/spec/output.md`](../../docs/spec/output.md) states the output, [`docs/spec/record.md`](../../docs/spec/record.md) the record, [`docs/spec/profile.md`](../../docs/spec/profile.md) the profile, [`docs/spec/questions.md`](../../docs/spec/questions.md) the questions' answers, [`docs/spec/impact.md`](../../docs/spec/impact.md) the impact, and [`docs/spec/check.md`](../../docs/spec/check.md) and [`docs/spec/compat.md`](../../docs/spec/compat.md) the check's, and a statement enters a page in the change that makes the code and a test hold it, so that the pages and the crate never differ. Each page's last section names each statement's test.
- **Every line carries `format_version`, which is the one constant `FORMAT_VERSION` and the number in each committed file's name,** so that a reader knows what it reads. Adding a field never raises it; a change that an older reader would misread does. Held by `src/output/tests/schema.rs`.
- **Every record carries `format_version` 0, the one constant `RECORD_VERSION` and the number in its schema's name; `Record::read` refuses a record deeper than `DEPTH`, then another version, then a value outside the page's sets, then a record that does not hold together,** so that a comparer never reads a record it would misread. Held by `src/record/tests/`.
- **A reader ignores a field that it does not know, and refuses a `format_version` that it does not know before it reads any other field,** so that a later writer can add and an older reader never misreads. `Output::read` is that reader. Held by `src/output/tests/read.rs`.
- **`Output::read` and `Record::read` read a `format_version` by one rule, its plain spelling alone, which `src/version.rs` states once,** so that no rounded number passes for a version. The schemas admit both. Held by `src/output/tests/read.rs`, `src/record/tests/read.rs` and `src/record/tests/schema.rs`.
- **No line nests objects and lists deeper than `DEPTH`, 64 levels, which `src/depth.rs` states once,** so that a reader can bound what it reads: `Output::read` refuses a deeper line with `ReadError::TooDeep`, and `Record::read` a deeper record with `RecordError::TooDeep`, each first of all and whatever its version. Held by `src/output/tests/read.rs` and `src/record/tests/read.rs`, and for every line the program prints by the census of `faces/cli`.
- **No object of a line is closed in its schema,** so that a line with a field added later still meets its schema. Held by `src/output/tests/schema.rs`.
- **Each file of `schemas/`, and `registry.v1.json`, is what the code states, as `generated` in `src/output/schema.rs` lists them, written only by `cargo xtask gen`,** which runs the example `schemas`; `gen --check` names a stale one. A file edited by hand fails `src/output/tests/schema.rs`: never edit one. Every file that the crate publishes is a schema or has one there. A schema whose change an older reader could not read, as `breaks` judges each kind of 3.3 of the page, is refused by both commands, and `gen` then writes no file; `cargo xtask verify` judges the committed schemas that a change touches against the base's once the base holds a release entry, each by the format that its `$id` states, through the example's `--against` (`OUT-003`). Held by `src/output/tests/breaks.rs` and `src/output/tests/schema.rs`.
- **Every refusal's reason is a member of `Reason`, in `src/output/reason.rs` and nowhere else,** with its one code, its message, its fix and the keys of its details, so that no two crates name one reason. It is added by an edit there and its constructor on `Refusal`; its row enters the page in the same change.
- **A refusal is made by its reason's constructor,** so that its message and its fix are the registry's text and its details hold the declared keys. One read from a line holds what the line carried, and its reason may be unknown here.
- **A text that the caller gave is carried no longer than `ECHO`, 128 characters, cut with `…`, by `echo`, which `src/output/bound.rs` states once,** so that a face and the application cut alike. A refusal's constructor takes its values as given: whoever makes one of a caller's text cuts it first. Held by `src/output/tests/bound.rs`, for the cut.
- **A refusal's line holds at most `LINE`, 4,096 bytes with its line feed, each counted as the line writes it, which `src/output/bound.rs` states once; where it would hold more, `Output::line` cuts the texts of `args` further, then names fewer of the list that the details hold, then drops next actions from the last, and nothing else,** so that no refusal passes its bound and the program's own words stay whole. A list of the details is kept by its constructor, as `unread_change`'s is, so that it can name fewer. Held by `src/output/tests/bound.rs`, for each step and for every reason's refusal with its texts at their longest.
- **`Code` and `ExitClass` are closed,** because another exit class would change what every script reading the exit status sees. The number `5` is not used.
- **A line is written by `Output::line` and nothing else:** its fields in the page's order, no space between tokens, and no character raw that could end a line for some reader or steer a terminal (`src/output/text.rs`). Held by `src/output/tests/line.rs`.
- **A message says what happened and its fix what to do, each a full sentence, and a fix never repeats its message.** Held by `src/output/tests/registry.rs`, which also refuses the words that a message never says.
- **The validator, `jsonschema`, is a test's dependency alone, pinned exactly,** so that no program ships it.

## Map

<!-- begin generated map -->
- [`src/decision/`](src/decision/AGENTS.md): a decision's record: what a run answers of one change, as section 9 of `docs/spec/record.md` states it.
- [`src/profile/`](src/profile/AGENTS.md): the profile: what `profile` returns of a codebase's graph, as the page `docs/spec/profile.md` states it.
- [`src/recording/`](src/recording/AGENTS.md): a recording of a run (section 6 of `docs/spec/impact.md`).
<!-- end generated map -->

## Language

Owns:

- **output**: the one JSON value that a command prints, as one line: `format_version`, `ok`, `command`, `args`, then `result`, or `error` and `fix`, then `next_actions`.
- **line**: the one line of JSON that the program prints.
- **format version**: the whole number that every line carries, and that a reader checks first.
- **depth**: how many objects and lists a line nests, the line's own object counted.
- **refusal**: what an output carries when the command is not answered with what was asked: its `error`, with the code, the reason, the message and the details, and its `fix`.
- **code**: the closed class of a refusal, which sets its exit class.
- **reason**: the refusal's own name, a member of the one registry.
- **setting**: a variable that the program reads, with the values that it takes; a value that is not understood is refused with the reason `invalid_setting`.
- **exit class**: one of the seven numbers that the process exits with.
- **next action**: a command that may follow, written so that it runs as it is.
- **description**: what `describe` returns: the tree or a leaf, under one key that names it.
- **leaf**: a command of the tree, as its description declares it: path, template, parameters, result, examples, effect and errors.
- **effect**: what a leaf does to what it works on: read, write or destructive.
- **record**: what a run leaves for a program to read: the rules it was asked to judge, each with its mode and verdict, its findings, and whether it refuses the change.
- **fingerprint**: with a finding's code, the identity of its breach.
- **hop**: one edge of a chain, in a record or an answer of `why` alike: the file, its line where the edge keeps one, the file or the package it loads, whether the edge is certain, its hop word and its mechanism.
- **proof**: the witness that an answer of `why` carries, `Proof`.
- **selection**: what `reach` and `dependents` return, `Selection`.
- **member**: one file or package of the answer of `reach` or `dependents`, with its certainty: `certain` where a chain of certain edges joins it.
- **impact**: `Impact`, what `impact` returns.
- **echo**: a text that the caller gave as an output carries it, `echo`: whole up to `ECHO`, 128 characters, and else cut there with `…`.
- **bound**: how many bytes a refusal's line holds, `LINE`, and what gives way where it would hold more.
- **listed**: the files of a part of a profile, `Listed`: how many in all, and the first `LISTED`, 100.
- **bounded**: the items other than files of a part of a profile, `Bounded`: how many in all, and the first `LISTED`, in the order that whoever made it gave.

Reads from below: nothing.

Reads from the specification: rule, breach, chain, verdict, state, mode, finding, base, cause, paid and a missing import left undecided, each as [`docs/spec/rules.md`](../../docs/spec/rules.md) and [`docs/spec/record.md`](../../docs/spec/record.md) define it, and decision, narrowed, everything, recording, a test's record, ground and ceiling as that page's section 9 does; profile, revision, cycle, size, not admitted, cap, capped and of the standard library, each as [`docs/spec/profile.md`](../../docs/spec/profile.md) defines it; left out, nested tree, environment, a link read through or left out at a path, a path through a link, cut at the bound, project, stated root, judged, invalid, passed over, dropped, missing import, witness, point and hop word (`HopWord`), each as [`docs/spec/graph.md`](../../docs/spec/graph.md) defines it; actor, and the uses opened, loaded, listed and checked, as section 6 of [`docs/spec/impact.md`](../../docs/spec/impact.md) defines them.

Never says: a word of the engine's own that no page states, such as door or debt, since this crate spells answers and knows no graph; envelope, for the output.

Synonyms to avoid: response and reply, for output; status, for exit class; error, for a whole refusal, since `error` is the part of it that holds the code, the reason, the message and the details.

## Commands

```sh
cargo nextest run -p ordy-formats  # the line, the readers, the registry, the profile and the committed files
cargo test --doc -p ordy-formats  # the examples in the documentation
cargo xtask gen  # writes the schemas and the registry from the code
cargo xtask gen --check  # names a stale one, and writes nothing
```

## Pointers

- [`src/output/reason.rs`](src/output/reason.rs), the registry of reasons
- [`schemas/`](schemas/output.v1.json), the committed schemas; [`registry.v1.json`](registry.v1.json), the registry as data
