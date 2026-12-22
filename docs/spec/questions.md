# The questions

What `ordy why`, `ordy reach` and `ordy dependents` answer of the graph of a codebase, as [`graph.md`](graph.md) states a graph and [`selector.md`](selector.md) a set: the witness that one set reaches another, and the files and external packages that a set reaches or that reach it, each with how surely. This page states version 1 of the formats of the two results, `chain.v1` and `set.v1`, which are stable, and the three commands that answer them, which are in preview, as [`../versioning.md`](../versioning.md) says.

## 1. The commands

```text
ordy why <from> --to <to> [--when <point>] [--avoiding <selector>] [--only <selector>] [--exclude <selector>] [--at <revision>]
ordy reach <from> [--when <point>] [--avoiding <selector>] [--only <selector>] [--exclude <selector>] [--at <revision>]
ordy dependents <to> [--when <point>] [--avoiding <selector>] [--only <selector>] [--exclude <selector>] [--at <revision>]
```

1. `ordy why` answers with the **witness** (3.14 of [`graph.md`](graph.md)) from the first set to the second, the result of section 2; `ordy reach` with the reach of its set and `ordy dependents` with its dependents (3.1 of [`selector.md`](selector.md)), the result of section 3. The effect of each is `read`.
2. The words after the command's path that are no option, joined by one space, are one selector: the first set of `why` and of `reach`, and the set of `dependents`. Each is read as the process gives it: a word that is not text is refused `invalid_word` (5.6 of [`output.md`](output.md)).
3. `--to`, `--when`, `--avoiding`, `--only`, `--exclude` and `--at` each take one value: the word after the option, or the text after `=` in `--to=<to>`. A value that begins with `-` is given after `=` alone. Each is given once at most. `--to` is taken by `why` alone, which asks for it.
4. The value of `--when` is a point, `at-import`, `loaded` or `mentioned` (2.8 of [`graph.md`](graph.md)): the edges are followed up to it, of every mechanism (2.11 there). With no `--when` the point is `mentioned`.
5. The value of `--to`, of `--avoiding`, of `--only` and of `--exclude` is a selector, and so is the positional: each is read as [`selector.md`](selector.md) section 8 writes one, its relative paths read from the **home**, the current folder's path from the codebase's top (8.16 there). So `ordy reach src/a.py` names the file `a.py` under `src` of the current folder, and `ordy reach //src/a.py` the file at that path from the top.
6. The graph asked is that of the working tree of the git repository that holds the current folder, read as `profile` reads the folder that is its top ([`profile.md`](profile.md) sections 1, 3 and 9). With `--at <revision>`, it is that of the revision that `--at` names in that repository's history, read as `profile --at` reads it (1.9 there), with no file of the working tree, and the answer's `revision` names the revision's commit by the id that the history gives it. A repository with no working tree is then answered too, as `profile` answers one at a revision, its folder taken as the top, so that the home is the top; a folder below the top of a working tree has the home of 1.5, and a folder inside a repository with no working tree is refused as without `--at` (4.6).
7. `--avoiding` gives the set that each route avoids (3.16 of [`graph.md`](graph.md); 3.21 of [`selector.md`](selector.md)). `--only` keeps of the answer the files and packages of its set, and `--exclude` drops those of its set: of the second set on `why`, and of the reach or the dependents on `reach` and `dependents`.
8. A set that names no file and no external package of the graph by its operators alone, each of its names naming something (4.5), is answered as the empty set, wherever it is given: a first set, a second set and the set of `dependents` so empty are joined by no witness and have no member, an `--only` so empty keeps nothing, an `--exclude` drops nothing, and a set to avoid avoids nothing (3.23 of [`selector.md`](selector.md)). So where nothing imports `a.py`, `ordy dependents a.py --only 'importers(a.py)'` lists no member. A name within any of these sets that names nothing is refused, as 4.5 says; a selector that names `self` or `siblings(self)` is refused, since no member is in hand (4.3 of [`selector.md`](selector.md)).
9. The line's `args` carry each part given, cut as 8.3 of [`output.md`](output.md) says: `from` or `to` for the positional, and `to`, `when`, `avoiding`, `only`, `exclude` and `at` for the options, by the option's name less its `--`.
10. A question judges nothing, so a result exits `0` whether a route is found or not, and whatever it lists.

## 2. `why`

1. The result is the witness from the first set to the second, narrowed by `--only` and `--exclude`, on the graph followed up to the point and avoiding the set to avoid, as 3.11 to 3.18 of [`graph.md`](graph.md) state it.

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `1`. |
| `producer` | text | always | What wrote the result, as a profile's `producer` (2.4 of [`profile.md`](profile.md)). |
| `revision` | object | always | Which state of the files was read, as a profile's `revision`: `working`, or, with `--at`, `fixed` and the id of the revision's commit (1.6). |
| `from` | text | always | The canonical form of the first set (8.25 of [`selector.md`](selector.md)). |
| `to` | text | always | The canonical form of the second set, with `intersect` and the set of `--only`, and `except` and the set of `--exclude`, where they are given. |
| `when` | text | always | The point: the one given, or `mentioned`. |
| `avoiding` | text | where a set to avoid is given | Its canonical form. |
| `witness` | object | where there is a witness | The witness, below. |

The parts of `witness`:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `certainty` | text | always | `certain` or `possible` (3.13 of [`graph.md`](graph.md)). |
| `weakest` | text | where the witness has a hop | Its weakest hop word, `at import`, `later` or `for types only`. |
| `start` | text | always | The path of its first file, from the top, or `ext:` and the dotted name of an external package. |
| `end` | text | always | The path of its last file, or `ext:` and the dotted name of an external package. |
| `hops` | list | always | Its hops, in the route's order, each as below; none where the start is in the second set. |

A hop, the one shape of a hop in every answer (section 4 of [`record.md`](record.md)):

| Field | Type | Present | Meaning |
|---|---|---|---|
| `file` | text | always | The path of the file that the hop leaves. |
| `line` | whole number | where its edge keeps a line | The line that the hop shows (3.12 of [`graph.md`](graph.md)). |
| `imports` | text | always | The path of the file that it reaches, or `ext:` and the package's dotted name. |
| `edge` | text | always | The certainty of the edge that it shows, `certain` or `possible`. |
| `when` | text | always | That edge's hop word, `at import`, `later` or `for types only`. |
| `mechanism` | text | always | The label of that edge's mechanism, such as `import statement` or `parent package`. |

2. Where there is no witness, the result holds no `witness`, and exits `0` all the same.
3. The result is valid against `crates/formats/schemas/chain.v1.json`, which is also the `result` that the description of `why` declares.

A result:

```json
{"format_version":1,"ok":true,"command":"ordy why","args":{"from":"app.py","to":"ext:httpx"},"result":{"format_version":1,"producer":"ordy 1.2.3","revision":{"working":{}},"from":"//app.py","to":"ext:httpx","when":"mentioned","witness":{"certainty":"certain","weakest":"at import","start":"app.py","end":"ext:httpx","hops":[{"file":"app.py","line":3,"imports":"shop/cart.py","edge":"certain","when":"at import","mechanism":"import statement"},{"file":"shop/cart.py","line":1,"imports":"ext:httpx","edge":"certain","when":"at import","mechanism":"import statement"}]}},"next_actions":[{"command":"ordy why //app.py --to ext:httpx --avoiding //shop/cart.py","description":"Find another route, one that also avoids the chain's first step."},{"command":"ordy dependents ext:httpx","description":"List what can load the chain's end."},{"command":"ordy describe why","description":"Describe `why`: its template, its parameters and its refusals."}]}
```

## 3. `reach` and `dependents`

1. The answer holds every file and every external package of the reach, or of the dependents, of the set on the possible graph followed up to the point and avoiding the set to avoid, so that it misses nothing that the code could load, narrowed by `--only` and `--exclude`. It is the set that the selector of `selector` names (3.9 of [`selector.md`](selector.md)).
2. Each member says its certainty: `certain` where the certain graph so followed, from the same set and avoiding the same set, reaches it too, or where it is reached from it on `dependents`, and `possible` otherwise. So a member is `certain` exactly where `why` from the set to it, or from it to the set on `dependents`, answers a certain chain.

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `1`. |
| `producer` | text | always | As in section 2. |
| `revision` | object | always | As in section 2. |
| `selector` | text | always | The canonical form of the set that the answer lists: `reach(` or `dependents(` and the set, with `when` and `avoiding` where they are given, then `intersect` and the set of `--only`, and `except` and the set of `--exclude`, where they are given. |
| `when` | text | always | The point: the one given, or `mentioned`. |
| `files` | object | always | The answer's files, as a list of members, below; each member's `path` is from the top. |
| `packages` | object | always | Its external packages, as a list of members, below; each member's `name` is the package's dotted name. |

A list of members:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `count` | whole number | always | How many members the list names, `total` at most. |
| `total` | whole number | always | How many members the answer holds. |
| `certain` | whole number | always | How many of those are certain, of all `total`. |
| `truncated` | boolean | always | `true` exactly when `total` is more than `count`. |
| `members` | list | always | The first `count` members, in the order of their paths, or of their names, by code point; each an object of the `path` or the `name`, and its `certainty`, `certain` or `possible`. |

3. The members are one list, each with its certainty, and not a list of each certainty, so that the members named are the first by path whatever their certainty, and a list that does not name them all still counts every certain one in `certain`. How many a list names is its producer's choice: this program names 100 at most. A reader holds a list to no number.
4. The result is valid against `crates/formats/schemas/set.v1.json`, which is also the `result` that the descriptions of `reach` and `dependents` declare.

A result:

```json
{"format_version":1,"ok":true,"command":"ordy reach","args":{"from":"app.py","when":"at-import"},"result":{"format_version":1,"producer":"ordy 1.2.3","revision":{"working":{}},"selector":"reach(//app.py, when=at-import)","when":"at-import","files":{"count":3,"total":3,"certain":2,"truncated":false,"members":[{"path":"app.py","certainty":"certain"},{"path":"shop/cart.py","certainty":"certain"},{"path":"shop/tax.py","certainty":"possible"}]},"packages":{"count":1,"total":1,"certain":1,"truncated":false,"members":[{"name":"httpx","certainty":"certain"}]}},"next_actions":[{"command":"ordy describe reach","description":"Describe `reach`: its template, its parameters and its refusals."}]}
```

## 4. Refusals

1. A value or a positional that is no selector is refused `invalid_selector`, with the code `invalid_input` and the exit `6`: `details.option` names where it was given, `<from>`, `<to>`, `--to`, `--avoiding`, `--only` or `--exclude`; `details.at` the byte at which it is refused, counted from 0, and `details.why` why (8.22 of [`selector.md`](selector.md)). A selector that names `self` or `siblings(self)` is refused so, its `at` `0`.
2. A value of `--when` that is no point is refused `invalid_point`, with the code `invalid_input` and the exit `6`: `details.option` is `--when`, and `details.value` the value given.
3. An option given twice, or with no value, is refused `invalid_option_use`, with the code `usage` and the exit `2`: `details.option` names it, and `details.why` is `twice` or `no_value`.
4. A command line that lacks what its leaf asks for, the positional or `why`'s `--to`, is refused `missing_option`, with the code `usage` and the exit `2`: `details.option` names it as the template writes it, `<from>`, `<to>` or `--to`.
5. The **names** of a set are the paths, the globs, the units and the external packages that its selector writes, at any depth, within a call and within a set that a call avoids too (1.2, 1.3, 1.9, 1.13 and 1.14 of [`selector.md`](selector.md)); a kind and missing names are no names, as they are no patterns of a rule (1.23 of [`rules.md`](rules.md)). A name **names nothing** where it names no file and no external package of the graph: a path or a glob at which the graph has no file and under which it has none, a unit of which no unit that it names holds a file, and `ext:` and a dotted name where the graph holds no package of that name and none under it (1.14 there). A set one of whose names names nothing is refused as invalid input, `names_nothing`, with the code `invalid_input` and the exit `6`, and no answer: a first set of `why` or `reach`, a second set of `why` before it is narrowed, a set of `dependents`, a set to avoid, an `--only` and an `--exclude`, in that order, each for the first of its names that names nothing, in the order that the set writes them. `details.option` names where the set was given, `details.selector` holds the set's canonical form, and `details.name` the canonical form of that name. A name is judged on the graph's files, units and packages and on no edge, so the same wherever it stands, in a set to avoid and in an `--exclude` as in a set kept; the graph names an imported package by its import root, or by its dotted name down to the part that a namespace package lacks, and by no longer name (2.26 of [`graph.md`](graph.md)). So where the codebase's files import `a.b` and the graph keeps `a`, `ext:a` names it and `ext:a.b` names nothing and is refused, though a file imports `a.b`; its next actions offer the graph's packages nearest to `a.b` (5.5), `ext:a` among them only where it is one of the three nearest. A name that names nothing is the caller's slip, such as a misspelt path, and an answer would read as "no route", "nothing reaches it" or as narrowing nothing; a set empty by its operators alone is an answer, and is given as one (1.8).
6. A current folder that is in no repository is refused `no_repository`; one in a repository with no working tree, `bare_repository`; one that cannot be read, `unreadable_folder`; a tree that lists entries that are no tree's, `not_a_tree`; and a graph that cannot be built, `unbuilt_graph`: each as `profile` refuses it (1.7 and 1.8 of [`profile.md`](profile.md)), with `details.folder` the current folder. A current folder inside a repository that cannot be placed under the top that the system gives for it, as one reached through a link, is refused `inside_repository`, as `profile` refuses one. With `--at`, a revision that the history of the repository that holds the current folder does not hold is refused `no_such_revision`, or `shallow_history` where that history is cut; a revision whose objects the repository does not hold every one of, `missing_objects`; and one that records a path that git refuses to check out, `invalid_path`: each as `profile` refuses it (1.10 of [`profile.md`](profile.md)), with `details.folder` the current folder and `details.option` `--at`. Whether a history holds a revision is the repository's, so these four, too, are met where the current folder is such as each names.
7. The refusals of a command line come in the order of 5.3 of [`output.md`](output.md), then `invalid_option_use` and `missing_option`, which the words alone give, then `invalid_point`; then the refusals of the current folder met while the repository that holds it is sought, `no_repository`, `bare_repository`, `inside_repository` and `unreadable_folder`; then, with `--at`, those of the revision that it names, met as its files are listed, `no_such_revision`, `shallow_history`, `missing_objects` and `invalid_path`, as `check` meets them after the folder's (1.5 of [`check.md`](check.md)); then `invalid_selector`, since a relative path is read from the home, which that repository gives, and `..` may climb above it; then the refusals of reading the files and building their graph, `not_a_tree` and `unbuilt_graph`; and `names_nothing` last. A question lists these eighteen in its `errors`, in this order, the ten of the current folder with them, since a line to it can meet each (6.6 of [`output.md`](output.md)).

## 5. Next actions

Each next action is made from what the program found and wrote, never from the caller's words (8.5 of [`output.md`](output.md)): a file is written from the top with `//`, a package as `ext:` and its dotted name, and a set as its canonical form. Each is the question as it was asked, with its `--when`, `--avoiding`, `--only`, `--exclude` and `--at`, changed only where it narrows the answer or moves on to the next question; one that moves on to another question carries its `--when`, `--avoiding` and `--at` alone, since `--only` and `--exclude` narrow this answer. `--at` is given the id of the commit that the answer's `revision` names, or that the refused question read, never the name that the line gave, which may name another commit by the time the action runs; an action after a question asked with no `--at` carries none. A node is written as the canonical selector that names it, `//` and its path or `ext:` and its name, in double quotes where it holds a character that ends a word (8.19 of [`selector.md`](selector.md)). Each value is then made one word of a shell: as it is where it holds only letters and digits of ASCII, `/`, `.`, `_`, `-` and `:` and does not open with `-`; else in single quotes, each single quote in it written `'\''`, so that `bash` and `zsh` read the word as the program wrote it, from any folder. An action is not offered where a word of it holds a control character, which no command line carries as it is, or where it would name a path that holds a double quote, which no selector can write (8.19 has no escape).

1. After a witness of two hops or more: `ordy why //<start> --to <end>` with the question's options, its set to avoid joined by `union` with the chain's first step, or that step alone where none was given: another route, one that also avoids the first step; then `ordy dependents <end>`; then the description of `why`.
2. After a witness of one hop or none: `ordy dependents <end>`; then the description of `why`.
3. After `why` with no witness: `ordy reach //<file>`, where the first set is one file; `ordy dependents <end>`, where the second set is one file or one package; then the description of `why`.
4. After `reach` or `dependents`: where the set asked is one file and `files` is truncated, the same question narrowed to its source files and to its test files: its `--only` is `kind:source`, or the set asked to keep `intersect kind:source`, and likewise `kind:test`; none where the set asked to keep is one `kind:` atom alone; a set of several operands is kept in parentheses and intersected with each kind, as `(//src union kind:test) intersect kind:source`. Then the description of the leaf.
5. After `names_nothing`: the same question with the name that names nothing, `details.name`, replaced at every place where its set writes it by each of the graph's names nearest to it, at most three, the nearest first, the rest of the set as it was, save that an operand that then repeats another of its operation is written once, any of `union` and of `intersect`, the operands of an operand of the same operator counted as its own since either reads alike however it is grouped, and one after the first of `except`, so that `shop/cart.py union shop/kart.py` is offered as `//shop/cart.py` where `shop/cart.py` is the nearest, and a set so offered twice is offered once; each set offered only where none of its names names nothing and no set of another part of the question holds a name that names nothing, so that no offer is refused again; where none is, none is offered: files by the measure that names the nearest leaf (section 5 of [`output.md`](output.md)), on the paths from the top, where the name is one path that is no glob; external packages by the same measure on their names, where it is one package. Then the description of the leaf, then the list of every leaf.
6. After every other refusal: the description of the leaf, then the list of every leaf.

## 6. The rendering

1. With `--human`, or under `ORDY_OUTPUT=human`, a witness is rendered as a line that says whether it is certain or possible and its weakest hop word, then a line for each hop with the file, its line where its edge keeps one, the file or package reached, and the hop word and mechanism of its edge; no witness, as a line that says that no route joins the two sets up to the point. A list of members is rendered as a line with its counts, then a line for each member, the possible ones marked.
2. The rendering shows no fact that the line lacks, and it is not covered (7.3, 7.5 of [`output.md`](output.md)). A refusal is rendered as every refusal is.

## 7. What is not promised

- The commands, beyond the formats of their results, from one release to the next: they are in preview.
- A `line` in every hop: a hop shows a certain edge before a possible one, and then an edge that keeps a line before one that keeps none, where both join its files at one hop word (3.11 of [`graph.md`](graph.md)); where the edge that it shows is one of pytest's loading (2.66 of [`graph.md`](graph.md)), as a certain one is before a possible edge by a string that keeps a line, its hop holds no `line`.
- A route through an external package, and what an external package loads (section 5 of [`graph.md`](graph.md)).
- More than one chain for one question: `--avoiding` asks again for another, as 5.1 offers.
- A graph of a change: each question reads one graph, of the working tree as it stands or of the revision that `--at` names.
- How many members a list names, 100 at most today (3.3).
- A way to read the members of a list past those that it names: no command of this version pages a list.
- The time that a question takes: each reads the whole working tree, or the whole revision that `--at` names, and builds its graph, as `profile` does.
- How the mechanisms of the edges followed are chosen: a question follows every mechanism (section 5 of [`selector.md`](selector.md)).
- The rendering (section 6).

## 8. What holds each statement

| Statement | Held by |
|---|---|
| 1.3, 1.9, 1.10, 4.3, 4.4, 5.1 to 5.6, for the leaves | `crates/faces/cli/src/question/tests.rs`, on the program's tree over an engine in memory, `--at` among the options, with its argument, the commit that an answer at a revision names and the revision refused; its `next.rs` and `kept.rs`, for each action, a node written as its selector and each word as a shell reads it, a set kept of several operands in either order, after `names_nothing`, each set that the engine offers in place of the one asked, one of several operands among them; and its `revision.rs`, after a question at a revision, `--at` with the commit's id in each action that asks a question |
| section 5, for the program | `crates/hosts/ordy/tests/it/shells.rs`, which runs each next action that names a path holding a space, a single quote, a dollar, braces, a letter outside ASCII, a part opening with `-` or a tilde, in `bash` and in `zsh`, from the top and from a folder below it; `crates/hosts/ordy/tests/it/offered.rs`, which runs each next action of a question as written, and the set offered after `names_nothing` with a walk's point kept |
| that the program's tree lists the three commands, their options and refusals, and that each line they state is answered as stated | `crates/faces/cli/tests/it/census.rs` and `crates/faces/cli/tests/it/profile.rs`, over a stand-in; `crates/hosts/ordy/tests/it/lines.rs`, over the program |
| 1.2, 1.4, 1.5, 1.7, 1.8, 2.1, 3.1, 3.2, 4.1, 4.2, 4.5, 5.5 | `crates/contexts/engine/application/run/src/question/tests.rs`, which asks each question of a graph in memory: a path read from the home and from the top, each point, a set avoided, narrowed by `--only` and `--exclude`, each member's certainty, each refusal of a selector and a point, and a set that names nothing, held equal to the selector that `selector` writes; its `narrowing.rs`, for a set to avoid or drop read on the certain graph and an `ext:` name below the one that the graph keeps; its `named.rs`, for a set empty by its operators alone as each part, answered as empty, a kind and missing names that name nothing, answered, and a name within a set that names nothing, refused for the first in the order written, a path, a package, one within a set that a call avoids and a unit, with the set and the name, and the set offered again with each nearest name in its place, at every place that writes it, none offered that another name of the set or of another part would refuse again, a nearest path that holds a double quote passed over, and an operand that the replacement makes repeat another, of a union, an intersection within a call, a difference and an operation that groups one of its own operator, written once, each set once and a walk's point kept; `crates/contexts/engine/application/run/src/spell/tests/questions.rs`, for the set and the name spelled as `details.selector` and `details.name`; for the set so offered, `crates/contexts/engine/domain/graph/src/select/tests/positions.rs`, which replaces an atom at each depth, and writes once an operand that repeats another, of each operator, at each depth and past the second place, a difference's first never dropped, a group of the same `union` or `intersect` counted as its own and a difference's not, and each walk's point kept |
| 1.6, 4.6, 4.7 | `crates/contexts/engine/ports/ports-suite/src/tree/folders.rs`, the checks that every adapter of a working tree passes for a folder below the top, of the working tree and of the history that hold it (`assert_holds_from`, `assert_history_holds_from`); `crates/contexts/engine/application/run/src/engine/tests/questions.rs`, for the question asked from a folder below the top, at a revision, there and in a repository with no working tree, and for the order of the refusals, with and without `--at`; `crates/faces/cli/tests/it/meets.rs`, for each question's `errors`, held equal to the reasons that 4.6 and 4.7 name, in their order, and for each of the ten refusals of the current folder and its revision; `crates/hosts/ordy/tests/it/lines.rs`, for those that the program meets on prepared repositories, the four of a revision among them |
| the spelling of each answer and each refusal | `crates/contexts/engine/application/run/src/spell/tests/questions.rs` |
| 2.2, the example lines of sections 2 and 3 | `crates/faces/cli/tests/it/questions.rs`, whose goldens are the page's examples, and which holds each against the schema it is valid against |
| section 2's tables, 2.3, section 3's tables, 3.3, 3.4 | `crates/formats/src/question/tests.rs`, which writes each result out and holds it against the committed schema, a list that this program cuts at 100, one that names 150, which meets the schema too, and a `revision` of each state |
| the witness and the reach, against a model | `crates/contexts/engine/domain/graph/tests/it/chains.rs`, which holds them to the graph model on drawn graphs |
| for the program, 1.2 to 1.6, 2.1, 3.1 | `crates/hosts/ordy/tests/it/questions.rs`, on a repository written to the disk, asked from its top and from a folder below it; its `revision.rs`, at a revision of a repository's history, from its top and from a folder below it, and in a repository with no working tree, with the commit's id in the answer and in each next action (5.2) |
| 6.1, 6.2 | `crates/faces/cli/src/human/tests/questions.rs` |
