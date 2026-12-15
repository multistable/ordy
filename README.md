# ordy

[![ci](https://github.com/multistable/ordy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/multistable/ordy/actions/workflows/ci.yml)

**See what a change does to the structure of your Python codebase.**

Every import ties two files together. One import in the wrong place is easy to miss in review, especially when agents write much of the code, and it makes every later change to either side reach further.

ordy reads your import graph and checks each change against it. It catches new import cycles and imports of modules that don't exist, holds the boundaries you declare, and lists the tests a change can reach. It reads your files without running them, and gets through Django's 2,943 Python files in under half a second on an Apple M5 Max.

## Try it

In a clone of a Python repository, using [uv](https://docs.astral.sh/uv/):

```sh
uvx --prerelease allow ordy profile --human   # what your import graph looks like
uvx --prerelease allow ordy check --human     # your change against the default branch
```

If the repository has no remote, name the branch to compare with: `--base main`.

Here is part of what `check` prints when a change adds a cycle:

```text
BROKEN ordy/no-cycle-at-import: shop/orders.py and shop/prices.py now load each other at import.
  shop/orders.py:1 imports shop/prices.py (at import, import statement)
  shop/prices.py:1 imports shop/orders.py (at import, import statement)  (added by the change)
  fix: Move what both files need into a module that imports neither, or import it where it is used.
```

You don't have to clean up first. ordy compares your change with the code it started from, fails only on problems the change adds, and reports the older ones without failing. A failed check exits with 4, so it works as a CI step.

## What you can ask

| Question | Command |
|---|---|
| Does this change break the structure? | `ordy check` |
| Which tests can it reach? | `ordy impact` |
| How does one file end up loading another? | `ordy why shop/orders.py --to shop/mail.py` |
| What can load this file? | `ordy dependents shop/prices.py` |
| Do my existing import-linter contracts still hold? | `ordy check --compat` |

Every command prints one line of JSON for agents and scripts, or text with `--human`. The [reference pages](https://github.com/multistable/ordy/tree/main/docs/spec) describe each one.

## Declare a boundary

Put your own rules in an `ordy.toml` at the top of the repository:

```toml
format_version = 0

[[forbid]]
id = "prices-send-no-mail"
from = "shop/prices.py"
to = "shop/mail.py"
why = "Prices are pure arithmetic."
fix = "Send the mail from shop/orders.py."
```

`ordy check` then fails a change that lets `prices.py` load `mail.py`, even through other files, and prints your `why` and `fix`.

## Status

ordy is an alpha, and any release may change its commands and output. `ordy impact` lists the tests a change can reach, but for now treat that list as the tests to run first. To skip the others safely, ordy needs [a recording of a full test run](https://github.com/multistable/ordy/blob/main/docs/spec/impact.md), and it doesn't come with a recorder yet.

To build ordy or send a change, start with [CONTRIBUTING.md](https://github.com/multistable/ordy/blob/main/CONTRIBUTING.md).

---

ordy is part of [Multistable](https://github.com/multistable), open-source tools for agentic engineering. Licensed under [MIT](https://github.com/multistable/ordy/blob/main/LICENSE-MIT) or [Apache 2.0](https://github.com/multistable/ordy/blob/main/LICENSE-APACHE), at your option.
