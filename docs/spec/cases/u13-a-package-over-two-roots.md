# U13: one package over two roots, two distributions in one repository

**For** a team whose library ships as two distributions of one namespace package, `acme`, from one repository. **They want** the core distribution never to load the billing add-on, judged whichever `__init__.py` a run takes, and to know what a change to either `__init__.py` can touch.

## Layer 1: a rule across the two portions

Each distribution is a project whose root is its folder `src`, inferred since its file states none and files of it stand there (1.18 of [`graph.md`](../graph.md)), and holds the package `acme` there with an `__init__.py` that extends its path, so `acme` is one namespace package with two portions (2.20, 2.37 and 2.38 there). Two files bear its name. Python runs one of them, by the order in which the two stand on its path, and for a name that passes through such a package the two projects are allowed in either order (2.59 there): so a statement of another file that loads `acme` on the way gives a possible edge to each `__init__.py`, which one order loads and the other does not; a statement of one of the two `__init__.py` gives none to the other, being read only on the order on which its own file is the package's (2.56 there); and the modules of the package, each of which one portion holds and every order finds, keep their certain edges (2.57 there). The case gives its graph by its two projects alone: its layer 1 lists no project for the top, and reads the graph under no root of the top.

The `__init__.py` of `billing` loads its `invoice` module. So `core/src/acme/ledger.py`, which only imports `rates` from its own distribution, possibly reaches `invoice.py`: on a path that puts `billing` first, loading `acme` runs that `__init__.py`. The forbid is possibly broken, and no breach is certain. The other forbid, that nothing of `billing` loads the ledger, is broken for certain: `invoice.py` names `ledger.py`, a module that one file bears. And `rates.py` imports `acme.tax.vat`, a part that neither portion holds: it names the external package `acme.tax`, which another distribution may hold, since `acme` is a namespace package from the name's first part (2.26 there).

```toml layer-1
[graphs.tree]
files = [
  "billing/src/acme/__init__.py",
  "billing/src/acme/invoice.py",
  "core/src/acme/__init__.py",
  "core/src/acme/ledger.py",
  "core/src/acme/rates.py",
]
projects = [
  { folder = "billing", roots = ["billing/src"] },
  { folder = "core", roots = ["core/src"] },
]
written = [
  { in = "billing/src/acme/__init__.py", from = "acme", names = ["invoice"] },
  { in = "billing/src/acme/invoice.py", from = "acme", names = ["ledger"] },
  { in = "core/src/acme/ledger.py", from = "acme", names = ["rates"] },
  { in = "core/src/acme/rates.py", import = "acme.tax.vat" },
]
binds = [
  ["billing/src/acme/__init__.py", "__path__"],
  ["core/src/acme/__init__.py", "__path__"],
]
external = [["core/src/acme/rates.py", "acme.tax", "at import"]]

[[rules]]
id = "core/loads-no-billing"
form = "forbid"
subject = ["core/src/acme/ledger.py", "core/src/acme/rates.py"]
grain = "files"
to = ["billing/src/acme/invoice.py"]

[[rules]]
id = "billing/loads-no-ledger"
form = "forbid"
subject = ["billing/src/acme/__init__.py", "billing/src/acme/invoice.py"]
grain = "files"
to = ["core/src/acme/ledger.py"]

[[judged]]
rule = "core/loads-no-billing"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "core/src/acme/ledger.py", reached = "billing/src/acme/invoice.py", chain = ["core/src/acme/ledger.py", "billing/src/acme/__init__.py", "billing/src/acme/invoice.py"], certainty = "possible" },
  { member = "core/src/acme/rates.py", reached = "billing/src/acme/invoice.py", chain = ["core/src/acme/rates.py", "billing/src/acme/__init__.py", "billing/src/acme/invoice.py"], certainty = "possible" },
]

[[judged]]
rule = "billing/loads-no-ledger"
on = "tree"
verdict = "broken"
breaches = [
  { member = "billing/src/acme/__init__.py", reached = "core/src/acme/ledger.py", chain = ["billing/src/acme/__init__.py", "billing/src/acme/invoice.py", "core/src/acme/ledger.py"], certainty = "certain" },
  { member = "billing/src/acme/invoice.py", reached = "core/src/acme/ledger.py", chain = ["billing/src/acme/invoice.py", "core/src/acme/ledger.py"], certainty = "certain" },
]
```

## Layer 2: the terminal

The two forbids stand as tables of `ordy.toml` at the repository's top (section 3 of [`documents.md`](../documents.md)), each set an array of paths, which names their union (4.1 there). A declared rule's id is one part (3.2 there), so each id is the first layer's with `-` for `/`. The history records the two projects' files alone, and the working tree adds the package's five files and the configuration, so that every breach of the head is new. `ordy check` and `ordy why` are leaves of the tree of [`output.md`](../output.md) 6.1, and `ordy describe check` gives the first.

```toml layer-2
waits_for = []

[tree]
"ordy.toml" = '''
[[forbid]]
id = "core-loads-no-billing"
from = ["core/src/acme/ledger.py", "core/src/acme/rates.py"]
to = "billing/src/acme/invoice.py"

[[forbid]]
id = "billing-loads-no-ledger"
from = ["billing/src/acme/__init__.py", "billing/src/acme/invoice.py"]
to = "core/src/acme/ledger.py"
'''
"billing/pyproject.toml" = "[project]\nname = \"acme-billing\"\nversion = \"1.0.0\"\n"
"billing/src/acme/__init__.py" = "__path__ = __import__(\"pkgutil\").extend_path(__path__, __name__)\n\nfrom acme import invoice\n"
"billing/src/acme/invoice.py" = "from acme import ledger\n"
"core/pyproject.toml" = "[project]\nname = \"acme-core\"\nversion = \"1.0.0\"\n"
"core/src/acme/__init__.py" = "__path__ = __import__(\"pkgutil\").extend_path(__path__, __name__)\n"
"core/src/acme/ledger.py" = "from acme import rates\n"
"core/src/acme/rates.py" = "import acme.tax.vat\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"billing/pyproject.toml" = "[project]\nname = \"acme-billing\"\nversion = \"1.0.0\"\n"
"core/pyproject.toml" = "[project]\nname = \"acme-core\"\nversion = \"1.0.0\"\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "One line, a result: the configuration `ordy.toml`; `billing-loads-no-ledger` broken, by the first layer's two certain breaches, each new and declared at its line; `core-loads-no-billing` possibly broken, by its two possible breaches through `billing/src/acme/__init__.py`, new, which refuse nothing; and the change refused, for the certain ones."

[[commands]]
line = "ordy describe check"
words = ["describe", "check"]
exit = 0
answer = "The leaf `check`, which holds the default rules and the rules that the repository declares."

[[commands]]
line = "ordy why core/src/acme/ledger.py --to billing/src/acme/invoice.py"
words = ["why", "core/src/acme/ledger.py", "--to", "billing/src/acme/invoice.py"]
exit = 0
answer = "The chain `core/src/acme/ledger.py`, `billing/src/acme/__init__.py`, `billing/src/acme/invoice.py`, its first edge possible and by a parent package."
```
