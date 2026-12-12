# U2: a layered monorepo, said once

**For** the architect of a monorepo of contexts, each with its layers, and of one adapter per vendor. **They want** the structure said once: a domain that loads no HTTP client, a door to each vendor, vendors that are peers, and a context map in levels.

The door is this case's one claim that waits on a page: a door is two rules, a grant and a constraint that reaches the vendor only through the door, and [`rules.md`](../rules.md) section 9 does not promise doors, grants or a set that a route must avoid. Everything else is a forbid that the pages state.

## Layer 1: the graph and its rules

Two contexts, `billing` and `orders`, two vendors, `post` and `pay`, and the shop's HTTP client, `clients/http.py`. `billing`'s domain is `invoice.py` and `rates.py`. `rates.py` may load the client: a dotted name handed to a loader inside a function, when it runs, so the edge is possible, not certain, and loads later (2.6 of [`graph.md`](../graph.md)). `invoice.py` names the client for types only, a certain edge that never loads it.

- `billing/domain-loads-no-client` forbids the domain's files to reach the client, following the edges up to `loaded` (1.9 of [`rules.md`](../rules.md)), so that `rates.py`'s edge, which loads later, is followed, and `invoice.py`'s edge for types only is not. Its strict reading, on the possible graph, finds a breach for each of the two files, and its lenient reading, on the certain graph, finds none: the rule is possibly broken (5.2 of [`rules.md`](../rules.md)), and each breach is possible.
- `vendors-are-peers` forbids each vendor, a member at the grain of units, to reach the files of every other vendor, `siblings(self)` ([`selector.md`](../selector.md) 4.2). `pay` imports `post`: one breach, certain.
- `context-map/billing-loads-no-orders` says the context map's levels: `orders` stands above `billing`, so `orders` may load `billing`, and `billing` never loads `orders`. It is kept.

Sketches:

- **Sketch, [`graph.md`](../graph.md) 5:** how a file's text is read into its edges, each with its mechanism and certainty; here each is written out, with the hop word that the order of 2.6 gives where its statement stands.
- **Sketch, [`rules.md`](../rules.md) 9:** `ext:` in a rule, for the client as an external package, and a template's paths relative to its unit. Here the client is a file of the codebase, and each set is written out.
- **Sketch, [`rules.md`](../rules.md) 9:** `levels` as a key of a rule file that writes the context map once, and `reads` and `publishes`.
- **Sketch, [`rules.md`](../rules.md) 9:** the door from `billing` to `post`, `contexts/billing/infrastructure/mail.py`, as a grant to name `post`'s words and a constraint that every other file of `billing` reaches `post` only through it, `avoiding=` the door, which a reach and a dependents of a set may be given (3.21 of [`selector.md`](../selector.md)) and a forbid may not.

```toml layer-1
[graphs.tree]
files = [
  "clients/http.py",
  "contexts/billing/application/send.py",
  "contexts/billing/domain/invoice.py",
  "contexts/billing/domain/rates.py",
  "contexts/billing/infrastructure/mail.py",
  "contexts/orders/application/place.py",
  "contexts/orders/domain/order.py",
  "vendors/pay/api.py",
  "vendors/post/api.py",
]
certain = [
  ["contexts/billing/application/send.py", "contexts/billing/domain/invoice.py"],
  ["contexts/billing/application/send.py", "contexts/billing/infrastructure/mail.py"],
  ["contexts/billing/domain/invoice.py", "clients/http.py", "for types only"],
  ["contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py"],
  ["contexts/billing/infrastructure/mail.py", "vendors/post/api.py"],
  ["contexts/orders/application/place.py", "contexts/billing/application/send.py"],
  ["contexts/orders/application/place.py", "contexts/orders/domain/order.py"],
  ["vendors/pay/api.py", "vendors/post/api.py"],
]
possible = [
  ["contexts/billing/domain/rates.py", "clients/http.py", "later", "discovery"],
]

[graphs.tree.units]
billing = ["contexts/billing/application/send.py", "contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py", "contexts/billing/infrastructure/mail.py"]
orders = ["contexts/orders/application/place.py", "contexts/orders/domain/order.py"]
pay = ["vendors/pay/api.py"]
post = ["vendors/post/api.py"]

[[rules]]
id = "billing/domain-loads-no-client"
form = "forbid"
subject = ["contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py"]
grain = "files"
to = ["clients/http.py"]
when = "loaded"

[[rules]]
id = "vendors-are-peers"
form = "forbid"
subject = { union = [{ unit = "pay" }, { unit = "post" }] }
grain = "units"
to = "siblings(self)"

[[rules]]
id = "context-map/billing-loads-no-orders"
form = "forbid"
subject = { unit = "billing" }
grain = "units"
to = { unit = "orders" }

[[judged]]
rule = "billing/domain-loads-no-client"
on = "tree"
verdict = "possibly broken"
breaches = [
  { member = "contexts/billing/domain/invoice.py", reached = "clients/http.py", chain = ["contexts/billing/domain/invoice.py", "contexts/billing/domain/rates.py", "clients/http.py"], certainty = "possible" },
  { member = "contexts/billing/domain/rates.py", reached = "clients/http.py", chain = ["contexts/billing/domain/rates.py", "clients/http.py"], certainty = "possible" },
]

[[judged]]
rule = "vendors-are-peers"
on = "tree"
verdict = "broken"
breaches = [
  { member = "pay", reached = "vendors/post/api.py", chain = ["vendors/pay/api.py", "vendors/post/api.py"], certainty = "certain" },
]

[[judged]]
rule = "context-map/billing-loads-no-orders"
on = "tree"
verdict = "kept"
breaches = []
```

## Layer 2: the structure said once, and asked

The rule file and the answers below are sketches:

- **Sketch, [`rules.md`](../rules.md) 9:** the rule file's keys and their spelling.
- **Sketch, [`output.md`](../output.md) 6.1:** each answer below, and each command below but `ordy why`, which section 1 of [`questions.md`](../questions.md) states; no other leaf of the output page's tree is a command below.

```toml layer-2
waits_for = ["output.md 6.1", "rules.md 9", "graph.md 5"]

[tree]
"ordy.toml" = '''
[templates.context]
layers = ["api", "application", "infrastructure", "domain"]
publishes = ["application", "domain"]

[[templates.context.forbid]]
id = "domain-loads-no-client"
from = "domain"
to = "//clients/http.py"
when = "loaded"
why = "A domain states its rules in its own words."
fix = "Ask through a port in application/, or move the call to infrastructure/."

[[units]]
match = "contexts/*"
template = "context"
levels = [["orders"], ["billing"]]

[[units]]
match = "vendors/*"
open = true

[[forbid]]
id = "vendors-are-peers"
from = "unit:vendors/*"
to = "siblings(self)"
'''
"contexts/billing/ordy.toml" = '''
[[doors]]
foreign = "//vendors/post"
at = "infrastructure/mail.py"
'''
"contexts/billing/domain/invoice.py" = "from typing import TYPE_CHECKING\n\nfrom contexts.billing.domain import rates\n\nif TYPE_CHECKING:\n    from clients import http\n"
"contexts/billing/domain/rates.py" = "import importlib\n\n\ndef client():\n    return importlib.import_module(CLIENT)\n"
"vendors/pay/api.py" = "from vendors.post import api\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "Sketch: a result whose findings hold the new breach of `vendors-are-peers`, with `billing/domain-loads-no-client` possibly broken, by two possible breaches."

[[commands]]
line = "ordy why contexts/billing/domain/invoice.py --to clients/http.py"
words = ["why", "contexts/billing/domain/invoice.py", "--to", "clients/http.py"]
exit = 0
answer = "Sketch: the chain that `why` follows, up to a point that no page states for it: up to `loaded`, `invoice.py`, `rates.py`, `clients/http.py`, its last edge possible and loading later; up to `mentioned`, `invoice.py`, `clients/http.py`, by the import for types only."

[[commands]]
line = "ordy scope contexts/billing/domain/invoice.py"
words = ["scope", "contexts/billing/domain/invoice.py"]
exit = 0
answer = "Sketch: the rules that govern the file, what it may name, and the door through which `billing` reaches `post`."

[[commands]]
line = "ordy explain billing/domain-loads-no-client"
words = ["explain", "billing/domain-loads-no-client"]
exit = 0
answer = "Sketch: the rule, its why and its fix."
```
