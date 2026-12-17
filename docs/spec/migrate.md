<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# The migration

What `ordy rules migrate` reads of a repository's import-linter contracts, the native rules that it writes for each, in which files, and what it answers: what each contract became, what each ignored import became, and what was left. The contracts are read as [`compat.md`](compat.md) reads them; what is written is the configuration of [`documents.md`](documents.md), which declares the rules of [`rules.md`](rules.md); the line that carries the answer is that of [`output.md`](output.md). Section 8 names what holds each statement.

## 1. What it keeps

1. The command reads the file of contracts that a check in the compatible reading reads: the one that `--config` names, else the first that holds them (2.1 of [`compat.md`](compat.md)); and the working tree of the repository whose top is the folder asked of, the current one where none is given.
2. A contract that the compatible reading judges is **migrated**: written as native rules that, on the tree as it stands, are broken where the contract is broken and kept where it is kept. Later, as the tree changes, they may be stricter than the contract, or judge less, only where this page says so, and what this migration could not write is listed by its contract, its pattern and its line (6.5). One whose verdict no native rule gives, and one that the compatible reading does not judge (5.1 of [`compat.md`](compat.md)), is **not migrated**, with its reason, and nothing is written for it.
3. The rules are written over the repository's own paths, as it stands, and not over module names. They are what a check in the native reading judges from then on: of a change, its new breaches ([`check.md`](check.md)).
4. The contracts' file is read and never written: `ordy check --compat` reads it as before.

## 2. What each contract becomes

1. Every rule that names a universe names the folders of the root packages, whole. It follows import statements alone, up to `mentioned`, or up to `loaded` where the file sets `exclude_type_checking_imports` (2.10 of [`compat.md`](compat.md)), and holds its possible breaches too. Files there that import-linter's walk does not read (3.5 there) are judged as well (3.5), and a rule leaves one out, by its path, only where judging it on the tree as it stands finds a breach that the contract does not have. Each path so left out is listed `left_out`: once it is deleted, the check refuses the rule, since its path names nothing (5.1 of [`check.md`](check.md)), until the path is taken out of the rule.
2. A `forbidden` contract becomes a forbid, on reaching, or with `direct = true` where it sets `allow_indirect_imports`. import-linter judges no pair of modules of which one holds the other: where the two expressions' own text says which module that is, as with `shop.*.web` and `shop.a`, the rule leaves it out by its path, so that a module added to both sides later is left out too, and where only the modules of the tree say it, they are written one by one (3.2). A package outside the roots is written `ext:` and its name, whether or not a file imports it yet. A forbidden module inside the roots that the tree does not hold is left `forbids_nothing`.
3. A `protected` contract becomes one forbid on naming, from every other file of the universe but the allowed importers', where the allowed importers' own expressions cover each protected module; else a forbid for each protected module, since no one of them may then name another.
4. A `layers` contract becomes a unit at each container, with its layers and, where it is exhaustive, its exhaustive set. Containers that a pattern gives become one match of units, a `[[units]]` whose `match` is the pattern's, so that a container added later has the layers too. The layers of a unit judge the source files alone (13.8 of [`rules.md`](rules.md)), where the contract judges a test file inside a container too: **a test file inside a layer is not judged**, each container that holds one is listed `tests_not_judged`, and a container is written as a unit only where its layers have, on the tree as it stands, the breaches that the contract has. Where they differ, where another contract gave the unit its layers, or where the contract has no container, it becomes a forbid for each layer's element, as 4.3 of [`compat.md`](compat.md) makes them. An optional layer that the tree does not hold is left `optional_absent`: a module added there later is of no layer until the layer is written.
5. An `independence` contract becomes a forbid for each module, to its siblings, and, where a pattern gives its modules, one forbid between the units of one match. An `acyclic_siblings` contract becomes, for each ancestor and each generation below it, an acyclic rule over the units of that generation, one match where one names them alike. Ancestors that a pattern gives have each their own rules, and the pattern is left `expanded` (3.2). A generation that the contract judges and that holds no module yet has no rule, and is left `empty_generation`.
6. A rule's id is the contract's, in the grammar of an id (3.2 of [`documents.md`](documents.md)), with what tells it from the contract's others where it makes more than one. Its `why` is the comment that stands directly above the contract's section, where the file of contracts is in the INI form, and its `fix` the contract's `broken_contract_guidance`, each where there is one. No comment of a `pyproject.toml` is read.

## 3. A pattern of modules

1. A module expression with a wildcard is written as a glob where one names, on the tree as it stands, exactly the files that the expression names, so that a module added under it later is judged with no change to the rule. `*` is written `*`, and `**`, which stands for one part or more in a contract, `*/**`, less the `__init__.py` of the packages above, which a glob's `*` names and the expression does not.
2. Where no glob names alike, as where two patterns of one contract can name the same module and no one path tells which, the modules are written one by one, and the pattern, or the ignored import that it is of, is left `expanded`: what is written does not grow as the contract would.
3. A pattern that names no module today, or a module that the tree does not hold, cannot be written: a path that names nothing refuses the check (5.1 of [`check.md`](check.md)). It is left `matches_no_module`. The contract guarded modules that do not exist yet, and the rules do not: **write the native rule when the first one is added**. A contract that is left with no rule at all is not migrated, and says so.
4. For the same reason a glob is written for the kinds of module that the pattern names on the tree, a package's folder and a module's file. Where `shop.*.web` names modules alone, a package `web` added later is not judged until its glob is written, and where it names packages alone, nor is a module: the pattern is left `one_kind`. Where a pattern so listed, here or in 3.2 and 3.3, is of `allowed_importers` or of `ignore_imports`, what is written lets through no more than it names: a module added later that the contract would allow, or whose import it would ignore, is a breach of the native rule.
5. A folder with no `__init__.py` is judged by the native rules wherever one names a folder above it: below a package, below a glob, and on a route through the universe. import-linter's walk never enters it. No selector tells the two kinds of folder apart, and the native reading is the stricter one.
6. Where a module and a package share a name, as `app/a.py` beside `app/a/__init__.py`, Python loads the package alone, and so does the native reading; the compatible reading holds both files under the one name, so the two can part on what the module's file imports.

## 4. An ignored import

1. In a file of the INI form, `.importlinter` or `setup.cfg`, the comment above an ignored import labels it: `# <label>: <reason>`, or `# <label> (<note>): <reason>`, the label one word of letters, digits, `-` and `_`. A comment whose text opens with more than one space after its `#` carries the reason on. Any other comment is a reason with no label. No comment of a `pyproject.toml` is read, so there every ignored import has no label.
2. A label holds for each ignored import below it until the next comment that is no carrying on, or the end of the option: one label speaks for a list.
3. An ignored import is written as an **exception**, whatever its label, and where it has none, save where the label is `debt`. The exception sets that import aside, as import-linter leaves it out, with its wildcards as section 3 writes them. Its `why` is the reason in the comment; where there is none, it says that the file of contracts ignored the import, at which line, with no reason.
4. An ignored import labelled `debt` is written as **accepts**: one for each breach that it hides, named by the breach's two ends, so that the breach is counted as owed. One ignored import can so become several accepts, and `ignores.accepts` counts the accepts. An accept's owner is the one that the note names, as `# debt (owner: billing): …`, else the deepest unit that holds its importing end, else the root package. **An accept is not the import that it was written for.** It covers every route between its two ends, so a new route there is no new breach, where import-linter would break the contract; and a new file that reaches the far end through the ignored import is a new breach, where import-linter's ignore lets it pass.
5. An ignored import that sets nothing aside is not written, since an exception or an accept that sets nothing aside refuses the check (16.7 of [`rules.md`](rules.md)), and is left: `matches_no_import`, where it matches none, or `masks_no_breach`, where the contract's verdict is the same without it. Every one so left can be deleted from the contracts at once.
6. Where a contract becomes several rules, an ignored import is an exception of each rule that it sets something aside for on the tree as it stands, and of no other, for the same reason. So a route added later through that import can be a breach of another of those rules, where import-linter's ignore lets it pass.

## 5. The files that it writes

1. The units, and each rule that speaks for no one folder, are written in the configuration at the top; each other rule, with its exceptions and its accepts, in the local file of the deepest folder that holds its subject's files, or its second set's (section 8 of [`documents.md`](documents.md)). A rule whose set is a glob stands at or above the folder before the glob's first `*`, so that what is added under the glob is a file of the unit that declares the rule.
2. The command writes only where nothing is declared. A configuration at the top, or a local file, that holds a key other than `format_version`, or at the top `decline` or `impact`, is refused `already_declared`, with that key and its line. A file that stands where one is made is refused `output_exists`, whatever it holds, and so is a configuration at the top that is read through a link, over which nothing is written. Before it writes, the command reads the configuration at the top and each local file as a check reads them, with what it would write in its place, and gives the check's refusal where they do not read: `two_configurations`, `invalid_configuration` or `unknown_key`. And it makes no file that no check would read: one that git ignores, or one in a folder that a link leads to, which a check would read at two paths, is refused `unwritable_output`, with why. Nothing is written on a refusal.
3. Where an `ordy.toml`, or a `[tool.ordy]` table in `pyproject.toml`, stands at the top and declares nothing, what is written follows what the file held, which stays as it was, byte for byte, under the same table. With neither, `ordy.toml` is made.
4. Where a file cannot be written, the command is refused `unwritable_output`, each file that it made is taken away, and the configuration that it followed is put back by the means that wrote it: the text whole in a file beside it, with its permissions, moved into its place. What the system lets it neither take away nor put back is named in `why`.
5. With `--out <file>` the whole result, each list with every item, is written to that file too, as one line: made where none stands, refused `output_exists` where one does, and `unwritable_output` where it cannot be made. It is written first and taken away with the rest (5.4).

## 6. What it answers

1. The result is a `migration.v0`: `file`, the file of contracts read; `universe` and `when`, as 2.1 writes them; and the parts below, each with its `count`, its `total` and `truncated`, at most twenty of each shown. The result exits `0`, whatever was left.
2. `written` holds each file, `created` or `appended`, with how many units, rules, exceptions and accepts it declares.
3. `contracts` holds each contract, those not migrated first: its `id`, its `type`, its `state`, `migrated` or `not_migrated` with `why`, the ids of its `rules` as a check names them, those of the units that a match makes today among them, and the `files` that declare them, the top's first.
4. `ignores` counts the ignored imports of the migrated contracts: the `total`, the `exceptions` and the `accepts` that they became, those `dropped`, and how many exceptions and accepts stand at the top, `in_root`.
5. `left` holds what was not written, or does not grow or judge as the contract does: its `cause`, the `contract`, `what`, as the contract writes it, the `module` that it is left of, where the contract writes a pattern, and its `line` in the file of contracts, where that file is in the INI form. `causes` counts them by cause, and `--out` writes every one (5.5).

| Cause | What was left |
|---|---|
| `not_migrated` | a contract (1.2, 3.3) |
| `masks_no_breach` | an ignored import that hides no breach (4.5) |
| `matches_no_import` | an ignored import that matches no import (4.5) |
| `expanded` | a pattern, or an ignored import that one names, whose modules are written one by one (3.2) |
| `one_kind` | a pattern, or an ignored import that one names, written for modules alone, or for packages alone (3.4) |
| `optional_absent` | an optional layer, or an item of `exhaustive_ignores`, that the tree does not hold (2.4) |
| `forbids_nothing` | a forbidden module that the tree does not hold (2.2) |
| `matches_no_module` | a pattern that names no module today (3.3) |
| `empty_generation` | an ancestor below which a generation holds no module yet (2.5) |
| `tests_not_judged` | a container with a test file inside, which its layers do not judge (2.4) |
| `left_out` | a path that import-linter does not read, and that a rule leaves out by its name (2.1) |

6. After a migration of the current folder, the next actions are `ordy check --base HEAD`, which judges what was written, and, with no `--config`, `ordy check --compat`.

## 7. What is not promised

- How the rules are spelled, which rule stands in which file, the ids of a contract's several rules, and the names of the units: a later version may write others that keep the same verdicts.
- The order of the keys in a file, and the words of a reason.
- A migration into a configuration that declares something, and one of a revision of the history.

## 8. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.4, 5.2, 5.3 | `crates/contexts/engine/application/run/src/engine/migrating/tests.rs`, for what stands at the top and in local files, and what a check would not read; `crates/hosts/ordy/tests/it/lines.rs`, for each line that the leaf states is refused |
| 5.4, 5.5 | `crates/faces/cli/tests/it/migrate.rs`, for the files written, followed, taken away and put back; `crates/faces/cli/src/migrate/out/tests.rs`, for each step that fails |
| 1.2, 2.1 to 2.5, 4.3 to 4.5 | `crates/contexts/engine/application/compat/tests/it/migrated/rows.rs` and `containers.rs`, each contract judged in both readings; `folds.rs`, for how the two are compared |
| 2.6, 5.1 | `crates/contexts/engine/application/compat/tests/it/migrated/placed.rs`, and `grown.rs` for a glob's rule |
| 2.1 to 2.5, 3.1 to 3.5, 4.3, 4.6 | `crates/contexts/engine/application/compat/tests/it/migrated/forms.rs`, `grown.rs` and `listed.rs`, each contract judged in both readings before a file is added and after |
| 4.1, 4.2 | `crates/contexts/engine/application/compat/src/migrate/tests.rs`, for each form of a comment |
| 6.1 to 6.5 | `crates/formats/src/migration/tests.rs`; `crates/faces/cli/tests/it/migrate.rs`, on its goldens, and `census.rs`, for the result against its schema |
| 6.6 | `crates/faces/cli/tests/it/migrate.rs` |
| the whole | `crates/hosts/ordy/tests/it/checked/moved.rs`, for the case [`u03-moved-contracts.md`](cases/u03-moved-contracts.md), its contract checked, migrated and checked natively by the program, and for the program's own writing on a tree that grows |

3.6 is read from the two readings' own pages, and no test holds it.
