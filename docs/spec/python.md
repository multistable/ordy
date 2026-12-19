# The Python package

The package `ordy`, which the distribution `ordy-api` installs, opens the graph of a repository's files read-only and reads it. It builds no graph: the program `ordy`, of the package's own version, profiles the files and writes the graph's snapshot (1.11 of [`profile.md`](profile.md)), and the package reads that file whole and lets it go. This page states the graph that the package opens, what it gives, and its refusals; and `ordy.grimp`, grimp 3.20's graph of a codebase's modules over the same program (section 6). The package is in preview, as the surfaces `import ordy` and `import ordy.grimp` of [`../versioning.md`](../versioning.md) are: any of this page may change from one release to the next.

## 1. Opening a graph

1. `ordy.Graph.open(folder=".", *, at=None)` returns the **graph** of the files of the repository whose top is `folder`, as they stand, or at the revision that `at` names, as `ordy profile [<folder>] [--at <revision>]` reads them (section 1 of [`profile.md`](profile.md)).
2. It runs the program `ordy` that the distribution `ordy` installed in the environment that runs the package, wherever it was installed, for every user or for one alone: the file that the distribution's own record names, `ordy`, or `ordy.exe` on Windows, found from the folder that holds the distribution, and one that the user may run. The distribution is the one that Python's own path finds, as `importlib.metadata` reads it, so where that path holds the current folder, as it does for `python -c` or an interactive session, what stands there is trusted as Python trusts it for any import. The program itself is never searched for: one that stands in the current folder, in the folder asked of or on `PATH` runs only where the record so found names it. It asks it `profile` of `folder`, with `--at` where `at` is given, and with `--snapshot` and a file in a folder of its own, made for the call and removed before it returns, whether it answers or refuses.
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
- Which of the chains equally short `ordy.grimp` gives, from one release to the next: one that grimp may give, the same on every call of one build (6.7).

## 6. grimp's graph of modules

1. `ordy.grimp` holds grimp 3.20's public names, `build_graph`, `ImportGraph`, `Layer`, `Route`, `PackageDependency`, `Module`, `DirectImport`, `Import` and `DetailedImport`, and `ordy.grimp.exceptions` its exceptions, under grimp's names, so that code written for grimp 3.20 reads as it did with `import ordy.grimp as grimp`.
2. `build_graph(package_name, *additional_package_names, include_external_packages=False, exclude_type_checking_imports=False, cache_dir=NotSupplied)` returns the module graph (7.1 of [`compat.md`](compat.md)) of the root packages named, in the repository whose top is the current folder, as its files stand: it runs the program as 1.2 says, and finds each package on the roots that the profile used, in their order (section 9 of [`profile.md`](profile.md)). `include_external_packages` and `exclude_type_checking_imports` are read as 7.1 and 7.2 of [`compat.md`](compat.md) read them. `cache_dir` names the folder that the program keeps its graphs in; `None` keeps none past the call; unsupplied, the program keeps them where it keeps them.
3. A root package that is a module, or that the roots do not hold, builds no graph, and `ValueError` says so in the words of 7.3 of [`compat.md`](compat.md); so does a profile whose list of roots used is cut short (2.7 of [`profile.md`](profile.md)), since a package may stand on a root that it does not name. The program's refusals are raised as 1.3 to 1.5 say.
4. Each method of `ImportGraph` that reads a graph takes grimp 3.20's parameters, in grimp's order and kinds, with grimp's defaults: `find_shortest_chains` takes its ends as packages unless asked otherwise, and every other method as modules; `direct_import_exists` and `get_import_details` take their modules by keyword alone. Each answers as section 7 of [`compat.md`](compat.md) says, as a set where grimp's answer is a set: `modules`, `is_module_squashed`, `find_children` and `find_descendants` as 7.1 and 7.4; `count_imports` as 7.5; `find_modules_directly_imported_by`, `find_modules_that_directly_import` and `direct_import_exists` as 7.6 and 7.7; `find_upstream_modules` and `find_downstream_modules` as 7.8; `find_shortest_chain`, `chain_exists` and `find_shortest_chains` as 7.9 to 7.11; `find_illegal_dependencies_for_layers` as 7.12 to 7.14, a layer given as a name or a collection of names being independent; `nominate_cycle_breakers` as 7.15; `find_matching_modules` as 7.18, and `find_matching_direct_imports` as the direct imports between the modules that its two expressions match, in their order.
5. Where a module is absent, each method raises grimp's exception in grimp's words: `ModuleNotPresent`, `"<module>" not present in the graph.`, of `is_module_squashed`, `find_children`, `find_descendants`, `find_modules_directly_imported_by`, `find_modules_that_directly_import` and `nominate_cycle_breakers`; `ModuleNotPresent`, `Module <module> is not present in the graph.`, of `direct_import_exists`, `find_upstream_modules`, `find_downstream_modules`, `chain_exists` and `find_shortest_chains`; and `ValueError` in those words of `find_shortest_chain`. `get_import_details` of an absent module is an empty list, as grimp's is. The children or descendants of a squashed module raise `ValueError`, `Cannot find children of a squashed module.` or `Cannot find descendants of a squashed module.`; two ends or packages that share a module, `ValueError`, `Modules have shared descendants.`; a container that the graph does not hold, `NoSuchContainer`, `Container <container> does not exist.`; layers that name a module twice, `ValueError`, naming each such module once; and an expression of another form than grimp's, `InvalidModuleExpression` or `InvalidImportExpression`.
6. A graph never changes: grimp's methods that change one, `add_module`, `remove_module`, `squash_module`, `add_import` and `remove_import`, are absent; no attribute of a graph may be set; and `copy.copy` and `copy.deepcopy` of a graph return the graph itself.
7. Where grimp's meaning differs, `ordy.grimp` answers as the compatible reading does (section 1 of [`compat.md`](compat.md)), and says so here:
   - an import is an edge of the graph followed at its point, a possible one as certain (7.2 of [`compat.md`](compat.md)), where grimp reads the statements alone;
   - `get_import_details` gives one item for an import, at its least line (7.16 of [`compat.md`](compat.md)), with `line_contents` and `is_lazy` `None`: the graph keeps no text of a statement, nor whether it is lazy;
   - of chains equally short, `find_shortest_chain` and a dependency's routes are the first by path (7.9 of [`compat.md`](compat.md)), the same on every call, where grimp's choice is not fixed; it is one that grimp may give;
   - the packages are found on the roots that the profile used, not on the path of the Python that calls, and the files are those of the repository's working tree, which leaves out what git ignores;
   - a graph built from a tree holds every package above each of its modules and the root packages named, so its hierarchy has no gap and it is never empty; an external package's module imports nothing;
   - a module imports itself only as 7.17 of [`compat.md`](compat.md) says: a statement that names its own module gives no import;
   - `SourceSyntaxError` is never raised: a file that does not parse is read as `profile` reads it;
   - `NamespacePackageEncountered`, a name that grimp keeps only to warn that it is gone, is not held;
   - grimp's exceptions are grimp's alone: none is also an `ordy.Refused`.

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
| 6.1, 6.4 of the parameters, 6.6 | `python/tests/grimp/test_face.py`, for each name, each reading method's parameters and defaults, and `build_graph`'s; each method that changes a graph absent, and an attribute set; `python/tests/grimp/test_copy.py`, for each copy |
| 6.2, 6.3 | `python/tests/grimp/test_build_and_use_graph.py`, grimp's own test package committed and built, with the imports for type checking kept and excluded; `python/tests/grimp/test_face.py`, for a package that the tree does not hold and a list of roots cut short; `crates/contexts/engine/application/compat/tests/it/queries/table.rs`, for 7.1 to 7.3 of `compat.md` |
| 6.4, 6.5 | `python/tests/grimp/`, grimp 3.20's own tests of these methods written again over trees drawn as files, each named in `upstream/ledger.toml`, with grimp's answers and exceptions; `crates/contexts/engine/application/compat/tests/it/queries/agreed.rs`, for layers whose dependencies are the breaches of a `layers` contract where both readings apply |
| 6.7 | `python/tests/grimp/test_direct_imports.py`, for an import's details and a module's import of itself; `python/tests/grimp/test_chains.py` and `test_layers.py`, for a choice among chains equally short that is one of grimp's, the same on each call; `python/tests/grimp/test_hierarchy.py`, for the packages above a module, matched; `python/tests/grimp/test_exceptions.py`, for grimp's exceptions none of which is a `ValueError` |
