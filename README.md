# ordy

[![ci](https://github.com/multistable/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/multistable/ordy/actions/workflows/ci.yml)

**Keep the complexity of your Python architecture under control.**

What a change costs depends on structure: how much else you have to read, test and worry about when you touch one file. Every import adds a little. No single one looks like a problem, so a codebase tangles one reasonable import at a time, until few of its parts can change on their own. In [a study of one company's product](https://dspace.mit.edu/handle/1721.1/79551), differences in architectural complexity could account for a 50% drop in productivity and three times the defect density.

ordy lets you write your architecture down as rules, and checks every change against them. It follows imports through any number of files, so it sees what one line really pulls in.

## One rule, checked on every change

Say prices should never touch the database. You write that in `ordy.toml`:

```toml
[[forbid]]
id = "prices-stay-pure"
from = "shop/prices.py"
to = "shop/database.py"
why = "Prices are plain arithmetic."
fix = "Pass the order in as an argument."
```

Then a change adds one line to `prices.py`:

```python
from shop.orders import latest_order
```

It doesn't mention the database, but `ordy check` sees where it leads and refuses it (output shortened):

```text
BROKEN prices-stay-pure: shop/prices.py can now load shop/database.py.
  shop/prices.py:1 imports shop/orders.py  (added by the change)
  shop/orders.py:1 imports shop/database.py
  why: Prices are plain arithmetic.
  fix: Pass the order in as an argument.
```

In a real codebase the path is longer and harder to spot. In Django, importing one template helper into `dateparse.py`, which only parses dates, makes it load the database layer, six imports away. A rule with `when = "at-import"`, which judges only what loads along with a module, refuses that change.

## Declare the architecture you want

You don't have to clean up first. A rule about your code can already be broken when you write it: `ordy check --human` shows the first old breaches of each rule, says how many there are, and fails only on new ones. Where a rule's `from` could already load its `to`, a change is still refused if it imports the one straight into the other, or if it joins them by imports where only a package's `__init__.py` did before. So you can declare the architecture you want, not just the one you have, and what it breaks stops growing from the first day. The files and folders a rule names do have to exist.

[Writing rules](https://github.com/multistable/ordy/blob/main/docs/writing-rules.md) shows every kind of rule, each with an import it refuses, and lists every key a rule can have.

A rule that only lives in a document can be false from the start. [A 2026 study](https://arxiv.org/abs/2611.29916) of import rules written down for AI agents found that nearly one in five was already broken on the day it was written, and almost all of those stayed broken.

If you use [import-linter](https://github.com/import-linter/import-linter), you already have rules like these. `ordy check --compat` reads the contracts you already have and judges the whole codebase by them. [A few things](https://github.com/multistable/ordy/blob/main/docs/spec/compat.md) differ, such as contract types you wrote yourself, which it doesn't run.

## Try it

In a clone of a Python repository, using [uv](https://docs.astral.sh/uv/):

```sh
uvx ordy profile --human
uvx ordy check --human
```

`profile` shows the shape of your codebase: its size and its import cycles. `check` judges your change against the default branch. With no rules of your own, it still refuses new import cycles in your source files, and catches many imports of your own modules that don't exist. To get first rules, run `ordy init`: it writes an `ordy.toml` that allows what each part of your code imports from the others today, and refuses the next import beyond that. Each part is a `[[units]]` in that file, and [Writing rules](https://github.com/multistable/ordy/blob/main/docs/writing-rules.md#8-a-folder-that-says-what-it-imports-and-what-it-offers) shows how to add your own.

`check` exits with 4 when it refuses a change, so it works as a CI step. On a pull request, check out two commits (`fetch-depth: 2`) and add `--base HEAD^1`, as in [this job](https://github.com/multistable/ordy/blob/main/docs/from-import-linter.md#5-in-ci). In a repository with no remote, add `--base main`.

To install it, run `uv tool install ordy` or `pip install ordy`. It needs Python 3.11 or later.

ordy keeps a cache so that the next run is quick: in `~/Library/Caches/ordy` on macOS, `~/.cache/ordy` on Linux and `%LOCALAPPDATA%\ordy\cache` on Windows, or in the folder that `ORDY_CACHE_DIR` names by its full path. It takes about 10 MB for Django and 40 MB for Airflow, and what no run has used for 7 days is removed.

Already on import-linter? Start from your contracts with [From import-linter](https://github.com/multistable/ordy/blob/main/docs/from-import-linter.md).

Using coding agents? Keep their changes inside your rules with [Coding agents](https://github.com/multistable/ordy/blob/main/docs/coding-agents.md).

## Ask before you change something

| Question | Command |
|---|---|
| Which files load this one, so that a change to it can break them? | `ordy dependents shop/database.py` |
| What does this file load? | `ordy reach shop/prices.py` |
| How does this file end up loading that one? | `ordy why shop/prices.py --to shop/database.py` |
| Which tests should I run first for my change? | `ordy impact` |

Every command prints one line of JSON for agents and scripts, or text with `--human`. ordy reads your files and never runs them. `ordy <command> --help --human` explains each command, and the [reference pages](https://github.com/multistable/ordy/tree/main/docs/spec) state exactly what each one answers.

## Status

[Versioning](https://github.com/multistable/ordy/blob/main/docs/versioning.md#the-surfaces-and-their-tiers) lists the stable surfaces, the line of JSON that every command prints and the `ordy.toml` that you write among them: a patch release never breaks one, and a minor release may. What it lists in preview, the Python package among it, may change in any release. Treat the list from `ordy impact` as the tests to run first. To skip the others safely, ordy needs [a recording of a full test run](https://github.com/multistable/ordy/blob/main/docs/spec/impact.md), which [the recorder](https://github.com/multistable/ordy/blob/main/docs/spec/recorder.md) of the Python package makes: `pip install ordy-api` installs it beside ordy, `pytest -p ordy.recorder --ordy-recording=recording.jsonl` records the run, and `ordy impact --recording recording.jsonl` reads it. A recording is worth making when the list is much shorter than your test suite. In a library whose `__init__.py` imports everything, like httpx, every test loads the file you changed, so the list is every test, and rightly.

To build ordy or send a change, start with [CONTRIBUTING.md](https://github.com/multistable/ordy/blob/main/CONTRIBUTING.md).

---

ordy is part of [Multistable](https://github.com/multistable), open-source tools for agentic engineering. Licensed under [MIT](https://github.com/multistable/ordy/blob/main/LICENSE-MIT) or [Apache 2.0](https://github.com/multistable/ordy/blob/main/LICENSE-APACHE), at your option.
