# The recorder

The plugin of pytest that records a run of a suite: which test used which path, written in the format `recording.v0` of section 6 of [`impact.md`](impact.md), so that `ordy impact --recording` can narrow a change to the tests that it owes. This page states what the plugin hears, whom it credits, and which tests its recording speaks for. Where it cannot hear a use, or cannot tell who may depend on it, the recording is written so that `ordy impact` owes more tests, and not fewer; section 5 names the uses for which it cannot. The plugin is in preview: a release may change anything that this page states.

## 1. The run

```sh
pytest -p ordy.recorder --ordy-recording=recording.jsonl
ordy impact --recording recording.jsonl
```

1. The **recorder** is the module `ordy.recorder` of the Python package, a plugin that pytest loads by that name. It adds one option, `--ordy-recording=<file>`, and without it records nothing and changes nothing of the run. It asks for pytest 8.0 or later.
2. The file is read from the folder that pytest starts in, and is written whole as the run ends, with each folder above it made, so that a recording that stood there is replaced by a whole one or left as it was.
3. The recording's `commit` is the commit that is checked out, and its paths are those beneath the top of the repository that holds the folder that pytest starts in. Its `whole` is `true`, whatever part of the suite the run was given: each test module that did not run whole is left out (2.2), and so is owed on every change, which makes the recording one of the whole suite, as 6.1 of [`impact.md`](impact.md) has it.
4. The run is refused before any test, as pytest refuses a wrong use of it, with status `4`: where the folder is in no repository of git with a commit, or where git is not installed; where a file that git tracks differs from the commit, since a recording is of one commit; and where `pytest-xdist` would run the tests over several processes, which the recorder does not hear: `-n 0` runs them in one; and where the option and its file are two words, since pytest, as it looks for its configuration, takes a file that stands alone for a path of tests, and may then run another suite.
5. Nothing is written where the run does not come to its end: where it is interrupted, a file fails as it is collected, or `-x` or `--maxfail` stops it. A run that ends with failed tests is recorded.
6. Two runs at one commit that make the same uses in one order write the same bytes: the recording holds no time, no machine's name and no path from outside the repository.
7. The run says at its end, under the heading `ordy`, how many test modules are recorded, which were left out (2.2), which modules of the repository were loaded before the recorder started (3.5), and which files start a program (4.1).

## 2. The tests that it speaks for

1. A recording names a test module, as 2.63 of [`graph.md`](graph.md) has one, where the module ran whole: every test that pytest collected of it ran, one at least passed, or failed as it was expected to, and none failed.
2. Every other is left out, so that `ordy impact` owes it on every change (2.9 of [`impact.md`](impact.md)), and its uses with it: a module with a failed test, which may have stopped before it used what it uses; one of which an option, as `-k` or a node's name, or a setting chose a part; and one whose every test was skipped, which costs little to run.
3. A test that stands in a file that is no test module, as a doctest, or a module that `python_files` alone names, is one that `ordy impact` does not know: what it uses is the run's, so that a change of it is owed by every test.

## 3. Who is credited

1. A use is credited to the test module in hand, from the moment that pytest loads it, with each of its tests and their fixtures.
2. It is credited as well to every other file of the repository whose code was running, from the one that made the use up to the test: such a file may keep what it read, as a cached function or a conftest's fixture does, and then every test that reaches the file depends on it, though none of them reads again.
3. What is used with no test in hand, as pytest starts or collects a folder, is credited to the files whose code was running where one of them was being loaded, as a conftest is; and otherwise to the run as a whole too, since a hook acts on every test.
4. What a fixture of the scope `session` or `package` uses as it is made is credited to the run as a whole where no file of the repository's code was running, as in a plugin's fixture, since every later test that asks for the fixture finds it made.
5. A module of the repository, a file beneath its top that git does not ignore, whether it tracks it or not, that was loaded before the recorder started is credited to the run as a whole, and the run then as one that starts a program (4.1): what the module used as it was loaded was not heard, so every change owes every test. The recorder starts as pytest begins to load the conftests: after each plugin that `-p` names, in `addopts`, in `PYTEST_ADDOPTS` or on the command line, before the recorder's own `-p` or after it, each that an entry point of an installed distribution names, and each that `PYTEST_PLUGINS` names; a plugin that a conftest names in `pytest_plugins` is loaded after it starts. So a plugin of the repository is heard where a conftest names it, and `-p no:<name>` blocks an entry point that names it too.
6. That pytest loads a conftest, and each package on the way to it, is credited to nobody: it is an edge of the graph (2.64 of [`graph.md`](graph.md)), from each test beneath the conftest's folder.

## 4. What counts as a use

1. A test or a file that starts a **program**, or forks, or starts a process of `multiprocessing` by any of its start methods, is credited as one that opened every file of Python and every other file that the recording holds a line of, and listed the whole tree: what the program or the process uses is not heard. So `ordy impact` owes it, or each test that reaches it, on every change.
2. A file is **opened** where Python opens it, whether it is there or not, but to write it alone: anew, as the modes `w`, `w+`, `x` and `x+` of `open` do, or to add to it, as `a` does without `+`; where SQLite connects to it; and where its time or its size is asked, since an edit moves both.
3. A module is **loaded** where its code runs, however it was found, and where `importlib.import_module` or `__import__` gives it by its name though it was loaded before.
4. A folder is **listed** where Python lists it, for `glob`, `os.walk` and `pathlib` too; what pytest lists to collect, and what Python lists to find a module or an installed distribution, is not.
5. A path is **checked** where code asks whether it is there, or what kind of path it is, and is told that it is not, or that it is a folder; what pytest asks to collect, and what Python asks to find a module or an installed distribution, is not.
6. A file that is there, that somebody asked for, and that nobody was seen to open or load has no line: who reads it is not known, so a change of it runs everything.
7. A path through a link, or through a repository inside this one, is credited at the entry that git tracks, and at the file of this repository that it leads to; a path from outside that a link leads into the repository is the path that it leads to.
8. A path that git is told to ignore has no line, nor has one under `.git`, one under `__pycache__`, or one whose name is not UTF-8.

## 5. What is not promised

- A use that Python tells nobody of: a file that a compiled extension opens by itself. Where nobody else was seen to open the file, a change of it runs everything; where somebody was, the test that used the extension is missing from what the recording credits.
- What an installed library keeps from one test to the next: a file that it read for one test, and hands to a second without asking for the file's time, is credited to the first, and to the files whose code was running then.
- A use that the recorded run did not make, as a test that another system, another version of Python or another setting would run otherwise: record where the tests run.
- What Hypothesis draws. It reads the constants of every module of the repository that is loaded, to draw examples from, and that is no test's use: a change of a module may move the examples of a test that reaches nothing of it, and does not owe it.
- What a plugin from outside the repository used as pytest loaded it, before the recorder started (3.5).
- Network, environment variables, the clock and any other thing that is no path.
- A run over several processes (1.4), and a run on Windows, which no test holds.
- The text of what the run says at its end.
- The time that a recorded run takes.

## 6. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2, 1.3, 1.7 | `python/tests/test_recorder.py`, for a run recorded in a folder that does not exist, its first line and what it says at its end, the modules loaded before the recorder started among it, a run of part of the suite, whose recording is whole, and a run without the option; that pytest 8.0 is enough, no test: the tests run on the release that the member's lock file pins |
| 1.4 | `python/tests/test_recorder.py`, for a folder in no repository, a tracked file edited, the option as two words and a run over several processes, by a plugin that takes the option of `pytest-xdist`; `python/tests/test_checkout.py`, for each refusal of git's, git missing among them |
| 1.5, 1.6 | `python/tests/test_recorder.py`, for a file that fails as it is collected, an interrupt and `-x`, each beside an earlier recording, and for two runs compared byte for byte |
| 2.1, 2.2 | `python/tests/test_recorder.py`, for a module that passes, one that fails as expected, one that skips a test, one with a failure, one skipped whole and one run in part |
| 2.3, 3.3 | `python/tests/test_recorder.py`, for a doctest, a conftest as it is loaded and a conftest's hook |
| 3.1, 3.2, 3.6 | `python/tests/test_uses.py`, for two files on the stack, with a test in hand and with none; `python/tests/test_recorder.py`, for a cached function and a conftest's fixture that two modules share |
| 3.4 | `python/tests/test_recorder.py`, for a plugin's fixtures of the scopes `session` and `function`; the scope `package`, the code alone |
| 3.5 | `python/tests/test_uses.py`, for a module loaded before; `python/tests/test_recording.py`, for one that git tracks, one that it does not track and one that it ignores; `python/tests/test_recorder.py`, for a plugin of the repository that `-p` names, before the recorder's and after it, that `PYTEST_PLUGINS` names and that an entry point names, for one that `-p` names and git does not track, and for one that a conftest names, with an entry point blocked and with none |
| 4.1 | `python/tests/test_uses.py`, for `subprocess`, `os.system`, `os.posix_spawn`, `os.fork` and a process of `multiprocessing` by each of its three start methods, `fork`, `forkserver` and `spawn`; `python/tests/test_recorder.py`, for two test modules that each start a pool through the forkserver; `python/tests/test_recording.py`, for what is then written |
| 4.2 to 4.5 | `python/tests/test_uses.py`, for each way to open, list and check a path, each mode of `open`, a file written anew, a file added to and a module loaded again by its name |
| 4.6 | `python/tests/test_recording.py` |
| 4.7 | `python/tests/test_checkout.py`, for a link inside the repository and one that leads out of it, and for whether git ignores a path in a submodule or through a link that it does not track, which the entry that the path stands under answers; `python/tests/test_recording.py`, for a file in a submodule or through such a link, recorded; `python/tests/test_uses.py`, for a link that leads in |
| 4.8 | `python/tests/test_uses.py`, for `.git` and `__pycache__`; `python/tests/test_recording.py`, for an ignored path and a name that is not UTF-8 |
