---
name: triaging-review
description: "Give every finding of a review one verdict (fix, decline with a reason, or defer with where it goes), answer each thread, and leave the review's record in the pull request: the review that you start before each push, against REVIEW.md, and any thread that a person opens. Use when you are about to push a change, when a review's findings arrive, when a person has commented, or when asked to address the review, answer the review comments or triage the findings. It never merges."
---

# Triaging review

One reviewer looks at your change, and it is not you: a reviewer that did not write the change, and that does not see this conversation. You start that review on your branch, before you push and open the pull request. Nothing reviews the pull request in CI; a person may still open a thread on it. Where each read stands among the steps from a finished change to `main`, and who pushes, opens and lands, is [`shipping`](../shipping/SKILL.md)'s.

The **review standard** is [`REVIEW.md`](../../../REVIEW.md), at the root of the repository that the change is in: what counts as a finding, the severities, what is out of scope, and the checks on every pull request. The review reads no `REVIEW.md` of its own accord; the card [`.claude/rules/review.md`](../../../.claude/rules/review.md) points it there. Read the standard once before you triage.

You own the verdict on every finding, and the reviewer owns nothing but the evidence. A reviewer asked to find faults usually finds some even when the work is sound, so chasing every finding leads to over-engineering. Equally, a finding you dismiss is one nobody independent checks. So each finding gets exactly one verdict, written down.

## The verdicts

| Verdict | When | What you do |
|---|---|---|
| **Fix** | It names a concrete failure (an input or state that goes wrong) inside this pull request's task | Fix it in its own commit (`fix(scope): …`), so that the reply can cite the commit |
| **Decline** | Speculative (no input named), already held by a lint, contrary to a rule of a hub or a skill, or wrong about the code | Say which, in one or two factual sentences; cite the line or the rule that shows it |
| **Defer** | Real, but outside this pull request's task | Open an issue, and cite it |

Write replies for a reader who was not here: what changed, or why not. No thanks, no "great catch", no "you're right": the reply is the record of why the code is the way it is.

## The review, before each push

1. **Verify, then commit.** Run `cargo xtask verify` first, and commit everything you mean to send, so that the review reads a fixed tree, and any edit made after it is a separate commit that you can revert.
2. **Start the review, with its depth, its cap and its target:**

   - **The depth** is `medium`, `high` or `xhigh`: `REVIEW.md` says which, by the paths that the change touches.
   - **The cap** is the most findings that the review is asked to report, and it follows the change's size: 5 for a change of under about 300 changed lines, 7 under about 1,500, and 12 beyond. The lines counted leave out recorded cases and lock files. A review of the tool that judges changes or of the workflows goes to the depth that `REVIEW.md` gives it and is not cut short by its cap: its record says how many it found.
   - **The target** is `origin/<base>...HEAD`: `<base>` is the pull request's base, `main`, or the parent of a pull request that is stacked on another. Never review the parent's commits as yours. Never a local `main`, and never no target: after the first push it reviews nothing.

   In Claude Code, the review is `/code-review <depth> --max-findings <cap> <target>`, which runs in a fresh subagent. It asks for at least half its cap whatever the change, so a large cap fills a small change with marginal findings. Never pass it `--fix`, and never use `ultra` or `claude ultrareview`: that one is billed to the user, and only the user starts it.

   Start it in the background and, while it runs, do only what writes nothing in the tree, such as drafting the pull request's description. Stay in the repository that it reviews: the review's git runs in the working directory.
3. **Wait for it.** Its findings arrive as a notification; do not triage, push or end the turn while it runs. When they arrive, note the commit that it read: it is the `head` of the record line, and the next follow-up starts after it, never after the push.
4. **Triage every finding** with the verdicts above, against `REVIEW.md`: what it lists as out of scope declines a finding on its own. Fix the ones that qualify, and run `cargo xtask verify` after the fixes.
5. **Never let the review apply its own findings,** since that applies every one of them unqualified: each is yours to judge first.
6. **Record every review** in the pull request's **Review** section: one line for each, in the form that [`REVIEW.md`](../../../REVIEW.md) gives under "The record a review leaves", each part as it says. One such line:

   ```text
   - first · high · cap 7 · 412 lines · head 1a2b3c4d5e · 3.2 min · 4 findings: fixed 3, declined 1, deferred 0
   ```

   A reason goes on an indented line under its record: `- declined: <reason>`, or `- deferred: <the issue>`.

   The form is fixed, so that a program can read the line: change nothing of it, and write `0` where there is none.
7. **A follow-up reviews the fix commits alone.** Before each later push, one that mends CI too, start the review again on the commits after the newest reviewed head: the branch's own commits that change something, and the resolution of a merge that a person resolved, never the base's commits that a merge brought in. After a merge of `main` that `REVIEW.md` has read, it reads the files that both sides changed, as the merge left them, and whatever the merge's commit itself wrote. A follow-up's reviewer is the one that `REVIEW.md` asks for. After a rebase, the reviewed head is the commit that the rebase made of it. The depth is `medium`, or `xhigh` when those commits touch what `REVIEW.md` gives `xhigh`, and the cap follows the fix's own size. When nothing of these follows the reviewed head, the earlier review stands: push. Then:
   - a follow-up finding on a line that the fix commits did not change is declined: "outside the fix; the first review covered it"; after a merge of `main` that is read, a finding in a file that both sides changed is the merge's, on whichever side's line it stands;
   - after the second follow-up on a branch, fix only High findings and record the rest as deferred: a third round of the same loop finds the review's floor, not new defects. A fix made after the third is still read, by a follow-up of its commits alone: no round of fixes merges unread.

   A change to the files that judge a change, which [`GOVERNANCE.md`](../../../GOVERNANCE.md) lists, waits for one whole read, the review of step 2, its `first`. Each round of fixes or merge of `main` after it gets a `follow-up` of its own, so that the last record line names the head that lands. Only after a High finding on a real repository does a reviewer that read none of the change read all of it again, a `second`, never the fix commits alone.

## Once the pull request is open

Opening the pull request asks no reviewer, and nothing waits on a review: answer any thread that a person opens. Nothing tells you that one was opened, so read the threads each time you come back to the pull request.

Answering a thread never merges. [`GOVERNANCE.md`](../../../GOVERNANCE.md) says who decides what merges, and [`shipping`](../shipping/SKILL.md) how a change lands.

### Read the open threads

Fetch them fresh each time you read them, all pages:

```bash
gh api graphql --paginate -F owner='{owner}' -F repo='{repo}' -f query='
query($owner:String!, $repo:String!, $pr:Int!, $endCursor:String) {
  repository(owner:$owner, name:$repo) { pullRequest(number:$pr) {
    reviewThreads(first:100, after:$endCursor) {
      pageInfo { hasNextPage endCursor }
      nodes { id isResolved isOutdated path line
        comments(first:50) { nodes { author { __typename login } body } } }
    } } } }' -F pr=<n>
```

Each thread has its `id`, which the reply and the resolve below take, its `path` and `line`, and its comments; the first comment's author is who opened it, and its `body` is the finding to judge. Every **unresolved** thread gets a verdict, the outdated ones included: an outdated thread only means that its line moved, not that the finding was fixed. Read the current code at that path before you decide.

### Answer each thread

Reply on the thread itself, then act by verdict. Write the reply to a file first, and pass it with `-F b=@<file>`: a reply quoted inline breaks on its first apostrophe or backtick.

```bash
gh api graphql -f query='mutation($t:ID!, $b:String!) {
  addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$t, body:$b}) { comment { id } } }' \
  -f t=<thread-id> -F b=@<reply-file>
```

- **Fixed:** reply `Fixed in <sha>: <what changed>`, once the fix is pushed.
- **Declined:** reply `Not changing: <reason>`. A High finding that you decline is also named in what you report, for a person to read, and with its reason in the pull request's Review section, on the line beneath its record, so that the record carries it.
- **Deferred:** reply `Deferred to <issue link>: <why it is out of scope>`.

A person's thread is theirs to resolve: reply, never resolve it. A thread that a bot opened you resolve once it is answered, by its id:

```bash
gh api graphql -f query='mutation($t:ID!) {
  resolveReviewThread(input:{threadId:$t}) { thread { isResolved } } }' -f t=<thread-id>
```

Resolve only the thread you just answered. Never resolve in bulk, and never resolve one to get it out of the way.

### Fixes

Push the fixes once every finding has a verdict, after `cargo xtask verify` and the follow-up review of step 7, which is the only independent look that a fix gets. Run no `cargo xtask verify --all` first: `ci-ok` judges every commit in full on the pull request.

If a fix commit carries a trailer, such as `Test-Change` or `Known-Finding`, list the branch's trailers again in the pull request's **Trailers** section before the push:

```bash
git log --format='%h %(trailers:only,unfold,separator=%x2C )' origin/main..HEAD
```

## Recurrence

When the same kind of finding comes back across pull requests, it belongs in a lint, not in another reply. Say so in your report, and propose the cheapest durable fix: a lint, a test, or a line under what is out of scope in `REVIEW.md`, for a finding that keeps being reported and is none. A person decides: you propose, and you never change `REVIEW.md` in the change that it judges.

## Report

Add to what you report at the end of the task, one line each:

- the review: its depth, and the findings fixed, declined (with reasons) and deferred (with the issue);
- a person's threads, where any: each verdict;
- what a person must read: any thread still open, and any High finding that you declined, with the reason that the Review section gives.

## What holds this

[`REVIEW.md`](../../../REVIEW.md) is the one home of the standard and of the record's form. `cargo xtask land` reads the record lines: one in the form for any change, and for a change to the files that judge a change a `first` or a `second` and a last line of the head that lands, each of a commit of the pull request. Nothing counts the follow-ups or refuses a push that owes one: each other rule above is held by the one who follows it.
