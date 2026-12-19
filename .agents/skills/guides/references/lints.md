# The lints on a guide

What each lint of the stage `guides` asks of a guide, how to write to it, and what it does not hold. Open this when a finding names one of them, or before you write the kind of guide that it reads.

Each section is a lint's rule in one sentence. What is named under it, a hub and where it is so a file of the tool, states the rule in full, with every number, and `cargo xtask explain` with the lint's id prints its row of the tool's table of lints. A finding's own line says what happened and what to do: read it first.

## GUIDE-001: what a guide names is there

**Every link, every path in a code span, every code name and every lint id that a guide names resolves, by its exact name, among the files that git holds;** none leads outside the repository, and every hub is reached from the root hub by links.

- A path in a code span is read beside the guide, then from the top. A link is read from the guide's own folder, as it renders.
- An example of a place is written so that it claims nothing: with one of the marks that [`skills/AGENTS.md`](../../../../tools/xtask/src/stages/guides/skills/AGENTS.md) lists in it, or in a code block.
- A file that git ignores answers no claim, so a guide that is true on one machine alone is a finding on every machine.
- What holds a rule is named after the words `held by`, on their line, or in the cells of a table's column that those words head: every code span there that is one identifier in small letters with a `_` is read. Such a name is one that a line of code of a Rust or Python file holds, outside `upstream/`, or a lint of `[workspace.lints]` in the root `Cargo.toml`; one that ends with `_` is the opening of names.
- A key or a setting is written before `of` and its file, as `timeout` of `python/pyproject.toml`, and so are several joined by a comma, `and` or `or`: it is then its file's, and is not looked up. A lint that the table does not name is written with its tool, as `clippy::needless_pass_by_value`. Any other name that is no code goes on a line of its own, or loses its code span. A test whose name a macro builds from parts is named by its file. Where nothing holds a rule, say so in words.
- The project's own files at the top, `README.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `REVIEW.md` and `SECURITY.md`, are read for the same claims, and by no other lint on a guide.

Not held: a Markdown file directly in `.agents/skills/`, which belongs to no skill; a file of a skill that is no Markdown; and anything under `.claude/` but the rule cards. A path or a code name written outside a code span and outside a link is read by no lint; neither is a holder named on another line than the words `held by`, or before them, nor a test joined from before to a key and its file. A name resolves while any line of code holds it, so a test renamed in one file is not found while a second file defines its name, or a test names it in a text. Whether the test that is named does hold the rule is a review's to read.

Stated in [the stage's hub](../../../../tools/xtask/src/stages/guides/AGENTS.md) and, for a skill, a pattern and a rule card, in [`skills/AGENTS.md`](../../../../tools/xtask/src/stages/guides/skills/AGENTS.md).

## GUIDE-002: a guide stays inside what an agent can read

**Each hub is inside the lines and the tokens of its class, each chain of hubs inside its own, and the rule cards together and the skills' descriptions together inside what an agent always reads.**

- A hub that the change grew ends with room under its allowance, so a hub that was full is over once a line is added to it.
- The finding of the cards, and of the descriptions, stands at the largest of them: the one to shorten first.
- When a hub is over, a rule moves to the hub that owns it: [finding room](../SKILL.md#finding-room).

Stated in [the stage's hub](../../../../tools/xtask/src/stages/guides/AGENTS.md) and [`class.rs`](../../../../tools/xtask/src/stages/guides/class.rs), for a hub; in [`allowance.rs`](../../../../tools/xtask/src/stages/guides/allowance.rs), for the room that a hub which grew leaves; in [`skills/AGENTS.md`](../../../../tools/xtask/src/stages/guides/skills/AGENTS.md), for what is always read.

## GUIDE-003: a hub has its form

**Every part that owes a hub has one, and a hub is a file of its own in the fixed form:** its header, its sections under their fixed names and in their order, `## Language` where its class carries it and nowhere else, no raw HTML but the two markers of its map, and its generated lines as `cargo xtask gen` writes them: its map, and its first line where its part has a line of its own.

- A stale map, or a stale first line of a part that has a line of its own, is mended by `cargo xtask gen`, never by hand. The root's first line and a member's are written by hand.
- A hub with a part below it and no generated map is a finding: put the map's two markers under `## Map`, and the generator writes between them.
- A section of another name is a finding: what it held goes into a rule, or leaves the hub.
- A hub that is a symbolic link is a finding, and the generator does not write through one.

Not held: what a section's lines say. A reviewer reads that.

Stated in [the stage's hub](../../../../tools/xtask/src/stages/guides/AGENTS.md).

## GUIDE-004: a skill, a pattern and a rule card have theirs

**A skill's index opens with its front matter, in its form; an index, a reference, a pattern and a rule card are inside their sizes and hold no raw HTML; every reference is linked from its index; and no skill and no command file takes a name that a harness keeps for itself.**

- The front matter stands between two `---` lines and holds `name`, the name of the skill's folder, and `description`, with the cue `Use when`, and no other key. A name that YAML would read as a number or a truth value is written in quotes.
- Every other Markdown file of a skill's folder is a reference, wherever it lies, and the index links it.
- A code name that holds angle brackets is written in a code span: outside one, Markdown reads it as a tag of HTML.
- A skill's folder, and a command file of a harness, as `.claude/commands/<name>.md`, takes no name that the harness keeps for itself: [`reserved.rs`](../../../../tools/xtask/src/stages/guides/skills/reserved.rs) lists them, and says what is not refused.

Stated in [`skills/AGENTS.md`](../../../../tools/xtask/src/stages/guides/skills/AGENTS.md).

## GUIDE-005: a guide says what holds now

**A guide's prose holds no calendar date, no to-do mark and no promise of what is to come,** a skill's description too.

- The lint reads forms, and no meaning. A version in calendar form, and a month's name beside a number that is no day of it, are read as dates: write such a one in a code span, or in other words.
- A code block and a code span are not read, which is where a guide names a form in order to refuse it, as `TODO` here.
- When a thing happened belongs to its commit's message, and what is owed to an issue.

Not held: a form beyond those that its hub lists, and a statement of history that holds no date.

Stated in [`standing/AGENTS.md`](../../../../tools/xtask/src/stages/guides/standing/AGENTS.md).

## GUIDE-007: a guide prescribes only what the guard passes

**No guide prescribes a command that the hooks' guard refuses to an agent,** a run of a whole tier first among them, so that an agent that follows a guide is never stopped by the guard.

- A guide prescribes a command on a line of a code block that states a shell or no language, and in a code span under `## Commands`.
- To name a refused command, in order to forbid it, write it in a code span of prose outside `## Commands`, or in a code block that states another language, as `text`.
- The finding gives the guard's own reason, and what the guard says to run in its place.

Not held: a command in the prose of another section; a block of PowerShell, which the guard does not read; the tests of the Python member; and what the guard itself does not judge, which [the guard's hub](../../../../tools/xtask/src/hook/shell/AGENTS.md) lists.

Stated in [`standing/AGENTS.md`](../../../../tools/xtask/src/stages/guides/standing/AGENTS.md).

## GUIDE-009: no `CLAUDE.md` beside a hub

**No `CLAUDE.md` sits in a folder that holds a hub,** for the reason that the root [`AGENTS.md`](../../../../AGENTS.md) gives. Move each of its lines to the hub, as a rule in the hub's form, and remove the file.

Stated in [the stage's hub](../../../../tools/xtask/src/stages/guides/AGENTS.md).

## GUIDE-011: a deleted or moved file brings its hub

**A change that removes or moves a file brings the hub nearest above it,** or a commit of the branch carries the trailer `Guides-Ack` with that hub's path and the reason.

- A moved file owes the hub above its place after the move too.
- One trailer answers for every file under the hub that it names, and for no other hub.
- Read the hub against the change first. The trailer is for a hub that says nothing which the change makes false.

Not held: a file under a folder named `tests`, or named `tests.rs`, which is `TEST-016`'s; a file under `upstream/`, which is `UPSTREAM-001`'s; a file under `changes/`, which is `CHANGE-002`'s; and a public name renamed in a file that stays.

Stated in [`standing/AGENTS.md`](../../../../tools/xtask/src/stages/guides/standing/AGENTS.md).

## WORD-002: a code name under `## Language` is the code's

**A code span under a hub's `## Language` that is one identifier with a capital letter or a `_` is held, as a whole identifier, by a source that its statement names:** the part's own under `Owns`, any part's under `Reads from` and `Translates at`.

- A name under `Never says` or `Synonyms to avoid` is one that the part keeps out, and is not judged.
- A word that names no code is written without the code span.

Not held: a plain word in small letters, a command, a key of one word and a folder's name; and a name with `::`, which is `GUIDE-001`'s. Not told apart: a name that only a string holds, or only a test written inside a source, resolves.

Stated in [`words/AGENTS.md`](../../../../tools/xtask/src/stages/guides/words/AGENTS.md).

## WORD-003: a `## Language` states what it owns in one form

**A hub's `## Language` states what its part owns in the one form that is read:** a paragraph that is `Owns:` and directly after it a list whose items each open with the owned word in bold and a colon, or the paragraph `Owns: no word.`.

- A list of that form under any other paragraph is a finding, since a reader cannot tell whether the part owns its words.
- An item nested under an owned word's item owns nothing: it says more of that word.

Not held, by design: that no two hubs own one word. Each context keeps its own sense of a word it shares, since a context bounds what its words mean; inside one context a word has one meaning, which a review holds, and the context's language rule judges where the semantic tier has one. Nothing refuses by machine that two hubs own one word.

Stated in [`words/AGENTS.md`](../../../../tools/xtask/src/stages/guides/words/AGENTS.md).
