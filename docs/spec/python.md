# The Python package

The package `ordy`, which the distribution `ordy-api` installs, opens the graph of a repository's files read-only and reads it. It builds no graph: the program `ordy`, of the package's own version, profiles the files and writes the graph's snapshot (1.11 of [`profile.md`](profile.md)), and the package reads that file whole and lets it go. This page states the graph that the package opens, what it gives, and its refusals. The package is in preview, as the surface `import ordy` of [`../versioning.md`](../versioning.md) is: any of this page may change from one release to the next.

## 1. Opening a graph

1. `ordy.Graph.open(folder=".", *, at=None)` returns the **graph** of the files of the repository whose top is `folder`, as they stand, or at the revision that `at` names, as `ordy profile [<folder>] [--at <revision>]` reads them (section 1 of [`profile.md`](profile.md)).
2. It runs the program `ordy` that the distribution `ordy` installed in the environment that runs the package, wherever it was installed, for every user or for one alone: the file that the distribution's own record names, `ordy`, or `ordy.exe` on Windows, found from the folder that holds the distribution, and one that the user may run. The distribution is the one that Python's own path finds, as `importlib.metadata` reads it, so where that path holds the current folder, as it does for `python -c` or an interactive session, what stands there is trusted as Python trusts it for any import. The program itself is never searched for: one that stands in the current folder, in the folder asked of or on `PATH`, and that no installed distribution's record names, never runs. It asks it `profile` of `folder`, with `--at` where `at` is given, and with `--snapshot` and a file in a folder of its own, made for the call and removed before it returns, whether it answers or refuses.
3. The program's answer is its one line. A refusal on that line is raised as `ordy.Refused`, with the line's reason, code, message, details and fix (3.1), as `no_repository` or `no_such_revision`. A line that is neither an answer nor a refusal of the program's form is refused `no_answer`, with how the program exited.
4. A profile whose `producer` is a program of another version than the package's, the program's version spelt as Python's index spells it, is refused `other_version`, and the file is not read.
5. The file is read whole into memory and opened. An answer that left no file that can be read is refused `no_answer`, with how the program exited. Bytes that are no snapshot, a snapshot of another major of its layout, or one cut short or damaged, are refused `invalid_snapshot`, its `why` `foreign`, `other_layout` or `damaged`.
6. A graph is of one state of the files, and never changes: its `revision` is the id of the revision whose files were read, as the profile's `revision` gives it, or `None` for the files as they stood. Opening it again reads the files as they stand then.

## 2. What a graph gives

1. `Graph.files()` returns the paths of the graph's files, from the repository's top, in the order of their paths compared byte by byte, as a tuple.
2. No attribute of a graph may be set, nor of the graph that the extension module holds for it, and no method changes either: setting one raises `AttributeError`, as `dataclasses.FrozenInstanceError` for the package's graph.
3. `copy.copy` and `copy.deepcopy` of a graph return the graph itself.

## 3. Refusals

1. `ordy.Refused` is an exception that carries `reason`, `code`, `message`, `details` and `fix`, as a refusal of the program's line carries them (section 5 of [`output.md`](output.md)); as text, it is its reason and its message.
2. The package's own reasons, beside the program's:

| Reason | Code | When | Details |
|---|---|---|---|
| `no_program` | `not_found` | no distribution `ordy` is installed, or its record names no program `ordy` that the user may run, whatever stands elsewhere (1.2) | none |
| `other_version` | `refused` | the profile is a program's of another version (1.4) | `producer` |
| `no_answer` | `generic` | the program printed no line that reads as its answer, as where it stopped, or a refusal of another form than its own (1.3); or it answered and left no file that can be read (1.5) | `status`, how it exited; `said`, the last line of its error stream |
| `invalid_snapshot` | `generic` | the file is no snapshot that this build reads (1.5) | `why` |

## 4. What is not promised

- Anything of this page, from one release to the next: the package is in preview.
- That a graph holds the files as they stand when it is read: it holds them as they stood when it was opened (1.6).
- The time that opening takes: the program reads the whole working tree and builds its graph, or takes the one that its cache keeps, as `profile` does.
- What a program of another version answers to `--snapshot`: one that does not know the option refuses it, and that refusal is raised as it stands (1.3).

## 5. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2, 1.6 | `python/tests/test_graph.py`, for the words that the program is given, the distribution found first on Python's path, with no revision and with one, the file gone once the graph is opened, and the revision read; for a program installed for one user; and for programs named `ordy`, `ordy.bat`, `ordy.cmd` and `ordy.exe` in the folder asked of, which is the current one and on `PATH`, none of which runs; that the record's file is `ordy.exe` on Windows, the code alone |
| 1.3, 3.1 | `python/tests/test_graph.py`, for a refusal of the program's, and a refusal of another form with the exit `1`; `python/tests/test_refused.py`, for a line read as it states it, and a line of another form |
| 1.4 | `python/tests/test_graph.py`, for a profile of another version whose file holds no snapshot, refused for its version and not for its file |
| 1.5 | `python/tests/test_graph.py`, for each of the three, and an answer that wrote no file; `crates/contexts/engine/application/run/src/opened/tests.rs`, for the same bytes in the engine's own words |
| 2.1 | `python/tests/test_graph.py`; `crates/hosts/ordy/tests/it/profile/snapshot.rs`, for the file that the program writes, opened by the reader that the extension module composes |
| 2.2, 2.3 | `python/tests/test_graph.py` |
| 3.2 | `python/tests/test_graph.py`, for each reason; `python/tests/test_refused.py`, for the codes and the fix of `no_program` and `other_version` |
