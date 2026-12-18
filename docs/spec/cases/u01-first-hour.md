# U1: a legacy monolith's first hour, with no rule written

**For** a maintainer of a large, old codebase who installs the program and writes no rule. **They want** the first `check` to find something true, and never to turn the first day red for what the codebase already owes.

The program holds two rules with no configuration, the default rules of section 11 of [`rules.md`](../rules.md): one of cycles **at import** over import statements alone, and one of a **missing** import. Its first layer declares the two as the pages write any rule, each judged on a base and on a head and compared (section 7 there). Its second layer is the first minute itself: the program run on the head's tree, over a history that states its base and its remote's default branch, as [`check.md`](../check.md) states a check; and then the first configuration, which `ordy init` writes, as [`init.md`](../init.md) states a draft.

## Layer 1: the graph and its rule

The codebase is a shop of seven files and its package's `__init__.py`, which imports `cart`. Its base already holds a cycle of three files, `invoice`, `ledger` and `totals`: that cycle is owed. `ledger` loads `report` at import, and `report` loads `ledger` inside a function, later (2.6 of [`graph.md`](../graph.md)): up to `at-import` that route back is not followed, so `ledger` and `report` are no pair, on the base or on the head (3.8). Every module of the shop that imports another loads `shop/__init__.py` on the way, by a parent package (2.22), and so reaches `cart` through it; the rule names the import statement alone, so those edges are not followed, and `cart` is in no pair. The head adds two imports: `wallet` imports `vouchers`, which closes a second cycle beside the owed one, and `invoice` imports `totals` directly, a second route inside the owed cycle.

`ordy/no-cycle-at-import` is acyclic over the source files, at the grain of files, up to `at-import` and of the import statement alone (11.2 of [`rules.md`](../rules.md)): a breach is a pair of files each of which reaches the other (2.1), compared by its identity alone (7.4). So the second cycle is one new pair, which comes after the owed pairs in the order of their names, and the route inside the owed cycle makes no new pair: its pairs are owed, though one of their chains is shorter on the head. `ordy/no-missing-import` is a forbid with `direct = true` from the source files into `missing:` (11.3): no statement of the shop writes a missing import, on the base or on the head (2.27 of [`graph.md`](../graph.md)), so it is kept on both.

Each statement below is the second layer's text as [`graph.md`](../graph.md) reads it: written out, with the hop word that the order of 2.6 gives where it stands, and the edges read from it (2.21, 2.22).

```toml layer-1
[graphs.base]
files = ["shop/__init__.py", "shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
roots = ["."]
written = [
  { in = "shop/__init__.py", from = "shop", names = ["cart"] },
  { in = "shop/cart.py", from = "shop", names = ["invoice"] },
  { in = "shop/invoice.py", from = "shop", names = ["ledger"] },
  { in = "shop/ledger.py", from = "shop", names = ["report", "totals"] },
  { in = "shop/report.py", from = "shop", names = ["ledger"], stands = "later" },
  { in = "shop/totals.py", from = "shop", names = ["invoice"] },
  { in = "shop/vouchers.py", from = "shop", names = ["wallet"] },
]

[graphs.head]
files = ["shop/__init__.py", "shop/cart.py", "shop/invoice.py", "shop/ledger.py", "shop/report.py", "shop/totals.py", "shop/vouchers.py", "shop/wallet.py"]
roots = ["."]
written = [
  { in = "shop/__init__.py", from = "shop", names = ["cart"] },
  { in = "shop/cart.py", from = "shop", names = ["invoice"] },
  { in = "shop/invoice.py", from = "shop", names = ["ledger", "totals"] },
  { in = "shop/ledger.py", from = "shop", names = ["report", "totals"] },
  { in = "shop/report.py", from = "shop", names = ["ledger"], stands = "later" },
  { in = "shop/totals.py", from = "shop", names = ["invoice"] },
  { in = "shop/vouchers.py", from = "shop", names = ["wallet"] },
  { in = "shop/wallet.py", from = "shop", names = ["vouchers"] },
]

[[rules]]
id = "ordy/no-cycle-at-import"
form = "acyclic"
subject = { kind = "source" }
when = "at-import"
mechanisms = ["import statement"]

[[rules]]
id = "ordy/no-missing-import"
form = "forbid"
subject = { kind = "source" }
to = "missing:"
direct = true

# The base owes the three pairs of its one cycle.
[[judged]]
rule = "ordy/no-cycle-at-import"
on = "base"
verdict = "broken"
breaches = [
  { first = "shop/invoice.py", second = "shop/ledger.py", there = ["shop/invoice.py", "shop/ledger.py"], back = ["shop/ledger.py", "shop/totals.py", "shop/invoice.py"], certainty = "certain" },
  { first = "shop/invoice.py", second = "shop/totals.py", there = ["shop/invoice.py", "shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py"], certainty = "certain" },
  { first = "shop/ledger.py", second = "shop/totals.py", there = ["shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py", "shop/ledger.py"], certainty = "certain" },
]

# The second cycle is one new pair, last by name; the shorter route inside the owed cycle is owed.
[[judged]]
rule = "ordy/no-cycle-at-import"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { first = "shop/invoice.py", second = "shop/ledger.py", there = ["shop/invoice.py", "shop/ledger.py"], back = ["shop/ledger.py", "shop/totals.py", "shop/invoice.py"], certainty = "certain", state = "owed" },
  { first = "shop/invoice.py", second = "shop/totals.py", there = ["shop/invoice.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py"], certainty = "certain", state = "owed" },
  { first = "shop/ledger.py", second = "shop/totals.py", there = ["shop/ledger.py", "shop/totals.py"], back = ["shop/totals.py", "shop/invoice.py", "shop/ledger.py"], certainty = "certain", state = "owed" },
  { first = "shop/vouchers.py", second = "shop/wallet.py", there = ["shop/vouchers.py", "shop/wallet.py"], back = ["shop/wallet.py", "shop/vouchers.py"], certainty = "certain", state = "new" },
]

# No statement writes a missing import, on either side.
[[judged]]
rule = "ordy/no-missing-import"
on = "base"
verdict = "kept"
breaches = []

[[judged]]
rule = "ordy/no-missing-import"
on = "head"
against = "base"
verdict = "kept"
breaches = []
```

## Layer 2: the first minute

The head is the tree below as it stands, with no rule file and no `[tool.ordy]` table: `ledger.py` imports `report` at the top, and `report.py` imports `ledger` inside a function. Its history is a clone's: one commit, the base, whose files are the first layer's base and which `HEAD` names; the branch `main` of the remote `origin` names it too, and `refs/remotes/origin/HEAD` points at that branch, as `git clone` writes it. The change is the working tree's, recorded in no commit: `invoice.py` imports `totals` too, and `wallet.py`, empty on the base, imports `vouchers`.

So `ordy check`, given no base, takes the merge base of `HEAD` and `origin/main` (2.4 of [`check.md`](../check.md)), which is the commit itself, and holds the two default rules on the graph of the working tree and on the graph of that commit (section 3 there). Its one new breach is the second cycle, whose cause is the import that `wallet.py` adds (7.8 of [`rules.md`](../rules.md)), so the result exits `4` (5.1 of [`check.md`](../check.md)). `crates/hosts/ordy/tests/it/checked/first_hour.rs` runs each line over that history, and holds its exit, and the new and owed breaches of its line to the first layer's judgment of the head.

Then `ordy init` drafts the shop's units. It has one root package, so they are its seven modules (2.3 of [`init.md`](../init.md)), each closed with what its statements name today: `report` reads `ledger`, though it loads it later, and `shop/__init__.py`, in none of the units, is read by none, since no statement names it alone (3.2 there). It writes `ordy.toml` and exits `0`. Nothing else of the first minute changes: a check with that configuration judges the fourteen drafted rules, each kept, beside the two default ones, and refuses the same new cycle. The same file holds that check too.

```toml layer-2
waits_for = []

[tree]
"pyproject.toml" = '''
[project]
name = "shop"
version = "1.0.0"
'''
"shop/__init__.py" = "from shop import cart\n"
"shop/cart.py" = "from shop import invoice\n"
"shop/invoice.py" = "from shop import ledger, totals\n"
"shop/ledger.py" = "from shop import report, totals\n"
"shop/totals.py" = "from shop import invoice\n"
"shop/vouchers.py" = "from shop import wallet\n"
"shop/wallet.py" = "from shop import vouchers\n"
"shop/report.py" = "def monthly():\n    from shop import ledger\n    return ledger\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"pyproject.toml" = '''
[project]
name = "shop"
version = "1.0.0"
'''
"shop/__init__.py" = "from shop import cart\n"
"shop/cart.py" = "from shop import invoice\n"
"shop/invoice.py" = "from shop import ledger\n"
"shop/ledger.py" = "from shop import report, totals\n"
"shop/totals.py" = "from shop import invoice\n"
"shop/vouchers.py" = "from shop import wallet\n"
"shop/wallet.py" = ""
"shop/report.py" = "def monthly():\n    from shop import ledger\n    return ledger\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "One line, a result: the base `origin/main`, the remote's default branch, at the one commit; `ordy/no-cycle-at-import` broken, by one new breach, the pair `shop/vouchers.py` and `shop/wallet.py` with its cycle and the import that `wallet.py` adds as its cause, and three owed, the pairs of the cycle of `invoice`, `ledger` and `totals`; and `ordy/no-missing-import` kept, with no missing import left undecided."

[[commands]]
line = "ordy check --human"
words = ["check", "--human"]
exit = 4
answer = "The same answer rendered for a person: the base, the profile's lines, the new cycle of two files with the import that the change added marked, each rule's counts, and the word that the change is refused."

[[commands]]
line = "ordy init"
words = ["init"]
exit = 0
answer = "One line, a result: `ordy.toml` written, with the seven units `cart`, `invoice`, `ledger`, `report`, `totals`, `vouchers` and `wallet`, whose `reads` hold nine entries and whose `publishes` hold seven, every rule of them kept."
```
