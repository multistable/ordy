# The configuration

What a codebase declares of itself in its configuration: the file that holds it, the tables and the keys that it may hold, what each key holds, and what is refused of it. The rules that it declares are those of section 12 of [`rules.md`](rules.md); its table `impact`, the repository's policy of selection, is that of section 7 of [`impact.md`](impact.md), read beside them; [`check.md`](check.md) says where `check` looks for it and how it refuses; [`migrate.md`](migrate.md) how import-linter's contracts are written as one; and [`versioning.md`](../versioning.md) what a version of ordy promises of it. Section 7 names what holds each statement.

## 1. Where it stands

1. A codebase has one **configuration**, or none: the file `ordy.toml` at the repository's top, or the table `[tool.ordy]` of the `pyproject.toml` there (3.2 of [`check.md`](check.md)). What this page says of the configuration's top is said of the whole of `ordy.toml`, and of that table: `[[forbid]]` in the one is `[[tool.ordy.forbid]]` in the other. Beside it, the **root**, a codebase may have **local files**, each an `ordy.toml` in a folder beneath the top, which add to the unit whose folder holds them (section 8).
2. The file is written in TOML, and read by a reader of TOML: what that reader refuses is refused in its words.
3. An empty configuration declares nothing, and a check with it answers what a check with none does.

A configuration:

```toml
format_version = 1

[[forbid]]
id = "domain-loads-no-client"
from = "shop/domain"
to = ["shop/clients", "ext:httpx"]
why = "The domain states its rules in its own words."
fix = "Ask through a port, and let the application hand the client in."

[[forbid]]
id = "web-names-no-store"
from = "shop/web"
to = "shop/store"
direct = true

[[acyclic]]
id = "packages-stand-apart"
members = "shop"
when = "at-import"
mode = "report"
```

## 2. What it holds

1. The configuration is a table of **keys**, each once, with its value; `[[forbid]]` and `[[acyclic]]` each hold tables of their own, one for each rule, and `[[units]]` one for each match of units, and each of those is a table of keys too.
2. Each `[[forbid]]` and each `[[acyclic]]` **declares** one rule: a forbid (1.5 of [`rules.md`](rules.md)) or an acyclic rule (1.6 there). A rule has an id, a `why` and a `fix`, and no title of its own. Its grain has no key: it is the sort of its subject, a set of files judged file by file and a set of units unit by unit (1.3 and 12.1 there). The rule is declared at the file, and at the line of the header of its table.
3. A key that a table may leave out, and leaves out, says what the column "Left out" of section 3 says.
4. Each `[[units]]` declares the units that its match names, their layers and levels, and the rules that they make, with no id of their own: each rule's id is its unit's name and its kind, as `sales/layers/domain` (section 13 of [`rules.md`](rules.md)).
5. Each `[templates.<name>]` declares a template: keys that each unit of a `[[units]]` that applies it is given, and rules that each such unit is given, each with the id `<unit>/<id>` (section 14 of [`rules.md`](rules.md)).
6. Each `[[exceptions]]` and each `[[accept]]` sets aside, beside it, what of one rule its two ends name: an exception the imports that it masks of that rule, an accept the breaches of it that it takes on (section 9, and section 16 of [`rules.md`](rules.md)).

## 3. The keys

The configuration's top:

| Key | Holds | Left out |
|---|---|---|
| `format_version` | a whole number: the version of this format, `1`; `0`, the version before it, is read as `1` is | it is `1` |
| `decline` | an array of the ids of default rules that the check does not judge (12.8 of [`rules.md`](rules.md)) | no default rule is declined |
| `forbid` | an array of tables, one for each forbid | none is declared |
| `acyclic` | an array of tables, one for each acyclic rule | none is declared |
| `units` | an array of tables, one for each match of units (section 13 of [`rules.md`](rules.md)) | none is declared |
| `templates` | a table of templates, each a table under its name, one part of lower-case letters, digits and `-` (section 14 of [`rules.md`](rules.md)) | none is declared |
| `impact` | a table: the repository's policy of selection, whose keys are those of 7.3 of [`impact.md`](impact.md) | the policy that states nothing |
| `exceptions` | an array of tables, one for each exception (section 9) | none is declared |
| `accept` | an array of tables, one for each accept (section 9) | none is declared |
| `roots` | an array of folders, one at least, each by its path from the top as the profile writes it, `.` for the top: the codebase's roots, in the order of Python's path, in place of those that its projects state or that are inferred (1.16 of [`graph.md`](graph.md)); a folder given twice is one root, at its first place (1.20 there) | the projects state the roots, or they are inferred (1.17 there) |

A `[[forbid]]` and an `[[acyclic]]`:

| Key | Of | Holds | Left out |
|---|---|---|---|
| `id` | both | the rule's id (3.2) | refused |
| `from` | `[[forbid]]` | a set (section 4): its members | refused |
| `to` | `[[forbid]]` | a set: the second set, which no member may load, or name | refused |
| `members` | `[[acyclic]]` | a set: its members | refused |
| `avoiding` | `[[forbid]]`, `[[acyclic]]` | a set: the set to avoid (1.32 of [`rules.md`](rules.md)) | it avoids nothing |
| `direct` | `[[forbid]]` | `true` or `false`: whether the rule judges what its members name, and not what they load (1.13 of [`rules.md`](rules.md)) | `false` |
| `when` | both | `at-import`, `loaded` or `mentioned`: the point up to which the rule follows the edges (1.9 of [`rules.md`](rules.md)) | 12.3 of [`rules.md`](rules.md) |
| `mechanisms` | both | an array of the labels of the mechanisms that the rule follows (2.7 of [`graph.md`](graph.md)): `import statement`, `parent package`, `conftest`, `string`, `declared`, `basedir`, `discovery` and `child program` | every mechanism |
| `tests` | both | `true` or `false`: whether the rule judges the test files too (1.11 of [`rules.md`](rules.md)) | `false` |
| `universe` | both | a set: the universe that the rule names (1.18 of [`rules.md`](rules.md)) | the source files, or every file with `tests = true` |
| `mode` | both | `hold` or `report`: whether a new breach that is certain refuses the change (12.6 of [`rules.md`](rules.md)) | `hold` |
| `possible` | both | `report` or `hold`: whether a new breach that is possible refuses it too | `report` |
| `why` | both | a text: why the rule holds | a finding says none |
| `fix` | both | a text: what to do with a breach | a finding says none |

A `[[units]]`:

| Key | Holds | Left out |
|---|---|---|
| `match` | a path or a glob from the top, or an array of them: the folders and modules that are its units (13.1, 13.2 of [`rules.md`](rules.md)) | refused |
| `name` | a text whose `*` take, in order, the parts that the match's `*` stand for: each unit's name | the parts that the match's `*` stand for, joined by `/`, or the path's last part |
| `template` | a text: the name of the template that the units are given (14.1 of [`rules.md`](rules.md)) | none |
| `layers` | an array, top first, of the unit's layers: each a path inside the unit; an array of such paths, peers that may not load each other; or a table whose `open` holds such paths, peers that may (13.3, 13.6 of [`rules.md`](rules.md)) | no layer |
| `levels` | an array, top first, of the match's units by their names, written as `layers` writes paths (13.7 of [`rules.md`](rules.md)) | no level |
| `when` | a table of `layers` and `levels`, each a point: what the rules of each count (13.8 of [`rules.md`](rules.md)) | `loaded` |
| `mechanisms` | a table of `layers`, `levels`, `reads` and `publishes`, each an array of the labels that a forbid's `mechanisms` takes: the mechanisms that the rules of each follow (13.8 of [`rules.md`](rules.md)) | every mechanism |
| `reads` | a set, or an array of them, each read from the unit's folder: what the unit may name outside it (13.4 of [`rules.md`](rules.md)) | nothing outside it |
| `publishes` | a set, or an array of sets and of tables of `path` and `to`, each read from the unit's folder: what of the unit outsiders may name, and, of a table, what of it, `path`, the units or folders of `to` alone may name (13.5, 13.12 of [`rules.md`](rules.md)) | nothing of it |
| `open` | `true` or `false`: whether the unit has no rule of what it reads and publishes | `false` |
| `exhaustive` | `true`, `false`, or a table whose `except` holds the children of the unit that need no layer, each spelled as a layer is, a module with no `.py` (13.9 of [`rules.md`](rules.md)) | `false` |
| `mode`, `possible` | as a rule's: what the unit's rules do with a new breach | `hold`, `report` |
| `why`, `fix` | a table of `reads`, `publishes`, `layers`, `levels` and `exhaustive`, each a text: the words of the rules, and of the findings, of that kind | none |

A `[templates.<name>]` holds the keys of a `[[units]]` but `match`, `name`, `template` and `levels`, its texts read from each unit's folder (14.2 of [`rules.md`](rules.md)). Each is as the table above says, but for four that hold no `levels`; those four, and the template's own, are:

| Key | Holds | Left out |
|---|---|---|
| `when` | a table of `layers`, a point: what the rules of the layers count (13.8 of [`rules.md`](rules.md)) | `loaded` |
| `mechanisms` | a table of `layers`, `reads` and `publishes`, each an array of the labels that a forbid's `mechanisms` takes: the mechanisms that the rules of each follow (13.8 of [`rules.md`](rules.md)) | every mechanism |
| `why`, `fix` | a table of `reads`, `publishes`, `layers` and `exhaustive`, each a text: the words of the rules, and of the findings, of that kind | none |
| `exceptions` | a table of `reads`, `publishes` and `layers`, each a whole number, 0 or more: the most exceptions that each unit's rule of that kind may have (14.3 of [`rules.md`](rules.md)) | 0 for each |
| `forbid` | an array of tables, each a forbid that the template gives each unit: the keys of a `[[forbid]]`, its sets read from the unit's folder, and `exceptions`, a whole number, 0 or more (14.4 of [`rules.md`](rules.md)) | it gives none |
| `acyclic` | an array of tables, each an acyclic rule that the template gives each unit, as `forbid` | it gives none |

1. The keys of each table are a closed set, those of `impact` among them, and no key is passed over in silence. A key that its table does not hold is refused, by its **path**: at the top, the key; in a rule's table, the table's name, its place among the tables of that name in the order of the file, from 1, in brackets, a dot, and the key, as `forbid[2].form`; in `impact`, as 7.8 of [`impact.md`](impact.md) writes it, as `impact.owes[2].test`. A table's sub-table is named by its key after the table's, as `units[1].when.layer`; a template's key after `templates.`, its name and a dot, as `templates.context.layers` and `templates.context.forbid[1].from`. The tables that a later version reads, `bound` and `doors`, are such keys at the top.
2. An **id** is one part: lower-case letters of ASCII, digits and `-`, opening with a letter or a digit, such as `domain-loads-no-client`. It is never a path, so that it stays the same when files move. No two rules of a configuration have one id, and no two rules of one template. `reads`, `publishes`, `layers` and `levels` are kept for a later version, and a default rule's id holds a `/`, so that no declared rule has one.
3. Each key holds a value of one shape. A value of another is refused, and never read as one of the right shape: `"true"` is no boolean.

## 4. The sets

1. A set is the text of a selector (section 8 of [`selector.md`](selector.md)), or an array of such texts, one at least, which names the union of their sets.
2. A path in it is read from the repository's top: `shop/domain` and `//shop/domain` name one folder.
3. `unit:` names the units that the configuration's `[[units]]` declare; where none declares the unit, a rule that holds it is told so by a finding of the declarations (12.11 of [`rules.md`](rules.md)).
4. The set of `universe` names files by paths, units, kinds and the operators that follow no edge (1.19 of [`rules.md`](rules.md)).

## 5. What is refused

A configuration with a fault is refused before any graph is asked, and no rule of it is judged.

| What the text holds | Refused |
|---|---|
| a key that its table does not hold, at the top, in a rule's table or in `impact` (3.1) | `unknown_key` |
| a file that is no TOML | `invalid_configuration` |
| an `impact` that is no table, or a policy that 7.8 of [`impact.md`](impact.md) refuses | `invalid_configuration` |
| a value of another shape than its key's (3.3) | `invalid_configuration` |
| a `[[forbid]]`, an `[[acyclic]]`, an `[[exceptions]]` or an `[[accept]]` without a key that it must hold | `invalid_configuration` |
| an `id` that is no id, one kept for a later version, or one that an earlier rule has (3.2) | `invalid_configuration` |
| a text that writes no selector | `invalid_configuration` |
| an empty array in a set or in `mechanisms`, and an empty text in a set, a `why` or a `fix` | `invalid_configuration` |
| a `universe` that follows edges, or that names no file (4.4) | `invalid_configuration` |
| a rule with both `tests` and `universe` | `invalid_configuration` |
| a word that `decline`, `when`, `mechanisms`, `mode` or `possible` does not take | `invalid_configuration` |
| an exception that holds `mark`, which marks itself (9.3) | `invalid_configuration` |
| an end of an exception or an accept, `from` or `to`, named by a set that follows edges or names `self` or `siblings(self)`, and a `from` that names an external package or missing names (9.2) | `invalid_configuration` |
| a rule with `mode = "report"` and `possible = "hold"`, which would refuse a possible breach and let a certain one through | `invalid_configuration` |
| a `format_version` other than `0` and `1` | `invalid_configuration` |
| a `match` that is no path or glob, a `name` with more `*` than its match, a layer, or a path of `exhaustive.except`, that is no path inside its unit, and a text of `reads`, `publishes`, a `path` or a `to` of `publishes`, or `exhaustive.except` that writes no selector from the shallowest unit that a path of the match may name, each part with a `*` standing for one part and `**` for none | `invalid_configuration` |
| two rules of one id that units of other names make, a name holding a `/`, a layer being a path or a template giving the rule, and a local file's rule of the id of a rule that its unit's template gives, found on the head's paths (13.9 and 15.3 of [`rules.md`](rules.md)) | `invalid_configuration` |
| a layer, or a level's name, written twice in its key | `invalid_configuration` |
| a template's name that is not one part of lower-case letters, digits and `-`, a `template` that names no template, and a template that no `[[units]]` applies | `invalid_configuration` |
| `layers` that a `[[units]]` and its template both state; a key of a `[[units]]` that loosens its template's value, stated or left at its default: `mode` or `possible` of `report` beside `hold`, a key of `when` at a point before the template's, `mechanisms` that lack a label of the template's, `open = true` beside a closed template, and an `exhaustive` that excepts a child that the template's does not; and a `possible = "hold"` that one states under the other's `mode = "report"` (14.2 of [`rules.md`](rules.md)) | `invalid_configuration` |
| a limit of `exceptions` below 0 | `invalid_configuration` |
| a text of a template's rule that writes no selector from the shallowest unit that a path of a match that applies the template may name, as a text of `reads` | `invalid_configuration` |
| an entry of `publishes` that is a table without `path` or `to`, and a text of a `to` that names no unit and no folder: a path or a glob whose last part names a module's file, by `.py` or `.pyi`, or a set that is no path and does not name units | `invalid_configuration` |
| a key of a local file that stands in the root alone: `roots`, `decline`, `units`, `templates` or `impact` (section 8) | `invalid_configuration` |
| a `roots` that is no array, or an empty one; a folder of it that is no text, an empty text, a path written from the system's root, one that climbs above the top, or one written otherwise than the profile writes it, as `./src` or `src/` for `src`; and a folder that is no folder of the tree, or under which no file of the codebase stands, so that the codebase would not be read (1.19 of [`graph.md`](graph.md)) | `invalid_configuration` |

1. Each refusal names the file, the line of the fault, and what to write. An unknown key's names the key by its path, its line, and the key of its table spelled **nearest** to it, by its path: of the table's keys that differ from it by the fewest changes of one character, the first in the order of section 3, or of 7.3 of [`impact.md`](impact.md) in `impact`. There is always one. A text of the file that the refusal quotes is cut after its first 48 characters, with `…` in place of the rest, so that what to write stands whole.
2. Every key is closed before any value is read. Where a configuration has several faults, the refusal is of its first unknown key, of the top, of a rule or of `impact`, in the order in which the file writes the keys; where it has none, of the fault of the top or of a rule on the first line that holds one, an `impact` that is no table and a fault of the value of `roots` among them; and then of the policy's, as 7.8 of [`impact.md`](impact.md) orders them. A folder of `roots` is held to the tree last, each in the order written.
3. Every command that builds a graph builds it under the roots that `roots` gives, so that its graphs are a check's: a profile, a question, `impact`, `rules freeze`, `rules migrate`, `init`, and `check` in the compatible reading as `check` does. A profile, a question and `check` in the compatible reading read that key alone, every other key passed over: each is refused `two_configurations` where both files hold a configuration (3.3 of [`check.md`](check.md)), and `invalid_configuration` where `ordy.toml` does not read as TOML, where a file holds `tool.ordy` in another shape than a table, or is a link that the reading leaves out, where `ordy.toml` is a folder, and where `roots` is at fault, as this section says; a fault of any other key, a rule's among them, refuses none of them: `check` says it. A top's `pyproject.toml` that does not read as TOML holds no configuration for them: its project is passed over, as 1.19 of [`graph.md`](graph.md) says, and the profile names it so, while `check` refuses it (3.4 of [`check.md`](check.md)).

## 8. Local files

1. A **local file** is an `ordy.toml` in a folder beneath the repository's top, among the head's files as the tree reads them through their links (1.33 of [`graph.md`](graph.md)) and outside every environment (1.80 there): a file that the codebase's reading leaves out is no local file, and neither is a `pyproject.toml` there told (8.5), so that a package installed in a virtual environment, with its own `ordy.toml`, declares nothing. It is read as the root is (section 1), and declares of the unit whose folder it stands in, beside the root (section 15 of [`rules.md`](rules.md)). A local file is read on the head alone, as every declaration is.
2. Its top holds the keys of the table below, and no other: its texts are read from its folder, so that `.` is the folder, `..` the folder that holds it, and a path that opens with `//` is read from the top.

| Key | Holds | Left out |
|---|---|---|
| `format_version` | a whole number: the version of this format, `1`; `0`, the version before it, is read as `1` is | it is `1` |
| `reads` | as a `[[units]]`'s: a set, or an array of them, read from the file's folder: more of what its unit may name outside it | it adds nothing |
| `publishes` | as a `[[units]]`'s: sets and tables of `path` and `to`, read from the file's folder: more of what of its unit outsiders may name | it adds nothing |
| `forbid` | an array of tables, each with the keys of a `[[forbid]]` (section 3), its sets and its `universe` read from the file's folder: a rule of its unit | none is declared |
| `acyclic` | an array of tables, each with the keys of an `[[acyclic]]`, as `forbid` | none is declared |
| `exceptions` | an array of tables, each with the keys of section 9, its ends read from the file's folder | none is declared |
| `accept` | an array of tables, each with the keys of section 9, as `exceptions` | none is declared |

3. `roots`, `decline`, `units`, `templates` and `impact` stand in the root alone: a local file that holds one is refused `invalid_configuration`, at its line. Any other key that the table does not hold is refused `unknown_key`, by its path as 3.1 writes one at the top, as `reads`, `publishes.path` or `forbid[1].form`, with the nearest key of its table.
4. A local file is refused for each fault of section 5 that its keys can hold, at its file and its line, as the root is, and 5.2 orders its faults. The root's faults refuse the check before any local file's, and the local files' are read in the order of their paths.
5. A `[tool.ordy]` of a `pyproject.toml` beneath the top, outside every environment, is not read and is told: a configuration beneath the top is written in an `ordy.toml` alone (15.1 of [`rules.md`](rules.md)).

## 9. Exceptions and accepts

1. An `[[exceptions]]` and an `[[accept]]` each stand beside the rule that they set aside, in the root or in a local file (16.1 of [`rules.md`](rules.md)), and hold the keys of the table below, each of which they must hold.

| Key | Of | Holds |
|---|---|---|
| `rule` | both | a text: the id of the rule that it sets aside, in the root the rule's whole id, and in a local file its id after the name of the file's unit and `/`, as `names-no-http` or `layers/domain` |
| `from` | both | a set (section 4), read from the file's folder: the first end, the files that an import or a breach starts from |
| `to` | both | a set, read from the file's folder: the second end, the files, external packages and missing names that an import or a breach ends at |
| `why` | both | a text: why |
| `owner` | `[[accept]]` | a text: who owes the breaches that it takes on |

2. Each end is named by a set that follows no edge: paths, units and kinds and the operators that follow none, as a universe is (1.19 of [`rules.md`](rules.md)), and in `to` external packages, by `ext:`, and missing names, by `missing:`, too. A set that follows edges, or names `self` or `siblings(self)`, and a `from` that names an external package or missing names, are refused `invalid_configuration`, at the key's line, since an import starts at a file and its ends are read on every graph alike.
3. An exception is design: it masks the imports, and the missing imports, from its `from` to its `to` that its rule follows, which the rule then does not judge, whether the base declares it or the change adds it, and it must match a breach of its rule, or a step of one, on the head (16.2 and 16.7 of [`rules.md`](rules.md)). Debt is an accept's: an exception that holds `mark` is refused `invalid_configuration` at the key's line, and one that holds `mark = "debt"` is told to stand as an `[[accept]]` with `rule`, `from`, `to`, `why` and `owner`. An accept that the base declares too, of the same rule with the same two ends in the same file, is **standing**, and takes on only the breaches that the base owes, so that a change adds no debt under it (16.6 there).

A local file's exception and accept, beside the rule that it declares:

```toml
[[forbid]]
id = "names-no-http"
from = "."
to = ["ext:httpx", "ext:requests"]
direct = true

[[exceptions]]
rule = "names-no-http"
from = "client.py"
to = "ext:httpx"
why = "The client is the one module that speaks HTTP."

[[accept]]
rule = "names-no-http"
from = "legacy/fetch.py"
to = "ext:requests"
why = "The old fetch moves behind the client next."
owner = "billing"
```

## 10. The schemas

1. Each of the two files has a **schema**, in JSON Schema, for a program that reads TOML into JSON's values and judges a file as it is written: [`configuration.v1.json`](../../crates/formats/schemas/configuration.v1.json) for the configuration, the whole of `ordy.toml` or what `[tool.ordy]` holds, and [`local-file.v1.json`](../../crates/formats/schemas/local-file.v1.json) for a local file. The number in its name is the `format_version` that it states. A schema states each key of its file and of every table there, with the meaning that this page, or [`impact.md`](impact.md), gives it, what the key holds, and which keys a table must hold, and it closes each table.
2. Both are written from the keys that the program reads, so that a key is in both or in neither. A configuration, or a local file, that the program reads meets its schema. One does not meet it that the program refuses for a key that its table does not hold, the `mark` of an exception and a key of the root alone among them, or one that the table lacks; for a value of another shape, a word or a number that its key does not take, an array or a text that is empty where it may not be, a blank `why` of `impact`, or a name or an id that is no one part or is kept for a later version; or for its `format_version`.
3. A file that meets its schema may still be refused, or told a finding, for what no schema of it states:
   - what a text writes: the grammar of a selector, a path, a glob, a layer or a unit's name, a set that a `universe`, an end or the `to` of `publishes` may not be, and whatever of these names nothing on the head;
   - what one key says beside another: two rules of one id; a layer or a level written twice; a rule with both `tests` and `universe`; `possible = "hold"` under `mode = "report"`; a `name` with more `*` than its `match`; a `template` that names none, one that no `[[units]]` applies, and a key that loosens or replaces its template's; and `up` beside `as = "package"` in `impact`;
   - what JSON does not write as TOML does: a date or a time, and `nan`, which JSON has no value for, and which a program may give as a text or a number; whether a whole number is written with a point, as `1.0`, which a key of a whole number refuses; and one of more than 64 bits.

## 6. What is not promised

- The words of a refusal's `why`.
- The tables and the keys that a later version reads: bounds and doors; and, in a local file, `[[units]]`, `open` and the other keys of a `[[units]]`. A key that this version refuses may be one of them.
- What a later version says of a `format_version` that this one refuses.
- Which version of TOML the reader reads, past what TOML 1.0 states.

## 7. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.3 | `crates/contexts/engine/application/run/src/check/tests/configured.rs`, for an `ordy.toml`, a `[tool.ordy]`, and each empty; `crates/hosts/ordy/tests/it/checked/declared.rs`, for one rule in each of the two files, read by the program |
| 1.2 | `crates/contexts/engine/infrastructure/project-files/src/tests/table.rs`, for each shape of a value, the line of each, and a file that is no TOML |
| the example configuration of section 1 | `crates/hosts/ordy/tests/it/checked/declared.rs`, which reads it from this page and checks a repository with it |
| section 2, section 3's tables, 3.2, section 4 | `crates/contexts/engine/domain/declarations/tests/it/held.rs`, where the reading is held equal to the reference model's on drawn configurations; `tools/ordy-model/src/declarations/tests.rs`, for each key on configurations written by hand; `crates/hosts/ordy/tests/it/checked/declared/keys.rs`, for what each key changes of the program's answer; `crates/hosts/ordy/tests/it/checked/declared.rs`, for a set that holds `unit:` (4.3); `crates/hosts/ordy/tests/it/checked/declared/cases.rs`, for the root files of the cases U13 and U14, whose sets are arrays of paths |
| 3.1, 3.3, section 5's table, 5.1 | `crates/contexts/engine/domain/declarations/tests/it/refused.rs`, for the words of each, and each label that `mechanisms` takes; `tools/ordy-model/src/declarations/tests.rs`, for each fault at its line; `crates/hosts/ordy/tests/it/checked/declared/refused.rs`, for each row refused by the program; `crates/contexts/engine/application/run/src/check/tests/configured.rs`, for an unknown key at the top and under `[tool.ordy]` with its line and the nearest; `crates/contexts/engine/application/run/src/impact/tests/policed.rs`, for the paths of `impact` |
| section 3's `[[units]]` table, 4.3, section 5's row of units | `crates/contexts/engine/domain/declarations/tests/it/held/units.rs`, where the reading of drawn `[[units]]`, and the refusal of each that the model refuses, at its line, are held equal to the reference model's, `tools/ordy-model/src/declarations/units.rs`; `crates/contexts/engine/domain/declarations/tests/it/units.rs`, for a `[[units]]` read and resolved, and each fault of its row refused at its line; `crates/hosts/ordy/tests/it/checked/declared/refused.rs`, for a key of `[[units]]` refused by its path; the second layer of the case `docs/spec/cases/u12-a-small-library.md`, a `[[tool.ordy.units]]` checked by the program in `crates/hosts/ordy/tests/it/checked/declared/cases.rs` |
| section 3's template table, section 5's rows of templates and of a layer twice | `crates/contexts/engine/domain/declarations/tests/it/held/units.rs`, where drawn templates and the `[[units]]` that apply them are read, or refused at the line of a fault that the model finds there, as the reference model reads them, `tools/ordy-model/src/declarations/templates.rs`; `crates/contexts/engine/domain/declarations/tests/it/templates.rs`, `each_fault_of_a_template_is_refused_with_what_to_write`, for the words of each row and the path of a template's key; `crates/hosts/ordy/tests/it/checked/declared/templates.rs`, for a template written in TOML and a key stated beside its template's, by the program |
| 1.1's local files, section 8, section 5's row of a key that stands in the root alone | `crates/contexts/engine/domain/declarations/tests/it/held/local.rs`, where drawn local files are read, or refused at the line of a fault that the model finds there, as the reference model reads them, `tools/ordy-model/src/declarations/local.rs`; `crates/contexts/engine/application/run/src/check/tests/units/local.rs`, `a_local_file_s_fault_refuses_the_check_at_its_line`, for an unknown key, a key that stands in the root alone and a local rule of its template's id, each at the local file's line, and `each_key_of_the_root_alone_is_refused_in_a_local_file`, for the four, and `a_text_outside_its_unit_a_file_in_no_unit_and_a_table_beneath_the_top_are_told`, for a `[tool.ordy]` beneath the top; `crates/hosts/ordy/tests/it/checked/declared/cases.rs`, for the local file of the case `docs/spec/cases/u02-layered-monorepo.md`, read by the program; `crates/hosts/ordy/tests/it/checked/declared/local.rs`, `the_root_s_faults_refuse_before_a_local_file_s`, for 8.4's order, and `no_file_in_an_environment_is_a_local_file`, for an `ordy.toml` and a `[tool.ordy]` in an environment, unread, and read once the folder is none |
| 5.2 | `crates/contexts/engine/domain/declarations/tests/it/held.rs`, where each broken configuration is refused for its first unknown key, else for a fault that the model finds on its first faulty line, as the model's `refusing` finds it; `crates/contexts/engine/domain/declarations/tests/it/refused.rs`, for an unknown key refused before faults of earlier lines; `crates/hosts/ordy/tests/it/checked/declared/refused.rs`, for an unknown key of a rule and one of `impact`, each where it comes first, by the program |
| section 3's `roots`, section 5's row of `roots`, 5.3, 8.3 of `roots` | `crates/contexts/engine/domain/declarations/tests/it/roots.rs`, for the key read alone, its folders with their lines and a folder given twice, every other key passed over, a rule's fault among them, and each fault of its shape and of its folders at its line, with what to write; `crates/hosts/ordy/tests/it/projects/roots/given.rs`, for the key given in `ordy.toml` and in `[tool.ordy]`, each fault refused at its line by the program, a folder that the tree does not hold, one whose name only begins another's and one under which no file stands among them, a question that reads the key alone, refused for its fault and for an `ordy.toml` that is no TOML, and answered beside a rule's fault and beside a top's `pyproject.toml` that is no TOML, each of which `check` refuses, the key read at a revision with `--at`, a local file that holds `roots`, and a check whose base is read under the head's roots that hold its files; `crates/contexts/engine/domain/declarations/tests/it/refused.rs`, for `roots` as the nearest key of a key spelled near it |
| section 3's `exceptions` and `accept`, 8.2's, 9.1, 9.2, and section 5's rows of an end and of `mark` and 9.3's refusal of `mark` | `crates/contexts/engine/domain/declarations/tests/it/held/local.rs`, where drawn exceptions and accepts of the root and of local files are read, or refused at the line of a fault, as the reference model reads them, `tools/ordy-model/src/declarations/aside.rs`; `crates/contexts/engine/domain/declarations/tests/it/asides.rs`, `an_exception_and_an_accept_are_read_with_their_ends_from_their_file_s_folder` and `each_fault_of_an_exception_or_an_accept_is_refused_with_what_to_write`; `crates/contexts/engine/domain/declarations/tests/it/refused.rs`, for `exceptions` and `accept` as keys of the top, each the nearest of a key spelled near it |
| 9.3 | `crates/contexts/engine/domain/declarations/tests/it/asides.rs`, `each_fault_of_an_exception_or_an_accept_is_refused_with_what_to_write`, for an exception marked `debt`, told the `[[accept]]` to write, and one marked `design`; `crates/contexts/engine/application/run/src/check/tests/units/standing.rs`, for a standing accept and a new one; `crates/contexts/engine/application/run/src/check/tests/units/debt.rs`, for debt grown under a standing accept and taken on by a new one; `crates/contexts/engine/application/run/src/check/tests/units/matching.rs`, for an exception that matches nothing and one into a missing name |
| the version of section 3 and of 8.2 | `tools/ordy-model/src/declarations/tests.rs`, `version_0_and_no_version_are_read_as_version_1_and_another_is_refused`; `crates/hosts/ordy/tests/it/checked/declared/schemas.rs`, `a_rule_file_of_version_0_and_of_none_is_read_as_one_of_version_1`, for the configuration and a local file, by the program |
| 10.1 | `crates/contexts/engine/application/run/src/spell/tests/rule_file.rs`: `each_committed_schema_of_a_rule_file_is_what_the_code_states`, and `each_key_of_the_schemas_says_what_its_page_says_of_it`, which reads the tables of sections 3, 8 and 9 and that of 7.3 of [`impact.md`](impact.md) |
| 10.2 | `crates/contexts/engine/application/run/src/spell/tests/rule_file/agreed.rs`, on the files that the reference model draws and on files drawn from the keys, whole and changed at one place; `crates/hosts/ordy/tests/it/checked/declared/schemas.rs`, for each file that a page or a case shows, and each that `ordy init` and `ordy rules migrate` write |
| 10.3 | `crates/contexts/engine/application/run/src/spell/tests/rule_file/agreed.rs`, where a file drawn from the keys is refused for what the first two lists name alone; `crates/hosts/ordy/tests/it/checked/declared/schemas.rs`, `a_value_that_json_does_not_write_as_toml_does_is_where_a_schema_and_the_program_part`, for the third but `nan` |
