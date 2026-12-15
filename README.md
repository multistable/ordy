# ordy

[![ci](https://github.com/multistable/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/multistable/ordy/actions/workflows/ci.yml)

**Keep the complexity of your Python architecture under control.**

What a change costs depends on structure: how much else you have to read, test and worry about when you touch one file. Every import adds a little. No single one looks like a problem, so a codebase tangles one reasonable import at a time, until few of its parts can change on their own. In [a study of one company's product](https://dspace.mit.edu/handle/1721.1/79551), differences in architectural complexity could account for a 50% drop in productivity and three times the defect density.

ordy lets you write your architecture down as rules, and checks every change against them. It follows imports through any number of files, so it sees what one line really pulls in.

## One import in Django

Django has 2,943 Python files. ordy reads them all in under half a second on a laptop (an Apple M5 Max).

Say you want Django's utilities to stay below its database layer. The rule is our example, not Django's own. You write it in `ordy.toml`:

```toml
format_version = 0

[[forbid]]
id = "utils-load-no-database"
from = "django/utils"
to = "django/db"
when = "at-import"
why = "Utilities sit below the database layer, so anything can use them."
fix = "Pass the value in, or move the helper up to the code that needs it."
```

Then someone working on `timesince.py`, a small date helper, reuses a function from the template code:

```python
from django.template.defaultfilters import date as format_date
```

It looks harmless. `ordy check` refuses it and shows why (shortened here):

```text
BROKEN utils-load-no-database: django/utils/timesince.py can now load django/db/__init__.py at import.
  django/utils/timesince.py:4 imports django/template/__init__.py  (added by the change)
  django/template/__init__.py:73 imports django/template/autoreload.py
  django/template/autoreload.py:5 imports django/template/backends/django.py
  django/template/backends/django.py:7 imports django/core/checks/__init__.py
  django/core/checks/__init__.py:21 imports django/core/checks/database.py
  django/core/checks/database.py:1 imports django/db/__init__.py
  why: Utilities sit below the database layer, so anything can use them.
  fix: Pass the value in, or move the helper up to the code that needs it.
```

The database layer was six imports away. ordy also reports that the same line creates a new import cycle.

## Declare the architecture you want

ordy finds 848 breaches of that rule already in Django, and the check still passes. Only a new breach fails it. So you can declare the architecture you want, not just the one you have, and it stops getting worse from the first day.

This matters because a rule nobody checks doesn't hold. [A 2026 study](https://arxiv.org/abs/2611.29916) looked at 184 import rules that open-source projects had written down for their AI agents. 33 were already broken on the day they were written, and nearly all of those stayed broken.

If you use [import-linter](https://github.com/import-linter/import-linter), you already have rules like these. `ordy check --compat` runs your existing contracts as they are.

## Try it

In a clone of a Python repository, using [uv](https://docs.astral.sh/uv/):

```sh
uvx --prerelease allow ordy profile --human   # the shape of your codebase: its size, its cycles
uvx --prerelease allow ordy check --human     # your change against the default branch
```

With no rules of your own, `check` still refuses new import cycles and imports of modules that don't exist. It exits with 4 when it refuses a change, so it works as a CI step. If the repository has no remote, add `--base main`.

## Ask before you change something

| Question | Command |
|---|---|
| What can this change reach? In Django, 2,141 files. | `ordy dependents django/db/models/base.py` |
| How does this end up loading that? | `ordy why django/http --to django/db` |
| Which tests can my change reach? | `ordy impact` |

Every command prints one line of JSON for agents and scripts, or text with `--human`. ordy reads your files and never runs them. The [reference pages](https://github.com/multistable/ordy/tree/main/docs/spec) describe each command and rule.

## Status

ordy is an alpha, and any release may change its commands and output. Treat the list from `ordy impact` as the tests to run first. To skip the others safely, ordy needs [a recording of a full test run](https://github.com/multistable/ordy/blob/main/docs/spec/impact.md), and it doesn't come with a recorder yet.

To build ordy or send a change, start with [CONTRIBUTING.md](https://github.com/multistable/ordy/blob/main/CONTRIBUTING.md).

---

ordy is part of [Multistable](https://github.com/multistable), open-source tools for agentic engineering. Licensed under [MIT](https://github.com/multistable/ordy/blob/main/LICENSE-MIT) or [Apache 2.0](https://github.com/multistable/ordy/blob/main/LICENSE-APACHE), at your option.
