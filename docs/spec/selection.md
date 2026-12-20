# The selection

The plugin of pytest that runs, of the test files that a decision chose among, those that it owes: it reads a decision's record, of section 9 of [`record.md`](record.md), as `ordy impact --out` writes one (1.6 of [`impact.md`](impact.md)), and leaves out of what pytest collects each test file of the decision's `suite` that the decision does not owe. Where it cannot hold the decision to the checkout as it stands, or the decision says too little to narrow by, every test runs, and the run says why: the selection never runs fewer tests than the decision owes. The plugin is in preview: a release may change anything that this page states.

## 1. The run

```sh
ordy impact --out .ordy
pytest --ordy-decision=.ordy/decision.json
```

1. The **selection** is the module `ordy.selection` of the Python package, a plugin of pytest that pytest finds in every run of an environment that holds the package, by the entry point `ordy`, so that `-p no:ordy` blocks it. Without its option, `--ordy-decision=<file>`, it does nothing and says nothing, and loads no extension module.
2. The file is read from the folder that pytest starts in, once, as the run is configured, by the one reader of the format, so that the selection reads a decision as the program reads it. The file is opened at its path as written, so that the system says whether it can be read, as it says to any program; the decision's own files are where that path leads, each link followed (2.1).
3. The run is refused before any test, as pytest refuses a wrong use of it, with status `4`, where the option and its file are two words, since pytest, as it looks for its configuration, takes a file that stands alone for a path of tests, and may then read another configuration.

## 2. When it narrows

1. The selection narrows a run where the decision is `narrowed`, states its `suite`, and is of the checkout as it stands, the repository that holds the folder that pytest starts in:
   - a decision of a commit, whose `working` is absent, where its `commit` is the commit checked out and no file differs from it, neither a file that git tracks nor one that git neither tracks nor ignores, but the decision's own `decision.json` and the `tests.txt` beside it, where the path leads (1.2), however the option writes it;
   - a decision of a working tree, where each path at which the tree differs now from its base, the first commit of its `base.commits`, is one of its `changed`, or the decision's own, and each path of `changed` holds the bytes whose digest its `digests` states, or nothing where it states none.
2. Otherwise every test runs, and the run says why: the file cannot be read, is not UTF-8, or is refused by the reader, as a record of another version is; the decision is `everything`, and the run names its grounds; it states no `suite`; it is of a working tree and states no `digests`; it is of another commit; the checkout has moved since, and the run names the first path at which it moved and how many more there are; or it cannot be held to the checkout, as where the folder is in no repository of git with a commit, git is not installed, or git does not know the decision's base (2.1).
3. The selection does not judge whether the decision's base is the one that the caller meant: a decision is of the change that it names, and another base is another decision.

## 3. What it leaves out

1. Where it narrows, each file that pytest walks to as it collects, that is a test file of `suite`, by its path from the top of the repository, and that the decision does not owe, is not collected: pytest never imports it.
2. A folder is never left out, and neither is a file that is itself a path that pytest collects from (4.4), since pytest never asks of it: one that the command line gives, or one that the `testpaths` of the configuration give where it gives none, by name or by a pattern. A test file that `suite` does not hold runs: one outside the tests that the decision chose among, one new since the decision, or a file that the decision does not know as a test, as a module of doctests is.
3. The selection answers last of those that pytest asks whether to leave a file out, so that a conftest that keeps a file, or leaves one out, is heeded first.
4. Under `pytest-xdist`, the process that leads the run reads the decision, and hands each worker what to leave out: no worker reads the decision or asks git, so every worker collects the same files, even where the decision's file changes as the run goes. Each worker tells it back how many files it left out, how many tests were deselected there (4.2), the path of each test file that it collected (4.3), and which of those a conftest or another plugin kept (4.1).

## 4. The end of the run

1. The run says at its end, under the heading `ordy`, either why every test runs (2.2), or, where it narrowed, how many test files it collected that the decision owes, how many of `suite` it did not collect, not owed, and how many it collected that the decision says nothing of; and the files that the decision owes that the run did not collect, as where it was given a part of the suite, the first ten named. A test file of `suite` that the decision does not owe is collected where it is itself a path that pytest collects from (3.2), or where a conftest or another plugin tells pytest to collect it (3.3), as a conftest whose `pytest_ignore_collect` answers `False` for every file does. Where there are files of the second kind, the run says whose doing it is and how many they are, each counted once however many workers collected it; of the first it says nothing, though they run, as where `testpaths` names each test file.
2. A run that ends with no test, in which the selection left out a test file beneath a path that pytest collects from (4.4), and in which every process told what it did and none deselected a test, as `-k` and `-m` deselect, exits `0`, and says that the decision owes no test of this run, where pytest exits `5` for a run with no test. Otherwise pytest's own exit stands: `5` for a narrowed run that `-k` or `-m` leaves with no test, for one whose paths hold no test file, whatever pytest walked past on its way to them, for one in which a worker of `pytest-xdist` told nothing, and for one in which the selection left nothing out.
3. A test file is counted by its own path, whichever folder the run is rooted in, as `-c` and `--rootdir` choose it, and never by its test's id.
4. The paths that pytest collects from are those that the run was given, or else the `testpaths` of its configuration, or else the folder that it starts in, as pytest decides; pytest 9, unless `--keep-duplicates` is given, drops a path that lies within another, so that a file given beside its folder is left out as the folder's others are; under `--pyargs`, a module that Python finds stands for its file, and a package for its folder, as pytest finds them. Pytest reads them as it begins to collect, and the selection asks it, and looks for no module itself: so a package that `--pyargs` names is loaded no earlier than in a run without the option, whether the selection narrows the run or not.

## 5. What is not promised

- That the decision's base is the one that the caller meant (2.3).
- What a conftest above files that are all left out loads: it still loads, since a folder is never left out.
- A test file that pytest collects through a path that the top of the repository does not hold, which runs.
- A run on Windows, which no test holds.
- That a run that exits `0` was left with no test by the decision alone: where the selection left out a file and another plugin's `pytest_ignore_collect` leaves out the rest, the run exits `0` too, and says the same.
- The text of what the run says at its end.

## 6. What holds each statement

| Statement | Held by |
|---|---|
| 1.1 | `python/tests/test_selection.py`, for a run without the option, in a process of its own, which loads the plugin and no extension module and has no section `ordy`, and for `-p no:ordy`; `python/tests/test_native.py`, for each module of the package imported by a fresh interpreter, `ordy.selection` among them |
| 1.2 | `python/tests/test_selection.py`, for a decision named by its path from the folder that pytest starts in, in each test; for one named through `..`, from a folder of the top's project and from a project of its own; for one named through a link from outside the repository, and through a link inside it to the file and to its folder; for a path that the system refuses, through a folder that is not there and with a last `.` after the file, each not read; and for one that the reader refuses, said in the reader's words |
| 1.3 | `python/tests/test_selection.py`, for the option and its file as two words |
| 2.1 | `python/tests/test_selection.py`, for a decision of the commit checked out and one of a working tree, each narrowing, for a base of two commits, held to the first, for one named through `..` and by its whole path, and for one named through each link of 1.2, each narrowing; `python/tests/test_checkout.py`, for the paths at which a tree differs from a revision, and a revision that git does not know |
| 2.2 | `python/tests/test_selection.py`, for a file missing, one not UTF-8, one not JSON, a record of version `0` and one whose version is text; a decision `everything`; one with no `suite`; one of another commit; a tracked file edited and an untracked file since a decision of a commit; a file edited, a new file, both, and no `digests`, since a decision of a working tree; a folder in no repository, and a base that the repository does not hold |
| 3.1, 3.2 | `python/tests/test_selection.py`, for a narrowed decision, a test file that the decision says nothing of, a file that the command line gives, and one that `testpaths` gives by its name and by a pattern |
| 3.3 | `python/tests/test_selection.py`, for a conftest that keeps a file |
| 3.4 | `python/tests/test_selection.py`, for a run with `-n 0` and with `-n 2`, in which each worker's conftest, before it collects, writes over the decision one that owes another file; and the runs of 4.2 with `-n 2` |
| 4.1 | `python/tests/test_selection.py`, for twelve files owed outside the run, of which ten are named; for a conftest that answers `False` for every file, in one process and under `pytest-xdist` with two processes; and for a file that is itself a path that pytest collects from, given on the command line or by `testpaths`, of which the run says nothing |
| 4.2 | `python/tests/test_selection.py`, for a narrowed decision that leaves no test of the run, for `-k` and `-m` that leave none, and for a folder given that holds no test file beside files left out, one that holds none on the way to it, and a folder of files left out, each in one process and under `pytest-xdist` with two processes; for a worker that tells nothing; and for a decision that chose among no file |
| 4.3 | `python/tests/test_selection.py`, for a test file collected outside the folder that the run is rooted in, by `-c` of a project's configuration and by `--rootdir`, each in one process and under `pytest-xdist` with two processes |
| 4.4 | `python/tests/test_selection.py`, for a file given beside its folder; for `testpaths` of no test and of files left out, a run started in a folder of no test, and `--pyargs` of a package of files left out, of one of no test, of one with no `__init__.py`, and of one found through `..` whose files lie in a package below it, and for a package that `--pyargs` names, not loaded as the session starts, under a decision that narrows and one that does not, each in one process and under `pytest-xdist` with two processes |
