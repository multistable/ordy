# U11: two agents in parallel

**For** two agents that work at once on one codebase, and for whoever merges their changes. **They want** to know where the two changes meet: the files that both may affect.

The question is the overlap of the dependents of what each change touches, asked of the tree with both changes applied: an intersection of two sets of dependents (2.2 and 3.1 of [`selector.md`](../selector.md)).

## Layer 1: the overlap, before and with both changes

Agent A touches `shop/cart.py` and `kernel/money.py`. Agent B touches `shop/ledger.py`, and adds its import of `kernel/money.py`. On the tree before either change the overlap is empty; with both applied, `ledger` depends on `money`, which A touched, so the overlap is `shop/ledger.py` and the test that reaches it, and of the overlap the test files, `kind:test` (1.6 of [`selector.md`](../selector.md)), are that test alone.

- **Sketch, [`selector.md`](../selector.md) 5:** `changed:` given two change sets, one for each agent, and a graph with both changes applied, made from the tree. Here what each touches is written out, and so is the graph.

```toml layer-1
[graphs.tree]
files = ["kernel/money.py", "shop/cart.py", "shop/ledger.py", "tests/test_cart.py", "tests/test_ledger.py"]
tests = ["tests/test_cart.py", "tests/test_ledger.py"]
certain = [
  ["shop/cart.py", "kernel/money.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]

[graphs.both]
files = ["kernel/money.py", "shop/cart.py", "shop/ledger.py", "tests/test_cart.py", "tests/test_ledger.py"]
tests = ["tests/test_cart.py", "tests/test_ledger.py"]
certain = [
  ["shop/cart.py", "kernel/money.py"],
  ["shop/ledger.py", "kernel/money.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]

[[selected]]
on = "tree"
selector = "dependents(//shop/cart.py union //kernel/money.py) intersect dependents(//shop/ledger.py)"
files = []

[[selected]]
on = "both"
selector = "dependents(//shop/cart.py union //kernel/money.py) intersect dependents(//shop/ledger.py)"
files = ["shop/ledger.py", "tests/test_ledger.py"]

# The tests that both changes owe: the test files of the overlap.
[[selected]]
on = "both"
selector = "dependents(//shop/cart.py union //kernel/money.py) intersect dependents(//shop/ledger.py) intersect kind:test"
files = ["tests/test_ledger.py"]
```

## Layer 2: the overlap, asked

The answers are sketches:

- **Sketch, [`selector.md`](../selector.md) 5:** each command below and its answer, since this version reads no `changed:` (8.24 there) and applies no two changes at once.

```toml layer-2
waits_for = ["selector.md 5"]

[tree]
"shop/ledger.py" = "from kernel import money\n"

[[commands]]
line = "ordy query 'dependents(changed:agent-a) intersect dependents(changed:agent-b)'"
words = ["query", "dependents(changed:agent-a) intersect dependents(changed:agent-b)"]
exit = 0
answer = "Sketch: the overlap, `shop/ledger.py` and `tests/test_ledger.py`, on the tree with both changes applied."
```
