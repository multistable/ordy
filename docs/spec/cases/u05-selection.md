# U5: a YAML file, a conftest and the lock file change together

**For** a developer whose change touches a data file, a conftest, the lock file and a module at once, and for the CI that runs what the change owes. **They want** the tests that the change owes, and to know which part of the answer the pages state.

The first clause of a selection is a selector, and its first layer is that clause alone: the dependents of what the change touches, intersected with the test files, `kind:test` (1.6 of [`selector.md`](../selector.md)), asked of the base and of the head. Its claim on a possible edge is 3.9 of [`selector.md`](../selector.md): a selector asked outside a rule reads the possible graph at a positive place, as a rule's strict reading does, and follows every edge (3.7), so that a selection misses no file that the graph may reach. What `ordy impact` answers of that clause is [`impact.md`](../impact.md), whose decision is every test. The rest of a selection is what sections 6 and 7 of [`impact.md`](../impact.md) state: what a test was recorded opening (the YAML file), and a repository's own policy, which never makes a change owe fewer tests, save by an entry that says which tests use a path or that none does (the lock file, a default input, needs none).

## Layer 1: the graph and the selector

The change touches `tests/api/conftest.py`, `shop/prices.yaml`, `uv.lock` and `shop/rates.py`, and adds a test, `tests/api/test_orders.py`. Each graph says `kinds = "read"`: its test files are those that its paths give, each standing under the folder `tests`, the conftest among them (1.21 of [`graph.md`](../graph.md)). Every test below `tests/api/` reaches its conftest by an edge of its own, since it stands in the conftest's scope (2.64 of [`graph.md`](../graph.md)). `tests/test_rates.py` loads `shop/rates.py` by a name computed when it runs, so that edge is possible.

- On the base, the clause selects `tests/api/test_api.py`, which reaches the conftest, `tests/test_rates.py`, which may reach `shop/rates.py`, and the conftest itself, a test file that the change touches.
- On the head, it selects the new `tests/api/test_orders.py` too.
- No test reaches `shop/prices.yaml` or `uv.lock` by an edge: `shop/prices.py` opens the YAML file as data, and nothing loads the lock file.

Sketches:

- **Sketch, [`selector.md`](../selector.md) 5:** what `changed:` names as a selector; here what the change touches, which is 2.1 of [`impact.md`](../impact.md) for the Python files, is written out as paths.

```toml layer-1
[graphs.base]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml", "shop/rates.py",
  "tests/api/conftest.py", "tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py",
  "uv.lock",
]
tests = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py"]
kinds = "read"
certain = [
  ["shop/cart.py", "shop/prices.py"],
  ["tests/api/test_api.py", "tests/api/conftest.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]
possible = [
  ["tests/test_rates.py", "shop/rates.py"],
]

[graphs.head]
files = [
  "shop/cart.py", "shop/ledger.py", "shop/prices.py", "shop/prices.yaml", "shop/rates.py",
  "tests/api/conftest.py", "tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py",
  "uv.lock",
]
tests = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_cart.py", "tests/test_ledger.py", "tests/test_rates.py"]
kinds = "read"
certain = [
  ["shop/cart.py", "shop/prices.py"],
  ["tests/api/test_api.py", "tests/api/conftest.py"],
  ["tests/api/test_orders.py", "tests/api/conftest.py"],
  ["tests/test_cart.py", "shop/cart.py"],
  ["tests/test_ledger.py", "shop/ledger.py"],
]
possible = [
  ["tests/test_rates.py", "shop/rates.py"],
]

[[selected]]
on = "base"
selector = "dependents(//tests/api/conftest.py union //shop/prices.yaml union //uv.lock union //shop/rates.py union //tests/api/test_orders.py) intersect kind:test"
files = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/test_rates.py"]

[[selected]]
on = "head"
selector = "dependents(//tests/api/conftest.py union //shop/prices.yaml union //uv.lock union //shop/rates.py union //tests/api/test_orders.py) intersect kind:test"
files = ["tests/api/conftest.py", "tests/api/test_api.py", "tests/api/test_orders.py", "tests/test_rates.py"]
```

## Layer 2: the tests that the change can reach, and why

The head is the working tree below over the one commit of its history, which `HEAD` and `origin/main` both name, as [`check.md`](../check.md) finds a base. `crates/hosts/ordy/tests/it/stated/impacted.rs` runs the first three lines over that history, and holds the tests of the first two to the first layer's, on the head, save one: `tests/api/conftest.py` is a test file and no test, so it stands in a chain and is not listed (1.2 of [`impact.md`](../impact.md)). The third gives a recording of each test that the base holds, which the working tree holds and the history's own rules ignore: its `commit` is the full id of the history's one commit, the base, which the case writes as `<commit>` and its runner as `git` made it, since a recording's commit is read as a full id alone (6.6 of [`impact.md`](../impact.md)). It adds the one test that the recording owes, and writes the decision's two files (1.6 of [`impact.md`](../impact.md)). The name that `tests/test_rates.py` makes from two strings is the possible edge of the first layer (2.69 and 2.70 of [`graph.md`](../graph.md)).

Only `query` takes a selector, and it is quoted. Its answer is a sketch:

- **Sketch, [`selector.md`](../selector.md) 5:** the last command and its answer, since this version reads no `changed:` (8.24 there). The first layer's selector, which writes the change out as paths, is refused `names_nothing` on a real tree, since `//shop/prices.yaml` is no Python file and so no file of the graph (4.5 of [`questions.md`](../questions.md)).

```toml layer-2
waits_for = ["selector.md 5"]

[tree]
"tests/api/conftest.py" = "import pytest\n\n\n@pytest.fixture\ndef client():\n    return 'api'\n"
"tests/api/test_orders.py" = "def test_place(client):\n    assert client\n"
"shop/rates.py" = "RATE = 2\n"
"shop/prices.yaml" = "coffee: 3\n"
"uv.lock" = "version = 1\n"
"run.jsonl" = "{\"format_version\":1,\"producer\":\"example-recorder 1.0.0\",\"name\":\"r1\",\"commit\":\"<commit>\",\"whole\":true,\"actors\":[{\"file\":\"shop/prices.py\"},{\"test\":\"tests/test_rates.py\"},{\"test\":\"tests/api/test_api.py\"},{\"test\":\"tests/test_cart.py\"},{\"test\":\"tests/test_ledger.py\"}]}\n{\"path\":\"shop/ledger.py\",\"loaded\":[1]}\n{\"path\":\"shop/prices.yaml\",\"opened\":[0]}\n"

[history]
remote = "origin"
branch = "main"

[history.commit]
"shop/cart.py" = "from shop import prices\n"
"shop/ledger.py" = ""
"shop/prices.py" = "PRICES = open('shop/prices.yaml')\n"
"shop/prices.yaml" = "coffee: 2\n"
"shop/rates.py" = "RATE = 1\n"
"tests/api/conftest.py" = "import pytest\n"
"tests/api/test_api.py" = "def test_api():\n    assert 1\n"
"tests/test_cart.py" = "from shop import cart\n"
"tests/test_ledger.py" = "from shop import ledger\n"
"tests/test_rates.py" = "import importlib\n\nrates = importlib.import_module('shop.' + 'rates')\n"
"uv.lock" = "version = 0\n"
".gitignore" = "run.jsonl\n"

[[commands]]
line = "ordy impact"
words = ["impact"]
exit = 0
answer = "One line, a result: every test is to run, since `uv.lock` is a default input, nothing says which test uses `shop/prices.yaml`, three of the five tests are owed, more than half, and no recording is given; the three are `tests/api/test_api.py` by the conftest that it reaches, `tests/api/test_orders.py` as changed, and `tests/test_rates.py` by `shop/rates.py`, which it may reach; each is pulled by one file; and no changed module is left that no test reaches."

[[commands]]
line = "ordy impact --test tests/api/test_api.py"
words = ["impact", "--test", "tests/api/test_api.py"]
exit = 0
answer = "The same, its one test with its chain: one certain hop, at import and with no line, by which pytest loads `tests/api/conftest.py`."

[[commands]]
line = "ordy impact --recording run.jsonl --out decided"
words = ["impact", "--recording", "run.jsonl", "--out", "decided"]
exit = 0
answer = "One line, a result: the recording `r1` of the base's commit is read, and explains `shop/prices.yaml`, which `shop/prices.py` opened for whoever loaded it; so `tests/test_cart.py` is owed too, by the recording, its chain two edges to `shop/prices.py` and the use; the recording's one load that no edge explains, `tests/test_rates.py` loading `shop/ledger.py`, is counted as `unmodelled` and owes nothing; every test is still to run, by `uv.lock` and by four tests of five; `decided/decision.json` holds the decision, those four tests with their chains, and `decided/tests.txt` the five tests of the suite."

[[commands]]
line = "ordy query 'dependents(changed:origin/main) intersect kind:test'"
words = ["query", "dependents(changed:origin/main) intersect kind:test"]
exit = 0
answer = "Sketch: the first clause alone, in its canonical form, and the four test files that it names, the conftest among them."
```
