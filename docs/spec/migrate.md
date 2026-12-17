<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# The migration

What `ordy rules migrate` reads of a repository's import-linter contracts, the native rules that it writes for each, in which files, and what it answers: what each contract became, what each ignored import became, and what was left. The contracts are read as [`compat.md`](compat.md) reads them; what is written is the configuration of [`documents.md`](documents.md), which declares the rules of [`rules.md`](rules.md); the line that carries the answer is that of [`output.md`](output.md). Section 8 names what holds each statement.

## 1. What it keeps

1. The command reads the file of contracts that a check in the compatible reading reads: the one that `--config` names, else the first that holds them (2.1 of [`compat.md`](compat.md)); and the working tree of the repository whose top is the folder asked of, the current one where none is given.
2. A contract that the compatible reading judges is **migrated**: written as native rules that, on the tree as it stands, are broken where the contract is broken and kept where it is kept, save where 3.5 says. One whose verdict no native rule gives, and one that the compatible reading does not judge (5.1 of [`compat.md`](compat.md)), is **not migrated**, with its reason, and nothing is written for it.
3. The rules are written over the repository's own paths, as it stands, and not over module names. They are what a check in the native reading judges from then on: of a change, its new breaches ([`check.md`](check.md)).
4. The contracts' file is read and never written: `ordy check --compat` reads it as before.

## 2. What each contract becomes

1. Every rule that names a universe names the same one: the folders of the root packages, less each folder and each file there that import-linter's walk does not read (3.5 of [`compat.md`](compat.md)). It follows import statements alone, up to `mentioned`, or up to `loaded` where the file sets `exclude_type_checking_imports` (2.10 there), and holds its possible breaches too.
2. A `forbidden` contract becomes a forbid for each group of its source modules that share their forbidden modules, on reaching, or with `direct = true` where it sets `allow_indirect_imports`. A forbidden module that the graph does not hold forbids nothing, and is left.
3. A `protected` contract becomes a forbid on naming for each protected module, from every other file of the universe but the allowed importers'.
4. A `layers` contract becomes a unit at each container, with its layers and, where it is exhaustive, its exhaustive set; and where a unit would judge other files than the contract does, or where it has no container, a forbid for each layer's element, as 4.3 of [`compat.md`](compat.md) makes them. An `independence` contract becomes a forbid for each module, to its siblings. An optional layer that the tree does not hold is left.
5. An `acyclic_siblings` contract becomes, for each ancestor and each generation below it, an acyclic rule over the units of that generation.
6. A rule's id is the contract's, in the grammar of an id (3.2 of [`documents.md`](documents.md)), with what tells it from the contract's others where it makes more than one. Its `why` is the comment that stands directly above the contract's section, and its `fix` the contract's `broken_contract_guidance`, each where there is one.

## 3. A pattern of modules

1. A module expression with a wildcard is written as a glob where one names, on the tree as it stands, exactly the files that the expression names, so that a module added under it later is judged with no change to the rule. `*` is written `*`, and `**`, which stands for one part or more in a contract, `*/**`.
2. Where no glob names alike, as where the rules of one contract split what the expression names, the modules are written one by one, and the rule, or the exception, is left `expanded`: it does not grow as the contract would. So is each rule of a `protected` contract whose protected modules a pattern names, since each module has a rule of its own (2.3).
3. A glob is written for the kinds that the expression names on the tree, a package's folder and a module's file. So where it names packages alone, a module added later under it is not judged until its glob is written, and where it names modules alone, nor is a package: a glob that names nothing refuses the check (5.1 of [`check.md`](check.md)), so one of the other kind cannot be written ahead.
4. A folder with no `__init__.py` that is added later under a glob is judged by the native rule, where import-linter's walk never enters it: no selector tells the two kinds of folder apart, and the native reading is the stricter one.
5. Where a module and a package share a name, as `app/a.py` beside `app/a/__init__.py`, Python loads the package alone, and so does the native reading; the compatible reading holds both files under the one name, so the two can part on what the module's file imports.

## 4. An ignored import

1. The comment above an ignored import labels it: `# <label>: <reason>`, or `# <label> (<note>): <reason>`, the label one word of letters, digits, `-` and `_`. A comment whose text opens with more than one space after its `#` carries the reason on. Any other comment is a reason with no label.
2. A label holds for each ignored import below it until the next comment that is no carrying on, or the end of the option: one label speaks for a list.
3. An ignored import labelled `debt`, and one with no label, is written as **accepts**: one for each breach that it hides, named by the breach's two ends, so that the breach is counted as owed, and a new import under the same pattern is a new breach. One ignored import can so become several accepts, and `ignores.accepts` counts the accepts. An accept's owner is the one that the note names, as `# debt (owner: billing): …`, else the deepest unit that holds its importing end, else the root package.
4. An ignored import with any other label is written as an **exception**, which sets the import aside for the rules of its contract, as import-linter leaves it out, with its wildcards as section 3 writes them.
5. An ignored import that sets nothing aside is not written, and is left: `matches_no_import`, where it matches none, or `masks_no_breach`, where the contract's verdict is the same without it. Every one so left can be deleted from the contracts at once.

## 5. The files that it writes

1. The units, and each rule that speaks for no one folder, are written in the configuration at the top; each other rule, with its exceptions and its accepts, in the local file of the deepest folder that holds its subject's files, or its second set's (section 8 of [`documents.md`](documents.md)). A rule whose set is a glob stands at or above the folder before the glob's first `*`, so that what is added under the glob is a file of the unit that declares the rule.
2. The command writes only where nothing is declared. A configuration at the top, or a local file, that holds a key other than `format_version`, or at the top `decline` or `impact`, is refused `already_declared`, with that key and its line. A file that stands where one is made is refused `output_exists`, whatever it holds: one that the tree's listing leaves out, as a file that git ignores, among them. Nothing is written on a refusal.
3. Where an `ordy.toml`, or a `[tool.ordy]` table in `pyproject.toml`, stands at the top and declares nothing, what is written follows what the file held, which stays as it was, byte for byte, under the same table. With neither, `ordy.toml` is made.
4. Where a file cannot be written, the command is refused `unwritable_output`, each file that it made is taken away, and the configuration that it followed is written back.

## 6. What it answers

1. The result is a `migration.v0`: `file`, the file of contracts read; `universe` and `when`, as 2.1 writes them; and the parts below, each with its `count`, its `total` and `truncated`, at most twenty of each shown. The result exits `0`, whatever was left.
2. `written` holds each file, `created` or `appended`, with how many units, rules, exceptions and accepts it declares.
3. `contracts` holds each contract, those not migrated first: its `id`, its `type`, its `state`, `migrated` or `not_migrated` with `why`, the ids of its `rules` as a check names them, and the `file` that declares them.
4. `ignores` counts the ignored imports of the migrated contracts: the `total`, the `exceptions` and the `accepts` that they became, those `dropped`, and how many exceptions and accepts stand at the top, `in_root`.
5. `left` holds what was not written, or does not grow: its `cause`, the `contract`, `what`, as the contract writes it, and its `line` in the file of contracts, where that file is in the INI form.

| Cause | What was left |
|---|---|
| `not_migrated` | a contract (1.2) |
| `masks_no_breach` | an ignored import that hides no breach (4.5) |
| `matches_no_import` | an ignored import that matches no import (4.5) |
| `expanded` | a rule, or an ignored import's exception, whose modules are written one by one (3.2) |
| `optional_absent` | an optional layer, or an item of `exhaustive_ignores`, that the tree does not hold (2.4) |
| `forbids_nothing` | a forbidden module that the tree does not hold (2.2) |

6. After a migration of the current folder, the next actions are `ordy check --base HEAD`, which judges what was written, and, with no `--config`, `ordy check --compat`.

## 7. What is not promised

- How the rules are spelled, which rule stands in which file, the ids of a contract's several rules, and the names of the units: a later version may write others that keep the same verdicts.
- The order of the keys in a file, and the words of a reason.
- A migration into a configuration that declares something, and one of a revision of the history.

## 8. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.4, 5.2 to 5.4 | `crates/contexts/engine/application/run/src/engine/migrating/tests.rs`, for what stands at the top and in local files; `crates/faces/cli/tests/it/migrate.rs`, for the files written, followed and taken away; `crates/hosts/ordy/tests/it/lines.rs`, for each line that the leaf states is refused |
| 1.2, 2.1 to 2.5, 4.3 to 4.5 | `crates/contexts/engine/application/compat/tests/it/migrated/rows.rs` and `containers.rs`, each contract judged in both readings; `folds.rs`, for how the two are compared |
| 2.6, 5.1 | `crates/contexts/engine/application/compat/tests/it/migrated/placed.rs`, and `grown.rs` for a glob's rule |
| 3.1 to 3.4 | `crates/contexts/engine/application/compat/tests/it/migrated/grown.rs` and `listed.rs`, each contract judged in both readings before a file is added and after |
| 4.1, 4.2 | `crates/contexts/engine/application/compat/src/migrate/tests.rs`, for each form of a comment |
| 6.1 to 6.5 | `crates/formats/src/migration/tests.rs`; `crates/faces/cli/tests/it/migrate.rs`, on its goldens, and `census.rs`, for the result against its schema |
| 6.6 | `crates/faces/cli/tests/it/migrate.rs` |
| the whole | `crates/hosts/ordy/tests/it/checked/moved.rs`, for the case [`u03-moved-contracts.md`](cases/u03-moved-contracts.md), its contract checked, migrated and checked natively by the program |

3.5 is read from the two readings' own pages, and no test holds it.
