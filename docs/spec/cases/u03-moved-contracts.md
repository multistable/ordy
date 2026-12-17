# U3: moving import-linter's contracts

**For** a team that holds its structure in import-linter's contracts today, some of them "must not import directly". **They want** each contract said plainly as a rule, with the meaning it had, tests included.

"Must not import directly" is a forbid with `direct = true`, which judges what a member names, the module that one of its import statements names, and not what it loads (1.13 of [`rules.md`](../rules.md)), up to its rule's point (1.14), so that up to `loaded` an import read for types only is left out, as import-linter leaves it out when it excludes the imports under `TYPE_CHECKING`. A rule judges the source files alone unless it says that it judges the tests too (1.11), or names its universe (1.18). A contract judges the modules that its graph holds: the files reached from a root package through folders that each hold an `__init__.py`, tests among them, and no other file, so none outside the roots, and none under a folder of a root that holds no `__init__.py`. On this tree, which holds a test inside a root, a test outside and a script in such a folder, that is neither the source files, nor the files of both kinds, nor every file of the roots, and the rule that keeps the contract's meaning names its universe, the files of those modules. [`migrate.md`](../migrate.md) states how the contract is written as that rule, and the second layer writes it. Its first layer holds the forbid on loads and with `direct = true`, in each universe, and shows where the readings part.

## Layer 1: the graph and its rules

The contexts may reach the payment library, the package `sdk/pay`, only through billing's gateway. `checkout.py` loads the library through the gateway and names it nowhere. `charge.py` names the library's client in the body of an `if TYPE_CHECKING:`, for types only (2.6 of [`graph.md`](../graph.md)). A test outside the roots, `tests/test_checkout.py`, names the client directly, to replace it with a stand-in, and a test inside the root `contexts`, `contexts/orders/application/test_totals.py`, names `checkout.py` alone. A script, `contexts/orders/scripts/seed.py`, in a folder that holds no `__init__.py`, names the client too. The gateway, the test outside and the script each load the package's `__init__.py` on the way to the client, by a parent package (2.7), and none of them names it (2.13).

Each rule's subject is every file but the gateway, the library and the script, the two tests among them, and the last rule's holds the script too:

- `only-the-gateway-loads-the-sdk` forbids them to reach a file of the library, up to `loaded`. It is broken by `checkout.py`, which reaches both of the library's files through the gateway; `charge.py`'s import for types only is not followed. It says nothing of tests, so it judges the source files alone (1.11 of [`rules.md`](../rules.md)), and neither test, each of which reaches the library too, is a member.
- `only-the-gateway-names-the-sdk` is the same forbid with `direct = true`, and it is kept: no import statement of `checkout.py` names the library, and `charge.py` names it for types only, which `loaded` does not include (2.16 of [`graph.md`](../graph.md)). It judges no test, inside a root or outside.
- `only-the-gateway-names-the-sdk-even-for-types` is that forbid up to `mentioned`, and `charge.py` breaks it, by its import for types only.
- `only-the-gateway-names-the-sdk-tests-included` is the forbid up to `loaded` judging the tests too, and the test outside the roots breaks it, by the client that it names; it names no `__init__.py` of the library, which it loads on the way. The contract judges no file outside its roots, so this rule says more than it.
- `only-the-gateway-names-the-sdk-in-the-contract` is the forbid up to `loaded` that names its universe, the files of the modules that the contract's graph holds (1.18 of [`rules.md`](../rules.md)): it judges the test inside a root, and neither the test outside nor the script (1.21). It is kept, since the test inside the root names `checkout.py` alone. This is what the contract of the second layer says, and what import-linter keeps.
- `only-the-gateway-loads-the-sdk-in-the-contract` is the forbid on loads in that universe, and shows which files it judges: `checkout.py` breaks it, and so does the test inside the root, which reaches both of the library's files through `checkout.py` and the gateway; the test outside, no file of the universe, does not.
- `only-the-gateway-names-the-sdk-in-every-file-of-the-roots` is the forbid of the contract's rule with the script in its subject and in its universe, every file under the two roots. The script breaks it, by the client that it names: so a universe of every file of the roots says more than the contract, whose graph reaches no module through a folder with no `__init__.py`.

The contract's universe is written here as the union of the folders that hold its modules on this tree, from the top, `//contexts/billing union //contexts/orders/application union //sdk`; the migration of the second layer names the same files of it as the two roots less the script's folder (2.1 of [`migrate.md`](../migrate.md)), so that a package added later is judged too.

The selector of the dependents of the library, asked outside a rule, follows every edge: it names the two tests and the script, which depend on it (1.7 of [`selector.md`](../selector.md)), and `charge.py`. The imports of the test outside the roots are `checkout.py` and the client alone (3.10).

A sketch:

- **Sketch, [`graph.md`](../graph.md) 5:** how a file's text is read into its statements; here each edge is written out as 2.21 and 2.22 give it for the second layer's statements, `from sdk.pay import client` naming `sdk/pay/client.py` and loading `sdk/pay/__init__.py` on the way, with the hop word that the order of 2.6 gives where its statement stands, and less what the graph leaves out: the contexts' own `__init__.py` files and `sdk/__init__.py`, with the edges by a parent package to them, and the edge by a parent package, for types only, from `charge.py` to `sdk/pay/__init__.py`.

```toml layer-1
[graphs.tree]
files = [
  "contexts/billing/domain/charge.py",
  "contexts/billing/infrastructure/gateway.py",
  "contexts/orders/application/checkout.py",
  "contexts/orders/application/test_totals.py",
  "contexts/orders/scripts/seed.py",
  "sdk/pay/__init__.py",
  "sdk/pay/client.py",
  "tests/test_checkout.py",
]
tests = ["contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
certain = [
  ["contexts/billing/domain/charge.py", "sdk/pay/client.py", "for types only"],
  ["contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py", "at import", "parent package"],
  ["contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"],
  ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py"],
  ["contexts/orders/application/test_totals.py", "contexts/orders/application/checkout.py"],
  ["contexts/orders/scripts/seed.py", "sdk/pay/__init__.py", "at import", "parent package"],
  ["contexts/orders/scripts/seed.py", "sdk/pay/client.py"],
  ["tests/test_checkout.py", "contexts/orders/application/checkout.py"],
  ["tests/test_checkout.py", "sdk/pay/__init__.py", "at import", "parent package"],
  ["tests/test_checkout.py", "sdk/pay/client.py"],
]

[[rules]]
id = "only-the-gateway-loads-the-sdk"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
to = "//sdk/pay"
when = "loaded"

[[rules]]
id = "only-the-gateway-names-the-sdk"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
to = "//sdk/pay"
direct = true
when = "loaded"

[[rules]]
id = "only-the-gateway-names-the-sdk-even-for-types"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
to = "//sdk/pay"
direct = true

[[rules]]
id = "only-the-gateway-names-the-sdk-tests-included"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
to = "//sdk/pay"
direct = true
when = "loaded"
tests = true

[[rules]]
id = "only-the-gateway-names-the-sdk-in-the-contract"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
to = "//sdk/pay"
direct = true
when = "loaded"
universe = "//contexts/billing union //contexts/orders/application union //sdk"

[[rules]]
id = "only-the-gateway-loads-the-sdk-in-the-contract"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "tests/test_checkout.py"]
to = "//sdk/pay"
when = "loaded"
universe = "//contexts/billing union //contexts/orders/application union //sdk"

[[rules]]
id = "only-the-gateway-names-the-sdk-in-every-file-of-the-roots"
form = "forbid"
subject = ["contexts/billing/domain/charge.py", "contexts/orders/application/checkout.py", "contexts/orders/application/test_totals.py", "contexts/orders/scripts/seed.py", "tests/test_checkout.py"]
to = "//sdk/pay"
direct = true
when = "loaded"
universe = "//contexts union //sdk"

# On loads, checkout reaches both files of the library; charge's import for types only is not followed, and neither test is judged.
[[judged]]
rule = "only-the-gateway-loads-the-sdk"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/__init__.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py"], certainty = "certain" },
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"], certainty = "certain" },
]

# What checkout names is the gateway alone, and charge names the client for types only; no test is judged.
[[judged]]
rule = "only-the-gateway-names-the-sdk"
on = "tree"
verdict = "kept"
breaches = []

# Up to mentioned, charge's import for types only names the client.
[[judged]]
rule = "only-the-gateway-names-the-sdk-even-for-types"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/billing/domain/charge.py", reached = "sdk/pay/client.py", chain = ["contexts/billing/domain/charge.py", "sdk/pay/client.py"], certainty = "certain" },
]

# The test outside the roots names the client, and loads the package's __init__.py by a parent package, never named.
[[judged]]
rule = "only-the-gateway-names-the-sdk-tests-included"
on = "tree"
verdict = "broken"
breaches = [
  { member = "tests/test_checkout.py", reached = "sdk/pay/client.py", chain = ["tests/test_checkout.py", "sdk/pay/client.py"], certainty = "certain" },
]

# In the contract's universe, the test inside a root is judged and names checkout alone, and neither the test outside nor the script is judged: kept, as import-linter keeps the contract.
[[judged]]
rule = "only-the-gateway-names-the-sdk-in-the-contract"
on = "tree"
verdict = "kept"
breaches = []

# On loads in that universe, checkout and the test inside the root each reach both files of the library; the test outside is no file of it.
[[judged]]
rule = "only-the-gateway-loads-the-sdk-in-the-contract"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/__init__.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py"], certainty = "certain" },
  { member = "contexts/orders/application/checkout.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"], certainty = "certain" },
  { member = "contexts/orders/application/test_totals.py", reached = "sdk/pay/__init__.py", chain = ["contexts/orders/application/test_totals.py", "contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/__init__.py"], certainty = "certain" },
  { member = "contexts/orders/application/test_totals.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/application/test_totals.py", "contexts/orders/application/checkout.py", "contexts/billing/infrastructure/gateway.py", "sdk/pay/client.py"], certainty = "certain" },
]

# With every file of the roots judged, the script, which the contract's graph does not hold, names the client.
[[judged]]
rule = "only-the-gateway-names-the-sdk-in-every-file-of-the-roots"
on = "tree"
verdict = "broken"
breaches = [
  { member = "contexts/orders/scripts/seed.py", reached = "sdk/pay/client.py", chain = ["contexts/orders/scripts/seed.py", "sdk/pay/client.py"], certainty = "certain" },
]

# The two tests and the script depend on the library, and the rules that say nothing of tests judge neither test; outside a rule, charge does too.
[[selected]]
on = "tree"
selector = { dependents = ["sdk/pay/__init__.py", "sdk/pay/client.py"] }
files = [
  "contexts/billing/domain/charge.py",
  "contexts/billing/infrastructure/gateway.py",
  "contexts/orders/application/checkout.py",
  "contexts/orders/application/test_totals.py",
  "contexts/orders/scripts/seed.py",
  "sdk/pay/__init__.py",
  "sdk/pay/client.py",
  "tests/test_checkout.py",
]

# What the test outside the roots names: checkout and the client, and not the package it loads on the way.
[[selected]]
on = "tree"
selector = { imports = ["tests/test_checkout.py"] }
files = ["contexts/orders/application/checkout.py", "sdk/pay/client.py"]
```

## Layer 2: the contract file, moved

The contract file is import-linter's own form, and import-linter keeps it on this tree: `checkout.py` names no module of `sdk.pay`, its import of the library is indirect, `charge.py`'s import under `TYPE_CHECKING` is excluded, the test inside `contexts.orders` names `checkout` alone, `tests` is no root package, so the test outside is not judged, and the script stands under a folder that holds no `__init__.py`, so it is no module of the contract's graph.

The contract is checked where it stands, then migrated, and then the change is checked in the native reading, by the rule that the migration wrote: the first layer's `only-the-gateway-names-the-sdk-in-the-contract`. The history is one commit, which holds the two packages' `__init__.py` alone, so that every other file is what the change adds.

```toml layer-2
waits_for = ["graph.md 5"]

[tree]
".importlinter" = '''
[importlinter]
root_packages =
    contexts
    sdk
exclude_type_checking_imports = True

[importlinter:contract:sdk]
name = Contexts never import the payment library directly
type = forbidden
source_modules =
    contexts.billing.domain
    contexts.orders
forbidden_modules =
    sdk.pay
allow_indirect_imports = True
'''
"contexts/__init__.py" = ""
"contexts/billing/__init__.py" = ""
"contexts/billing/domain/__init__.py" = ""
"contexts/billing/domain/charge.py" = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    from sdk.pay import client\n\nTOTAL = 0\n"
"contexts/billing/infrastructure/__init__.py" = ""
"contexts/billing/infrastructure/gateway.py" = "from sdk.pay import client\n"
"contexts/orders/__init__.py" = ""
"contexts/orders/application/__init__.py" = ""
"contexts/orders/application/checkout.py" = "from contexts.billing.infrastructure import gateway\n"
"contexts/orders/application/test_totals.py" = "from contexts.orders.application import checkout\n"
"contexts/orders/scripts/seed.py" = "from sdk.pay import client\n"
"sdk/__init__.py" = ""
"sdk/pay/__init__.py" = ""
"sdk/pay/client.py" = "TIMEOUT = 5\n"
"tests/test_checkout.py" = "from contexts.orders.application import checkout\nfrom sdk.pay import client\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"contexts/__init__.py" = ""
"sdk/__init__.py" = ""

[[commands]]
line = "ordy check --compat"
words = ["check", "--compat"]
exit = 0
answer = "One line, a result: the contract `sdk`, a `forbidden` one, read where it stands and kept, as import-linter keeps it."

[[commands]]
line = "ordy rules migrate"
words = ["rules", "migrate"]
exit = 0
answer = "One line, a result: the contract `sdk` migrated to the rule `contexts/sdk`, and two files made: `ordy.toml`, which declares the unit `contexts`, and `contexts/ordy.toml`, which declares the rule, a forbid with `direct = true` up to `loaded` from the contract's source modules to `//sdk/pay`, its universe the files of the two roots but the script's folder; nothing left."

[[commands]]
line = "ordy check"
words = ["check"]
exit = 0
answer = "One line, a result: the rule `contexts/sdk` kept, with nothing new and nothing owed, as the contract is kept."
```
