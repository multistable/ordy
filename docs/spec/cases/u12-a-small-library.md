# U12: a small library, one package, a person at a terminal

**For** the one maintainer of a small library of one package, at a terminal. **They want** the package's layers said in the fewest lines, `cli` over `service` over `core`, and an answer they can read.

## Layer 1: layers as modules

Each layer is one module of the package `tally`. A layer may load those below it and never those above, so two forbids: `core` reaches neither `service` nor `cli`, and `service` does not reach `cli`. The package's `__init__.py` imports `cli`, to give its command at the top, and `core` imports a name from the package itself, which loads `__init__.py` first. So `core` reaches both layers above it, and `service` reaches `cli`, by the package's `__init__.py`, which every import of a module of `tally` loads on the way (2.22 of [`graph.md`](../graph.md)): three breaches, each proved by its chain. `core` also imports `tally/output.py`, a helper that is no layer and that loads `cli`'s console: so each chain from `core` to `cli` has two routes of one length, through `__init__.py` and through `output.py`, and the chain is the one whose path comes first at the first place where they differ, `tally/__init__.py` (3.5 and 3.6 of [`graph.md`](../graph.md)).

`service` also names a type, for type checkers only, from `tally/compat.py`, a module that the library no longer has: an import that would fail where a type checker reads it, and that a run of the library never runs. The maintainer wants each such name caught, by a forbid with `direct = true` into missing names: no source file writes a missing name (1.16 of [`selector.md`](../selector.md)), each by one statement, `direct = true`, up to `mentioned`, so that a name for types only counts (1.37 of [`rules.md`](../rules.md)). `service` breaks it with `tally.compat.Alias`, the name that its statement looks up, proved by that statement.

The smallest configuration of these layers is one `[[units]]` of `pyproject.toml`'s `[tool.ordy]`, whose match is the package and whose layers are its modules (section 13 of [`rules.md`](../rules.md)); the second layer writes it.

```toml layer-1
[graphs.tree]
files = ["tally/__init__.py", "tally/cli.py", "tally/core.py", "tally/output.py", "tally/service.py"]
roots = ["."]
written = [
  { in = "tally/__init__.py", from = "tally.cli", names = ["main"] },
  { in = "tally/cli.py", from = "tally", names = ["service"] },
  { in = "tally/core.py", from = "tally", names = ["__version__", "output"] },
  { in = "tally/output.py", from = "tally.cli", names = ["console"] },
  { in = "tally/service.py", from = "tally", names = ["core"] },
  { in = "tally/service.py", from = "tally.compat", names = ["Alias"], stands = "for types only" },
]
missing = [["tally/service.py", "tally.compat.Alias", "for types only"]]

[[rules]]
id = "layers/core-loads-nothing-above"
form = "forbid"
subject = ["tally/core.py"]
grain = "files"
to = ["tally/cli.py", "tally/service.py"]

[[rules]]
id = "layers/service-loads-no-cli"
form = "forbid"
subject = ["tally/service.py"]
grain = "files"
to = ["tally/cli.py"]

[[rules]]
id = "names/each-name-a-module"
form = "forbid"
subject = "kind:source"
grain = "files"
to = "missing:"
direct = true
when = "mentioned"

[[judged]]
rule = "layers/core-loads-nothing-above"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tally/core.py", reached = "tally/cli.py", chain = ["tally/core.py", "tally/__init__.py", "tally/cli.py"], certainty = "certain" },
  { member = "tally/core.py", reached = "tally/service.py", chain = ["tally/core.py", "tally/__init__.py", "tally/cli.py", "tally/service.py"], certainty = "certain" },
]

[[judged]]
rule = "layers/service-loads-no-cli"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tally/service.py", reached = "tally/cli.py", chain = ["tally/service.py", "tally/__init__.py", "tally/cli.py"], certainty = "certain" },
]

[[judged]]
rule = "names/each-name-a-module"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tally/service.py", reached = "missing:tally.compat.Alias", chain = ["tally/service.py", "tally.compat.Alias"], certainty = "certain" },
]
```

## Layer 2: the terminal

The package is one unit, `tally`, declared by a `[[units]]` of `[tool.ordy]` whose `layers` are its three modules, top first; each layer is a unit of its own, `tally/cli`, `tally/service` and `tally/core`, and a module is a unit as a folder is (13.2 of [`rules.md`](../rules.md)). The unit makes the rules `tally/layers/service` and `tally/layers/core`: each layer loads no layer above it, avoiding the other layers, so that each breach is told once, at the step that goes up (13.6 there). So `core` breaks its rule once, by `tally/cli.py` through `tally/__init__.py`, and not by `tally/service.py`, which it reaches only through `cli`; `service` breaks its own by `tally/cli.py`. The unit is closed, and names nothing outside it, so `tally/reads` and `tally/publishes` are kept (13.4, 13.5 there). The missing name `tally.compat.Alias` is the default rule's breach, `ordy/no-missing-import`, which counts a name for types only; and the package's modules load each other at import through `__init__.py`, which the default `ordy/no-cycle-at-import` finds. The history holds `pyproject.toml` with no configuration; the working tree adds the configuration and the package, so that every breach of the head is new.

```toml layer-2
waits_for = []

[tree]
"pyproject.toml" = '''
[project]
name = "tally"
version = "0.3.0"

[[tool.ordy.units]]
match = "tally"
layers = ["cli", "service", "core"]
'''
"tally/__init__.py" = "from tally.cli import main\n"
"tally/cli.py" = "from tally import service\n"
"tally/service.py" = "from typing import TYPE_CHECKING\n\nfrom tally import core\n\nif TYPE_CHECKING:\n    from tally.compat import Alias\n"
"tally/core.py" = "from tally import __version__\nfrom tally import output\n"
"tally/output.py" = "from tally.cli import console\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"pyproject.toml" = "[project]\nname = \"tally\"\nversion = \"0.3.0\"\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "One line, a result: the configuration `pyproject.toml`, table `tool.ordy`; `tally/layers/core` broken by `tally/cli.py`, chain `tally/core.py`, `tally/__init__.py`, `tally/cli.py`; `tally/layers/service` broken by `tally/cli.py`, chain `tally/service.py`, `tally/__init__.py`, `tally/cli.py`; `tally/reads` and `tally/publishes` kept; `ordy/no-missing-import` broken by `tally.compat.Alias`, and `ordy/no-cycle-at-import` broken; every breach new, and the change refused."

[[commands]]
line = "ordy describe check"
words = ["describe", "check"]
exit = 0
answer = "The leaf `check`, which holds the default rules and the rules that the repository declares."

[[commands]]
line = "ordy why tally/core.py --to tally/cli.py"
words = ["why", "tally/core.py", "--to", "tally/cli.py"]
exit = 0
answer = "The chain `tally/core.py`, `tally/__init__.py`, `tally/cli.py`."
```
