# ordy-api

The Python package of ordy: `import ordy` opens the import graph of a repository's files, read-only, and answers the questions of ordy's commands about it, `why`, `reach`, `dependents` and `select`. `ordy.grimp` gives grimp 3.20's graph of a codebase's modules over the same program, under grimp's names. The distribution also installs two plugins of pytest: `ordy.recorder`, which records which test used which path of a repository, and `ordy.selection`, which runs, of the test files that a decision chose among, those that it owes.

For the command line, the rules and their check, install the program, [`ordy`](https://pypi.org/project/ordy/).

## Install

```sh
pip install ordy-api
```

It needs Python 3.11 or later. It installs the program `ordy` of its own version, which builds the graph that the package opens.

## An example

In a repository whose `app.py` imports `shop.cart` on its line 1, `shop/cart.py` the package `httpx` on its line 1, and `my-scripts/run.py` `app`:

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

The program and the Python package carry one version. Each of the package's surfaces, `import ordy`, `ordy.grimp`, `ordy.recorder` and `ordy.selection`, is in **preview**: it may change or go in any release. None of them is **stable** yet, which would mean that what the versioning page states holds for it.

## Links

- [The Python package](https://github.com/multistable/ordy/blob/main/docs/spec/python.md): what a graph gives, its questions and its refusals
- [Versioning](https://github.com/multistable/ordy/blob/main/docs/versioning.md): the surfaces and their tiers
- [Changelog](https://github.com/multistable/ordy/blob/main/CHANGELOG.md)
- [Repository](https://github.com/multistable/ordy)
