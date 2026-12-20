---
name: shipping
description: "How a finished change goes from its branch to `main`: verify, the commit, the reads by reviewers that did not write it, the push, the pull request, the wait for `ci-ok`, and `cargo xtask land`, with what to do when a step refuses. Use when a change on a branch is done, when a stop asks you to commit or to ship, when you are asked to ship, land, push or open a pull request, or when `land` or `ci-ok` holds one."
---

# Shipping

A change is done when it is on `main`, and no sooner: not at the last edit, not at the commit, not at a green check. This file is the one home of the steps between, in their order. Each rule that a step rests on lives where its link leads, and is not said again here.

Follow these steps, and never a harness's own command to ship in their place: such a command reads neither [the template](../../../.github/pull_request_template.md) nor [`REVIEW.md`](../../../REVIEW.md), and lands nothing.

## Before the first step

1. **A change travels on a branch of its own.** `git branch --show-current` names it. On `main`, move the work to a branch first, with `git switch -c <name>`; where it names none, the head is on no branch: stop, and say so.
2. **Know who you push as.** `cargo xtask land` lands a pull request that the project's bot or the maintainer opened, and no other, as [`GOVERNANCE.md`](../../../GOVERNANCE.md) says. A session is given its identity from outside the repository, by `gh auth login` or by a token in `GH_TOKEN`, and git pushes under it where git's credential helper is `gh`'s. Ask GitHub who that is:

   ```sh
   gh api graphql -f query='query { viewer { login databaseId } }'  # who this session's `gh` is
   ```

   | The answer | You are | What follows |
   |---|---|---|
   | `databaseId` is the number that `BOT_ID` states in [`owners.rs`](../../../tools/xtask/src/land/owners.rs) | the project's bot | every step below |
   | `login` is the one user that [`.github/CODEOWNERS`](../../../.github/CODEOWNERS) names | the maintainer's session | every step below |
   | another account | a contributor | steps 1 to 7, then the report: open the pull request, run no `land`, and report that the maintainer reads and merges it |
   | no answer | nobody | stop before the push, and report what `gh auth status` printed |

   The guard judges every line of `gh api`, so while its program is missing or still building this line is refused, and the refusal says so: run `sh .claude/hooks/hook.sh build`, which builds the program and waits, and ask again.

   Ask it this way: a token of the bot answers this question, and not `gh api user`. Such a token lasts an hour, so a step that GitHub refuses after a long wait needs another, from whoever gave the first. Never write a token into a file or into a command line.

## The steps

1. **Verify.** `cargo xtask verify` exits `0`. A finding is mended in the code, never passed.
2. **Commit all that the change holds, and nothing else.**
   - Stage each file by its name. Nothing private goes into the tree: no secret, no scratch file, no build output, no person's name, no path of your machine, nothing of another repository, as the root [`AGENTS.md`](../../../AGENTS.md) says of what is cited.
   - The message's first line is `type(scope): summary`, with one scope. Its last paragraph holds the trailers: the one that names the tool that wrote it, and never `Signed-off-by`, as [`CONTRIBUTING.md`](../../../CONTRIBUTING.md) says; and `Test-Change`, `Known-Finding` or `Guides-Ack` where the change owes one.
   - A hook that fails is mended, and the commit made again: no option skips one.
   - Read the message back with `git log -1 --format=%B`. Every line of it is public, and a line that your machine added is yours to take out before the push.
3. **Have the change read, before the first push.** [The reads](#the-reads) gives the order.
4. **Take in `main`.** `git fetch origin`, then `git -c core.attributesFile=/dev/null merge origin/main` (no merge driver of the machine's, so that a conflict shows as plain git and GitHub see it) where `origin/main` holds a commit that the branch does not. A pushed branch is never rebased, and a push is never forced. Run `cargo xtask gen` and `cargo xtask verify` on the merged tree. [`REVIEW.md`](../../../REVIEW.md) says which merge needs no reviewer and how it is recorded; any other is read as a fix is.
5. **Push the branch,** by its name:

   ```sh
   git push origin HEAD:<branch>  # the branch of the change, never `main`
   ```

6. **Open the pull request, ready,** or use the one that the branch has (`gh pr view`):

   ```sh
   gh pr create --base main --head <branch> --title '<type>(<scope>): <summary>' --body-file <file>  # the six sections, filled
   ```

   - **The title** becomes the squashed commit's first line: conventional, with one scope. A title that holds `merge`, `review` or `api` as a word makes the guard judge the line, which goes ahead; while the guard's program is missing or still building it is refused, and `sh .claude/hooks/hook.sh build` is the way on.
   - **`## Task`** becomes that commit's body. Write what holds on `main` once the change lands, and why, in the present tense: no history, no other pull request, no list of files, and no line of the form `Key: value` at its end.
   - **`## Review`** holds one record line for each read, in the form that [`REVIEW.md`](../../../REVIEW.md) gives, and nothing that names who read.
   - **`## Trailers`**, **`## Scope`**, **`## Guides`** and **`## Verification`** as the template asks: under the last, each command with what it printed, and each break that you made on purpose with the test that failed.
   - It mentions nobody. To change it later, fetch the description, change one section, and write it back with `gh pr edit <n> --body-file <file>`: a copy that you kept loses what was written since.
7. **Wait for `ci-ok`,** the one check that `main` requires, as [`.github/rules.toml`](../../../.github/rules.toml) states. `land` waits for nothing, so the wait is yours, as a command in the background, and then a look at the check itself:

   ```sh
   gh pr checks <n> --watch --interval 30  # ends when every check that the head shows has ended
   gh pr checks <n> --json name,bucket --jq '.[] | select(.name == "ci-ok") | .bucket'  # `pass`, once `ci-ok` has ended well
   ```

   `ci-ok` is the last check to be shown, some seconds after the others end: where the second line prints nothing, or `pending`, wait again. [When `ci-ok` is red](#when-ci-ok-is-red) says what follows `fail`.
8. **Land it,** where you are the bot or the maintainer's session:

   ```sh
   cargo xtask land --check <n>  # judges, and merges nothing
   cargo xtask land <n>  # judges, and squashes what nothing holds
   ```

   `land` runs only as the build of a checkout whose tool is `main`'s tip, as [its hub](../../../tools/xtask/src/land/AGENTS.md) says. The branch's own checkout is one when the branch holds `main`'s tip and changes nothing under `CODE` of [`checkout.rs`](../../../tools/xtask/src/land/checkout.rs). Otherwise make one beside it, with `git worktree add --detach <folder> origin/main`, run both commands there, and remove it once the change has landed, with `git worktree remove <folder>`. [When `land` holds it](#when-land-holds-it) says what follows a refusal.
9. **See it on `main`.** `git fetch origin`, and `git log -1 origin/main` shows the squashed commit, with the message that `land` printed. Then leave the branch: `git switch --detach origin/main`.
10. **Report,** as [the last section](#the-report) says.

## The reads

A change is read by reviewers that did not write it. You are never one of them: you give each finding its verdict, and whoever gave a finding its verdict reads no round of that change. [`triaging-review`](../triaging-review/SKILL.md) is the one home of how a read is started, triaged and recorded, and [`REVIEW.md`](../../../REVIEW.md) of what a reviewer is and what a record line holds. This is their order alone:

| When | The read | Its record |
|---|---|---|
| before the first push | the whole change, by a reviewer that wrote none of it | `first` |
| after a High finding on a real repository, and only then, as [`GOVERNANCE.md`](../../../GOVERNANCE.md) says | the whole change again, by a reviewer that read none of it | `second` |
| after every round of fixes, one that mends CI too, and after each merge of `main` that `REVIEW.md` does not excuse | that round alone, by the reviewer that `REVIEW.md` asks of a `follow-up` | `follow-up` |

- **Write each fix in your own words.** `REVIEW.md` says whose a fix is that takes a reviewer's wording, and what that costs the round.
- **Every record line stands in `## Review` before `cargo xtask land --check`,** the last of them of the head that lands. For a merge of `main` that needs no reviewer, the line is yours to write, as `REVIEW.md` says.
- **The semantic tier is a maintainer's,** and no step of these: [`semantic`](../semantic/SKILL.md) says when it runs.

## When `ci-ok` is red

1. **Read the run before you touch the code:** `gh run list --commit <head>` names it, and `gh run view <run> --log-failed` prints what failed.
2. **The change caused it:** mend the cause, verify, commit, have the round read, push, and wait again.
3. **Something outside the change caused it** (a runner that was lost, a download that failed, a test that the change does not touch and that failed by its time): run the failed jobs once more, with `gh run rerun <run> --failed`, and say so in the report.
4. **The same test fails a second time:** it is a fault to report, with its name and both runs, and never one to run again until it passes.

## When `land` holds it

Each reason that holds a pull request is one line that opens `[land]` and ends with its fix, and a tool that failed says its own: do what the line says, and run `cargo xtask land --check <n>` again. No option weakens a reason. [`mod.rs`](../../../tools/xtask/src/land/mod.rs) lists the reasons in their order; where a fix leads back into this file:

| The reason | Go to |
|---|---|
| neither the bot nor the maintainer opened it | the report: the maintainer reads and merges it |
| it is a draft | mark ready only a draft that you made |
| the check has not ended, or did not succeed | step 7 |
| the branch does not hold `main`'s tip | step 4, then its read, the push and the wait |
| no record line, a record whose findings are not all answered, or a held path without its whole read, a `first` or a `second`, and a last line of the head | [the reads](#the-reads) |
| a thread is unresolved, or the maintainer asks for changes | [`triaging-review`](../triaging-review/SKILL.md): answer it, and dismiss no review |
| the title, `## Task`, or a trailer that git reads from it | step 6 |
| the checkout is not `main`'s tip, or the program is not its own build | step 8 |

## What a session never does

| Never | Held by |
|---|---|
| push to `main`, or force a push | the hooks' guard, as [its hub](../../../tools/xtask/src/hook/AGENTS.md) says |
| skip a hook of git, or run a whole tier in place of `verify` | the same guard |
| merge by hand, by `gh pr merge` or by GitHub's API | the same guard, for the plain act, as [the guard's hub](../../../tools/xtask/src/hook/shell/AGENTS.md) says: `land` is the one way |
| approve a pull request, or dismiss a review | the same guard, for the plain act: [`GOVERNANCE.md`](../../../GOVERNANCE.md) says whose each is |
| mark ready a draft that another made | nothing yet: [`GOVERNANCE.md`](../../../GOVERNANCE.md) says whose it is |
| change `REVIEW.md` in a change that it judges | nothing yet |

The guard stops the plain act and is no wall against a hidden one. It reads the command that the harness's `Bash` tool is about to run, and no other tool that takes a command line, such as `Monitor` or `PowerShell`. It does not read a file or a pipe that the line runs or feeds, another client of GitHub's API, an alias or an extension of `gh`, or a guide's command that runs over several lines. The act passes behind a word that runs its arguments and that the guard's table of such words does not hold, such as a helper whose name has no shell's ending, a program that runs a command it is given, or a shell that the guard does not know. A line that hides the act passes where a word is built as the line runs, by the shell, by a program that adds words from its input, or by `gh` from a placeholder in a value or a query, or in a path with a filling that moves the path's parts; and wherever the guard's reading of the shell parts from the shell's own: its code lists the places known, which are not all. Nothing holds what passes.

## The report

End the task with these, one line each:

- the pull request, its head, and where it stands: landed, with the commit on `main`; waiting, and for what; or left to the maintainer, and why;
- the reads: each record line, and each finding declined or deferred with its reason, as [`triaging-review`](../triaging-review/SKILL.md) says;
- what you ran, and what each printed;
- each job that you ran again, and why its failure was not the change's;
- what a person must do or read: a refusal that is a person's to lift, a thread that is open, a test that failed twice.

## What holds this

The stop asks a branch other than `main` to commit what no commit holds, and then to ship what no remote branch holds, once for each state of the tree: [`landing.rs`](../../../tools/xtask/src/hook/landing.rs) says which checkout is asked. A branch that is pushed is asked nothing, and these steps take it on. `cargo xtask land` holds its ten reasons, with their tests in [`tests/verify/land/`](../../../tools/xtask/tests/verify/land/); the guard holds a push to `main` and a forced one, and the plain act of a merge, an approval and a dismissal by hand. Nothing holds the order of these steps, the question of who you are, or the wait: each is held by the one who follows it.
