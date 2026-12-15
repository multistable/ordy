# ordy

[![ci](https://github.com/multistable/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/multistable/ordy/actions/workflows/ci.yml)

**Keep the complexity of your Python architecture under control.**

What a change costs depends on structure: how much else you have to read, test and worry about when you touch one file. Every import adds a little. No single one looks like a problem, so a codebase tangles one reasonable import at a time, until few of its parts can change on their own. In [a study of one company's product](https://dspace.mit.edu/handle/1721.1/79551), differences in architectural complexity could account for a 50% drop in productivity and three times the defect density.

ordy lets you write your architecture down as rules, and checks every change against them. It follows imports through any number of files, so it sees what one line really pulls in. And it is fast enough to run after every edit: about 0.2 seconds on Django, and about a second on a codebase of 20,000 files.

## One rule, checked on every change

Say prices should never touch the database. You write that in `ordy.toml`:

```toml
format_version = 0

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

## Fast enough to run after every edit

| Codebase | Python files | First check | After an edit |
|---|---|---|---|
| pytest | 274 | 0.1 s | under 0.1 s |
| Django | 2,943 | 0.5 s | 0.2 s |
| Airflow | 8,697 | 4.1 s | 1.5 s |
| Home Assistant | 20,686 | 2.9 s | 1.0 s |

These are median times for `ordy check` with one rule, on an Apple M5 Max laptop, so yours will differ. Later checks are quicker because ordy keeps what it has already read.

## Declare the architecture you want

You don't have to clean up first. A rule about your code can already be broken when you write it: `ordy check` reports the old breaches and fails only on new ones. So you can declare the architecture you want, not just the one you have, and it stops getting worse from the first day. The files and folders a rule names do have to exist.

A rule that only lives in a document can be false from the start. [A 2026 study](https://arxiv.org/abs/2611.29916) of import rules written down for AI agents found that nearly one in five was already broken on the day it was written, and almost all of those stayed broken.

If you use [import-linter](https://github.com/import-linter/import-linter), you already have rules like these. `ordy check --compat` reads the contracts you already have and judges the whole codebase by them. [A few things](https://github.com/multistable/ordy/blob/main/docs/spec/compat.md) differ, such as contract types you wrote yourself, which it doesn't run.

## Try it

In a clone of a Python repository, using [uv](https://docs.astral.sh/uv/):

```sh
uvx --prerelease allow ordy profile --human
uvx --prerelease allow ordy check --human
```

`profile` shows the shape of your codebase: its size and its import cycles. `check` judges your change against the default branch. With no rules of your own, it still refuses new import cycles in your source files, and catches many imports of your own modules that don't exist.

It exits with 4 when it refuses a change, so it works as a CI step: fetch the full git history, and add `--base origin/main`. In a repository with no remote, add `--base main`.

To install it, run `uv tool install --prerelease allow ordy` or `pip install --pre ordy`.

## Ask before you change something

| Question | Command |
|---|---|
| What can a change to this file reach? | `ordy dependents shop/database.py` |
| How does this file end up loading that one? | `ordy why shop/prices.py --to shop/database.py` |
| Which tests can my change reach? | `ordy impact` |

Every command prints one line of JSON for agents and scripts, or text with `--human`. ordy reads your files and never runs them. The [reference pages](https://github.com/multistable/ordy/tree/main/docs/spec) describe each command and rule.

## Status

ordy is an alpha, and any release may change its commands and output. Treat the list from `ordy impact` as the tests to run first. To skip the others safely, ordy needs [a recording of a full test run](https://github.com/multistable/ordy/blob/main/docs/spec/impact.md), and it doesn't come with a recorder yet.

To build ordy or send a change, start with [CONTRIBUTING.md](https://github.com/multistable/ordy/blob/main/CONTRIBUTING.md).

---

ordy is part of [Multistable](https://github.com/multistable), open-source tools for agentic engineering. Licensed under [MIT](https://github.com/multistable/ordy/blob/main/LICENSE-MIT) or [Apache 2.0](https://github.com/multistable/ordy/blob/main/LICENSE-APACHE), at your option.
