# Writing rules

How to say in `ordy.toml` what may import what. Sections 1 and 2 are enough for a first rule that holds. Open the others when you need them: each shows one kind of rule in its smallest form, with an import that it refuses and what `ordy check --human` then prints of that rule, `…` standing for lines left out between. Section 14 lists every key. ordy's own tests run every example. Any release may change the words of the output, which are for a person, as [Versioning](versioning.md#the-surfaces-and-their-tiers) says.

| You want to say | Write | Section |
|---|---|---|
| This part must never load that one, by any route | `[[forbid]]` | 1, 2 |
| This part must never import that one itself | `direct = true` | 3 |
| This part must start without that one | `when = "at-import"` | 4 |
| That part is reached through its front door alone | `avoiding` | 5 |
| This part must not depend on that library | `to = "ext:…"` | 6 |
| These files must not load each other in a cycle | `[[acyclic]]` | 7 |
| This folder names its imports, and what others may import of it | `[[units]]` | 8 |
| These parts stand in an order | `layers`, `levels` | 9 |
| Every folder like these keeps one shape | `[templates.<name>]` | 10 |
| The team that owns a folder writes its rules there | an `ordy.toml` in the folder | 11 |

Section 12 holds the two rules that need no configuration, and section 13 the imports that a repository decides to let through.

The examples share one small project. Each folder also holds an empty `__init__.py`.

```text
shop/web/pages.py      from shop.domain import prices
shop/domain/orders.py  from shop.domain import prices
shop/domain/prices.py  TAX = 2
shop/store/api.py      from shop.store import tables
shop/store/tables.py   import sqlite3
```

A rule stands in `ordy.toml` at the top of the repository, or under `[tool.ordy]` in `pyproject.toml`. The files and folders that it names must be there.

## 1. One part never loads another

A `[[forbid]]` follows every import, through any number of files. Use it for what must stay true however the code between changes.

```toml
# ordy.toml
[[forbid]]
id = "web-loads-no-store"
from = "shop/web"
to = "shop/store"
why = "A page is drawn from the domain alone."
fix = "Pass the rows in from the caller."
```

The page never mentions the store. One line in a file that it imports is enough:

```python
# shop/domain/prices.py
from shop.store import api
```

```text
BROKEN web-loads-no-store: shop/web/pages.py can now load shop/store/__init__.py.
…
BROKEN web-loads-no-store: shop/web/pages.py can now load shop/store/api.py.
  shop/web/pages.py:1 imports shop/domain/prices.py (at import, import statement)
  shop/domain/prices.py:2 imports shop/store/api.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
  why: A page is drawn from the domain alone.
  fix: Pass the rows in from the caller.
and 1 more new breach, not shown here: 1 of web-loads-no-store
…
  web-loads-no-store: 3 new, 0 owed, 0 paid
refused: a held rule has a new certain breach, or was not judged
```

One added import gives `3 new` here: the page can now load three files of the store, and each of the three is a breach, which `ordy check` also calls a finding.

`why` and `fix` are yours to write, and optional: they are what a person or an agent reads at the moment that the rule stops them.

`from` and `to` take a file, a folder, a glob such as `shop/*/api.py`, or a list of them. Paths start at the top of the repository.

## 2. A rule that the code breaks already

`ordy check` judges a change, and not the whole code. What the change breaks is **new**: the check refuses it, with the exit `4`. What the code broke before is **owed**: the check names it, and passes. So you can write the rule that you want before the code keeps it.

In the project above, `shop/store/api.py` loads `sqlite3` through `tables.py`. A rule against it owes one breach from its first day:

```toml
# ordy.toml
[[forbid]]
id = "api-speaks-no-sql"
from = "shop/store/api.py"
to = "ext:sqlite3"
```

```text
  api-speaks-no-sql: 0 new, 1 owed, 0 paid
    owed: shop/store/api.py can load sqlite3
…
passed
```

Under each rule the check names the first three breaches that it owes, or fewer where many rules owe some, and says how many more there are. Its line of JSON, which it prints without `--human`, lists more where there is room. `owed, possible:` stands before one that ordy cannot be sure of. `ordy why`, at the end of this section, shows how one comes about. A breach is **paid** once a change takes its import away.

Where a rule's `from` could already load its `to`, two things are new all the same: an import straight from the one into the other, and a route of imports where only a package's `__init__.py` joined them before. Another way round, through other files, stays owed, since the one could load the other already, unless it could only possibly, as a dotted string in a file may make it: a route that makes it certain is new. Once a breach is owed, the rule refuses only those three between the one and the other. Here the import goes straight:

```python
# shop/store/api.py
import sqlite3
```

```text
BROKEN api-speaks-no-sql: shop/store/api.py could load sqlite3 before, and now imports it straight.
  shop/store/api.py:2 imports ext:sqlite3 (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

**A package whose `__init__.py` imports its modules** surprises most people. Python runs a package's `__init__.py` before any module inside it, so a file that imports one module of the package loads all that its `__init__.py` imports:

```toml
# ordy.toml
[[forbid]]
id = "domain-loads-no-store"
from = "shop/domain"
to = "shop/store"
```

```python
# shop/__init__.py
from shop.store import api
```

```text
BROKEN domain-loads-no-store: shop/domain/orders.py can now load shop/store/api.py.
  shop/domain/orders.py:1 imports shop/__init__.py (at import, parent package)
  shop/__init__.py:1 imports shop/store/api.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

The finding is right: `import shop.domain.orders` now loads the store, and `sqlite3` with it.

Many packages are built this way from the start. `httpx/__init__.py` imports most of httpx, so a file there that imports any other loads them all, and a rule against one of them is broken on the day that you write it. The rule still works: a change that joins the two by imports of their own is new, and refused. But what it owes tells you little. To leave that way of loading out, name the ways that the rule follows, with `mechanisms`:

```toml
# ordy.toml
[[forbid]]
id = "domain-loads-no-store"
from = "shop/domain"
to = "shop/store"
mechanisms = ["import statement"]
```

```python
# shop/__init__.py
from shop.store import api
```

```text
  domain-loads-no-store: 0 new, 0 owed, 0 paid
…
passed
```

The rule now follows only what is written as an import, through any number of files.

Before you trust a rule, see it refuse once: add the import that it is there to stop, run `ordy check --base HEAD --human`, and take the import out again. These commands show what a rule sees:

| Question | Command |
|---|---|
| Which files does this name? | `ordy query 'shop/*/api.py' --human` |
| How does this part load that one? | `ordy why shop/store --to ext:sqlite3 --human` |
| How much of my rules does the code break already? | `ordy check --base HEAD --human` |

## 3. One part never imports another itself

With `direct = true` the rule reads the import statements of `from` and follows nothing. Use it where being loaded along the way is fine, and knowing the other part's names is not.

```toml
# ordy.toml
[[forbid]]
id = "web-names-no-store"
from = "shop/web"
to = "shop/store"
direct = true
```

```python
# shop/web/pages.py
from shop.store import api
```

```text
BROKEN web-names-no-store: shop/web/pages.py now names shop/store/api.py.
  shop/web/pages.py:2 imports shop/store/api.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

The import of section 1, in `shop/domain/prices.py`, passes this rule:

```python
# shop/domain/prices.py
from shop.store import api
```

```text
  web-names-no-store: 0 new, 0 owed, 0 paid
passed
```

It counts an import under `if TYPE_CHECKING:` too, since the file then knows the name. The rule of section 1 does not, since nothing is loaded.

With `direct = true`, a rule against one module does not see a name of that module that is taken through its package:

```toml
# ordy.toml
[[forbid]]
id = "store-names-no-prices"
from = "shop/store"
to = "shop/domain/prices.py"
direct = true
```

```python
# shop/domain/__init__.py
from shop.domain.prices import TAX
```

```python
# shop/store/api.py
from shop.domain import TAX
```

```text
  store-names-no-prices: 0 new, 0 owed, 0 paid
passed
```

The store's import names `shop/domain/__init__.py`, and not `shop/domain/prices.py`. Name the package's `__init__.py` in `to` as well, and the same change is refused:

```toml
# ordy.toml
[[forbid]]
id = "store-names-no-prices"
from = "shop/store"
to = ["shop/domain/prices.py", "shop/domain/__init__.py"]
direct = true
```

```text
BROKEN store-names-no-prices: shop/store/api.py now names shop/domain/__init__.py.
  shop/store/api.py:2 imports shop/domain/__init__.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

The rule then refuses every name that the store takes from the package itself, and still passes `from shop.domain import orders`, which names another module. It does not see a name that another module imported and so holds, as in `from shop.domain.orders import prices`, where `orders.py` imports `prices`; nor one that a package above re-exports, as in `from shop import TAX`, until that package's `__init__.py` is in `to` as well.

## 4. One part starts without another

With `when = "at-import"` the rule counts only what loads as the module itself is imported. Use it to keep a program quick to start, or a small module light. In Django, importing one template helper into `dateparse.py`, which only parses dates, makes it load the database layer, six imports away.

```toml
# ordy.toml
[[forbid]]
id = "domain-starts-light"
from = "shop/domain"
to = "shop/store"
when = "at-import"
```

```python
# shop/domain/prices.py
from shop.store import api
```

```text
BROKEN domain-starts-light: shop/domain/prices.py can now load shop/store/api.py at import.
  shop/domain/prices.py:2 imports shop/store/api.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

The same import inside a function runs later, and passes:

```python
# shop/domain/prices.py
def stored():
    from shop.store import api

    return api
```

```text
  domain-starts-light: 0 new, 0 owed, 0 paid
…
passed
```

## 5. Through the front door alone

`avoiding` names the way that is allowed: the rule finds only a route that goes round it. Use it to give a part one public module.

```toml
# ordy.toml
[[forbid]]
id = "store-through-its-api"
from = "shop/web"
to = "shop/store/tables.py"
avoiding = "shop/store/api.py"
```

```python
# shop/web/pages.py
from shop.store import tables
```

```text
BROKEN store-through-its-api: shop/web/pages.py can now load shop/store/tables.py.
  shop/web/pages.py:2 imports shop/store/tables.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

```python
# shop/web/pages.py
from shop.store import api
```

```text
  store-through-its-api: 0 new, 0 owed, 0 paid
passed
```

Where a folder should say this of all that it holds, `publishes` of section 8 is shorter.

## 6. Not that library

`ext:` names a package that is not yours, by the name that you import.

```toml
# ordy.toml
[[forbid]]
id = "domain-speaks-no-sql"
from = "shop/domain"
to = ["ext:sqlite3", "ext:sqlalchemy"]
```

```python
# shop/domain/prices.py
import sqlalchemy
```

```text
BROKEN domain-speaks-no-sql: shop/domain/prices.py can now load sqlalchemy.
  shop/domain/prices.py:2 imports ext:sqlalchemy (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

## 7. No cycles

Every new cycle of imports that run as modules load is refused already, by a rule that needs no configuration (section 12). Write an `[[acyclic]]` to hold more: here, imports inside functions count too.

```toml
# ordy.toml
[[acyclic]]
id = "domain-has-no-cycle"
members = "shop/domain"
```

```python
# shop/domain/prices.py
def latest():
    from shop.domain import orders

    return orders
```

```text
BROKEN domain-has-no-cycle: shop/domain/orders.py and shop/domain/prices.py now load each other.
  shop/domain/orders.py:1 imports shop/domain/prices.py (at import, import statement)
  shop/domain/prices.py:3 imports shop/domain/orders.py (later, import statement)  (added by the change)
  declared: ordy.toml:2
```

## 8. A folder that says what it imports and what it offers

A `[[units]]` makes a folder closed. `reads` lists what it may import from outside itself, and `publishes` what others may import of it. What neither lists is refused. Use it where you would rather list what is allowed than what is not.

Each path is read from the folder itself, so `../domain` is its neighbour.

```toml
# ordy.toml
[[units]]
match = "shop/web"
reads = ["../domain"]

[[units]]
match = "shop/store"
publishes = ["api.py"]
```

The page imports what it does not list, and what the store does not offer:

```python
# shop/web/pages.py
from shop.store import tables
```

```text
BROKEN store/publishes: shop/web/pages.py now names shop/store/tables.py.
  shop/web/pages.py:2 imports shop/store/tables.py (at import, import statement)  (added by the change)
  declared: ordy.toml:6
BROKEN web/reads: shop/web/pages.py now names shop/store/tables.py.
  shop/web/pages.py:2 imports shop/store/tables.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

Both rules look at import statements alone, as `direct = true` does. A package from outside the repository needs no entry.

A folder with no table of its own, as `domain` here, has neither rule. A folder's table may stand beside one for the folder above it, and then the rules of both hold.

[`ordy init`](spec/init.md) writes these tables for a repository that declares nothing, with what each imports today.

`ordy init` and `ordy rules migrate` write some names in a longer form, which you may use too. The first unit that `init` writes for this page's project has `match = "//shop/domain"`: `//` is the top of the repository. `unit:domain`, in `reads`, is the unit of that name. `match` takes a module too, without its `.py`, as `//shop/domain/prices`, or a list of folders and modules. In `universe = '"//shop"'` the inner quotes change nothing: they are for a path that holds a space.

## 9. An order from top to bottom

`layers` puts the parts inside one folder in an order, top first. A part may load those beneath it, and none above.

```toml
# ordy.toml
[[units]]
match = "shop"
layers = ["web", "domain", "store"]
open = true
```

```python
# shop/store/api.py
from shop.domain import prices
```

```text
BROKEN shop/layers/store: shop/store/api.py can now load shop/domain/prices.py.
  shop/store/api.py:2 imports shop/domain/prices.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

`open = true` leaves out the two rules of section 8, so that the order is all this table says.

Two parts on one level go in a list of their own, `["web", ["domain", "store"]]`, and may not load each other. `levels` gives the same order to the folders that a `match` names, by their names:

```toml
# ordy.toml
[[units]]
match = "shop/*"
levels = ["web", "domain", "store"]
open = true
```

```python
# shop/store/api.py
from shop.domain import prices
```

```text
BROKEN store/levels: shop/store/api.py can now load shop/domain/prices.py.
  shop/store/api.py:2 imports shop/domain/prices.py (at import, import statement)  (added by the change)
  declared: ordy.toml:2
```

## 10. One shape for every folder like these

A template says once what each folder of a match keeps. Its paths are read from each folder, so `.` is the folder in hand. A folder that is added later has the rules from its first commit.

```toml
# ordy.toml
[templates.part]
open = true

[[templates.part.forbid]]
id = "sends-no-request"
from = "."
to = "ext:requests"

[[units]]
match = "shop/*"
template = "part"
```

```python
# shop/domain/prices.py
import requests
```

```text
BROKEN domain/sends-no-request: shop/domain/prices.py can now load requests.
  shop/domain/prices.py:2 imports ext:requests (at import, import statement)  (added by the change)
  declared: ordy.toml:5
```

## 11. Rules beside the code

A folder that is a unit may hold an `ordy.toml` of its own, so that the people who own the code own its rules. It can speak only of imports into or out of that folder.

```toml
# ordy.toml
[[units]]
match = "shop/store"
open = true
```

```toml
# shop/store/ordy.toml
[[forbid]]
id = "knows-no-page"
from = "."
to = "../web"
```

```python
# shop/store/api.py
from shop.web import pages
```

```text
BROKEN store/knows-no-page: shop/store/api.py can now load shop/web/pages.py.
  shop/store/api.py:2 imports shop/web/pages.py (at import, import statement)  (added by the change)
  declared: shop/store/ordy.toml:2
```

## 12. The two rules that you did not write

With no configuration at all, `ordy check` holds two **default rules**.

`ordy/no-cycle-at-import` refuses two files that each load the other as they are imported:

```python
# shop/domain/prices.py
from shop.domain import orders
```

```text
BROKEN ordy/no-cycle-at-import: shop/domain/orders.py and shop/domain/prices.py now load each other at import.
  shop/domain/orders.py:1 imports shop/domain/prices.py (at import, import statement)
  shop/domain/prices.py:2 imports shop/domain/orders.py (at import, import statement)  (added by the change)
  fix: Move what both files need into a module that imports neither, or import it where it is used.
```

`ordy/no-missing-import` refuses an import of your own code that names nothing:

```python
# shop/domain/prices.py
import shop.domain.discounts
```

```text
BROKEN ordy/no-missing-import: shop/domain/prices.py imports shop.domain.discounts, which names nothing in the codebase.
  shop/domain/prices.py:2 imports missing:shop.domain.discounts (at import, import statement)  (added by the change)
```

A repository for which one of them is wrong turns it off, for every change, with one line at the top of `ordy.toml`:

```toml
# ordy.toml
decline = ["ordy/no-missing-import"]
```

```python
# shop/domain/prices.py
import shop.domain.discounts
```

```text
  ordy/no-cycle-at-import: 0 new, 0 owed, 0 paid
passed
```

That is a decision about the rule, for the people who own the repository. It is no answer to one finding, and neither is anything in the next section: a [coding agent](coding-agents.md) that meets a finding changes the import, or says that the rule looks wrong.

## 13. What a rule lets through

An `[[exceptions]]` says that one import is part of the design. The rule no longer sees it.

```toml
# ordy.toml
[[forbid]]
id = "web-names-no-store"
from = "shop/web"
to = "shop/store"
direct = true

[[exceptions]]
rule = "web-names-no-store"
from = "shop/web/pages.py"
to = "shop/store/api.py"
why = "The admin page shows the stored rows."
```

```python
# shop/web/pages.py
from shop.store import api
```

```text
  web-names-no-store: 0 new, 0 owed, 0 paid
    1 import masked by its exceptions
passed
```

An `[[accept]]` says that it is a debt, and whose. The rule still counts it.

```toml
# ordy.toml
[[forbid]]
id = "web-names-no-store"
from = "shop/web"
to = "shop/store"
direct = true

[[accept]]
rule = "web-names-no-store"
from = "shop/web/pages.py"
to = "shop/store/api.py"
why = "The page moves to the domain with the new prices."
owner = "web"
```

```python
# shop/web/pages.py
from shop.store import api
```

```text
  web-names-no-store: 0 new, 1 owed (1 accepted), 0 paid
passed
```

Neither can wait unused: one that matches nothing refuses the check, so each goes in with its import and out with it. What the code broke before the rule was written needs no `[[accept]]`: it is owed already (section 2).

## 14. Every key

At the top of the file, `format_version` is the version of the file's form, `1` where you leave it out ([the configuration's page](spec/documents.md#3-the-keys)), and the table `[impact]` holds what you tell `ordy impact` about your tests, such as which of them use a data file ([its page](spec/impact.md#7-the-policy)). `decline` turns default rules off (section 12), and `roots` lists the folders that Python imports from, where ordy does not find them by itself.

A `[[forbid]]` and an `[[acyclic]]`. The first four have no default: a forbid needs `id`, `from` and `to`, and an acyclic `id` and `members`.

| Key | What it says | If you leave it out |
|---|---|---|
| `id` | The rule's name, which every finding prints: lower-case letters, digits and `-`. | |
| `from` | The files that must not load the others. | |
| `to` | What they must not load: files, or packages by `ext:`. | |
| `members` | Of an `[[acyclic]]`: the files that must not load each other. | |
| `direct` | Of a `[[forbid]]`: `true`: only an import that a file of `from` writes itself counts. | `false`: a route through any number of files counts |
| `when` | `"at-import"`: what loads as the module is imported. `"loaded"`: that, and what a function loads when it runs. `"mentioned"`: both, and what is imported under `if TYPE_CHECKING:`. | `"loaded"`, or `"mentioned"` with `direct = true` |
| `mechanisms` | The ways of loading that count, from the list below. | every one |
| `avoiding` | The way that is allowed: a route through it does not count. | every route counts |
| `mode` | `"report"`: the rule prints what it finds and refuses nothing. | `"hold"`: it refuses |
| `possible` | `"hold"`: the rule refuses, too, a route that ordy finds only possible. A call that loads a module whose name ordy can't work out is not refused: the check counts it, under `not checked`. | `"report"`: it only prints that |
| `tests` | `true`: test files are judged too. | `false` |
| `universe` | The only files that the rule sees. A route through any other file does not count. | the source files, or every file with `tests = true` |
| `why`, `fix` | Your words on why the rule stands and what to do instead, printed with each finding. | nothing is printed |

The ways of loading that `mechanisms` takes:

| Label | How the one loads the other |
|---|---|
| `import statement` | An import that is written. |
| `parent package` | The `__init__.py` of each folder on the way to a module, which Python runs first. |
| `string` | A module's name in a string, as in `importlib.import_module("shop.store")`. Never sure: see `possible`. |
| `discovery` | A call that lists the modules of a package, such as `pkgutil.walk_packages`. Never sure. |
| `child program` | A program that the code starts, such as `python -m shop.web`. Never sure. |
| `declared` | A comment beside a call, `# ordy: loads(shop.store)`, that says what it loads. |
| `conftest`, `basedir` | What pytest loads for a test, and where it looks. |

A `[[units]]`. All but `match` can be left out. `mechanisms`, `when`, `why` and `fix` are tables here, with a value by kind of rule, as in `why = { reads = "…", layers = "…" }`: `when` takes `layers` and `levels` alone, `mechanisms` takes `reads` and `publishes` too, and `why` and `fix` take those four and `exhaustive`.

| Key | What it says | If you leave it out |
|---|---|---|
| `match` | The folders and modules that the table is about: a path, a glob or a list of them, a module without its `.py`. | |
| `name` | The name of each unit, with a `*` for each `*` of `match`. | the folder's own name, or what the `*`s stand for |
| `reads` | What the unit may import from outside itself. | nothing of the repository |
| `publishes` | What others may import of the unit. `{ path = "…", to = "…" }`: what the folders of `to` alone may. | nothing |
| `open` | `true`: `reads` and `publishes` are not judged. | `false` |
| `layers` | The parts inside the unit in their order, top first. An entry may be a table, `{ open = ["domain", "store"] }`, for parts side by side that may load each other. | no order |
| `levels` | The units of the match in their order, top first. An entry may be a table, `{ open = ["domain", "store"] }`, for units side by side that may load each other. | no order |
| `exhaustive` | `true`: every part of the unit must stand on a layer. `{ except = ["…"] }`: every part but these. | `false` |
| `template` | The template that the units take their other keys from. | none |
| `when`, `mechanisms`, `mode`, `possible`, `why`, `fix` | As in a `[[forbid]]`; `reads` and `publishes` look at the import statements alone, whatever `mechanisms` says. | As in a `[[forbid]]` |

A `[templates.<name>]` takes the keys of a `[[units]]` but `match`, `name`, `template` and `levels`, with `forbid` and `acyclic` for rules of its own (section 10). Its `when`, `mechanisms`, `why` and `fix` take no `levels` either. Its `exceptions = { reads = 1 }` is the most exceptions that each unit's rule of that kind may have, and `exceptions = 1` in one of its own rules that of the rule: none if you leave it out. An `[[exceptions]]` needs `rule`, `from`, `to` and `why`, and an `[[accept]]` those and `owner` (section 13).

An editor that reads JSON Schema checks the file as you type, with [its schema](../crates/formats/schemas/configuration.v1.json). For the exact meaning of a key, down to the last case, there is [the configuration's page](spec/documents.md#3-the-keys), and for everything that a `from` or a `to` can say [the selector's](spec/selector.md#8-the-written-form).
