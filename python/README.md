# ordy-api

ordy's Python package: a repository's import graph for your own code, and two plugins for pytest.

- **`import ordy`** opens the graph, read-only, and answers the questions of `ordy why`, `reach`, `dependents` and `query` (its `select`).
- **`ordy.grimp`** answers grimp 3.20's read-only queries, under grimp's names.
- **`ordy.recorder`**, a pytest plugin, records which test used which path of the repository.
- **`ordy.selection`**, a pytest plugin, leaves out the test files that a decision of `ordy impact` does not owe.

It installs the program [`ordy`](https://pypi.org/project/ordy/) too, of its own version, which checks rules and asks these questions in a terminal.

## Install

```sh
pip install ordy-api
```

It needs CPython 3.11 or later.

## An example

In a git repository, run at its top, whose `app.py` imports `shop.cart` on its line 1, `shop/cart.py` the package `httpx` on its line 1, and `my-scripts/run.py` `app`:

```pycon
>>> import ordy
>>> graph = ordy.Graph.open()
>>> chain = graph.why("app.py", "ext:httpx")
>>> [(hop.file, hop.line, hop.imports) for hop in chain.witness.hops]
[('app.py', 1, 'shop/cart.py'), ('shop/cart.py', 1, 'ext:httpx')]
>>> [file.path for file in graph.dependents("shop/cart.py", exclude="shop").files.members]
['app.py', 'my-scripts/run.py']

```

## What is promised

The program and the Python package carry one version. Each of the package's surfaces, `import ordy`, `ordy.grimp`, `ordy.recorder` and `ordy.selection`, is in **preview**: it may change or go in any release.

## Links

- [The Python package](https://github.com/multistable/ordy/blob/main/docs/spec/python.md): what a graph gives, its questions and its refusals
- [Versioning](https://github.com/multistable/ordy/blob/main/docs/versioning.md): the surfaces and their tiers
- [Changelog](https://github.com/multistable/ordy/blob/main/CHANGELOG.md)
- [Repository](https://github.com/multistable/ordy)
