# The review standard

What a review of a change to this repository reports, whether a person or an agent makes it. It is complete on its own: the files it links are context.

## What a review reads

The change, the tree, git's history and the pull request: its description, its commits, the result of `ci-ok` and its threads. Nothing else. The rules a change is held to are in [`AGENTS.md`](AGENTS.md) and in the hub nearest each file it touches.

## What a finding is

Report a finding only when you can name the concrete input or state that goes wrong, and what happens then:

- a wrong answer or a crash, on a path that input can reach;
- a broken promise of a published format: an exit code, a field or the shape of a line that a reader relies on, such as those [`tools/xtask/AGENTS.md`](tools/xtask/AGENTS.md) states;
- an answer that depends on order: one input, two runs, two results;
- a test that cannot fail: it asserts nothing, or it takes its expected value from the code it tests.

A finding gives the input, what happens and the line. "This could go wrong", with no input, is not a finding.

## Severity

- **High:** the failure happens on a path that a user or CI reaches. It is fixed, or declined with its reason, before the change merges.
- **Medium:** a real fault on a path that few inputs reach, or a check below that fails.

There is no third severity, and no style: nothing about format, taste in names or what you would have written.

## What is out of scope

- **What a lint already holds:** the format, the compiler's and Clippy's lints, the documentation's, every file's licence. `cargo xtask verify` reports them on every pull request, so a finding that repeats one adds nothing.
- **Generated files and lock files,** such as `Cargo.lock`.
- **A recorded case or a golden that the change regenerated on purpose.**
- **A fault the change did not make worse,** wherever it sits.

## The checks on every pull request

These judge the change as a whole. Read first what it is for: its commit messages, and the Task and the Scope of the pull request. Report each check that fails as a Medium finding on the file it concerns most, with the evidence.

1. **A hub the change made stale.** The change adds, drops or renames something that the nearest `AGENTS.md` states (a crate, a `mod`, a command, a rule, a word), and that `AGENTS.md` is not in the change. Name the file.
2. **Scope beyond the task.** A changed file that the Task and the Scope do not explain: a rename in passing, a reformat, a second concern.
3. **A lint or a test weakened.** A test is removed, skipped or loosened, or a lint is dropped, lowered or given a wider threshold, and neither a commit message nor the pull request says why for that exact change.
4. **Code written twice.** The change adds a function, a type or a constant whose name or shape the tree already holds. Search before you report it, and give the path of the one that exists.
5. **A name with no home.** The change adds a public name (a crate, a type, a command, a word of a message) for a concept that the `## Language` of the hub owning it neither lists under Owns nor gains in this change; or it uses a word that hub lists under Never says or Synonyms to avoid. Cite the hub's line. A hub with no `## Language` raises no finding.
6. **A behaviour and its page apart.** The change alters what a page of `docs/` states, a page of `docs/spec/` or the versioning page `docs/versioning.md` (what a command prints, a field, an exit status, a bound, what a version promises), and that page is not in the change; or it alters a statement of a page of `docs/spec/`, or a statement of the versioning page that a test holds, and neither the code nor a test changes with it. Cite the statement by its number, or by its section where its page numbers none. A change of wording that leaves what is stated as it was is no finding. A statement of the versioning page that its section "What holds this page" says no test holds is the maintainer's to change.
7. **An expected value moved with the code.** The change alters the value that a test expects together with the code that the test holds, and neither a page of `docs/spec/` nor a rule of a hub, in the change or before it, says why the value is now the other one. Give the test and the two values. No lint sees this: `TEST-016` counts a test's assertions, not what they expect.

## The record a review leaves

Every finding gets one verdict: fixed, declined with its reason, or deferred. Each review then leaves one line under Review in the pull request's description:

```text
- <first|second|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>
```

Two such lines:

```text
- first · high · cap 7 · 412 lines · head 1a2b3c4d5e · 3.2 min · 4 findings: fixed 3, declined 1, deferred 0
- follow-up · medium · cap 5 · 38 lines · head 6f7a8b9c0d · 1.4 min · 1 finding: fixed 1, declined 0, deferred 0
```

`first` is the first review of a pull request; `second`, an independent review of the whole change by a reviewer that read none of it before, which follows only a High finding on a real repository, as `GOVERNANCE.md` says; and `follow-up`, one that comes after a fix and reads the fix commits alone. A `follow-up` is made by a reviewer that wrote none of the change and gave none of its findings their verdict. It may have read an earlier round; a reviewer whose wording a fix takes word for word wrote that fix. One merge of `main` needs no reviewer: one whose tree is plain git's merge of the two sides, the tree that `git -c core.attributesFile=/dev/null merge-tree --write-tree` gives with no merge driver of the machine's, and in which no file is changed by both, a lock file or a generated file apart. Whoever lands the change records it as a `follow-up` of the merge's commit with `0 findings`, saying so on a line beneath. Any other merge of `main` is read as a fix is: its `follow-up` reads the files that both sides changed, as the merge left them, what a hand or a tool resolved, as `git -c core.attributesFile=/dev/null show --remerge-diff` shows it, and whatever the merge's commit itself wrote. The record names no reviewer, so nothing holds this: it is trusted as the project's own agents write it. The depth is how far the review went: `high` by default, `xhigh` for a change to `tools/xtask/` or `.github/workflows/`, `medium` for a change to documents alone. The cap is the most findings the review was asked to report; the head, the first ten characters of the commit it read; the minutes, how long it ran. One finding is written `1 finding`. A declined or a deferred finding gives its reason on a line beneath.
