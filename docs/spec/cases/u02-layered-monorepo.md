# U2: a layered monorepo, said once

**For** the architect of a monorepo of contexts, each with its layers, and of one adapter per vendor. **They want** the structure said once: a domain that loads no HTTP client, a door to each vendor, vendors that are peers, and a context map in levels.

The door is this case's one claim that waits on a page: a door is two rules, a grant and a constraint that reaches the vendor only through the door, and [`rules.md`](../rules.md) section 9 does not promise doors. Everything else is a rule that the pages state.

## Layer 1: the graph and its rules

Two contexts, `billing` and `orders`, two vendors, `post` and `pay`, and the shop's HTTP client, `clients/http.py`. `billing`'s domain is `invoice.py` and `rates.py`. `rates.py` may load the client: a dotted name handed to a loader inside a function, when it runs, so the edge is possible, not certain, and loads later (2.6 of [`graph.md`](../graph.md)). `invoice.py` names the client for types only, a certain edge that never loads it.

- `billing/domain-loads-no-client` forbids the domain's files to reach the client, following the edges up to `loaded` (1.9 of [`rules.md`](../rules.md)), so that `rates.py`'s edge, which loads later, is followed, and `invoice.py`'s edge for types only is not. Its strict reading, on the possible graph, finds a breach for each of the two files, and its lenient reading, on the certain graph, finds none: the rule is possibly broken (5.2 of [`rules.md`](../rules.md)), and each breach is possible.
- `vendors-are-peers` forbids each vendor, a member at the grain of units, to reach the files of every other vendor, `siblings(self)` ([`selector.md`](../selector.md) 4.2). `pay` imports `post`: one breach, certain.
- `context-map/billing-loads-no-orders` says the context map's levels: `orders` stands above `billing`, so `orders` may load `billing`, and `billing` never loads `orders`. It is kept.

Here each edge is written out, with the hop word that the order of 2.6 gives where its statement stands, and each set by its files; the second layer writes the code, which the program reads, and says the sets once, with a template, `levels`, `reads` and `publishes` (sections 13 to 15 of [`rules.md`](../rules.md)).

- **Sketch, [`rules.md`](../rules.md) 9:** the door from `billing` to `post`, `contexts/billing/infrastructure/mail.py`, as a grant to name `post`'s words and a constraint that every other file of `billing` reaches `post` only through it, avoiding the door (1.32 of [`rules.md`](../rules.md)).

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
to = ["clients/http.py"]
when = "loaded"

[[rules]]
id = "vendors-are-peers"
form = "forbid"
subject = { union = [{ unit = "pay" }, { unit = "post" }] }
to = "siblings(self)"

[[rules]]
id = "context-map/billing-loads-no-orders"
form = "forbid"
subject = { unit = "billing" }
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

## Layer 2: the structure said once, and checked

The root `ordy.toml` says the structure once: a template, `context`, gives each context its layers, top first, reads its siblings (`..`), publishes its `application` and `domain`, and gives it the rule `domain-loads-no-client`, read from the context, so that `billing`'s is `billing/domain-loads-no-client` (section 14 of [`rules.md`](../rules.md)); the match of `contexts/*` applies it and puts the contexts on its levels, `orders` above `billing`, so that `billing/levels` says the context map (13.7 there); the vendors are open units; and `vendors-are-peers` forbids each vendor, a member at the grain of units of `units(vendors)`, to reach `siblings(self)`. What `billing` alone may name stands beside its code, in its local file `contexts/billing/ordy.toml`: it reads the client and the vendor `post` (section 15 there). The door stays the first layer's sketch, which the second layer waits for: here `billing` reads `post` whole, and every other line of the case is answered. `rates.py` hands the client's dotted name to `importlib.import_module` inside a function, a possible edge that loads later (2.85 of [`graph.md`](../graph.md)). The history holds nothing; the working tree adds every file, so that every breach of the head is new. The first layer's `context-map/billing-loads-no-orders` is the template's `billing/levels`; its other two rules keep their ids.

```toml layer-2
waits_for = ["rules.md 9"]

[tree]
"ordy.toml" = '''
[templates.context]
layers = ["application", "infrastructure", "domain"]
reads = [".."]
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
from = "units(vendors)"
to = "siblings(self)"
'''
"contexts/billing/ordy.toml" = '''
reads = ["//clients", "//vendors/post"]
'''
"clients/http.py" = "x = 1\n"
"contexts/billing/application/send.py" = "from contexts.billing.domain import invoice\nfrom contexts.billing.infrastructure import mail\n"
"contexts/billing/domain/invoice.py" = "from typing import TYPE_CHECKING\n\nfrom contexts.billing.domain import rates\n\nif TYPE_CHECKING:\n    from clients import http\n"
"contexts/billing/domain/rates.py" = "import importlib\n\n\ndef client():\n    return importlib.import_module(\"clients.http\")\n"
"contexts/billing/infrastructure/mail.py" = "from vendors.post import api\n"
"contexts/orders/application/place.py" = "from contexts.billing.application import send\nfrom contexts.orders.domain import order\n"
"contexts/orders/domain/order.py" = "x = 1\n"
"vendors/pay/api.py" = "from vendors.post import api\n"
"vendors/post/api.py" = "x = 1\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"README.md" = "A shop.\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "One line, a result: the configuration `ordy.toml` and the local file `contexts/billing/ordy.toml`, of the unit `billing`, with two grants; `vendors-are-peers` broken by `pay`, chain `vendors/pay/api.py`, `vendors/post/api.py`; `billing/domain-loads-no-client` possibly broken by `invoice.py` and `rates.py`, each by its possible edge to `clients/http.py`; `billing/levels` and every other rule kept; every breach new, and the change refused."

[[commands]]
line = "ordy describe check"
words = ["describe", "check"]
exit = 0
answer = "The leaf `check`, which holds the default rules and the rules that the repository declares."

[[commands]]
line = "ordy why contexts/billing/domain/invoice.py --to clients/http.py"
words = ["why", "contexts/billing/domain/invoice.py", "--to", "clients/http.py"]
exit = 0
answer = "The chain that `why` follows: `invoice.py`, `rates.py`, `clients/http.py`, its last edge possible and loading later."
```
