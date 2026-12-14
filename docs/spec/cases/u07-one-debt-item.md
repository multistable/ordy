# U7: an agent pays one debt item

**For** an agent handed one item of what the codebase owes. **They want** the one import to cut, and to see what that cut clears and what it leaves.

This case's central claim waits on a page: the item and its cut, the import whose removal clears breaches, and [`rules.md`](../rules.md) section 9 does not promise a cut or an item of work. Its first layer holds the base and the base with that import cut, each judged, and what the cut clears read from the two.

## Layer 1: the base, and the base with the cut

On the base, `ledger-loads-no-mail`, whose subject is the files of the unit `ledger`, each a member of its own (1.3 of [`rules.md`](../rules.md)), is broken by nine certain breaches and possibly broken by two more. Eight of the certain ones pass through one import, `ledger/notify.py` to `mail/send.py`; the ninth is `ledger/audit.py`'s own import of `mail/template.py`. `ledger/export.py` loads `mail/send.py` by a name computed when it runs, a possible edge, so its two breaches are possible.

The head is the base with that one import cut. On it the rule is still broken, by the ninth certain breach, which is owed, and the two possible ones are owed too: a possible breach of the head is owed when any breach of the base has its identity (7.2 of [`rules.md`](../rules.md)). So the cut clears the eight breaches of the base whose identities the head no longer holds (2.3 and 7.4), and leaves three.

- **Sketch, [`rules.md`](../rules.md) 9:** the item, its cut and its brief, and `debt next`, which hands it to the agent. What a cut clears is read here as the base's breaches that the head lacks.
- **Sketch, [`graph.md`](../graph.md) 5:** `--cut`, which makes the head from the tree; here it is written out.

```toml layer-1
[graphs.base]
files = ["ledger/audit.py", "ledger/close.py", "ledger/export.py", "ledger/notify.py", "ledger/post.py", "ledger/report.py", "mail/send.py", "mail/template.py"]
certain = [
  ["ledger/audit.py", "mail/template.py"],
  ["ledger/close.py", "ledger/notify.py"],
  ["ledger/notify.py", "mail/send.py"],
  ["ledger/post.py", "ledger/notify.py"],
  ["ledger/report.py", "ledger/notify.py"],
  ["mail/send.py", "mail/template.py"],
]
possible = [
  ["ledger/export.py", "mail/send.py"],
]
units = { ledger = ["ledger/audit.py", "ledger/close.py", "ledger/export.py", "ledger/notify.py", "ledger/post.py", "ledger/report.py"], mail = ["mail/send.py", "mail/template.py"] }

[graphs.cut]
files = ["ledger/audit.py", "ledger/close.py", "ledger/export.py", "ledger/notify.py", "ledger/post.py", "ledger/report.py", "mail/send.py", "mail/template.py"]
certain = [
  ["ledger/audit.py", "mail/template.py"],
  ["ledger/close.py", "ledger/notify.py"],
  ["ledger/post.py", "ledger/notify.py"],
  ["ledger/report.py", "ledger/notify.py"],
  ["mail/send.py", "mail/template.py"],
]
possible = [
  ["ledger/export.py", "mail/send.py"],
]
units = { ledger = ["ledger/audit.py", "ledger/close.py", "ledger/export.py", "ledger/notify.py", "ledger/post.py", "ledger/report.py"], mail = ["mail/send.py", "mail/template.py"] }

[[rules]]
id = "ledger-loads-no-mail"
form = "forbid"
subject = "files(unit:ledger)"
to = { unit = "mail" }

[[judged]]
rule = "ledger-loads-no-mail"
on = "base"
verdict = "broken"
breaches = [
  { member = "ledger/audit.py", reached = "mail/template.py", chain = ["ledger/audit.py", "mail/template.py"], certainty = "certain" },
  { member = "ledger/close.py", reached = "mail/send.py", chain = ["ledger/close.py", "ledger/notify.py", "mail/send.py"], certainty = "certain" },
  { member = "ledger/close.py", reached = "mail/template.py", chain = ["ledger/close.py", "ledger/notify.py", "mail/send.py", "mail/template.py"], certainty = "certain" },
  { member = "ledger/export.py", reached = "mail/send.py", chain = ["ledger/export.py", "mail/send.py"], certainty = "possible" },
  { member = "ledger/export.py", reached = "mail/template.py", chain = ["ledger/export.py", "mail/send.py", "mail/template.py"], certainty = "possible" },
  { member = "ledger/notify.py", reached = "mail/send.py", chain = ["ledger/notify.py", "mail/send.py"], certainty = "certain" },
  { member = "ledger/notify.py", reached = "mail/template.py", chain = ["ledger/notify.py", "mail/send.py", "mail/template.py"], certainty = "certain" },
  { member = "ledger/post.py", reached = "mail/send.py", chain = ["ledger/post.py", "ledger/notify.py", "mail/send.py"], certainty = "certain" },
  { member = "ledger/post.py", reached = "mail/template.py", chain = ["ledger/post.py", "ledger/notify.py", "mail/send.py", "mail/template.py"], certainty = "certain" },
  { member = "ledger/report.py", reached = "mail/send.py", chain = ["ledger/report.py", "ledger/notify.py", "mail/send.py"], certainty = "certain" },
  { member = "ledger/report.py", reached = "mail/template.py", chain = ["ledger/report.py", "ledger/notify.py", "mail/send.py", "mail/template.py"], certainty = "certain" },
]

[[judged]]
rule = "ledger-loads-no-mail"
on = "cut"
against = "base"
verdict = "broken"
breaches = [
  { member = "ledger/audit.py", reached = "mail/template.py", chain = ["ledger/audit.py", "mail/template.py"], certainty = "certain", state = "owed" },
  { member = "ledger/export.py", reached = "mail/send.py", chain = ["ledger/export.py", "mail/send.py"], certainty = "possible", state = "owed" },
  { member = "ledger/export.py", reached = "mail/template.py", chain = ["ledger/export.py", "mail/send.py", "mail/template.py"], certainty = "possible", state = "owed" },
]
```

## Layer 2: the item, handed and paid

The answers are sketches:

- **Sketch, [`output.md`](../output.md) 6.1:** each command below and its answer, since no leaf of the output page's tree is a command below.

```toml layer-2
waits_for = ["output.md 6.1", "rules.md 9", "graph.md 5"]

[tree]
"ledger/notify.py" = "from mail import send\n"
"ledger/audit.py" = "from mail import template\n"
"ledger/export.py" = "import importlib\n\nsender = importlib.import_module('mail.' + 'send')\n"

[[commands]]
line = "ordy debt next"
words = ["debt", "next"]
exit = 0
answer = "Sketch: one item, the cut of `ledger/notify.py` importing `mail.send`, with its brief: it clears eight breaches of `ledger-loads-no-mail`."

[[commands]]
line = "ordy check --cut ledger/notify.py mail/send.py"
words = ["check", "--cut", "ledger/notify.py", "mail/send.py"]
exit = 0
answer = "Sketch: no new breach, eight cleared and three owed."
```
