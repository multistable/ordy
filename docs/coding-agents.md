# Coding agents

For a team whose coding agents change a repository that ordy checks. There are four steps, earliest first:
- tell the agent to run the check before it finishes;
- stop a commit that the check refuses;
- keep CI as the backstop;
- with Claude Code, run the check when an agent stops.

Each script and setting below works with the version of ordy that [section 2](#2-a-commit-hook) names. Any release may change the words that ordy prints, which are for a person, as [Versioning](versioning.md#the-surfaces-and-their-tiers) says.

## 1. Tell the agent

Add these lines to the agent's instructions, `AGENTS.md` or `CLAUDE.md`:

```markdown
## Imports

Before you finish, run `ordy check` at the top of the repository. It exits 0 when it passes the change and 4 when it refuses it.
When it refuses the change, fix what it names by changing the import or the design.
Never loosen a rule, add an exception or an accept, or delete code to get past a finding.
When a rule seems wrong, say so, with the finding, and leave the rule as it is.
```

Where your contracts still stand in import-linter's files, write `ordy check --compat` instead: it exits 1 where a contract is broken.

## 2. A commit hook

A plain hook, `.git/hooks/pre-commit`, made executable with `chmod +x .git/hooks/pre-commit`:

```sh
#!/bin/sh
exec ordy check --human
```

Git runs the hook at the top of the working tree, with no argument and nothing on its input. Any exit but `0` stops the commit, and the check's output says why. The hook judges the working tree, so an edit that is not staged counts too, and so does an untracked file.

Or, with the [pre-commit](https://pre-commit.com) framework, in `.pre-commit-config.yaml`, installed by `pre-commit install`:

```yaml
repos:
  - repo: local
    hooks:
      - id: ordy
        name: ordy check
        entry: ordy check --human
        language: python
        additional_dependencies: ["ordy==0.1.1"]
        pass_filenames: false
        always_run: true
```

pre-commit sets aside what is not staged while the hook runs, so the check judges what the commit holds, and any untracked file, since `ordy check` reads untracked files. Keep scratch files out of either hook's check by ignoring them, in `.gitignore` or `.git/info/exclude`. `always_run` runs it on a commit that only deletes files, which can leave a rule naming a module that is gone.

Both judge the change against the remote's default branch, which `git clone` records. Where none is recorded, the check is refused `no_default_base`, with the exit `3`, and so is the commit. To fix that:
- record the default branch with `git remote set-head origin --auto`;
- or, in a repository with no remote, name the base in the hook: `ordy check --base main --human`.

## 3. CI, the backstop

Run the job of [section 5 of From import-linter](from-import-linter.md#5-in-ci) on every pull request. An agent can skip its instructions, and `git commit --no-verify` skips the hook. The job judges the pull request whatever ran before. A change of your rules can let through what the same change breaks, so have a code owner look at each change of an `ordy.toml` or a `pyproject.toml`. Where you write `--compat` in [section 1](#1-tell-the-agent), add `- run: ordy check --compat --human` to the job too, as the end of its section says, and have a code owner look at your contracts' file.

## 4. Claude Code, optionally

Claude Code runs a `Stop` hook when the agent finishes its turn, and a `SubagentStop` hook when one of its sub-agents finishes.

A `Stop` hook alone does not reach sub-agents. It never runs when a sub-agent stops, so a sub-agent's edits are not checked until the main agent ends its turn.

The script, `.claude/hooks/ordy-check.sh`:

```sh
#!/bin/sh
input=$(cat)
dir=$(printf '%s\n' "$input" | sed -n 's/.*"cwd": *"\([^"]*\)".*/\1/p' | head -n 1)
top=$(git -C "${dir:-$CLAUDE_PROJECT_DIR}" rev-parse --show-toplevel) || exit 1
report=$(ordy check "$top" --human 2>&1) && exit 0
printf '%s\n' "$report" >&2
case $input in
  *'"stop_hook_active":true'* | *'"stop_hook_active": true'*) exit 1 ;;
esac
exit 2
```

It checks the repository that holds `cwd`, the folder that the input names as Claude's: a worktree's, after Claude enters one. `CLAUDE_PROJECT_DIR` stays the folder that the session started in, and stands in only where the input has no `cwd`.

What its exits do:
- `0` lets the agent stop.
- `2` keeps the agent working, and Claude Code hands it the check's output.
- Where the agent is already working on a stop hook's word, Claude Code sends `stop_hook_active` as `true`. The script then exits `1`: the agent stops and the person sees the output. A rule that the agent should not change then does not hold it in a loop.

Where no default branch is recorded, name the base in the script, as section 2 does in the hook, or the refusal sends the agent back at the end of each turn:

```sh
report=$(ordy check "$top" --base main --human 2>&1) && exit 0
```

The settings, in `.claude/settings.json`:

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          { "type": "command", "command": "sh \"$CLAUDE_PROJECT_DIR/.claude/hooks/ordy-check.sh\"" }
        ]
      }
    ],
    "SubagentStop": [
      {
        "matcher": ".+",
        "hooks": [
          { "type": "command", "command": "sh \"$CLAUDE_PROJECT_DIR/.claude/hooks/ordy-check.sh\"" }
        ]
      }
    ]
  }
}
```

The matcher `.+` runs the hook for sub-agents, which have a type. It skips the agents that Claude Code runs for its own features, whose type is empty unless the session runs as a named agent.

## 5. Whether it helps

Three measures, each taken from CI's runs and git's history, before the steps above and after:

- **Breaks that reach CI, per 100 pull requests that agents open.** Count the pull requests whose ordy job refused a push. Count a rule broken, `BROKEN`, apart from a rule left naming what a change deleted: `matches_nothing`, or, under `--compat`, a contract `NOT JUDGED` because a module does not exist.
- **Time to green, by where a break was caught.** Measure from a pull request's first push to its first passing job. Keep apart the pull requests whose job never refused, where any break was caught in the agent's session, and those whose job refused, where CI caught it.
- **Changes that got past a finding the wrong way.** These are commits that loosened a rule, added an `[[exceptions]]`, an `[[accept]]` or an `ignore_imports` (`ignored_imports` since import-linter 2.18), or removed code to get past a finding. `git log -p -- '*ordy.toml' .importlinter pyproject.toml setup.cfg` shows each change to the rules for review, among other changes of the last two. Code removed to get past a finding shows only in the commit's diff.
