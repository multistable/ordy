# U10: which hub widens selections most

**For** a maintainer who sees most changes owe most of the tests. **They want** to know which hub widens selections most, and what cutting one import into it would save.

The first half stands outside the core: which hub widens selections most is a ranking of the records of past runs, a query over those records and no selector of one graph, and no page states it. The second half is the what-if, a comparison of two graphs: the tree, and the tree with one import cut. Its first layer is that comparison alone.

## Layer 1: the selection, with an import and without it

`kernel/util.py` is the hub: `shop/cart.py` and `shop/ledger.py` import it, and `shop/views.py` imports `cart`. The dependents of the hub intersected with the test files, `kind:test`, name every test that reaches it (3.4 of [`graph.md`](../graph.md), 1.6 and 2.2 of [`selector.md`](../selector.md)): on the tree, all three. With `shop/cart.py`'s import of the hub cut, they name `tests/test_ledger.py` alone.

- **Sketch, [`graph.md`](../graph.md) 5:** `--cut`, which makes the second graph from the tree; here it is written out.
- **Sketch, [`rules.md`](../rules.md) 9:** the ranking of hubs by how much each widened the selections of past runs, read from their records.

```toml layer-1
[graphs.tree]
files = ["kernel/util.py", "shop/cart.py", "shop/ledger.py", "shop/views.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]
tests = ["tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]
kinds = "read"
certain = [
  ["shop/cart.py", "kernel/util.py"],
  ["shop/ledger.py", "kernel/util.py"],
  ["shop/views.py", "shop/cart.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
  ["tests/test_views.py", "shop/views.py"],
]

[graphs.cut]
files = ["kernel/util.py", "shop/cart.py", "shop/ledger.py", "shop/views.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]
tests = ["tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]
kinds = "read"
certain = [
  ["shop/ledger.py", "kernel/util.py"],
  ["shop/views.py", "shop/cart.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
  ["tests/test_views.py", "shop/views.py"],
]

[[selected]]
on = "tree"
selector = "dependents(//kernel/util.py) intersect kind:test"
files = ["tests/test_cart.py", "tests/test_ledger.py", "tests/test_views.py"]

[[selected]]
on = "cut"
selector = "dependents(//kernel/util.py) intersect kind:test"
files = ["tests/test_ledger.py"]
```

## Layer 2: the what-if

The answers are sketches:

- **Sketch, [`graph.md`](../graph.md) 5:** the answers below, since `query` takes no `--cut`; `dependents` and its `--only` are stated (section 1 of [`questions.md`](../questions.md)), and its answer waits for the line with the import cut.
- **Sketch, [`selector.md`](../selector.md) 5:** which command reads a selector as `query` does; the first layer writes each set in the pages' words.

```toml layer-2
waits_for = ["graph.md 5", "rules.md 9", "selector.md 5"]

[tree]
"shop/cart.py" = "from kernel import util\n"
"shop/ledger.py" = "from kernel import util\n"

[[commands]]
line = "ordy dependents kernel/util.py --only kind:test"
words = ["dependents", "kernel/util.py", "--only", "kind:test"]
exit = 0
answer = "Sketch: the three tests that reach the hub."

[[commands]]
line = "ordy query 'dependents(kernel/util.py) intersect kind:test' --cut shop/cart.py kernel/util.py"
words = ["query", "dependents(kernel/util.py) intersect kind:test", "--cut", "shop/cart.py", "kernel/util.py"]
exit = 0
answer = "Sketch: one test, `tests/test_ledger.py`, with the import cut."
```
