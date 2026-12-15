# U8: bounds for each member, on both sides

**For** a team whose structural rules are hand-written tests today: "each router is mounted by exactly one host", "each router has two tests", "nothing is unused". **They want** each said as a declaration, and to know plainly what a declaration still cannot say.

## Layer 1: bounds with both sides, a lower limit, and a bound of zero

`one-host-per-router` is a bound for each router, a member at the grain of files, whose count is the hosts among the router's importers, the files whose import statements name it (3.10 of [`selector.md`](../selector.md)), with both sides: at least one, at most one. A bound with both sides is two rules, one for each side, each with its own breaches, verdict and sign, and the id of each is the bound's with its side (1.8 of [`rules.md`](../rules.md)). Here `orders` is mounted by both hosts, which breaks the upper side, and `users` by none, which breaks the lower side; `billing` keeps both.

`two-tests-per-router` is a lower side alone: each router is reached by at least two tests, `kind:test` among its dependents. It counts tests, so it says that it judges the tests too: a rule that says nothing of them judges the source files alone (1.11 of [`rules.md`](../rules.md)), and in it `kind:test` would name no file (1.7 of [`selector.md`](../selector.md)). `orders` has two; `billing` has one, so its count is one and it lacks one; `users` has none, and lacks two (3.1).

`nothing-unused` is a bound with no subject, at most zero, on the source files that neither host nor any test reaches, and it too judges the tests: `users`' router and the legacy module it loads.

Each rule's sign follows from where it reads the graph (4.5 and 4.6): the upper side of `one-host-per-router` reads it at a positive place alone, so it holds on smaller graphs, and the unit graph, which here is the graph itself since no unit is declared, shows a breach of it, which proves nothing (6.2). Each lower side reads the graph at a negative place alone, and so does `nothing-unused`, whose reach stands in the second part of a difference (4.4): each holds on larger graphs, and is judged on the graph alone (6.3).

Two rules more show the other answers of a sign and of the unit graph. `kernel-loads-no-router` forbids the kernel to reach any router, and is kept: it holds on smaller graphs, and the strict reading of the unit graph finds no breach, so the unit graph keeps it (6.1). `web-beyond-worker` bounds, at two, the files that the web host loads and the worker does not: its count reads the graph at a positive place and at a negative one, so neither sign is known (4.5), and it is judged on the graph alone (6.3). It is kept: the web host's own file and `billing`'s router.

What a declaration cannot say: "each adapter loads its own port" pairs the members of two sets one by one, and a rule has one member in hand, `self`, while a selector holds no other name and no loop (1.4 and 4.1 of [`selector.md`](../selector.md)).

Sketches:

- **Sketch, [`selector.md`](../selector.md) 5:** how a bound counts a set of units, as `units(importers(self))` intersected with the hosts' units is. Here the count is the hosts' files among `importers(self)`, which is the same number on this graph. And what `tag:router` and `tag:entrypoint` name; here each set is written out.
- **Sketch, [`rules.md`](../rules.md) 9:** `each`, `min` and `max` as a rule file's keys, how the id of each side is spelled, and how a rule says that it judges the tests too.

```toml layer-1
[graphs.tree]
files = [
  "contexts/billing/api/router.py",
  "contexts/orders/api/router.py",
  "contexts/users/api/router.py",
  "contexts/users/legacy.py",
  "hosts/web/main.py",
  "hosts/worker/main.py",
  "kernel/app.py",
  "tests/test_billing.py",
  "tests/test_orders.py",
  "tests/test_orders_api.py",
]
tests = ["tests/test_billing.py", "tests/test_orders.py", "tests/test_orders_api.py"]
kinds = "read"
certain = [
  ["contexts/billing/api/router.py", "kernel/app.py"],
  ["contexts/orders/api/router.py", "kernel/app.py"],
  ["contexts/users/api/router.py", "contexts/users/legacy.py"],
  ["hosts/web/main.py", "contexts/billing/api/router.py"],
  ["hosts/web/main.py", "contexts/orders/api/router.py"],
  ["hosts/worker/main.py", "contexts/orders/api/router.py"],
  ["tests/test_billing.py", "contexts/billing/api/router.py"],
  ["tests/test_orders.py", "contexts/orders/api/router.py"],
  ["tests/test_orders_api.py", "contexts/orders/api/router.py"],
]

[[rules]]
id = "one-host-per-router"
form = "bound"
subject = "//contexts/*/api/router.py"
count = "importers(self) intersect //hosts"
at_least = 1
at_most = 1

[[rules]]
id = "two-tests-per-router"
form = "bound"
subject = "//contexts/*/api/router.py"
count = "dependents(self) intersect kind:test"
at_least = 2
tests = true

[[rules]]
id = "nothing-unused"
form = "bound"
count = "kind:source except reach(//hosts union kind:test)"
at_most = 0
tests = true

[[rules]]
id = "kernel-loads-no-router"
form = "forbid"
subject = ["kernel/app.py"]
to = "//contexts/*/api/router.py"

[[rules]]
id = "web-beyond-worker"
form = "bound"
count = "reach(//hosts/web) except reach(//hosts/worker)"
at_most = 2

[[judged]]
rule = "kernel-loads-no-router"
on = "tree"
verdict = "kept"
holds = "smaller"
on_units = "kept"
breaches = []

[[judged]]
rule = "web-beyond-worker"
side = "upper"
on = "tree"
verdict = "kept"
holds = "unknown"
on_units = "files alone"
breaches = []

[[judged]]
rule = "one-host-per-router"
side = "lower"
on = "tree"
verdict = "broken"
holds = "larger"
on_units = "files alone"
breaches = [
  { member = "contexts/users/api/router.py", count = 0, lacks = 1, certainty = "certain" },
]

[[judged]]
rule = "one-host-per-router"
side = "upper"
on = "tree"
verdict = "broken"
holds = "smaller"
on_units = "not shown"
breaches = [
  { member = "contexts/orders/api/router.py", count = 2, counted = ["hosts/web/main.py", "hosts/worker/main.py"], certainty = "certain" },
]

[[judged]]
rule = "two-tests-per-router"
side = "lower"
on = "tree"
verdict = "broken"
holds = "larger"
on_units = "files alone"
breaches = [
  { member = "contexts/billing/api/router.py", count = 1, lacks = 1, certainty = "certain" },
  { member = "contexts/users/api/router.py", count = 0, lacks = 2, certainty = "certain" },
]

[[judged]]
rule = "nothing-unused"
side = "upper"
on = "tree"
verdict = "broken"
holds = "larger"
on_units = "files alone"
breaches = [
  { count = 2, counted = ["contexts/users/api/router.py", "contexts/users/legacy.py"], certainty = "certain" },
]
```

## Layer 2: the declarations, checked

The rule file and the answers below are sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the rule file's keys and their spelling.
- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since no leaf of the output page's tree is a command below.

```toml layer-2
waits_for = ["output.md 6.1", "rules.md 9", "selector.md 5"]

[tree]
"ordy.toml" = '''
[[bound]]
id = "one-host-per-router"
each = "tag:router"
count = "unit:hosts/* intersect units(importers(self))"
min = 1
max = 1

[[bound]]
id = "two-tests-per-router"
each = "tag:router"
count = "dependents(self) intersect kind:test"
min = 2
tests = true

[[bound]]
id = "nothing-unused"
count = "kind:source except reach(tag:entrypoint union kind:test)"
max = 0
tests = true

[[tags]]
name = "router"
match = "contexts/*/api/router.py"

[[tags]]
name = "entrypoint"
match = "hosts/*/main.py"
'''
"hosts/web/main.py" = "from contexts.billing.api import router as billing\nfrom contexts.orders.api import router as orders\n"
"hosts/worker/main.py" = "from contexts.orders.api import router\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "Sketch: `orders` mounted twice, on the upper side of `one-host-per-router`; `users` mounted by no host, on its lower side; two routers short of tests; and two files unused."

[[commands]]
line = "ordy explain one-host-per-router"
words = ["explain", "one-host-per-router"]
exit = 0
answer = "Sketch: the bound, its two sides as two rules with two ids, and the sign of each."
```
