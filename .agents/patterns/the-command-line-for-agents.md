# The command line for agents

The program's first reader is another program: an agent that runs `ordy` in a subprocess and reads what it prints. So every call prints one line of JSON, a call that cannot be answered is answered with a line too, each line says what may be run next, and the program describes its own commands. A person is served second, by a rendering they ask for.

The contract is the page [`docs/spec/output.md`](../../docs/spec/output.md): what a reader may rely on is stated there, and only there. This file says why the page has the shape it has, and how a leaf is built to it. The exemplar is the leaf `describe`, in [`crates/faces/cli/src/describe/`](../../crates/faces/cli/src/describe/leaf.rs).

## What an agent needs, and what gives it

| An agent needs | So | The page |
|---|---|---|
| one read, and one parse | every call prints exactly one JSON object, on one line of standard output, the same to a terminal as to a pipe | section 1 |
| never to guess at prose | a refusal is a line too: an unknown command, an unknown option and a setting that is not understood are each answered in the one form | 1.2 |
| something stable to branch on | a refusal carries a `code` and a `reason`, and every value that varies is a key of `details`; no program reads a `message` | section 2 |
| to branch without parsing | the exit status is the class of the outcome | section 4 |
| to know what to do about it | a refusal carries a `fix`, as an instruction | section 2 |
| to know what to run next | every line carries `next_actions`: commands that run as they are written | section 2, 8.5 |
| to learn the commands with no document | the tree describes itself: `describe`, and `--help`, which returns the same with the result's schema by its name | section 6 |
| to trust that description | a census holds every leaf to what its description declares | 6.4, 6.6 |
| lines that cannot grow or steer at a caller's choice | a caller's text is carried cut, escaped and bounded | section 8 |
| to go on working after an upgrade | the format has a version, a reader ignores a field it does not know, and the codes and the exit classes are closed | section 3 |

Run it and read it:

```sh
cargo run -q -p ordy -- describe  # the tree, as one line
cargo run -q -p ordy -- describe nope  # a refusal: exit 3, and the nearest leaf next
cargo run -q -p ordy -- describe describe --human  # one leaf, rendered for a person
```

## A refusal is data

A refusal is the answer when the command is not answered with what was asked. It is made of parts that a program reads, and parts that a reader reads:

- **`code`** is one of six, and sets the exit class. A program branches on it.
- **`reason`** is the refusal's own name in the one registry. A program branches on it.
- **`details`** holds every value that varies, under the keys that the reason declares.
- **`message`** says what happened and **`fix`** what to do, each in full sentences, for a reader. Their wording is not promised.

In the code a refusal is a value, made by its reason's constructor, and the leaf returns it as it returns a result: [`failure.md`](../skills/coding-style/references/failure.md) of `coding-style`. The registry is one closed sum: [`alternatives-as-a-closed-sum.md`](alternatives-as-a-closed-sum.md).

## Next actions

A next action is a command that the program takes, with a sentence that says what it does. A line lists the commands that may follow, the most useful first. After a refusal they are the way back: the description of the nearest leaves, then the list of every leaf.

- **It runs as it is written:** it begins `ordy `, holds no placeholder and sets no variable.
- **It is made from the tree, never from the caller's words,** so that no line carries a caller's text into a command that an agent may run. `Tree::listing`, `Tree::describing` and `Tree::near`, in [`crates/faces/cli/src/tree/next.rs`](../../crates/faces/cli/src/tree/next.rs), are the three that exist.
- **Run back, it is answered with a result.** The census runs every next action of every answer.

## The tree describes itself

`ordy describe` returns every leaf with its path and its description, and the options that every command takes. `ordy describe <name>` returns one leaf as it declares itself: its template, the JSON Schema of its arguments and of its result, examples that run as written, its effect, and every refusal that a command line to it can meet. `<path> --help` returns the same but for the result's schema, which it gives by its name, so that a reader who asks how to call a command is not handed the whole of what it returns; the bare program returns the tree.

A description is a promise, so it is held. The census, in [`crates/faces/cli/tests/it/census.rs`](../../crates/faces/cli/tests/it/census.rs), reads every leaf from the one list, `tree()`, and checks what each declares against what it does: its examples run and meet its schemas, each refusal it lists is provoked by a command line it states, and it lists each refusal that such a command line can meet. Each check must find a leaf made wrong on purpose, in [`crates/faces/cli/tests/it/planted.rs`](../../crates/faces/cli/tests/it/planted.rs).

## Building a leaf

1. **The page first.** State what the leaf returns and each refusal it gives, in [`docs/spec/output.md`](../../docs/spec/output.md) or the page of its area. A reason that the registry lacks is added to `formats` first. [`writing-the-specification`](../skills/writing-the-specification/SKILL.md) says how a statement enters a page.
2. **One folder, and one entry.** A folder of `crates/faces/cli/src/` named for the leaf, with `leaf.rs`, `args.rs`, `run.rs` and `tests.rs`; and one entry of `tree()`, in [`crates/faces/cli/src/answer/leaves.rs`](../../crates/faces/cli/src/answer/leaves.rs).
3. **`leaf.rs` declares.** The path, the description, the template, the two schemas, the examples, the effect and the refusals; and, with `Command::refusing`, a command line that provokes each refusal it lists. Every leaf lists `unknown_option`, `invalid_setting` and `invalid_word`, which a command line to any leaf can meet.
4. **`args.rs` reads the leaf's own words** into arguments, by name. A text that the caller gave passes through `echo`, which carries at most `ECHO` characters of it.
5. **`run.rs` returns** the outcome and the next actions, as a `Ran`. It prints nothing, and reads nothing of the process.
6. **The tests.** The unit tests in `tests.rs` state exact lines from the page. The census holds the leaf from the change that adds it. Add the leaf's cases to the goldens, in both forms: [`cases-and-goldens.md`](../skills/writing-tests/references/cases-and-goldens.md) of `writing-tests`.

[`crates/faces/cli/AGENTS.md`](../../crates/faces/cli/AGENTS.md) states the crate's rules, and [`crates/faces/AGENTS.md`](../../crates/faces/AGENTS.md) the row's.

## What a leaf never does

- It never prints, and never ends the process: it returns, and the host writes. [`decide-apart-from-apply.md`](decide-apart-from-apply.md) says why.
- It never answers in a second form: no text beside the line, no line that is not the output.
- It never builds a `message` from what the caller gave: what varies goes in `details`.
- It never chooses an exit number: the code sets the class.
- It never offers a next action that needs editing before it runs.
- It never makes the rendering say more than the line: the rendering is made from the output alone, and is no promise.

## What holds it

- The census and its planted leaves, for what each leaf declares, each next action, each bound of a line.
- The goldens of [`crates/faces/cli/tests/it/goldens/`](../../crates/faces/cli/tests/it/goldens/json/tree.json), for the bytes of every answer in both forms.
- The committed schemas, [`crates/formats/schemas/output.v1.json`](../../crates/formats/schemas/output.v1.json) and [`crates/formats/schemas/description.v1.json`](../../crates/formats/schemas/description.v1.json), which every line and every description meets.
- Section 10 of the page, which names what holds each of its statements.
