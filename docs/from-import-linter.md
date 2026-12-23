# From import-linter

For a team whose import-linter contracts stand in `.importlinter`, in `[tool.importlinter]` of `pyproject.toml` or in `importlinter.toml`: install ordy, judge your contracts as they are, move them into ordy's own rules, and check every pull request. Each output below is ordy 0.1.0-alpha.7's, shortened only where `…` stands; any alpha may change it.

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
pip install --pre ordy
```

Or `uv tool install ordy`. Every version of ordy that PyPI offers is an alpha, so a plain `pip install ordy` finds none: pip takes an alpha with `--pre`, or with the version named, `pip install ordy==0.1.0a7`. uv takes one by itself where no other version stands.

```text
$ ordy --version
{"format_version":1,"ok":true,"command":"ordy","args":{},"result":{"version":"0.1.0-alpha.7"},…}
```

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

Your contracts' file is never written, so `ordy check --compat` reads it as before. `left` lists what was not written, or does not judge as the contract does, each with its cause: a contract of a type you wrote yourself is left `not_migrated`. The command exits `0` whatever it left: [section 6 of the migration's page](spec/migrate.md#6-what-it-answers) names every cause.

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

`ordy init` drafts the rules of a repository that declares none, in `ordy.toml`: a unit for each package or module of the first level that holds two or more, granted what its imports need today and no more.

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
          fetch-depth: 0
      - uses: actions/setup-python@v7
        with:
          python-version: "3.x"
      - run: pip install ordy==0.1.0a7
      - run: ordy check --base origin/main --human
```

`fetch-depth: 0` fetches the history, and `origin/main` with it: from the default checkout, which is shallow, the check is refused `shallow_history`, with the exit `3`. A checkout in CI records no default branch, so the job names the base; name yours where it is not `main`. On its first run, a breach that `main` already holds is owed, not new, and the job passes:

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
