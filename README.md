<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/multistable/ordy/main/docs/name-dark.svg">
  <img alt="ordy" src="https://raw.githubusercontent.com/multistable/ordy/main/docs/name-light.svg" height="64">
</picture>

**Keep the complexity of your Python architecture under control.**

[![PyPI](https://img.shields.io/pypi/v/ordy?label=PyPI)](https://pypi.org/project/ordy/)
[![Python](https://img.shields.io/python/required-version-toml?tomlFilePath=https%3A%2F%2Fraw.githubusercontent.com%2Fmultistable%2Fordy%2Fmain%2Fpyproject.toml&label=Python)](https://pypi.org/project/ordy/)
[![ci](https://github.com/multistable/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/multistable/ordy/actions/workflows/ci.yml)
[![licence](https://img.shields.io/pypi/l/ordy?label=licence)](https://pypi.org/project/ordy/)

Agentic engineering is an exercise in controlling complexity. Agents can change a system faster than anyone can keep it in their head, and [a 2026 study](https://arxiv.org/abs/2605.02741) found that as AI-written code grows, its structure decays, even with detailed prompts. So the rules of a system can't live in a prompt. Tools have to check them on every change, before the agent finishes, and say what to fix and what they couldn't judge.

What a change costs depends on structure: how much else you have to read, test and worry about when you touch one file. Every import adds a little. No single one looks like a problem, so a codebase tangles one reasonable import at a time, until few of its parts can change on their own. In [a study of one company's product](https://dspace.mit.edu/handle/1721.1/79551), differences in architectural complexity could account for a 50% drop in productivity and three times the defect density.

ordy lets you write your architecture down as rules, and checks every change against them. It follows imports through any number of files, so it sees what one line really pulls in.

![The rule says that prices.py never loads database.py. Someone adds one import of shop/orders.py, which loads shop/database.py, so ordy answers BROKEN, with the fix: pass the order in as an argument.](https://raw.githubusercontent.com/multistable/ordy/main/docs/readme.svg)

## Try it

In a clone of any Python repository, with [uv](https://docs.astral.sh/uv/):

```sh
uvx ordy profile --human   # your codebase's size and import cycles
uvx ordy init              # first rules, drawn from today's imports
uvx ordy check --human     # is this change allowed?
```

Or `pip install ordy`. ordy reads your files and never runs them. To check every pull request, copy [this CI job](https://github.com/multistable/ordy/blob/main/docs/from-import-linter.md#5-in-ci).

## How it keeps complexity under control

1. **Declare.** Write down which parts of your code may import which: layers, public interfaces, no cycles.
2. **Check.** ordy judges every change: in CI, in a commit hook, or before an agent finishes. Old breaches don't fail it, so you can start from the code you have.
3. **Fix.** A refusal gives the path, your reason and your fix, as text for people or one line of JSON for agents.
4. **Ask.** Before an edit, see what depends on a file. After it, see which tests to run first.

## Write a rule

The rule in the picture, in `ordy.toml`:

```toml
[[forbid]]
id = "prices-stay-pure"
from = "shop/prices.py"
to = "shop/database.py"
why = "Prices are plain arithmetic."
fix = "Pass the order in as an argument."
```

Layers, public interfaces and cycles work the same way. [Writing rules](https://github.com/multistable/ordy/blob/main/docs/writing-rules.md) shows each one. Already using import-linter? `ordy check --compat` judges the contracts you have.

## Ask before you change something

| Question | Command |
|---|---|
| What could this change break? | `ordy dependents shop/database.py` |
| What does this file load? | `ordy reach shop/prices.py` |
| How does this one load that one? | `ordy why shop/prices.py --to shop/database.py` |
| Which tests should I run first for my change? | `ordy impact` |

## Beside other tools

| | ordy | import-linter | grimp | Tach |
|---|---|---|---|---|
| Rules follow imports through other files | **Yes** | **Yes** | By query | No |
| Old breaches don't fail the check | **Yes** | Ignore list | Not found | By sync |
| Shows which tests a change needs | **Yes** | Not found | Not found | **Yes** |
| Your own rule types, in Python | No | **Yes** | Your code | Not found |
| The import graph in Python | Read-only | In rule types | **Yes, editable** | Undocumented |

**How long a check takes,** with each project's rules judged by both tools, as ordy / import-linter:

| Project | After you add an import | First run |
|---|---|---|
| [kedro](https://github.com/kedro-org/kedro), its own 4 contracts | **0.014 s** / 0.11 s | **0.022 s** / 0.12 s |
| [opensre](https://github.com/Tracer-Cloud/opensre), its own 4 | **0.20 s** / 0.23 s | 0.39 s / **0.30 s** |
| [Django](https://github.com/django/django), 16 that we wrote | **0.34 s** / 1.5 s | **0.42 s** / 1.5 s |
| [home-assistant](https://github.com/home-assistant/core), 7 that we wrote, one very broad | **7.0 s** / 19.6 s | **7.6 s** / 19.8 s |

**Where ordy is behind, among others:** a first run on opensre, above; home-assistant with only the first 2 of the 7 contracts, 1.0 s against import-linter's 0.95 s after you add an import, and 1.6 s against 1.2 s on a first run; building home-assistant's import graph from Python, 1.7 s against grimp's 0.8 s after you add an import, and 3.1 s against 1.1 s on a first run; and memory, 1,488 MiB against import-linter's 151 MiB on all 7 home-assistant contracts.

Median of eleven rounds on one of GitHub's Linux machines, with ordy 0.1.0, import-linter 2.18 and grimp 3.21. [All ten cases, and how to run them yourself.](https://github.com/multistable/ordy/blob/main/docs/comparison.md) The same page has every case where ordy is behind, and the source of each cell of the table of what each tool can do.

## Learn more

- [Writing rules](https://github.com/multistable/ordy/blob/main/docs/writing-rules.md): every kind of rule, each with an import it refuses
- [From import-linter](https://github.com/multistable/ordy/blob/main/docs/from-import-linter.md): move at your own pace
- [Coding agents](https://github.com/multistable/ordy/blob/main/docs/coding-agents.md): keep their changes inside your rules
- [Versioning](https://github.com/multistable/ordy/blob/main/docs/versioning.md): what is stable, and what is still in preview

---

The name is Latin *ordo*, a row or an order, with a *y* on the end. It may share a root with *ordiri*, to set the threads on a loom before weaving.

ordy is part of [Multistable](https://github.com/multistable), open-source tools for agentic engineering. Licensed under MIT or Apache 2.0, at your option. Want to help? Start with [Contributing](https://github.com/multistable/ordy/blob/main/CONTRIBUTING.md).
