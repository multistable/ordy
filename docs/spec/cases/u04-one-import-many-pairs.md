# U4: one import connects many pairs

**For** the author of a pull request whose one added import lets a whole unit reach another, and for the reviewer who reads its result. **They want** to see the import they added, and how many breaches it caused, before the pairs it connected.

Its first layer holds every breach, each with its chain, its state and its **cause**, the hops of its chain that the base does not hold (7.8 of [`rules.md`](../rules.md)), so that the new breaches group by the import that caused them; and what a later change that takes the import out again pays (7.6 of [`rules.md`](../rules.md)). How a cause and its group are shown waits on the output pages.

## Layer 1: the graph and its rule

The folder `web` has five pages, the unit `pages`, and a hub, which every page imports; the unit `store` has four files, reached from `store/db.py`. The head adds two imports: `web/hub.py` imports `store/db.py`, and `web/page1.py` imports `store/cache.py`. So each of the six files of `web` now reaches each of the four of `store`: 24 pairs, each a new breach of `web-loads-no-store`, whose subject, the folder `web`, names files, so that it is judged file by file (1.3 and 2.1 of [`rules.md`](../rules.md)), each proved by its chain (3.6 of [`graph.md`](../graph.md)). The base holds none.

The cause of each is the hops of its chain that the base does not hold, on the reading that found it (7.8 of [`rules.md`](../rules.md)): the chain of `web/page1.py` to `store/cache.py` is the one added import `web/page1.py` to `store/cache.py`, which is its cause, and each of the 23 other chains passes `web/hub.py` to `store/db.py`, the one hop of it that the base lacks, which is its cause. Grouped by the first hop of their causes, the new breaches number 23 and 1, and the two add up to the 24 breaches.

- **Sketch, [`rules.md`](../rules.md) 9:** how a cause and its group are shown: a finding that leads with the first hop of its cause and the count of its group.

A second rule, `pages-load-no-store`, judges the pages alone at the grain of units: its subject is the unit `pages`, a set of units, so its one member, `pages`, holds the five pages and not the hub (1.3 of [`rules.md`](../rules.md)), and its chain to `store/db.py` starts at a page, never at the hub. It is broken by four new breaches, one for each file of `store`, each proved by the shortest chain from a page, of the routes of one length the one whose path comes first (3.5 and 3.6 of [`graph.md`](../graph.md)). Their causes are the page's import of `store/cache.py` for the breach of that file, and the hub's import of `store/db.py` for the three others.

A third graph, `fixed`, is the head with the hub's import of `store/db.py` taken out again. Compared against the head, `pages-load-no-store` owes the one breach that the import of `store/cache.py` by `web/page1.py` still gives, and pays the three that the hub's import gave: each a certain breach of the head of which `fixed` has no certain breach (7.6 of [`rules.md`](../rules.md)). The head's three paid and its one owed breach are its four.

```toml layer-1
[graphs.base]
files = [
  "store/cache.py", "store/db.py", "store/rows.py", "store/schema.py",
  "web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py",
]
certain = [
  ["store/db.py", "store/cache.py"],
  ["store/db.py", "store/rows.py"],
  ["store/db.py", "store/schema.py"],
  ["web/page1.py", "web/hub.py"],
  ["web/page2.py", "web/hub.py"],
  ["web/page3.py", "web/hub.py"],
  ["web/page4.py", "web/hub.py"],
  ["web/page5.py", "web/hub.py"],
]

[graphs.base.units]
store = ["store/cache.py", "store/db.py", "store/rows.py", "store/schema.py"]
pages = ["web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py"]

[graphs.head]
files = [
  "store/cache.py", "store/db.py", "store/rows.py", "store/schema.py",
  "web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py",
]
certain = [
  ["store/db.py", "store/cache.py"],
  ["store/db.py", "store/rows.py"],
  ["store/db.py", "store/schema.py"],
  ["web/hub.py", "store/db.py"],
  ["web/page1.py", "store/cache.py"],
  ["web/page1.py", "web/hub.py"],
  ["web/page2.py", "web/hub.py"],
  ["web/page3.py", "web/hub.py"],
  ["web/page4.py", "web/hub.py"],
  ["web/page5.py", "web/hub.py"],
]

[graphs.head.units]
store = ["store/cache.py", "store/db.py", "store/rows.py", "store/schema.py"]
pages = ["web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py"]

[graphs.fixed]
files = [
  "store/cache.py", "store/db.py", "store/rows.py", "store/schema.py",
  "web/hub.py", "web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py",
]
certain = [
  ["store/db.py", "store/cache.py"],
  ["store/db.py", "store/rows.py"],
  ["store/db.py", "store/schema.py"],
  ["web/page1.py", "store/cache.py"],
  ["web/page1.py", "web/hub.py"],
  ["web/page2.py", "web/hub.py"],
  ["web/page3.py", "web/hub.py"],
  ["web/page4.py", "web/hub.py"],
  ["web/page5.py", "web/hub.py"],
]

[graphs.fixed.units]
store = ["store/cache.py", "store/db.py", "store/rows.py", "store/schema.py"]
pages = ["web/page1.py", "web/page2.py", "web/page3.py", "web/page4.py", "web/page5.py"]

[[rules]]
id = "web-loads-no-store"
form = "forbid"
subject = "web"
to = { unit = "store" }

[[rules]]
id = "pages-load-no-store"
form = "forbid"
subject = { unit = "pages" }
to = { unit = "store" }

[[judged]]
rule = "web-loads-no-store"
on = "base"
verdict = "kept"
breaches = []

[[judged]]
rule = "pages-load-no-store"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { member = "pages", reached = "store/cache.py", chain = ["web/page1.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/page1.py", "store/cache.py"]] },
  { member = "pages", reached = "store/db.py", chain = ["web/page1.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "pages", reached = "store/rows.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "pages", reached = "store/schema.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
]

[[judged]]
rule = "web-loads-no-store"
on = "head"
against = "base"
verdict = "broken"
breaches = [
  { member = "web/hub.py", reached = "store/cache.py", chain = ["web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/hub.py", reached = "store/db.py", chain = ["web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/hub.py", reached = "store/rows.py", chain = ["web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/hub.py", reached = "store/schema.py", chain = ["web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page1.py", reached = "store/cache.py", chain = ["web/page1.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/page1.py", "store/cache.py"]] },
  { member = "web/page1.py", reached = "store/db.py", chain = ["web/page1.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page1.py", reached = "store/rows.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page1.py", reached = "store/schema.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page2.py", reached = "store/cache.py", chain = ["web/page2.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page2.py", reached = "store/db.py", chain = ["web/page2.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page2.py", reached = "store/rows.py", chain = ["web/page2.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page2.py", reached = "store/schema.py", chain = ["web/page2.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page3.py", reached = "store/cache.py", chain = ["web/page3.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page3.py", reached = "store/db.py", chain = ["web/page3.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page3.py", reached = "store/rows.py", chain = ["web/page3.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page3.py", reached = "store/schema.py", chain = ["web/page3.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page4.py", reached = "store/cache.py", chain = ["web/page4.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page4.py", reached = "store/db.py", chain = ["web/page4.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page4.py", reached = "store/rows.py", chain = ["web/page4.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page4.py", reached = "store/schema.py", chain = ["web/page4.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page5.py", reached = "store/cache.py", chain = ["web/page5.py", "web/hub.py", "store/db.py", "store/cache.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page5.py", reached = "store/db.py", chain = ["web/page5.py", "web/hub.py", "store/db.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page5.py", reached = "store/rows.py", chain = ["web/page5.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
  { member = "web/page5.py", reached = "store/schema.py", chain = ["web/page5.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain", state = "new", cause = [["web/hub.py", "store/db.py"]] },
]

[[judged]]
rule = "pages-load-no-store"
on = "fixed"
against = "head"
verdict = "broken"
breaches = [
  { member = "pages", reached = "store/cache.py", chain = ["web/page1.py", "store/cache.py"], certainty = "certain", state = "owed" },
]
paid = [
  { member = "pages", reached = "store/db.py", chain = ["web/page1.py", "web/hub.py", "store/db.py"], certainty = "certain" },
  { member = "pages", reached = "store/rows.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/rows.py"], certainty = "certain" },
  { member = "pages", reached = "store/schema.py", chain = ["web/page1.py", "web/hub.py", "store/db.py", "store/schema.py"], certainty = "certain" },
]
```

## Layer 2: the one line the author reads

The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each answer below, and each command below but `ordy why`, which section 1 of [`questions.md`](../questions.md) states; no other leaf of the output page's tree is a command below.

```toml layer-2
waits_for = ["output.md 6.1", "rules.md 9"]

[tree]
"ordy.toml" = '''
[[forbid]]
id = "web-loads-no-store"
from = "web"
to = "store"
'''
"web/hub.py" = "from store import db\n"
"web/page1.py" = "from web import hub\nfrom store import cache\n"

[[commands]]
line = "ordy check"
words = ["check"]
exit = 4
answer = "Sketch: a result whose new breaches are grouped under two causes: `web/hub.py` importing `store.db`, the cause of 23 new breaches, and `web/page1.py` importing `store.cache`, the cause of 1; each finding's chain in the record."

[[commands]]
line = "ordy why web/page3.py --to store/rows.py"
words = ["why", "web/page3.py", "--to", "store/rows.py"]
exit = 0
answer = "Sketch: the chain `web/page3.py`, `web/hub.py`, `store/db.py`, `store/rows.py`, its second edge added by this change."
```
