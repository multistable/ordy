# The record

What a run leaves for a program to read: the run's record, with the record of each rule that it judged and of each finding, and the record of a decision, section 9. This page states version 0 of each format, in the words of [`rules.md`](rules.md) and [`graph.md`](graph.md). `check` writes a run's record as its result ([`check.md`](check.md)), and `impact` a decision's record where `--out` asks (1.6 of [`impact.md`](impact.md)). Section 12 names what holds each statement.

## 1. A record

1. A run's **record** is one JSON object that says which revision a run judged, which rules it was asked to judge, and what it found.
2. A file of records holds one record on each line, written in UTF-8, each line ended by one line feed. A line that holds nothing is no record.
3. A reader reads each field by its name; the order of the fields and the spacing are not promised.

A record:

```json
{"format_version":0,"producer":"ordy 0.1.0","commit":"c2","refuses":true,"base":{"asked":"origin/main","from":"default","commits":["c1"],"shallow":false},"rules":{"count":2,"total":2,"truncated":false,"rules":[{"id":"billing/ledger-stays-pure","mode":"hold","verdict":"broken","new":{"certain":1,"possible":0},"owed":{"certain":0,"possible":0},"paid":{"certain":1,"possible":0}},{"id":"billing/no-cycles","mode":"report","verdict":"kept","new":{"certain":0,"possible":0},"owed":{"certain":0,"possible":0},"paid":{"certain":0,"possible":0}}]},"findings":{"count":1,"total":1,"truncated":false,"findings":[{"code":"billing/ledger-stays-pure","mode":"hold","verdict":"broken","state":"new","message":"billing/ledger can now load billing/client.","span":{"file":"billing/ledger/post.py","line":3},"chain":[{"file":"billing/ledger/post.py","line":3,"imports":"billing/client.py","edge":"certain","when":"at import","mechanism":"import statement"}],"cause":[0],"why":"A ledger states its rules in its own words.","fix":"Call the client from the application through a port.","fingerprint":["billing/ledger","billing/client.py"]}]},"owed":{"count":0,"total":0,"truncated":false,"findings":[]},"paid":{"count":1,"total":1,"truncated":false,"paid":[{"code":"billing/ledger-stays-pure","fingerprint":["billing/ledger","billing/http.py"]}]}}
```

## 2. The fields of a record

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `0`. Section 5. |
| `producer` | text | always | What wrote the record: a program's name and its version, one space apart, such as `ordy 0.1.0`. |
| `commit` | text | always | The revision whose code the run judged: its graph is the **head** (7.1 of [`rules.md`](rules.md)). For a working tree, the commit that its files were read over. |
| `working` | `true` | when the run read a working tree | That the head is a working tree's files over `commit`, with work that no commit holds among them. |
| `refuses` | `true` or `false` | always | Whether the run refuses the change that it judged (5.1 of [`check.md`](check.md)). A reader takes it from here alone (3.1): an option that turns the exit, as `--exit-zero`, leaves it as it is. |
| `base` | object | when the run compared its head with a base | The **base** that each finding's state is against (2.1). |
| `configuration` | object | when the top holds one | The configuration at the repository's top: `file`, its path from the repository's top, `table`, `tool.ordy`, where it is that table of `pyproject.toml` (section 3 of [`check.md`](check.md)), and `declined`, the ids of the default rules that it declines, where it declines one (12.8 of [`rules.md`](rules.md)). |
| `declarations` | list | when one is found | A **finding of the declarations** for each thing that is wrong, on the head, with what the configuration declares, and that no breach says (2.4). |
| `rules` | object | always | The rules that the run was asked to judge, a bounded part (2.2) whose items, under `rules`, are each a **rule's record** (section 3). |
| `findings` | object | always | The breaches that the run found and that are not owed, a bounded part whose items, under `findings`, are each a **finding's record** (section 4). |
| `owed` | object | with `base` | The owed breaches, a bounded part whose items, under `findings`, are each a finding's record. |
| `paid` | object | with `base` | The base's breaches that the head pays (7.6 of [`rules.md`](rules.md)), a bounded part whose items, under `paid`, are each the breach's `code` and `fingerprint` (4.3). |
| `profile` | object | when the run is a check | The head's profile in a few lines (2.3). |

A text is never empty. A rule that was asked and has no finding was kept, was not judged, or has breaches that its own record counts and that `findings` does not name; and a rule that `rules` counts and does not name was asked all the same: what is not named is never read as absent.

1. A **base** is an object: `asked`, the revision whose merge bases with the head are the base, as it was given, or, where none was given, the remote's default branch as the history names it, such as `origin/main`; `from`, `option` where the caller named it and `default` otherwise; `commits`, the id of each merge base, one at least, in the order of the ids; and `shallow`, `true` where the repository's history is cut, as a shallow clone's is (section 2 of [`check.md`](check.md)). A base of several commits is several graphs, against which a breach is owed where any of them owes it (7.13 of [`rules.md`](rules.md)).
2. A **bounded part** counts its items whole and names some of them: `count`, how many it names; `total`, how many there are, never fewer; `truncated`, `true` where `total` is more than `count`; and the items that it names. How many it names, and which, is its producer's choice: `ordy check` names 20 at most of each (4.6 of [`check.md`](check.md)), and an answer recorded to be compared (section 8) names every one. A reader holds no part to a number. This program writes `rules` in the order of their ids, and `findings`, `owed` and `paid` in the order of their codes and then their fingerprints.
3. The **profile** holds the head's own facts that a person reads first, each part under the name and in the shape that it has in a profile (section 2 of [`profile.md`](profile.md)): `files`; `roots.used`; `imports.missing`; `cycles`; and, under `unread`, `not_admitted`, `capped` and `left_out.environments`.
4. A **finding of the declarations** is an object: `code`, the id of the rule that it is about, or, of a `[[units]]` where no rule is, the table's `match`, each path from the top with `//` (6.9); `says`, the word of what is wrong, an open set that a reader passes a new word of, of which this version writes six: `matches_nothing`, for a path or a unit of the rule, or the rule itself, that matches nothing on the head (12.11 of [`rules.md`](rules.md)), or for a match, a layer, a level or a path of a `[[units]]` that names nothing (13.9 there); `not_exhaustive`, for a child of an exhaustive unit on no layer, or a unit of an exhaustive match on no level; `same_name`, for a name that two units have; `units_nest`, for a declared rule whose member units nest (13.10 there); `unused`, for an entry of `publishes` with a `to` that no unit uses (13.12 there); and `overridden`, for a grant that another rule wholly forbids (13.13 there), whose `message` names that rule; whose `code` is, of `unused` and `overridden`, the rule that the grant takes pairs out of, `<unit>/publishes` or `<unit>/reads`, and, of a finding of units of which no rule is the subject, the table's `match` (6.9); `name`, what the finding is about, in its canonical form, a path from the top with `//` or `unit:<name>`, as every answer echoes a pattern: of a rule, the pattern that matches nothing (so `shop/nothing/` is `//shop/nothing`), and absent where the rule itself does; of a `[[units]]`, its match, a child that is not exhaustive, a module by its file, or a text read from each unit's folder, a layer, a path of `reads`, `publishes`, a `path`, a `to` or `exhaustive.except`, or a grant, read from each path of its match, each part with a `*` standing for one part, the forms that the paths give joined by `, ` (so of `shop/*`, `api` is `//shop/*/api` and `../kernel` is `//shop/kernel`), and a level's name or a unit as `unit:<name>`; `file` and `line`, where the rule is declared, or, of `unused` and `overridden`, where their entry is (6.9), while a text of a `[[units]]` that matches nothing stands at its table's line (13.9 of [`rules.md`](rules.md)); `message`, what was found, as one line that stands alone; `fix`, what to do; and `refuses`, `true` where it makes the check fail (5.1 of [`check.md`](check.md)). It has no state and no certainty, and is no breach.

## 3. A rule's record

| Field | Type | Meaning |
|---|---|---|
| `id` | text | The rule's id (1.1 of [`rules.md`](rules.md)). |
| `mode` | text | The rule's mode: `report` or `hold`. |
| `possible` | text | `hold`, where the rule, whose mode is `hold`, refuses a new breach that is possible too (12.6 of [`rules.md`](rules.md)); absent otherwise. |
| `declared` | object | For a rule that a configuration declares, where: `file`, by its path from the repository's top, and `line`, a whole number from `1`. A default rule has none. |
| `verdict` | text | The rule's verdict: `kept`, `possibly_broken`, `broken` or `not_judged`. |
| `new`, `owed`, `paid` | object | With the record's `base`: how many breaches of the rule are new, how many owed, and how many of the base's the head pays, each as `certain` and `possible`, two whole numbers. |
| `undecided` | object | For a rule whose second set holds missing names: the missing imports that it leaves undecided (3.4). |
| `refused` | text | Where the run refused the rule, judging it on no graph: why, as the program says it (3.3). |

1. A rule's **mode** says what it does with its breaches. Each records them; `report` refuses nothing, and `hold` refuses the change where 5.1 of [`check.md`](check.md) says: a new breach that is possible is recorded, and refuses nothing unless the rule's `possible` is `hold`. A rule's mode, its verdict and its counts do not by themselves say whether a run refuses the change: a finding of the declarations refuses it too, and a later version may refuse for more. So a reader takes the record's `refuses` for it, and never works it out.
2. `kept`, `possibly_broken` and `broken` are the three verdicts of section 5 of [`rules.md`](rules.md). `not_judged` says that the run could not judge the rule.
3. A rule that holds missing names where 1.38 of [`rules.md`](rules.md) refuses them is `not_judged`, with `refused` saying where they stand, and no finding.
4. The missing imports that a rule **leaves undecided** are those of the files of its subject, in its universe, that write no missing name ([`selector.md`](selector.md) 1.16): each import of a file, by its file and its name, counted once in `total`, and under each reason that holds of it: `installed` (2.62 of [`graph.md`](graph.md)), `caught` (2.60 there), `in_a_module`, looked up in a module (2.61 there), and `no_module_name`, written by a file that has no module name (1.10 there). `installers` is a bounded part (2.2) whose items, under `files`, are the paths of the codebase's files that install names (2.62 there), in the order of the paths. So a codebase whose missing imports are each installed counts them here, where the rule finds none.

## 4. A finding's record

A **finding** is one breach that a run found (2.1 of [`rules.md`](rules.md)), as one diagnostic.

| Field | Type | Present | Meaning |
|---|---|---|---|
| `code` | text | always | The id of the rule that the breach breaks. |
| `mode` | text | always | That rule's mode. |
| `declared` | object | when a configuration declares that rule | Where it declares it, as the rule's record says. |
| `verdict` | text | always | `broken` when the breach is certain, and `possibly_broken` when it is possible (5.3 of [`rules.md`](rules.md)). |
| `state` | text | always | The breach's state: `new`, `owed`, `accepted` or `design`. |
| `message` | text | always | What was found, as one line that stands alone. |
| `span` | object | always | Where the author acts: `file`, a path (1.1 of [`graph.md`](graph.md)), and `line`, a whole number from `1`, where the hop that the span is at (4.2) keeps one. |
| `chain` | list | always | The breach's chain (3.6 of [`graph.md`](graph.md)), as one **hop** for each of its edges, in the route's order. The list is empty for a breach whose proof is no chain. |
| `cause` | list of whole numbers | for a new breach, with the record's `base` | The breach's cause (4.2), as the places in `chain` of its hops, from `0`, in order; empty where the cause is. |
| `why` | text | when the rule says why it holds | Why the rule holds, as its author wrote it. |
| `fix` | text | when the rule says how to mend a breach | What to do, as the rule's author wrote it; for a possible breach of a default rule whose missing import is ignored, that breach's own fix (11.4 of [`rules.md`](rules.md)). |
| `fingerprint` | list of text | always | With `code`, the breach's identity (2.1 of [`rules.md`](rules.md)): for a forbid, the member and the file or the external package that it reaches or names (1.30 of [`rules.md`](rules.md)), or the missing name that it writes (1.37 of [`rules.md`](rules.md)); for an acyclic rule, its two members, the one whose name comes first by code point first; for a bound, its member, or nothing for a bound with no subject. |
| `ignored_path` | object | for a possible breach of a missing name whose missing import is ignored (2.68 of [`graph.md`](graph.md)) | Why the breach is possible: `path`, the least path at which the file of the missing part would stand and that the repository's own ignore rules ignore; `file`, the file that holds the rule that ignores it, by its path from the tree's top, or from the repository's folder for `info/exclude`; and `line`, the rule's line in it, a whole number from `1`. |

A hop, the one shape of a hop wherever a chain is shown, as in the result of `why` (section 2 of [`questions.md`](questions.md)):

| Field | Type | Meaning |
|---|---|---|
| `file` | text | The path of the file that the edge goes from. |
| `line` | whole number | The line of `file`, from `1`, that states the edge (3.12 of [`graph.md`](graph.md)). A hop holds it where the edge is read from a statement and keeps its line, and leaves it out where the edge keeps none, as an edge of pytest's loading may (2.66 of [`graph.md`](graph.md)). The records that this version's `check` writes hold one in each hop, since its rules follow no such edge; a reader does not count on it: a reader of a record, as one of a question's result, reads a hop with no `line`. |
| `imports` | text | The path of the file that the edge goes to, or `ext:` and the dotted name of the external package that it goes into (3.17 of [`graph.md`](graph.md)); for the one hop of a breach of a missing name, `missing:` and the name that its missing import writes (1.37 of [`rules.md`](rules.md)). |
| `edge` | text | `certain` or `possible` (2.2 of [`graph.md`](graph.md)). |
| `when` | text | The edge's hop word, `at import`, `later` or `for types only` (2.6 of [`graph.md`](graph.md)). |
| `mechanism` | text | The label of the edge's mechanism (2.7 of [`graph.md`](graph.md)), such as `import statement`. |

1. `new` and `owed` are the states of 7.2 of [`rules.md`](rules.md). A breach is **accepted** when a declaration takes it on, with a reason, to be cleared later, and it is **design** when a declaration says that its route is the architecture.
2. The **cause** of a new breach is the hops of its chain whose edges the base does not hold (7.8 of [`rules.md`](rules.md)). A breach may be **named for an import**: the first hop of its cause that stands alone between the breach's own two ends, as the one hop of its chain or, for an acyclic rule, the one hop of its chain there or of its chain back. The `span` of a new breach of a forbid or an acyclic rule is at the import that it is named for, though another hop of its cause stands before it in the chain, so that two imports that close one cycle are two findings at two places; where it is named for none, at the first hop of its cause that keeps a line, or else at its cause's first hop; and at the first hop of its chain where its cause is empty. An owed breach's is at the first hop of its chain.
3. Two findings of one record are of one breach exactly when their `code` and their `fingerprint` are the same.
4. Where a record is compared with answers that name modules, as import-linter's do, each name of a fingerprint is read as the **module** that it names. A file's path is read as the file's name under a root (1.8 of [`graph.md`](graph.md)), the deepest of the codebase's roots that holds the path and gives it a name (1.9, 1.10 of [`graph.md`](graph.md)): its path from that root, its ending taken off, its parts joined by dots, an `__init__.py` naming its folder. The comparison is given the codebase's roots, and reads from the top alone where it is given none. So from the top `billing/client.py`, `billing/client/__init__.py` and the unit `billing/client`, a folder's path, each name `billing.client`, and so does `services/api/billing/client.py` where `services/api` is a root. A stub is the one exception to 1.9 of [`graph.md`](graph.md), which gives it no name: it is read as its source would be, `billing/client.pyi` as `billing.client`, so that a finding of a file and one of its stub name one module.
5. A name that holds no `/` and has neither ending is read as itself, whatever the roots, so a module's dotted name, such as `billing.client`, names that module. A name that has one of the endings is a file's path, and a name that has neither is a unit's name or a module's dotted name.
6. Each name so read names one module, or the file that holds it is refused and the comparison gives no outcome. A path names none where a part of it, between its `/`, is empty or is `.` or `..`; where no root holds it; where, from each root that holds it, a part is one that no import statement can write, being no identifier of Python or being one of its keywords (1.9 of [`graph.md`](graph.md)), as a part that holds a `.` once the ending is taken off: an identifier opens with `_` or a character of Unicode's XID_Start, and each of its other characters is one of XID_Continue; and where it is an `__init__.py` that stands in each root that holds it. A dotted name names none where a part of it is empty or is one that no import statement can write. So `shop/domain/../web/views.py`, `shop//a.py`, `shop/v1.2/a.py` and `shop/class/a.py` are refused. The names so read are those of each finding's fingerprint, the `file` and the `imports` of each of its hops, and those of an explanation's fingerprint (8.7).
7. The chain of an acyclic rule's breach is its proof's chain there and then its chain back (3.1 of [`rules.md`](rules.md)), as one route from its first member round to itself.

## 5. The format's version, and a reader's duties

1. Every record carries its **format version**, `format_version`, a whole number. It is `0`. The committed schema of a record carries the same number in its file name, `crates/formats/schemas/record.v0.json`, and in the format that it states as its `$id`, `record.v0`. A reader reads it in its plain spelling alone, digits with no sign, fraction or exponent, so a record that writes it `0.0`, `-0` or `1e-400` is not of version 0, and neither is one that gives the text `"0"`. The schema states the version as a number, which JSON Schema compares by its value, so a record that writes it `0.0` meets the schema: meeting the schema is necessary and not sufficient, and the plain spelling is the reader's rule alone.
2. **A reader ignores a field that it does not know.** A later release may add a field to a record, to a rule's record, to a finding's, to a span, to a hop, or to any other object of a record, and adding one never raises the number.
3. **A reader refuses a record whose `format_version` it does not know,** and reads no other field of it.
4. **A reader refuses a record that gives a field a value outside those that sections 2 to 4 list for it.**
5. The number is raised for a change that a reader of version 0 would misread, of each kind that 3.3 of [`output.md`](output.md) lists for the output. Before the first release no reader exists, and no change raises it.
6. A record's **depth**, the levels of objects and lists that it nests with its own object counted, is 64 at most. **A reader refuses a deeper record for its depth,** before it reads its version.

## 6. What a record holds together

A reader refuses a record that does not hold each of these.

1. No two rules' records have one id.
2. The `code` of each finding of `findings` is the id of a rule's record, and so is that of each finding of `owed` where `rules` names every rule; and a finding's `mode` is that of its rule's record.
3. A rule that is kept or not judged has no finding, and counts no new or owed breach; a rule that is broken has a finding that is `broken`, or a certain breach that is not named; a rule that is possibly broken has a finding, or a possible breach that is not named, and has none that is `broken` and counts no certain one. The findings of a rule are those of `findings` and of `owed`. A rule has a breach that is not named only where one of the two names fewer than it counts, and then where the rule counts one, or has no counts.
4. No two findings are of one breach (4.3), among `findings` and `owed` together.
5. A record with a `base` holds `owed`, `paid`, and the counts of each rule; one with none holds none of them, and no finding that is `owed`. No finding of `findings` is `owed`, and each of `owed` is `owed` and has no `cause`.
6. A finding of `findings` has a `cause` exactly where the record has a `base` and the finding is `new`; its places rise, and each is a place of its chain.
7. In a record with a `base`, each rule counts as many new breaches of each certainty as its findings of `findings` that are `new`, where `findings` names every one, and no fewer where it does not; and as many owed ones as its findings of `owed`, likewise. The totals of `findings`, `owed` and `paid` are the rules' new, owed and paid breaches together, where `rules` names every rule, and no fewer than those of the rules that it names where it does not.
8. Only a rule that is not judged says why it was refused.
9. A rule whose `possible` is `hold` has the mode `hold`. A finding whose rule `rules` names is declared where that rule is, and nowhere where it is declared nowhere; a finding of `declarations` whose rule `rules` names is declared where that rule is, but for one that tells of an entry, `unused` and `overridden`, or a word that the reader does not know, which is declared in that rule's file, at its line or below it, at the line of the entry that it is about; and the `code` of each finding of `declarations` is the id of a rule's record, where `rules` names every rule, but where the finding is of a `[[units]]` and no rule is its subject: then it is the table's `match`, each path from the top with `//`, joined by `, `, which no rule's id can be (2.4).

So 6.1, 6.4, 6.5, 6.6, 6.8 and 6.9 hold of the items that a record names, 6.2 and 6.3 of the named items and, where a part names fewer than it counts, of the counts too, and 6.7 of the totals and the counts. No statement ties `refuses` to them (3.1).

## 7. Order

1. A reader does not rely on the order of `rules` or of `findings`: two records that list the same members in two orders say the same.
2. Which items a bounded part names is a fact of the record (2.2); the order in which it lists them is not.

## 8. Comparing records with recorded answers

Records are held against answers recorded elsewhere, an **oracle**'s, such as import-linter's verdicts.

1. A comparison is over the oracle's commits: each must be answered by a record, and is compared rule by rule. A commit that a record alone answers changes no outcome.
2. Its outcome is **equal** when the records answer what the oracle answers; an **explained superset** when they answer more and an explanation covers each extra; and **unexplained** when a difference is left.
3. A superset is the records saying more, never less. An explanation covers an extra of the records alone: a breach that the oracle lacks (8.7, 8.12), a direct import that it does not list (8.14) or a proof shorter than its shortest (8.16); a verdict that says more broken than the oracle's, kept then possibly broken then broken, where no such breach accounts for it; a rule that the oracle does not answer and that a record judges; or a verdict of a record's where the oracle has none.
4. Where the records say less, a commit, a rule or a breach of the oracle's that they lack (8.7, 8.11), a direct import of the oracle's that they lack (8.13), a chain that is not valid (8.15), a shortest proof that is longer or absent (8.16), a verdict that says less broken, or no verdict where the oracle has one, the difference is unexplained whatever the explanations say, and an explanation that names it is a difference too. A rule that neither side judged, the oracle's `not_judged` or `invalid` beside a record's `not_judged`, is equal there.
5. A commit of the oracle's that no record answers is a difference that no explanation covers, and an explanation that names a commit and no rule is refused. A run that cannot judge a commit answers it with each rule `not_judged`, which is an answer and not an absence.
6. An explanation that covers nothing is a difference.
7. Two breaches are one when their rule's id and their fingerprints, read as 4.4 says, are the same: two findings of the records, a finding and an explanation's fingerprint, and, for an acyclic rule, a finding and a breach of the oracle's. An acyclic rule's two members are compared in the order of 2.1 of [`rules.md`](rules.md), whatever order either side gives them in. A comparison reads each name as its module, so a record's findings are read as pairs of modules, and findings that name one pair are one breach: a record that finds a file and its stub finds one pair of modules. A breach of the oracle's of a rule that is not acyclic is held against the findings at the oracle's own grain, as 8.9 to 8.18 say. An acyclic pair that a record gives in both orders is one breach given twice, by 2.1 of [`rules.md`](rules.md), and gives no outcome, at each commit that both sides answer; a commit that the records alone answer is not read for breaches. An explanation's fingerprint is read as 4.4 says, and its pair in order at a commit where the oracle says that the rule is acyclic, as the sides' are there, and as given elsewhere; one pair of such a rule explained twice, once in each order, gives no outcome.
8. A comparison whose oracle failed at any commit, or in which the oracle judges no rule, kept, possibly broken or broken, at a commit that both sides answer, gives no outcome, whatever the explanations say. Two sides that do not judge one rule are equal there (8.4), and a comparison in which no verdict was compared has no outcome.
9. An oracle names a breach by a **pair**: the two modules that its rule names, each of which may be a package, where a finding names the member and the file that it reaches (section 4). import-linter's answers state each rule's type, and the table says what the two names of a pair are for each.

| Type | The pair's first name | The pair's second name |
|---|---|---|
| `forbidden` | a source module of the rule, as the rule names it | a forbidden module of the rule, as the rule names it |
| `layers` | a layer of the rule, by its module: the layer that imports | another layer of the rule, by its module: the layer imported |
| `independence` | a module that the rule lists: the one that imports | another module that the rule lists: the one imported |
| `protected` | the module that imports, itself: the one whose file states the import | the protected module, as the rule names it |
| `acyclic_siblings` | a child of a package that the rule judges | another child of that package; the pair is an acyclic rule's (8.7) |

10. A finding **stands under** a pair when its first name is the pair's first module or a module beneath it, and its second name is the pair's second module or a module beneath it. A module is **beneath** another when its name is the other's name, then a `.`, then more: `shop.clients.http` is beneath `shop.clients`, and `shop.clients2` is not. Each name of a finding is read as its module first (4.4), so a stub stands where its file stands.
11. Each pair of the oracle's has a finding of the records under it, of that rule at that commit. A pair with none is a breach of the oracle's that the records lack (8.4).
12. Each finding of the records stands under a pair of the oracle's, of that rule at that commit, and a finding that stands under two pairs stands under each. A finding that stands under none is a breach that the oracle lacks, an extra of the records (8.3).
13. An oracle may list **proofs** of a pair: **direct imports**, each the module that an import stands in and the module that it names, and chains of two imports or more. A finding's proof is its `chain`, and a chain of one hop is a direct import, from the module of the hop's `file` to the module of its `imports` (4.4). Direct imports are compared for a rule whose members are files (8.22): each direct import that the oracle lists for a pair is the one hop of a finding of the records, of that rule at that commit; one that is not is a proof of the oracle's that the records lack (8.4).
14. Each direct import of a finding that stands under a pair is one that the oracle lists, of that rule at that commit. One that the oracle does not list is an extra of the records, which an explanation of the finding covers (8.3).
15. A finding's chain is **valid** when each hop's `imports` is the next hop's `file`, its first hop's `file` is the finding's first name, or a file beneath it where that name is not a file's path (4.5), and its last hop's `imports` is the finding's second name, each read as its module (4.4). A chain that holds a hop and is not valid proves nothing, and the records say less there (8.4): of every rule that a record judges, at each commit that both sides answer, whatever the oracle says of the rule and also where it says nothing, a rule that is acyclic apart (8.18).
16. In this version a chain's length is compared by the shortest proof alone: under each pair for which the oracle lists a proof, the shortest proof is as long on both sides: the fewest imports of a proof that the oracle lists for the pair, and the fewest hops of a valid chain of a finding under it. Where the records' is longer, or no finding under the pair carries a valid chain, the records say less (8.4); where the records' is shorter, they say more, an extra that an explanation of the pair covers (8.3). A pair with no finding under it is told once, by 8.11.
17. Nothing else of a proof is compared: not which chains an oracle lists for a pair or how many, not a module of a chain of two imports or more, and not a line. So an oracle that lists another chain of the same length on another run is answered by the same records.
18. 8.11 to 8.17 hold of a rule that the oracle does not say is acyclic. An acyclic rule's pair is compared as 8.7 says, by its two members exactly and in one order, and no proof of it is read on either side. A rule is acyclic at a commit where the oracle's answer for it states that type; at a commit where the oracle gives the rule no answer, it is acyclic where the oracle says so of its id at any commit, so that a record's finding of such a rule, whose chain is a cycle's, is not held to 8.15 there.
19. A comparison reads, of a record, its `commit`, each rule's `id` and `verdict`, and each finding's `code`, its `fingerprint` and the `file` and `imports` of each hop of its `chain`: a rule of the oracle's and a rule's record are one rule when their ids are the same text. It compares no other field: not `producer` or `base`, a `mode`, a finding's `verdict` or `state`, a `message`, a `span`, a hop's `line` or `edge`, a `why` or a `fix`; a record is still read whole, as sections 5 and 6 say.
20. An oracle's answers say how many commits and how many lines they hold, and answers that hold another number of either give no outcome: answers cut short, though at a commit's end, are never compared as whole.
21. An oracle's `invalid` is its own answer of a rule that it refuses as declared, such as one that names a module that the codebase does not hold at that commit: the oracle did not judge the rule (8.4), which a record answers with `not_judged`, and it did not fail (8.8).
22. A breach has one chain (3.1 of [`rules.md`](rules.md)), so the one finding of a member that holds several files cannot carry every direct import of those files. Where the oracle lists a direct import of a rule, and a finding of that rule names its member otherwise than by a file's path (4.5), the comparison gives no outcome at that commit, whatever else the sides say: the direct imports are never called the same where the records could not show them all. So a rule that is held against an oracle's direct imports is judged at the grain of files, each file of a module that the oracle's rule names a member of its own (1.3 of [`rules.md`](rules.md)).
23. A record whose `findings` or whose `rules` names fewer than it counts (2.2) is not compared: a breach that it does not name would read as one that it lacks. Its file is refused at its line, as one that holds a line that is no record. `owed` and `paid` are not compared (8.19), and may name fewer.

## 9. A decision's record

A **decision** is what a run answers of one change: the test files that the change owes, each with why it is owed, which is **narrowed**, or every test, **everything**, with the grounds on which it could not be narrowed. A **decision's record** is one JSON object that says which change a run decided and what it decided.

A decision's record:

```json
{"format_version":0,"producer":"ordy 0.1.0","base":"c1","commit":"c2","changed":["shop/rates.py","uv.lock"],"recording":"r7","decision":"narrowed","tests":[{"path":"tests/test_rates.py","by":"reached","says":"`tests/test_rates.py` may reach `shop/rates.py`."}]}
```

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `0`. 9.1. |
| `producer` | text | always | What wrote the record, as a run's record's `producer`. |
| `base` | text | always | The revision that the change is measured from: its graph is the base. Where the change has several merge bases, `impact` names the first, and the others stand in its result's `base.commits` (3.1 of [`impact.md`](impact.md)). |
| `commit` | text | always | The revision that the change ends at: its graph is the head. |
| `working` | boolean | when the head is the working tree | `true` where the head is the working tree's files over `commit`, which so names no head that another run can read again; absent, or `false`, where the head is the commit itself. |
| `changed` | list of text | always | Each path that differs between the base and the head, deleted files among them. The list may be empty. |
| `recording` | text | when the run was given one that reads | The recording of what tests read that the run was given, by the name that its maker gives it, whether it was fresh or not. |
| `decision` | text | always | `narrowed` or `everything`. |
| `tests` | list | when the decision is `narrowed` | A **test's record** for each test file that the change owes. The list may be empty: the change owes no test. |
| `grounds` | list | when the decision is `everything` | A **ground** for each thing that kept the decision from being narrowed. |
| `at_least` | list | when the decision is `everything`, and its producer knows them | A test's record for each test file that the change owes at the least, to run first: the decision still holds every test. A reader ignores it on a decision `narrowed`. |

A test's record holds `path`, the test file's path (1.1 of [`graph.md`](graph.md)), `by` and `says`, and may hold `chain`, the hops that say why the test is owed, each as a hop of a chain of [`impact.md`](impact.md) holds it (4.2 there): `file`, `imports`, `edge` and `mechanism`; a use that a recording shows, whose mechanism is `recorded`, holds neither `line` nor `when`, and every other hop holds `when`, and `line` where its edge keeps one (2.33 of [`graph.md`](graph.md)). A reader refuses a hop that is `recorded` and holds `line` or `when`, and one that is not `recorded` and holds no `when`. A ground holds `by` and `says`, and may hold `paths`, the paths that it is about, each written as a line of a recording writes its path (6.3 of [`impact.md`](impact.md)): from the repository's top, `.` for the top folder and `**` for the whole tree, as the ground `recorded` may name them, and a path that is no text in the tree's form for a path (5.8 of [`profile.md`](profile.md)). `by` is one of the words below, and `says` is the producer's own sentence. A text is never empty.

| `by` of a test's record | The change owes the test file because |
|---|---|
| `changed` | the change touches the test file itself |
| `reached` | the test file may reach a changed file |
| `recorded` | a recording says that the test read a changed path |
| `unrecorded` | the recording given does not name the test file, so what it reads is not known |
| `stage` | a stage of policy added it, which only widens a decision |

| `by` of a ground | The decision could not be narrowed because |
|---|---|
| `input` | a changed path is one that every test may depend on, such as the lock file, the toolchain, the tests' configuration or a file of CI |
| `unparsed` | a changed file could not be read |
| `unread` | no edge, recording or stage explains a changed path |
| `recorded` | a recording says that every test read a changed path |
| `stage` | a stage of policy widened the decision to everything |
| `ceiling` | the narrowed decision would pass the **ceiling**: the share of the tests that policy allows |
| `unrecorded` | no fresh recording was given |
| `asked` | the caller asked for everything |

1. A decision's record carries its own format version, `format_version`, a whole number: `0`. Its committed schema is `crates/formats/schemas/decision.v0.json`, the format that it states as its `$id`, `decision.v0`. 5.1 to 5.6 hold of it as of a run's record, each read for a decision's record, its fields and its schema: a reader reads the version in its plain spelling alone, ignores a field that it does not know, refuses a version that it does not know before any other field, refuses a value outside those that this section lists, and refuses a record deeper than 64 levels first of all.
2. The tests of a decision are test files (1.21 of [`graph.md`](graph.md)) that hold tests that a run collects: a `conftest.py` is a test file and never a test of a decision.
3. **Everything** holds every test of the change, whatever the tests are, so that it holds each narrowed decision of the same change. A narrowed decision holds the tests that it lists, and no other.
4. A reader refuses a decision's record that does not hold each of these: a decision `narrowed` has `tests` and no `grounds`; a decision `everything` has `grounds`, one at least, and no `tests`; each path of `changed` and of a test's record names a file, refused as 4.6 refuses a path where a part is empty, `.` or `..`; no path stands twice in `changed`; no test's path is a `conftest.py`; and no two tests have one path. Each test's record of `at_least` is held so too, as the tests of a decision of everything.
5. A reader does not rely on the order of `changed`, `tests` or `grounds`: two records that list the same members in two orders say the same.

## 10. Comparing decisions with recorded ones

Decisions are held against decisions recorded elsewhere, an oracle's, as records are held against an oracle's answers in section 8.

1. A comparison of decisions is over the oracle's decisions, each named by its `base` and its `commit`, and each must be answered by a decision's record of the same two, the records standing one on each line of a file, as 1.2 says of a run's records. A decision that a record alone answers changes no outcome. A side that answers one base and commit twice gives no outcome.
2. The oracle's answers are decisions' records after a first line that says how many lines follow it; a decision that the oracle could not make stands as a line that names its base and commit and says why, and such a line is a decision not made whatever else it holds. Answers that hold another number of lines, and answers that hold a decision not made, give no outcome, as 8.8 and 8.20 say of an oracle's verdicts.
3. Two decisions of one base and commit answer one question only where the same `recording` was given to both, or none to either, and where neither is `working`: a decision of a working tree is never compared as the commit's, since its files are no commit's. Where either fails, the comparison gives no outcome, whatever else the sides say.
4. A decision is **equal** where both sides read the same `changed`, and both decide everything or both narrow to the same paths; an **explained superset** where the records decide everything where the oracle narrows, or narrow to more paths, and an explanation covers each extra; and **unexplained** where a difference is left. A comparison is unexplained where a decision is or a difference of the explanations stands, an explained superset where a decision is and none is unexplained, and equal otherwise.
5. A superset is the records selecting more, never less. Where the records say less, a decision of the oracle's that no record answers, a narrowed decision where the oracle's is everything, a test of the oracle's narrowed decision that the records' narrowed decision lacks, or another `changed`, the difference is unexplained whatever the explanations say, and an explanation that names it is a difference too.
6. An explanation covers an extra of the records alone: a test that the records select and the oracle's narrowed decision does not, named by its path at that decision or at every decision; or everything where the oracle narrows, named by the decision alone. An explanation of a decision alone covers no test, and an explanation that covers nothing is a difference.
7. A comparison of decisions reads of a decision's record its `base`, `commit`, `changed`, `recording`, `decision` and the `path` of each test, and compares no other field: not `producer`, a test's or a ground's `by` or `says`, or an order; a record is still read whole, as section 9 says.
8. A comparison in which no decision of the oracle's is answered by a record gives no outcome.

## 11. What is not promised

- That an object holds only the fields this page lists: fields are added (section 5).
- The order of the fields, and of the members of `rules` and `findings` (section 7).
- The wording of `producer` after the program's name, of `message`, of `why` and of `fix`.
- A cut and an item of work; a bound's proof, its count and what it lacks.
- Where a rule's mode, the verdict `not_judged` and the states `accepted` and `design` are defined: [`rules.md`](rules.md) does not state them, so this page defines each as far as a record uses it (3.1, 3.2, 4.1), and once that page states one, its definition is that page's and leaves this one.
- What a run is asked, and how, beyond what [`check.md`](check.md) states of `check`.
- Which owed findings and paid breaches a record names past the bound of 2.2, other than the first in their order; and a way to list them all.
- How records are stored, gathered or exported.
- Whether the lookup gives a file by the name that 4.4 reads (1.10, 1.11 of [`graph.md`](graph.md)): a comparison holds paths and no codebase, so a file that another hides by its name, as a module beside a package of that name, is read by that name all the same.
- The normal form, NFKC, that Python brings an identifier to before it reads it: a part of a name is read as it is written (4.6), so two parts that Python reads as one identifier are read as two.
- How a comparison is given a codebase's roots, and roots that change from one commit to another: a comparison reads every record under one list of roots.
- The form of an explanation, of an oracle's answers beyond what section 8 states, and the wording of a comparison's report.
- Which rule of a record answers a rule of import-linter's, beyond its id; and a pair's two names for a type that 8.9 does not list.
- More of a chain's length than 8.16 holds: this version compares the shortest proof under each pair, and a later one may compare more.
- Which merge base `base` names where a change has several: `impact` names the first that it finds (2.8 of [`impact.md`](impact.md)).
- Which test files hold tests that a run collects (9.2), as [`selector.md`](selector.md) does not promise it either; the wording of `says` after its `by`; and how a recording is named.
- The form of an explanation of a decision, of the oracle's first line and of a decision that it could not make, and the wording of a comparison of decisions' report.

## 12. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.3, sections 2, 3 and 4 | `crates/formats/src/record/tests/read.rs`, which reads a record with every field and with each optional field absent, a hop and a span with no `line` among them, and refuses one that lacks each field that is always present; `crates/formats/src/record/tests/schema.rs`, for the schema of each table and of each bounded part; `crates/formats/src/record/tests/declared.rs`, for a declared rule, a finding of the declarations and a default rule declined, and each fault of one refused at its field; `crates/contexts/engine/application/run/src/spell/tests/checks.rs`, for a hop and a span written with no `line` where the edge keeps none; `crates/formats/src/record/tests/check.rs`, for a check's record with every part written and read back, and each fault of a base, a bounded part, a rule's counts, the profile, `working` and a finding's `ignored_path` refused at its field |
| 2.1, 2.3, 3.3, 3.4, 4.7 | `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for a base asked, by default and by its option, of one merge base and of two, and cut; `crates/contexts/engine/application/run/src/check/tests/rules.rs`, for the profile, a rule refused, the missing imports left undecided by each reason with the files that install names, and the chain of a cycle; `crates/contexts/engine/domain/rules/src/undecided/tests.rs`, for each reason counted |
| 2.4 | `crates/contexts/engine/application/run/src/check/tests/declared.rs`, for a path and a rule that match nothing; `crates/contexts/engine/application/run/src/check/tests/units.rs`, for `units_nest`, and `crates/contexts/engine/application/run/src/check/tests/grants.rs`, for `unused` and `overridden`, neither refusing; `crates/hosts/ordy/tests/it/checked/declared/findings.rs`, for every kind of finding of units written, read back by the program's own reader and rendered, each `code` a rule's id or the table's match; `crates/contexts/engine/domain/declarations/tests/it/units.rs`, for what `not_exhaustive`, `same_name` and `matches_nothing` are of units, and `what_a_units_finding_echoes_is_written_from_the_top`, for the canonical form of each pattern of a `[[units]]`; `crates/hosts/ordy/tests/it/checked/declared/nothing.rs`, for what the program writes of them, the pattern in `name`, in its canonical form, and none for the rule's own; `crates/formats/src/record/tests/declared.rs`, for each field written, read back and refused, `name` among them |
| 3.1, and `refuses` | `crates/contexts/engine/application/run/src/check/tests/named.rs`, for a run that refuses a new certain breach and a rule not judged, and not a new possible one; `crates/faces/cli/src/check/tests.rs`, for an exit and a rendering that follow `refuses` against the rules' modes and counts |
| 2.2, 7.2 | `crates/formats/src/record/tests/bounded.rs`, for each part's counts held to its items, and a part that names more than 20; `crates/contexts/engine/application/run/src/check/tests/named.rs`, for what `check` names |
| 1.2 | `tools/replay/src/records/tests.rs`, which reads a file of records and refuses a line that is not one |
| the example of section 1 | `crates/formats/src/record/tests/schema.rs`, which reads the example from this page, with the reader and against the committed schema |
| 4.3 | `crates/formats/src/record/tests/read.rs`, with 6.4 |
| 5.1 | `crates/formats/src/record/tests/schema.rs`, for the number in the file's name and the format that the schema states; `crates/formats/src/record/tests/read.rs`, for the plain spelling and each spelling that is not; `crates/formats/src/record/tests/schema.rs`, for a record that writes the version `0.0`, which meets `record.v0.json` and which the reader refuses |
| 5.2 to 5.4, 5.6 | `crates/formats/src/record/tests/read.rs` |
| 5.5 | `OUT-003`: `cargo xtask gen` refuses each such change to the committed schema, and `cargo xtask verify` judges the committed schema that a change touches against the base's, as for the output; for another meaning, no test: it is the rule for whoever changes the format |
| section 6 | `crates/formats/src/record/tests/read.rs`, a record planted for each statement; `crates/formats/src/record/tests/held.rs`, for 6.5 to 6.8, among them a cause that goes back and one that names a place twice; `crates/formats/src/record/tests/declared.rs`, for 6.9, a finding of units coded by its match and one below its rule's line among it; `crates/formats/src/record/tests/bounded.rs`, for 6.2, 6.3 and 6.7 where a part names fewer than it counts |
| 7.1 | `crates/formats/src/record/tests/read.rs` |
| 4.1 | no test: definitions, which no answer of this version gives, but `new` and `owed`, the states of [`rules.md`](rules.md) |
| 4.2 | `crates/contexts/engine/application/run/src/check/tests/rules.rs` and `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for the cause of a new breach as places of its chain and its span, against one base and against two; `crates/contexts/engine/application/run/src/check/tests/named.rs`, for the span of two imports that close one cycle, and of a breach that is named for none; `crates/contexts/engine/domain/rules/tests/it/leads.rs`, for the import that a breach is named for; `crates/hosts/ordy/tests/it/checked.rs`, for the hop that uncommitted work adds |
| 4.4 | `tools/replay/src/records/tests.rs`, for each form of a name from the top; `tools/replay/src/records/tests/roots.rs`, for a name under the deepest root that gives it one, for the roots as they are given, for a stub, and for each file of a made-up codebase against the reference model's module name; `tools/replay/src/command/tests/roots.rs`, for the roots that a comparison is given; `tools/replay/src/command/tests/outcomes.rs`, for a breach spelled by paths against one spelled by modules |
| 4.5 | `tools/replay/src/records/tests.rs`, for a module's dotted name, and for the findings that name their member by a unit's name |
| 4.6 | `tools/replay/src/records/tests.rs`, for each part that is refused, in a fingerprint's two names and in a hop's two files, of a record's first finding and of a later one; `tools/replay/src/records/tests/roots.rs`, for a path that no root holds, for an `__init__.py` in its root, and, against the reference model, for the whole list of Python's keywords and for every character as the first of a part and as a later one; `tools/replay/src/explained/tests.rs`, for an explanation's name |
| 8.1, 8.5 | `tools/replay/src/compare/tests/sides.rs` and `tools/replay/src/compare/tests/differences.rs`, for a commit that a record alone answers; `tools/replay/src/explained/tests.rs`, for an explanation that names a commit and no rule |
| 8.2, 8.6 | `tools/replay/src/compare/tests/differences.rs` and `tools/replay/src/compare/tests/explanations.rs` |
| 8.3, 8.4 | `tools/replay/src/compare/tests/explanations.rs`, which plants each place where the records say less beside an explanation of it, and the three pairs of a rule with no verdict on one side or both; `tools/replay/src/command/tests/grain.rs` and `tools/replay/src/command/tests/proofs.rs`, for a pair, a direct import and a shortest proof on each side of 8.11 to 8.16, each beside an explanation of it; `tools/replay/src/compare/tests/grain.rs`, for an explanation of a chain that is not valid, and of a shortest proof that is longer |
| 8.7 | `tools/replay/src/compare/tests/differences.rs`, `tools/replay/src/import_linter/tests.rs` and `tools/replay/src/command/tests/grain.rs`, for both orders; `tools/replay/src/command/tests/outcomes.rs`, for both spellings; `tools/replay/src/explained/tests.rs` and `tools/replay/src/compare/tests/acyclic.rs`, for an explanation's fingerprint and its order; `tools/replay/src/records/tests.rs` and `tools/replay/src/command/tests/outcomes.rs`, for a file and its stub; `tools/replay/src/compare/tests/sides.rs`, for an acyclic pair given twice |
| 8.8 | `tools/replay/src/compare/tests/sides.rs` and `tools/replay/src/command/tests/failures.rs` |
| 8.9 | `tools/replay/src/import_linter/tests.rs`, for a pair read as the module that imports and then the module imported; for the table, no test: it says how import-linter names a pair, and a comparison reads the two names whatever the type |
| 8.10 | `tools/replay/src/compare/tests/grain.rs`, name for name; `tools/replay/src/command/tests/grain.rs`, for a pair's own modules, a module beneath each, two pairs at once, one module named twice, a name that is longer by letters alone, and a stub |
| 8.11, 8.12 | `tools/replay/src/command/tests/grain.rs`; `tools/replay/src/compare/tests/grain.rs`, for a pair and a finding that are each told once |
| 8.13, 8.14 | `tools/replay/src/command/tests/proofs.rs`; `tools/replay/src/import_linter/tests.rs` and `tools/replay/src/records/tests.rs`, for a direct import as each side lists it |
| 8.15 | `tools/replay/src/records/tests.rs`, for each way in which a chain is not valid, a file's chain that starts in another file among them; `tools/replay/src/command/tests/proofs.rs`; `tools/replay/src/compare/tests/grain.rs`, for a rule that the oracle did not judge and one that it does not answer; `tools/replay/src/command/tests/grain.rs`, for an acyclic rule, at a commit where the oracle answers it and at one where it does not |
| 8.16 | `tools/replay/src/command/tests/proofs.rs`, for a shortest proof that is as long, longer, absent and shorter; `tools/replay/src/compare/tests/grain.rs` |
| 8.17 | `tools/replay/src/command/tests/proofs.rs`, for records proved by other chains than the oracle's; `tools/replay/src/import_linter/tests.rs`, where a chain is read as how many imports it holds and nothing else |
| 8.18 | `tools/replay/src/command/tests/grain.rs`, also for a rule that the oracle answers at one commit alone; `tools/replay/src/compare/tests/grain.rs`, for a rule whose type the oracle states otherwise at the commit in hand; `tools/replay/src/import_linter/tests.rs`, for the proofs of an acyclic pair, which are not read |
| 8.19 | `tools/replay/src/command/tests/grain.rs`, for two records that differ in every other field |
| 8.20 | `tools/replay/src/import_linter/tests.rs`, for each number counted otherwise and each header that does not give both; `tools/replay/src/command/tests/report.rs`, for answers cut at a commit's end |
| 8.21 | `tools/replay/src/command/tests/report.rs`, for `invalid` beside `not_judged`, and for `error` in its place; `tools/replay/src/import_linter/tests.rs` |
| 8.22 | `tools/replay/src/command/tests/proofs.rs`, for a unit's finding where the oracle lists direct imports, alone and beside a file's, at a later commit and under another pair, for one where it lists none, and for a stub, which is a file; that a rule is judged at the grain of files, no test: it is the rule for whoever writes the records |
| 8.23 | `tools/replay/src/records/tests.rs`, for each of the two parts, and for `owed` and `paid`, which are read |
| the example and the tables of section 9 | `crates/formats/src/decision/tests/schema.rs`, which reads the example from this page, with the reader and against the committed schema, and holds the schema to each table's fields and words; `crates/formats/src/decision/tests/read.rs`, for a decision with every field, one of everything, an empty `changed` and `tests`, and each word of each `by` |
| 9.1 | `crates/formats/src/decision/tests/schema.rs`, for the number in the file's name, the format that the schema states, a field added, and the version `0.0`, which meets the schema and which the reader refuses; `crates/formats/src/decision/tests/read.rs`, for the plain spelling, a field that the reader does not know, a value outside its set, and the depth |
| 9, for `at_least`, `chain`, `paths` and `working` | `crates/formats/src/decision/tests/written.rs`, for a record that holds each, read back and held to the schema, one that leaves `at_least` out, a hop that is not `recorded` and holds no `when`, and one that is `recorded` and holds `line` or `when`, each refused by the reader and the schema, a decision of the working tree, which holds `working`, and one of a commit, which does not, and a `working` that is no boolean, which the reader refuses; `crates/formats/src/decision/tests/schema.rs`, for the table |
| 9.2 | `crates/formats/src/decision/tests/held.rs`, for a test that is a `conftest.py`; which test files hold tests that a run collects, no test: it is not promised |
| 9.3 | no test: a definition, which a comparison holds by 10.4 and 10.5 |
| 9.4 | `crates/formats/src/decision/tests/held.rs`, a record planted for each statement, each test owed at least held as a test is, and the order in which they are refused; `tools/replay/src/decisions/tests/read.rs`, for each refused at its line of a file of records |
| 9.5 | `crates/formats/src/decision/tests/read.rs`; `tools/replay/src/decisions/tests/compared.rs`, for records that list their paths and tests in another order |
| 10.1 | `tools/replay/src/decisions/tests/less.rs`, for a decision that no record answers; `tools/replay/src/decisions/tests/compared.rs`, for a decision that a record alone answers; `tools/replay/src/decisions/tests/read.rs`, for a side that answers one base and commit twice |
| 10.2 | `tools/replay/src/decisions/tests/nothing.rs`, for answers cut at a decision's end and in a line, answers that hold more lines than the first line counts, and a decision that the oracle could not make, also on a line that holds a whole decision; `tools/replay/src/decisions/tests/read.rs`, for a first line that is absent or of another version |
| 10.3 | `tools/replay/src/decisions/tests/nothing.rs`, for another recording, for a recording on one side alone, and for a decision of a working tree on either side |
| 10.4 | `tools/replay/src/decisions/tests/compared.rs`, `tools/replay/src/decisions/tests/less.rs` and `tools/replay/src/decisions/tests/more.rs`, for each outcome of a decision and of a comparison |
| 10.5 | `tools/replay/src/decisions/tests/less.rs`, which plants each place where the records say less, each beside an explanation that names it, and an explanation of a test at every decision that covers an extra and names a lack |
| 10.6 | `tools/replay/src/decisions/tests/more.rs`, for a test explained at its decision and at every decision, everything explained by its decision, a test explained at another decision and by its decision alone, and an explanation that covers nothing; `tools/replay/src/decisions/tests/explained.rs`, for each line that the explanations' reader refuses |
| 10.7 | `tools/replay/src/decisions/tests/compared.rs`, for another producer, other words of `by` and `says`, other grounds of everything, and another order |
| 10.8 | `tools/replay/src/decisions/tests/nothing.rs`, for an empty side, sides that share no decision, and base and commit swapped |
