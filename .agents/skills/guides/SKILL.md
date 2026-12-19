---
name: guides
description: "How a guide is written and kept true in this repository: the kinds of guide and what each is for, how a rule is admitted, the form of a hub and the language of a part, what each lint on a guide asks, what a guide never holds, when a change owes a guide an edit, and how to find room in a hub that is full. Use when you write or change a hub, a skill, a pattern or a rule card, move or delete a file that a hub describes, or read a GUIDE or WORD finding."
---

# Guides

How a guide is written, and how it is kept true. This file is an index: what a guide is, what to do before you write one, the form that each part of it takes, the one reference to open for a lint, and each rule in one line with what holds it.

Two kinds of file state the facts, and this skill repeats neither. The hubs of the stage `guides` state what each lint holds: [the stage's own](../../../tools/xtask/src/stages/guides/AGENTS.md), and below it [`skills/`](../../../tools/xtask/src/stages/guides/skills/AGENTS.md), [`standing/`](../../../tools/xtask/src/stages/guides/standing/AGENTS.md) and [`words/`](../../../tools/xtask/src/stages/guides/words/AGENTS.md). With them, [`class.rs`](../../../tools/xtask/src/stages/guides/class.rs) and [`allowance.rs`](../../../tools/xtask/src/stages/guides/allowance.rs) state a chain of hubs' and a hub's numbers: the first the classes of hub, the allowance of each and what the hubs along a chain of hubs may add up to, the second the room that a hub which grew leaves under its own.

## The kinds of guide

| A guide | Where | What it is for |
|---|---|---|
| a hub | an `AGENTS.md`, in the folder of its part | it states the rules and the words of the part it stands in, and what is run there |
| a skill | a folder of `.agents/skills/`: its index, `SKILL.md`, and its references | it says how to do a kind of work, and points at the hubs for the rules |
| a pattern | a file of `.agents/patterns/` | the long form of an engineering pattern that several rules rest on |
| a rule card | a file of `.claude/rules/` | it is always loaded, so it says only what must be read before anything else, and points |

A file is a guide by its place alone, as [`roster.rs`](../../../tools/xtask/src/stages/guides/roster.rs) says. The root hub says where a hub is owed.

## Before you write a guide

1. **Read the hubs,** from the root [`AGENTS.md`](../../../AGENTS.md) down to the folder of the guide. What a hub above states is not said again below it.
2. **Find the one home of what you are about to say.** A rule lives in the hub of the part that owns every file it governs, a word in the `## Language` that owns it, a procedure in a skill. Every other guide points there, and copies nothing.
3. **Admit a rule in its order:** the lint, then the hub's rule, then a skill's step, as the next section says.
4. **Write the guide in the change that makes it true,** with the code, so that no commit holds a guide that is false.
5. **Run `cargo xtask gen`,** which writes each hub's map and, where its part has a line of its own, its first line, **and then `cargo xtask verify --fast`.** The stage `guides` judges the hubs above each changed path, and every skill, pattern and rule card; when the change touches a Rust or Python file, it judges in every hub what the hub names as holding a rule.
6. **Read a finding by its id:** `cargo xtask explain` prints what the lint holds, the hub that states its rule and how its findings are mended, and [`lints.md`](references/lints.md) says what each lint asks of you and what it does not hold.

## How a rule is admitted

**A rule enters in this order, and in no other,** so that a guide never states what nothing holds without saying so.

1. **A lint that holds it,** with a case that must fail. A lint is a row of the tool's table of lints, [`lints.rs`](../../../tools/xtask/src/lints.rs), and [`writing-tests`](../writing-tests/SKILL.md) says how its case is recorded and proved to bite.
2. **The hub's rule,** in the hub of the part that owns every file the rule governs: a bold clause that stands alone, its reason in one clause, and what holds it.
3. **A skill's step,** where doing it needs a procedure.

Never an appended note: a sentence added under a guide's last section, outside its form, is a rule that no reader looks for. And never "held by" what does not hold it. Name the lint or the test that fails when the rule is broken, and open the test before you name it. Where nothing fails, say "nothing yet", plainly.

Exemplar: in the root [`AGENTS.md`](../../../AGENTS.md), the rule that no answer depends on order is a bold clause, then "so that two runs give the same bytes", then the lint that holds it; and its rule on licences says in so many words what nothing holds.

Held by the census of [`census.rs`](../../../tools/xtask/tests/verify/table/census.rs), for a lint with no case that must fail and for a row whose hub does not name its id. Nothing holds the order. `GUIDE-001` holds that each name which a guide gives there is one that the code holds, a lint of the workspace, or a key with its file, and nothing holds that it does hold the rule: a review opens the test.

## The form of a hub

**A hub is a header, then its sections in one order, each left out where it does not apply.**

| Part | What it holds |
|---|---|
| the header | the text before the first heading. Its first line is the part's own line, which `cargo xtask gen` writes where the part has one; the root and a member have none, and theirs is written by hand, as [`tree.rs`](../../../tools/xtask/src/stages/guides/tree.rs) says. What follows says by hand what the part is and where it stands |
| `## Rules` | a list, each item one rule: the bold clause, the reason, what holds it |
| `## Map` | the generated map between its two markers, one line for each part below; a line written by hand stands outside the markers |
| `## Language` | the words of the part, as the next section says; only in a hub whose class carries it |
| `## Commands` | one code block of a shell: what is run in this part, each command with a comment that says what it runs |
| `## Pointers` | a list of links to what to read next, each with what it is |

A hub's class comes from its folder's place, and sets its allowance and whether it carries `## Language`: [`class.rs`](../../../tools/xtask/src/stages/guides/class.rs) states both, and [the tool's hub](../../../tools/xtask/AGENTS.md) owns the words class, allowance and chain of hubs. A hub that a change grows ends with room under its allowance, the share that [`allowance.rs`](../../../tools/xtask/src/stages/guides/allowance.rs) states. So a hub that is full needs room before it takes a line: the last section says how.

Held by `GUIDE-002` and `GUIDE-003`. Nothing holds what a section's lines say beyond their form.

## The language of a part

**`## Language` states the words of its part, each statement a paragraph that opens with its own words.**

| Statement | What it is for |
|---|---|
| `Owns:`, and directly after it a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` | the words that this part defines |
| `Reads from`, with where it reads them | the words that another part owns and this part uses, in their owner's sense |
| `Translates at`, with the files | where a word of another part or of an outside tool becomes one of this part's |
| `Never says`, each with the word to use | the words that this part keeps out |
| `Synonyms to avoid`, each with the word it stands for | the near words that would blur an owned one |

- **Two contexts may each keep their own sense of a word,** since a context bounds what its words mean: inside a part each word has one sense, which a review holds, and the part's language rule judges where the semantic tier has one. A part that means another part's sense reads the word from it, and nothing refuses by machine that two hubs own one word. A word of an outside tool and a word in its plain sense are not owned.
- **A code name in a code span there is the code's,** spelled as the code spells it: under `Owns` it is of the part's own sources, under `Reads from` and `Translates at` of any part's.
- **A word of the product enters its page of `docs/spec/` first,** as [`docs/AGENTS.md`](../../../docs/AGENTS.md) says: [`writing-the-specification`](../writing-the-specification/SKILL.md) is how.

Exemplar: [`crates/formats/AGENTS.md`](../../../crates/formats/AGENTS.md) owns its words in a list, and [`crates/faces/AGENTS.md`](../../../crates/faces/AGENTS.md) reads some of them from below.

Held by `WORD-003` and `WORD-002`, and by the fifth check of [`REVIEW.md`](../../../REVIEW.md), for a public name with no home. As advice, the rules `LANG-001.tools`, `LANG-001.python` and `LANG-001.engine` of the semantic tier hold a file of the tool, of the Python member and of the engine to its part's language, as [`semantic`](../semantic/SKILL.md) says; no rule reads the other hubs under `crates/` yet.

## What a guide never holds

| A guide never holds | Held by |
|---|---|
| a calendar date, a to-do mark, or a promise of what is to be built | `GUIDE-005` |
| a statement of history: what a part was, when a thing changed, who asked for it | `GUIDE-005`, for a date; a review for the rest |
| a command that the hooks' guard refuses to an agent, a run of a whole tier first among them | `GUIDE-007` |
| raw HTML | `GUIDE-003` in a hub, `GUIDE-004` in every other guide |
| a rule copied from the guide that owns it | nothing yet |
| a name, a path or a title of anything that is not in this repository | `GUIDE-001`, for a link or a path that leads nowhere; nothing yet for a name in prose |

A guide says what holds now. When a thing happened belongs to its commit's message, and what is owed to an issue. The last row is the root hub's rule, cite only what is in this repository, read of a guide.

## When a change owes a guide an edit

**The guide changes in the change that makes it false,** so that the code and what is said of it are read together.

| The change | It owes | Held by |
|---|---|---|
| deletes or moves a file | the hub nearest above the file, and above its place after the move; or the trailer below | `GUIDE-011` |
| renames a public name: a crate, a type, a command, a word of a message | each guide that names it, and the `## Language` that owns the word | `GUIDE-001`, for a path, or an item named from its crate, in a code span; `WORD-002`, for a name under `## Language`; the first check of [`REVIEW.md`](../../../REVIEW.md) for the rest |
| changes what holds a rule: a lint, a test, a lint of the compiler | the rule's "held by", in its hub and in each skill that gives it in one line | `GUIDE-001`, for a lint id that is no row, and for a holder's name that no code holds any longer; nothing yet for a holder named on another line than the words, or for a name that another file or a text still holds |
| changes a command or one of its options | the `## Commands` of the hub that states it, and each skill that shows it | `GUIDE-007`, for a command that the guard refuses; nothing yet for one that is gone |
| adds, moves or removes a part that has a hub | the generated lines of the hubs around it: run `cargo xtask gen` | `GUIDE-003` |

Where the hub above a deleted or moved file says nothing that the change makes false, a commit of the branch carries a trailer that names the hub and says so. One trailer answers for every file under that hub:

```text
Guides-Ack: crates/formats/AGENTS.md, the hub names no file of its folder
```

Read the hub against the change before you write the trailer. It records that the hub was read, and is never a way around the reading.

## Finding room

**When a hub is full, a rule goes to its one home, and no rule is dropped or cut to fit.** The remedies, in this order:

1. **A rule moves, word for word, to the hub of the part that owns every file it governs.** Find the rule of the full hub that governs the files of one part below it, and no file outside that part. Where the part has no hub yet, a folder that carries rules of its own gains one, as [`class.rs`](../../../tools/xtask/src/stages/guides/class.rs) says that a folder inside a crate may; it gains one for that reason, and never because the hub above is full. Then make the hub above show the part: where it holds no generated map, put `## Map` at its place among the sections, with the two markers below on lines of their own, and run `cargo xtask gen`. The generator writes a map between markers that stand, and writes none where they do not.
2. **A rule that a skill or the code's own doc states in full becomes one line that points at that one home.**
3. **Where neither is so, the work stops there, and you report it:** which hub, which rule, and why no part below owns it and no other home states it. An allowance is never raised to fit a rule: it is the tool's, among the files that judge a change that [`GOVERNANCE.md`](../../../GOVERNANCE.md) lists.

```markdown
## Map

<!-- begin generated map -->
<!-- end generated map -->
```

Never let an allowance decide where code lives: a `mod` is laid out as [`architecture`](../architecture/SKILL.md) says, and its hub follows it.

Held by `GUIDE-002`, for the allowance, and by `GUIDE-003` and `GUIDE-001`, for a hub below that the hub above does not show. Nothing holds that a rule which left a hub arrived in another: a review reads the two hubs together.

## The rules, each in one line

[`lints.md`](references/lints.md) gives each lint a section: what it asks, how to write to it, and what it does not hold.

| Rule | Held by |
|---|---|
| What a guide names is there: a link, a path, a code name, a lint id, what holds a rule | `GUIDE-001` |
| A guide stays inside what an agent can read | `GUIDE-002` |
| A hub has its form and its generated lines | `GUIDE-003` |
| A skill, a pattern and a rule card have their form and their size, and no skill takes a name that a harness keeps for itself | `GUIDE-004` |
| A guide says what holds now | `GUIDE-005` |
| A guide prescribes only what the guard passes | `GUIDE-007` |
| No `CLAUDE.md` sits beside a hub | `GUIDE-009` |
| A deleted or moved file brings the hub above it | `GUIDE-011` |
| A code name under `## Language` is the code's | `WORD-002` |
| Inside a part a word has one sense, and two contexts may each keep their own | a review, and as advice a part's language rule of the semantic tier |
| `## Language` states what its part owns in one form | `WORD-003` |
| A fact has one home, and every other guide points | nothing yet |
| A rule is admitted by its lint, then its hub, then a skill | the census, for a lint with no case; nothing yet for the order |
| A full hub moves a rule to its one home, and never drops one | nothing yet |

## Running the lints

```sh
cargo xtask gen  # writes each hub's map, and its first line where its part has a line of its own
cargo xtask verify --fast  # the lints alone, the stage `guides` among them
cargo xtask explain GUIDE-011  # one lint's row: what it holds, where it is stated, how it is mended
cargo nextest run -p xtask -E 'test(/guides/)'  # the tool's tests of the lints on a guide, and their recorded cases
```

## Pointers

- [`tools/xtask/src/stages/guides/AGENTS.md`](../../../tools/xtask/src/stages/guides/AGENTS.md), the stage's hub, and the hubs of its three parts below it
- [`tools/xtask/src/lints.rs`](../../../tools/xtask/src/lints.rs), the tool's table of lints
- [`tools/xtask/src/hook/AGENTS.md`](../../../tools/xtask/src/hook/AGENTS.md), what the guard refuses, and below it [`shell/AGENTS.md`](../../../tools/xtask/src/hook/shell/AGENTS.md), what it does not judge
- [`REVIEW.md`](../../../REVIEW.md), what a review reports of a hub
- [`architecture`](../architecture/SKILL.md), where the code that a hub describes goes
- [`writing-the-specification`](../writing-the-specification/SKILL.md), where a word of the product enters
- [`writing-tests`](../writing-tests/SKILL.md), how a lint's case is recorded
