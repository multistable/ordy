# From import-linter

For a team whose import-linter contracts stand in `.importlinter`, in `[tool.importlinter]` of `pyproject.toml` or in `importlinter.toml`: install ordy, judge your contracts as they are, move them into ordy's own rules, and check every pull request. Each output below is that of the version that the job of [section 5](#5-in-ci) installs, shortened only where `…` stands. Any release may change its words, which are for a person, as [Versioning](versioning.md#the-surfaces-and-their-tiers) says.

The example is a small project whose `.importlinter` holds two contracts. `shop/web.py` imports `shop.orders` and `shop.prices`, and `shop/orders.py` imports `shop.database`.

```ini
[importlinter]
root_package = shop

[importlinter:contract:layers]
name = Web on top of orders on top of the database
type = layers
layers =
    shop.web
    shop.orders
    shop.database

[importlinter:contract:prices-stay-pure]
name = Prices never touch the database
type = forbidden
source_modules =
    shop.prices
forbidden_modules =
    shop.database
```

## 1. Install

```sh
pip install ordy
```

Or `uv tool install ordy`. `ordy --version` says which you have.

## 2. Your contracts, judged as they are

```text
$ ordy check --compat --human
=============
Import Linter
=============
…
Web on top of orders on top of the database KEPT
Prices never touch the database KEPT

Contracts: 2 kept, 0 broken.
```

`--compat` reads your contracts where import-linter finds them and judges the whole working tree by them, as `lint-imports` does; nothing of import-linter runs. It exits as import-linter does: `0` where every contract is kept, `1` otherwise. Without `--human` it prints one line of JSON, for scripts and agents:

```text
$ ordy check --compat
{"format_version":1,"ok":true,"command":"ordy check","args":{"compat":true},"result":{…,"file":".importlinter","files":5,"dependencies":3,"kept":2,"broken":0,"not_judged":0,"contracts":[…]…}
```

From 0.1.3, `--compat` says how many files of your packages import-linter does not read, and names the folders: those with no `__init__.py`, inside a package. A contract can stay kept whatever the files there import. Add an empty `__init__.py` to each, and import-linter reads them. A contract may then break, and an ignored import may match nothing, for which import-linter stops before it judges any contract.

From 0.2.0, `--compat` judges no contract while a file of your packages is not read whole: each is not judged, with the file and why, and the check exits `1`. import-linter stops at a syntax error too; it reads a file that declares `latin-1` or the like, which ordy reads only where the file holds ASCII alone.

If the check stops with `Could not find package 'app' in your Python path`, your package stands in a folder that ordy didn't take for a root, as one that a `PYTHONPATH` in your CI names. Name that folder in `roots`, at the head of an `ordy.toml` at the repository's top or in `[tool.ordy]` of `pyproject.toml`: for the package `app` at `backend/app/__init__.py`, `roots = [".", "backend"]`. The key takes the place of the roots that ordy found, so write those first, as `ordy profile` lists them under `roots.used`, and your other rules still see the files that they saw. From 0.2.0, the refusal's `fix` gives the whole line when one folder more is the whole answer and the list is short and plain enough to quote, and otherwise asks you for each folder that your root packages are imported from.

From 0.2.0, where your file sets `exclude_type_checking_imports`, `--compat` leaves out what stands under any `if TYPE_CHECKING:`, wherever the name comes from, as import-linter does. ordy's own rules leave it out only where the name is `typing`'s or `typing_extensions`'s, or is assigned `False`, so an import under a `TYPE_CHECKING` that a module of yours gives can break the rule that a kept contract becomes. In that file, write `from typing import TYPE_CHECKING` and test that name, or `import typing` and test `typing.TYPE_CHECKING`, where `typing` is Python's own module, and the rule leaves the import out too where that import stands above the test in the file's text and is the only statement before the test that binds the name or deletes it: below a function that tests the name, or after another binding of it, it does not.

A contract of a type you wrote yourself, one that `contract_types` names, is never run: it is not judged, with that reason, and the check exits `1`.

## 3. Into ordy's own rules

```text
$ ordy rules migrate
{"format_version":1,"ok":true,"command":"ordy rules migrate",…,"written":{…,"files":[{"file":"ordy.toml","how":"created",…},{"file":"shop/ordy.toml","how":"created","units":0,"rules":3,…}]},"contracts":{…,"contracts":[{"id":"layers","type":"layers","state":"migrated","rules":["shop/layers-shop-orders","shop/layers-shop-database"],…},{"id":"prices-stay-pure","type":"forbidden","state":"migrated","rules":["shop/prices-stay-pure"],…}]},…,"left":{"count":0,…}},…}
```

It writes your contracts as rules over your files' paths: `ordy.toml` at the top, and an `ordy.toml` in the deepest folder that holds the files each rule is about. `prices-stay-pure` becomes, in `shop/ordy.toml`:

```toml
[[forbid]]
from = "//shop/prices.py"
id = "prices-stay-pure"
mechanisms = ["import statement"]
possible = "hold"
to = "//shop/database.py"
universe = '"//shop"'
when = "mentioned"
```

**A contract's name is not carried.** The rule takes the contract's id, and a refusal prints that. Write what the name said as the rule's `why`, and each refusal says it too: here, `why = "Prices never touch the database."`. In a file of the INI form, the migration takes the comment that stands directly above a contract as its `why`, and in any form its `broken_contract_guidance` as its `fix`.

A `layers` contract that names its `containers` usually becomes a `[[units]]`, with the layers in the contract's order, and each ignored import an `[[exceptions]]` beside it. The first contract of [kedro](https://github.com/kedro-org/kedro), eight layers of the package `kedro`, becomes this in `ordy.toml`, with one of its four exceptions shown:

```toml
[[exceptions]]
from = "//kedro/runner/task.py"
rule = "kedro/layers/runner"
to = "//kedro/framework/project/__init__.py"
why = "Ignored in the contract file, a TOML file, whose comments are not read: write its reason here."

[[units]]
layers = ["framework/cli", "framework/session", "framework/context", "framework/project", "runner", "io", "pipeline", "config"]
match = "//kedro"
open = true
possible = "hold"

[units.mechanisms]
layers = ["import statement"]

[units.when]
layers = "mentioned"
```

Each layer but the top has a rule of its own, as `kedro/layers/runner`. Write the contract's name yourself, in a table beside the last two: `[units.why]`, with `layers = "…"`. The migration writes that table only from a comment above the contract, as it does a rule's `why`, and never from the name. The `why` of an exception is yours to write as well, where no comment gave the reason, or where the contracts' file is a TOML file, as kedro's is, whose comments are not read. [Writing rules](writing-rules.md) says what each key does, and in [section 3](writing-rules.md#3-one-part-never-imports-another-itself) what a contract with `allow_indirect_imports`, or the rule with `direct = true` that it becomes, does not see.

Your contracts' file is never written, so `ordy check --compat` reads it as before. `left` lists what was not written, or does not judge as the contract does, each with its cause: a contract of a type you wrote yourself is left `not_migrated`. [The migration's page](spec/migrate.md#6-what-it-answers) has a table of the causes. The command exits `0` whatever it left.

Then `ordy check` judges your change against the remote's default branch, or the base that `--base` names:

```text
$ ordy check --human
checked the working tree over 4e901dff9644 against origin/main, the remote's default branch, at 4e901dff9644, with the configuration ordy.toml
…
  shop/layers-shop-database: 0 new, 0 owed, 0 paid
  shop/layers-shop-orders: 0 new, 0 owed, 0 paid
  shop/prices-stay-pure: 0 new, 0 owed, 0 paid
passed
…
```

Say a change makes `shop/prices.py` import `shop.orders`:

```text
$ ordy check --human
…
BROKEN shop/prices-stay-pure: shop/prices.py can now reach shop/database.py, counting what is imported for types only.
  shop/prices.py:1 imports shop/orders.py (at import, import statement)  (added by the change)
  shop/orders.py:1 imports shop/database.py (at import, import statement)
  declared: shop/ordy.toml:21
…
refused: a held rule has a new certain breach, or was not judged
…
```

`ordy check` exits `4` where it refuses a change, and `0` where it passes it. To go back, `ordy rules freeze --out contracts.ini` writes your rules as one file of import-linter's contracts.

## 4. No contracts yet

`ordy init` drafts the rules of a repository that declares nothing: a `[[units]]` for each part that it finds, granted what its imports need today and no more. [Writing rules](writing-rules.md) shows each kind of rule that you can write yourself.

```text
$ ordy init
{"format_version":1,"ok":true,"command":"ordy init","args":{},"result":{…,"file":"ordy.toml","grants":{"reads":3,"publishes":3},"units":{…,"units":[{"name":"database",…},{"name":"orders","match":"//shop/orders","reads":1,"publishes":1},{"name":"prices",…},{"name":"web",…}]},"held":true},…}
```

Its unit `orders`:

```toml
[[units]]
match = "//shop/orders"
publishes = ["//shop/orders.py"]
reads = ["unit:database"]
```

Every rule of the draft is kept on the code as it stands, so the next import that it does not grant refuses the change: `BROKEN prices/reads: shop/prices.py now names shop/orders.py.`

## 5. In CI

```yaml
name: ordy
on: pull_request
permissions:
  contents: read
jobs:
  ordy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 2
      - uses: actions/setup-python@v7
        with:
          python-version: "3.x"
      - run: pip install ordy==0.1.3
      - run: ordy check --base HEAD^1 --human
```

On a pull request, GitHub checks out your branch merged into the branch that it goes to, and `HEAD^1` is that branch as it stood. So the job needs two commits of the history, `fetch-depth: 2`, and no name of a branch. From the default checkout, of one commit, the check is refused `shallow_history`, with the exit `3`. To judge a branch that is not such a merge, fetch the whole history with `fetch-depth: 0`, and name the branch: `--base origin/main`.

A change of your rules can let through what the same change breaks, so have a code owner look at each change of an `ordy.toml`, of a `pyproject.toml` and, while the job runs `--compat`, of your contracts' file.

On its first run, a breach that `main` already holds is owed, not new, and the job passes:

```text
…
  shop/prices-stay-pure: 0 new, 1 owed, 0 paid
    owed: shop/prices.py can reach shop/database.py, counting what is imported for types only
passed
…
```

To keep judging your contracts' file as well, add `- run: ordy check --compat --human`.

## 6. What differs from import-linter

- `ordy check` judges a change: a breach that the base already holds is owed, and only a new one refuses. `--compat` judges the whole tree, as import-linter does.
- `--compat` runs nothing of import-linter: a contract of a type you wrote yourself is not judged. [The compatible reading's page](spec/compat.md) names the rest.
- `--compat` judges as import-linter 2.15 does, and as 2.18 does where 2.18 reads a file otherwise: a team on 2.18 gets 2.18's answer, and a file that 2.18 refuses for an unknown option, a boolean that is neither word or no contract at all is refused, or its contract not judged ([1.1 there](spec/compat.md#1-what-it-holds-to)).
- Migrated and then frozen, your contracts come back as they were, their names and comments aside, but for what the migration lists and the ten differences that [section 8.2 of the migration's page](spec/migrate.md#8-the-round-trip) names.
