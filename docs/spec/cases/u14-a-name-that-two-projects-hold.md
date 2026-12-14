# U14: one name in two projects, a repository of small services

**For** the maintainers of a repository of small services, each a project of its own with its own `helpers` package. **They want** each service read with its own `helpers` and no other's, and a script that belongs to no service shown for what it is: one that may load either.

## Layer 1: each file's own project first

Three projects, each rooted at its own folder: `orders` and `payments` each hold a regular package `helpers`, and `tools` holds a script. A file's own project stands first on every order of the roots that is allowed for a statement of it whose name passes through no namespace package of several `__init__.py` (2.36 and 2.59 of [`graph.md`](../graph.md)), as each statement here is, and a regular package closes its name where it is found (2.20 there). So `orders/app.py` names its own `helpers.audit`, for certain, and no edge goes from it to the package of `payments`. And `payments/app.py`, which writes the same statement, names nothing of `orders`: its own `helpers` holds no `audit`, and that is a missing import, as it is for Python, which never consults a second package (2.27 and 2.58 there).

`tools/report.py` is of a project that holds no `helpers`. Two projects hold one, and nothing written says which a run's path puts first: the two are allowed in either order (2.36 there), the statement is read on each, and an edge to a file that one order alone loads is possible (2.57 there). The case gives its graph by its three projects alone: its layer 1 lists no project for the top, and reads the graph under no root of the top. Where `orders` stands first it names `audit.py`, with the `__init__.py` on the way; where `payments` does, whose package holds the name no further, it names nothing and loads that `__init__.py` on the way (2.22 there). It writes no missing import, since on one of the two orders the name is found (2.58 there). So the forbid on the script is possibly broken, and the forbid between the two services is kept.

```toml layer-1
[graphs.tree]
files = [
  "orders/app.py",
  "orders/helpers/__init__.py",
  "orders/helpers/audit.py",
  "payments/app.py",
  "payments/helpers/__init__.py",
  "tools/report.py",
]
projects = [
  { folder = "orders", roots = ["orders"] },
  { folder = "payments", roots = ["payments"] },
  { folder = "tools", roots = ["tools"] },
]
written = [
  { in = "orders/app.py", import = "helpers.audit" },
  { in = "payments/app.py", import = "helpers.audit" },
  { in = "tools/report.py", import = "helpers.audit" },
]
missing = [["payments/app.py", "helpers.audit", "at import"]]

[[rules]]
id = "services/payments-loads-no-orders"
form = "forbid"
subject = ["payments/app.py"]
grain = "files"
to = ["orders/helpers/__init__.py", "orders/helpers/audit.py"]

[[rules]]
id = "tools/loads-no-service"
form = "forbid"
subject = ["tools/report.py"]
grain = "files"
to = ["orders/helpers/audit.py", "payments/helpers/__init__.py"]

[[judged]]
rule = "services/payments-loads-no-orders"
on = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "tools/loads-no-service"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "tools/report.py", reached = "orders/helpers/audit.py", chain = ["tools/report.py", "orders/helpers/audit.py"], certainty = "possible" },
  { member = "tools/report.py", reached = "payments/helpers/__init__.py", chain = ["tools/report.py", "payments/helpers/__init__.py"], certainty = "possible" },
]
```

## Layer 2: the terminal

The two forbids stand as tables of `ordy.toml` at the repository's top (section 3 of [`documents.md`](../documents.md)), the second set of the script's an array of paths, which names their union (4.1 there). A declared rule's id is one part (3.2 there), so each id is the first layer's with `-` for `/`. The history records the three projects' files alone, and the working tree adds the services' code, the script and the configuration, so that every breach of the head is new: among them the missing import of `payments/app.py`, which the default rule `ordy/no-missing-import` finds and which refuses the change. `ordy check` and `ordy why` are leaves of the tree of [`output.md`](../output.md) 6.1, and `ordy describe check` gives the first.

```toml layer-2
waits_for = []

[tree]
"ordy.toml" = '''
[[forbid]]
id = "services-payments-loads-no-orders"
from = "payments/app.py"
to = "orders/helpers"

[[forbid]]
id = "tools-loads-no-service"
from = "tools/report.py"
to = ["orders/helpers/audit.py", "payments/helpers/__init__.py"]
'''
"orders/pyproject.toml" = "[project]\nname = \"orders\"\nversion = \"1.0.0\"\n"
"orders/app.py" = "import helpers.audit\n"
"orders/helpers/__init__.py" = ""
"orders/helpers/audit.py" = ""
"payments/pyproject.toml" = "[project]\nname = \"payments\"\nversion = \"1.0.0\"\n"
"payments/app.py" = "import helpers.audit\n"
"payments/helpers/__init__.py" = ""
"tools/pyproject.toml" = "[project]\nname = \"tools\"\nversion = \"1.0.0\"\n"
"tools/report.py" = "import helpers.audit\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"orders/pyproject.toml" = "[project]\nname = \"orders\"\nversion = \"1.0.0\"\n"
"payments/pyproject.toml" = "[project]\nname = \"payments\"\nversion = \"1.0.0\"\n"
"tools/pyproject.toml" = "[project]\nname = \"tools\"\nversion = \"1.0.0\"\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "One line, a result: the configuration `ordy.toml`; `services-payments-loads-no-orders` kept; `tools-loads-no-service` possibly broken, by the first layer's two possible breaches, new, which refuse nothing; `ordy/no-missing-import` broken by the new missing import of `payments/app.py`; and the change refused, for it."

[[commands]]
line = "ordy describe check"
words = ["describe", "check"]
exit = 0
answer = "The leaf `check`, which holds the default rules and the rules that the repository declares."

[[commands]]
line = "ordy why tools/report.py --to orders/helpers/audit.py"
words = ["why", "tools/report.py", "--to", "orders/helpers/audit.py"]
exit = 0
answer = "The chain `tools/report.py`, `orders/helpers/audit.py`, its one edge possible."
```
