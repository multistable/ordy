<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# The draft

What `ordy init` writes for a repository that declares nothing, as 4.2 reads it: the units that it finds in the code as it stands, what each may read and what it publishes, the file that holds them, and what it answers. What is written is the configuration of [`documents.md`](documents.md), which declares the units of section 13 of [`rules.md`](rules.md); the line that carries the answer is that of [`output.md`](output.md). The result is a `draft.v0`. Section 7 names what holds each statement.

## 1. What it is for

1. A **draft** is the set of units that a first configuration declares. Every rule that they make is kept on the tree as it stands, so a repository that adopts a draft owes nothing for it, and an import statement that a change adds, by which a source file of one of its units names a file of another that the one does not read, or that the other does not publish (3.1), is a new breach of a check ([`check.md`](check.md)).
2. The command reads the working tree of the repository whose top is the folder asked of, the current one where none is given, and the graph that a check builds of it ([`graph.md`](graph.md)). It asks nothing of the history.
3. A draft says what the code does, and not what it should do. Narrowing a grant, or giving a unit its layers, is the reader's next step.

## 2. Its units

1. The **package tree** of a graph holds each source file that has a module name (1.10 of [`graph.md`](graph.md)), each at the parts of that name: a file whose name is `shop.sales.model`, under the root `src`, stands at `src/shop`, then at `src/shop/sales`, then at `src/shop/sales/model`. A package's `__init__.py` stands at its folder.
2. The **root packages** are the tree's first level: the folders and the modules directly under a root, each of which holds a source file that has a module name.
3. The units of a draft are the first level of the tree that holds two or more. Where the codebase has several root packages, they are the units. Where it has one, the units are that package's children, or, where it has one child alone, that child's, and so on down.
4. A level that holds nothing ends the search: the code is one module, or none, and the draft has no unit (4.5).
5. A folder and a module at one path are one unit, as a `match` makes them (13.2 of [`rules.md`](rules.md)). A package whose children are the units gives its own `__init__.py` to none of them, and nor is a file in a unit that stands under the folder of none.
6. Root packages can nest, where a root stands inside a root package: their units nest too (4.2 of [`graph.md`](graph.md)), and a file is of the smallest that holds it.
7. A unit is named by the last part of its path. Units that share that part are each named by their whole paths.

## 3. Its grants

1. Each unit is closed: it makes the rules `<unit>/reads` and `<unit>/publishes` (13.4 and 13.5 of [`rules.md`](rules.md)), and is granted what the code needs today and no more, at the grain of 3.2 and 3.3. What the code needs is read from its import statements, certain and possible, up to `mentioned`, between two source files: what a file names (2.12 of [`graph.md`](graph.md)).
2. `reads` holds, for each file outside the unit that a file of the unit names, the smallest unit that holds it, whole, as `unit:billing`; or, where no unit does, the file itself by its path from the top, as `//shop/__init__.py`.
3. `publishes` holds, for each file of the unit that a file outside it names, the child of the unit that holds it, one level below the unit: a folder whole, as `api`, or a file by its name, as `types.py` or `__init__.py`. A unit that is a module publishes its own file by its path from the top, as `//shop/billing.py`. A name that opens with `_` is published as any other is, since the code names it.
4. A unit that reads nothing has no `reads`, and one that publishes nothing no `publishes`.
5. Before anything is written, the configuration is read as a check reads it, and judged on the graph: both rules of each unit are kept, with no possible breach, and nothing that it names is missing. A draft that fails this is a fault of the program, refused `unbuilt_graph` with what failed, and nothing is written.

## 4. The file that it writes

1. The whole draft is written in the configuration at the top, one `[[units]]` for each unit, in the order of their paths. No local file is written.
2. The command writes only where nothing is declared: a configuration at the top, or a local file, that holds a key other than `format_version`, or at the top `roots`, `decline` or `impact`, is refused `already_declared`, with that key and its line.
3. Where an `ordy.toml`, or a `[tool.ordy]` table in `pyproject.toml`, stands at the top and declares nothing, the draft follows what the file held, which stays as it was, byte for byte, under the same table. With neither, `ordy.toml` is made.
4. A file that git ignores is not written, whether or not it stands: no commit would carry its rules, though a check of the working tree reads the one that stands at the top. One that git tracks it does not ignore, whatever a `.gitignore` names. The command is then refused `unwritable_output`, with why, as it is where the system lets the program write the file in no part; and for a file that is read through a link, `output_exists`. What stands at the top and beneath it is read as a check reads it, with what would be written in its place and its policy on the same graph, and refused as a check refuses it: `two_configurations`, `invalid_configuration` or `unknown_key`. Nothing is written on a refusal, and a file that could not be written whole is as it was before.
5. A draft of no unit writes nothing. That is a result, and no refusal, once 4.2 and 4.4 refuse nothing.
6. A person edits the file, so a `reads` or a `publishes` of two entries or more holds each on a line of its own, in the order of their texts, and one of a single entry stands on the line of its key.
7. What is written follows what the file held when the command read it. Where the file holds anything else at the last step, as where a person saved an edit meanwhile, the edit is kept, nothing is written, and the command is refused `unwritable_output`, with why: asked again, it follows the edit.
8. What follows a file is first written whole beside it, in `.ordy.toml.partial` or `.pyproject.toml.partial`, and then moved into its place. An `ordy.toml` that the command makes is written whole beside it the same way, and only then put at its path, where nothing stands, as a hard link to the file beside it: a filesystem that makes no hard links, as FAT or exFAT, refuses it `unwritable_output`, and nothing is left. The command makes that file only where none stands, so that of two runs at once one alone writes; one that a stopped run left is kept, and the command is refused `unwritable_output`, with its name.

## 5. What it answers

1. The result exits `0`. `file` is the file written, by its path from the top, and is left out where nothing is written.
2. `units` is the part of the result that holds the units, in the order of their names: how many there are, as `total`, and the first twenty, each with its `name`, its `match`, and how many entries its `reads` and its `publishes` hold. The file holds every one.
3. `grants` counts the entries of every unit's `reads` and `publishes`.
4. `held` is `true` in every result: each drafted rule was kept when it was judged (3.5).
5. After a draft of the current folder that wrote a file, the next action is `ordy check --base HEAD`, which judges what was written.

## 6. What is not promised

- Which units a draft has, and how its grants are spelled: a later version may draft others that hold on the tree as it stands.
- The order of the keys in a file.
- An edit saved in the instant between the command's last look at the file (4.7) and its next step, which puts the draft in the file's place: that edit is lost.
- A draft into a configuration that declares something, and one of a revision of the history.
- A draft of a tree whose root packages stand under a folder whose name holds a `*` or a `"`, which no selector names alone (section 5 of [`selector.md`](selector.md)).

## 7. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 3.1, 3.5 | `crates/contexts/engine/domain/declarations/tests/it/drafted.rs`, on drawn codebases, where the reference model judges both rules of each unit kept, and broken once any one grant is taken out; `crates/contexts/engine/domain/declarations/src/drafted/tests.rs`, for a draft that does not hold, refused |
| 2.1 to 2.7, 3.2 to 3.4 | `crates/contexts/engine/domain/declarations/tests/it/drafted.rs`, where what is drafted is held equal to the model's reading of this page on drawn codebases; `crates/contexts/engine/domain/rules/src/draft/tests.rs`, for each case by itself |
| 4.4 | `crates/hosts/ordy/tests/it/checked/followed.rs`, for a file that git ignores or tracks, and a policy that a check refuses |
| 4.7, 4.8 | `crates/faces/cli/src/migrate/out/tests.rs`; `crates/faces/cli/tests/it/init.rs`, for what the command answers; that a filesystem with no hard links refuses an `ordy.toml` made, the code alone: `made` puts the path only as a hard link |
| 1.2, 4.1 to 4.5 | `crates/contexts/engine/application/run/src/engine/migrating/drafting/tests.rs`; `crates/faces/cli/tests/it/init.rs`, for the file written; `crates/hosts/ordy/tests/it/lines.rs`, for each line that the leaf states is refused |
| 4.6 | `crates/contexts/engine/infrastructure/project-files/tests/it/written.rs`, for both forms of a list; `crates/hosts/ordy/tests/it/checked/drafted.rs`, for the whole file that the program writes |
| 5.1 to 5.4 | `crates/formats/src/draft/tests.rs`; `crates/faces/cli/tests/it/init.rs`, on its goldens, and `census.rs`, for the result against its schema |
| 5.5 | `crates/faces/cli/tests/it/init.rs` |
| the whole | `crates/hosts/ordy/tests/it/checked/first_hour.rs`, for the case [`u01-first-hour.md`](cases/u01-first-hour.md), and `crates/hosts/ordy/tests/it/checked/drafted.rs`, where a draft is checked, exits `0` for what stands, and refuses a new import that it does not grant |

1.3 is why the command exists, and no test holds it.
