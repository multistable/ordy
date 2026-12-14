# U6: an agent's plan, edit and stop

**For** a coding agent that plans a change before it writes it, and for the harness that asks at each edit. **They want** to check a plan whose imports, and sometimes whose files, do not exist yet, and an answer at the edit in the harness's own form.

This case's central claim waits on a page: `--add`, which makes a head from the tree with an import, and its target's file, assumed into being, is no part of a page; [`graph.md`](../graph.md) section 5 does not promise how a graph is built. Its first layer holds each plan's head written out, compared with the tree as the pages state.

## Layer 1: the plan as a head

A plan is checked by assuming an import into being: the head is the tree with that import added, and with its target added too where the file does not exist yet. Two plans of one agent, on one tree, each compared with the tree as its base under `domain-loads-no-web`:

- the first adds `shop/domain/discounts.py`, which does not exist yet, imported by `shop/domain/checkout.py`. The new file is in the domain's unit. The rule is kept, with no breach. The plan also writes a rule for its new file, `discounts-load-no-web`: the rules are the head's (7.1 of [`rules.md`](../rules.md)), and on the tree, its base, that rule's path matches nothing and so does the rule, which raises nothing, since what matches nothing is read on the head alone (7.5). It is kept, with no breach and no finding;
- the second has `shop/domain/prices.py` import `shop/web/session.py`. The domain then reaches the web, by one new breach whose chain is that one edge, the shortest of the domain's files to it. This head does not hold the first plan's file, and the first layer judges that plan's rule on it too: the rule has no member and no breach, is kept (1.28), and its declaration has two findings, its path and the rule itself, each of which matches nothing (1.23, 1.24 and 1.26). Compared with the first plan's head, which holds the file, the findings are the same: what a base holds silences none (7.5).

Sketches:

- **Sketch, [`graph.md`](../graph.md) 5:** `--add`, which makes such a head from the tree, the target's file included, and which graph a command asks; here each head is written out, and so is the rule that the first plan writes, which the second layer's rule file does not hold.
- **Sketch, [`rules.md`](../rules.md) 9:** that a file under `shop/domain/` is in the unit `domain`, by how a rule file declares a unit; here each unit's files are written out.

```toml layer-1
[graphs.tree]
files = ["shop/domain/checkout.py", "shop/domain/prices.py", "shop/web/session.py", "shop/web/views.py"]
certain = [
  ["shop/domain/checkout.py", "shop/domain/prices.py"],
  ["shop/web/views.py", "shop/domain/checkout.py"],
  ["shop/web/views.py", "shop/web/session.py"],
]
units = { domain = ["shop/domain/checkout.py", "shop/domain/prices.py"], web = ["shop/web/session.py", "shop/web/views.py"] }

[graphs.first-plan]
files = ["shop/domain/checkout.py", "shop/domain/discounts.py", "shop/domain/prices.py", "shop/web/session.py", "shop/web/views.py"]
certain = [
  ["shop/domain/checkout.py", "shop/domain/discounts.py"],
  ["shop/domain/checkout.py", "shop/domain/prices.py"],
  ["shop/web/views.py", "shop/domain/checkout.py"],
  ["shop/web/views.py", "shop/web/session.py"],
]
units = { domain = ["shop/domain/checkout.py", "shop/domain/discounts.py", "shop/domain/prices.py"], web = ["shop/web/session.py", "shop/web/views.py"] }

[graphs.second-plan]
files = ["shop/domain/checkout.py", "shop/domain/prices.py", "shop/web/session.py", "shop/web/views.py"]
certain = [
  ["shop/domain/checkout.py", "shop/domain/prices.py"],
  ["shop/domain/prices.py", "shop/web/session.py"],
  ["shop/web/views.py", "shop/domain/checkout.py"],
  ["shop/web/views.py", "shop/web/session.py"],
]
units = { domain = ["shop/domain/checkout.py", "shop/domain/prices.py"], web = ["shop/web/session.py", "shop/web/views.py"] }

[[rules]]
id = "domain-loads-no-web"
form = "forbid"
subject = { unit = "domain" }
to = { unit = "web" }

[[rules]]
id = "discounts-load-no-web"
form = "forbid"
subject = ["shop/domain/discounts.py"]
to = { unit = "web" }

[[judged]]
rule = "domain-loads-no-web"
on = "first-plan"
against = "tree"
verdict = "kept"
breaches = []

[[judged]]
rule = "domain-loads-no-web"
on = "second-plan"
against = "tree"
verdict = "broken"
breaches = [
  { member = "domain", reached = "shop/web/session.py", chain = ["shop/domain/prices.py", "shop/web/session.py"], certainty = "certain", state = "new" },
]

# The plan's own rule on the plan's head: its file is there, and what the tree lacks raises nothing.
[[judged]]
rule = "discounts-load-no-web"
on = "first-plan"
against = "tree"
verdict = "kept"
breaches = []

# The same rule on a head that does not hold the file: no member, no breach, and its path and the rule match nothing.
[[judged]]
rule = "discounts-load-no-web"
on = "second-plan"
against = "tree"
verdict = "kept"
breaches = []
matches_nothing = { paths = ["shop/domain/discounts.py"], rule = true }

# The same rule and head, compared with the first plan's head, which holds the file: the findings are the head's alone.
[[judged]]
rule = "discounts-load-no-web"
on = "second-plan"
against = "first-plan"
verdict = "kept"
breaches = []
matches_nothing = { paths = ["shop/domain/discounts.py"], rule = true }
```

## Layer 2: the plan, the edit, the stop

The hook's line is one call that reads the harness's event on standard input. The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since no leaf of the output page's tree is a command below.
- **Sketch, [`rules.md`](../rules.md) 9:** what a run that judges rules does with a finding of the declarations. A check whose head does not hold the first plan's file, with that plan's rule in its rule file, fails for the rule's two findings, whatever the verdicts of the rules, and every rule is judged all the same. The rules page states what the findings are (1.23 to 1.29 of [`rules.md`](../rules.md)), and is silent on the run, which waits for the command that judges rules. The rule file below does not hold that rule, and no command below shows such a run.

```toml layer-2
waits_for = ["output.md 6.1", "rules.md 9", "graph.md 5"]

[tree]
"ordy.toml" = '''
[[forbid]]
id = "domain-loads-no-web"
from = "shop/domain"
to = "shop/web"
'''
"shop/domain/checkout.py" = "from shop.domain import prices\n"
"shop/web/views.py" = "from shop.domain import checkout\nfrom shop.web import session\n"

[[commands]]
line = "ordy check --add shop/domain/checkout.py shop/domain/discounts.py"
words = ["check", "--add", "shop/domain/checkout.py", "shop/domain/discounts.py"]
exit = 0
answer = "Sketch: the plan holds: no new breach, with the file that does not exist yet assumed into being."

[[commands]]
line = "ordy check --add shop/domain/prices.py shop/web/session.py"
words = ["check", "--add", "shop/domain/prices.py", "shop/web/session.py"]
exit = 4
answer = "Sketch: a result whose findings hold the one new breach of `domain-loads-no-web`, the assumed import its chain."

[[commands]]
line = "ordy hook edit"
words = ["hook", "edit"]
exit = 0
answer = "Sketch: the harness's own decision for the edit that writes the second plan's import, with the finding as its reason."
```
