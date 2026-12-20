# The Python package

The package `ordy`, which the distribution `ordy-api` installs, opens the graph of a repository's files read-only and reads it. It builds no graph: the program `ordy`, of the package's own version, profiles the files and writes the graph's snapshot (1.11 of [`profile.md`](profile.md)), and the package reads that file whole and lets it go. This page states the graph that the package opens, what it gives, and its refusals; `ordy.grimp`, grimp 3.20's graph of a codebase's modules over the same program (section 6); and the questions that a graph answers, `why`, `reach`, `dependents` and `select` (section 7). The package is in preview, as the surfaces `import ordy` and `import ordy.grimp` of [`../versioning.md`](../versioning.md) are: any of this page may change from one release to the next.

## 1. Opening a graph

1. `ordy.Graph.open(folder=".", *, at=None)` returns the **graph** of the files of the repository whose top is `folder`, as they stand, or at the revision that `at` names, as `ordy profile [<folder>] [--at <revision>]` reads them (section 1 of [`profile.md`](profile.md)).
2. It runs the program `ordy` that the distribution `ordy` installed in the environment that runs the package, wherever it was installed, for every user or for one alone: the file that the distribution's own record names, `ordy`, or `ordy.exe` on Windows, found from the folder that holds the distribution, and one that the user may run. The distribution is the one that Python's own path finds, as `importlib.metadata` reads it, so where that path holds the current folder, as it does for `python -c` or an interactive session, what stands there is trusted as Python trusts it for any import. The program itself is never searched for: one that stands in the current folder, in the folder asked of or on `PATH` runs only where the record so found names it. It asks it `profile` of `folder`, with `--at` where `at` is given, and with `--snapshot` and a file in a folder of its own, made for the call and removed before it returns, whether it answers or refuses.
3. The program's answer is its one line. A refusal on that line is raised as `ordy.Refused`, with the line's reason, code, message, details and fix (3.1), as `no_repository` or `no_such_revision`. A line that is neither an answer nor a refusal of the program's form is refused `no_answer`, with how the program exited.
4. A profile whose `producer` is a program of another version than the package's, the program's version spelt as Python's index spells it, is refused `other_version`, and the file is not read.
5. The file is read whole into memory and opened. An answer that left no file that can be read is refused `no_answer`, with how the program exited. Bytes that are no snapshot, a snapshot of another major of its layout, or one cut short or damaged, are refused `invalid_snapshot`, its `why` `foreign`, `other_layout` or `damaged`.
6. A graph is of one state of the files, and never changes: its `revision` is the id of the revision whose files were read, as the profile's `revision` gives it, or `None` for the files as they stood. Opening it again reads the files as they stand then.

## 2. What a graph gives

1. `Graph.files()` returns the paths of the graph's files, from the repository's top, in the order of their paths compared byte by byte, as a tuple; given a module name, those of that module alone (7.8).
2. No attribute of a graph may be set, nor of the graph that the extension module holds for it, and no method changes either: setting one raises `AttributeError`, as `dataclasses.FrozenInstanceError` for the package's graph.
3. `copy.copy` and `copy.deepcopy` of a graph return the graph itself.
4. `Graph.digest` is the profile's `digest`: one text for two graphs exactly where they are one graph, with the same calls not worked out and the same files not read whole (section 11 of [`profile.md`](profile.md)).
5. `Graph.unresolved()` returns the profile's `unresolved` (section 12 of [`profile.md`](profile.md)) as an `ordy.Unresolved`: its `total`, how many calls the graph holds whose names their files do not work out, and its `calls`, a tuple of the first 100 at most, in the profile's order, each an `ordy.UnresolvedCall` of its `path`, `line`, `called` and `tests`.
6. A profile that gives no `digest` as a text, or no `unresolved` with a whole `total` and calls of those four fields, is no answer, and is refused `no_answer` (1.3).

## 3. Refusals

1. `ordy.Refused` is an exception that carries `reason`, `code`, `message`, `details` and `fix`, as a refusal of the program's line carries them (section 5 of [`output.md`](output.md)), and `nearest`, the selectors to give in place of one of whose names names nothing (7.6), empty for every other refusal; as text, it is its reason and its message; and pickled, it is read back whole.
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
- The calls not worked out past the first 100: `Graph.unresolved()` lists those that the profile lists, and says how many there are (2.5).
- The time that opening takes: the program reads the whole working tree and builds its graph, or takes the one that its cache keeps, as `profile` does.
- What a program of another version answers to `--snapshot`: one that does not know the option refuses it, and that refusal is raised as it stands (1.3).
- Which of the chains equally short `ordy.grimp` gives, from one release to the next: one that grimp may give, the same on every call of one build (6.7).

## 6. grimp's graph of modules

1. `ordy.grimp` holds grimp 3.20's public names, `build_graph`, `ImportGraph`, `Layer`, `Route`, `PackageDependency`, `Module`, `DirectImport`, `Import` and `DetailedImport`, and `ordy.grimp.exceptions` its exceptions, under grimp's names, so that code written for grimp 3.20 reads as it did with `import ordy.grimp as grimp`.
2. `build_graph(package_name, *additional_package_names, include_external_packages=False, exclude_type_checking_imports=False, cache_dir=NotSupplied)` returns the module graph (7.1 of [`compat.md`](compat.md)) of the root packages named, in the repository whose top is the current folder, as its files stand: it runs the program as 1.2 says, and finds each package on the roots that the profile used, in their order (section 9 of [`profile.md`](profile.md)). `include_external_packages` and `exclude_type_checking_imports` are read as 7.1 and 7.2 of [`compat.md`](compat.md) read them. `cache_dir` names the folder that the program keeps its graphs in, a relative one from the current folder; `None` keeps none past the call; unsupplied, or a value that Python reads as false, as `""` or `False`, the program keeps them where it keeps them; and any other that is no `str`, as a `Path`, raises `TypeError`, as grimp's does.
3. A root package that is a module, or that stands inside a regular package, builds no graph, and raises `NotATopLevelModule`, with no words, as grimp's does; one that the roots do not hold raises `ValueError`, in grimp's words, `Could not find package '<name>' in your Python path.`, and so does a profile whose list of roots used is cut short (2.7 of [`profile.md`](profile.md)), since a package may stand on a root that it does not name. The program's refusals are raised as 1.3 to 1.5 say.
4. Each method of `ImportGraph` that reads a graph takes grimp 3.20's parameters, in grimp's order and kinds, with grimp's defaults: `find_shortest_chains` takes its ends as packages unless asked otherwise, and every other method as modules; `direct_import_exists` and `get_import_details` take their modules by keyword alone. Each answers as section 7 of [`compat.md`](compat.md) says, as a set where grimp's answer is a set: `modules`, `is_module_squashed`, `find_children` and `find_descendants` as 7.1 and 7.4; `count_imports` as 7.5; `find_modules_directly_imported_by`, `find_modules_that_directly_import` and `direct_import_exists` as 7.6 and 7.7; `find_upstream_modules` and `find_downstream_modules` as 7.8; `find_shortest_chain`, `chain_exists` and `find_shortest_chains` as 7.9 to 7.11; `find_illegal_dependencies_for_layers` as 7.12 to 7.14, a layer given as a name or a collection of names being independent; `nominate_cycle_breakers` as 7.15; `find_matching_modules` as 7.18, and `find_matching_direct_imports` as the direct imports between the modules that its two expressions match, in their order.
5. Where a module is absent, each method raises grimp's exception in grimp's words: `ModuleNotPresent`, `"<module>" not present in the graph.`, of `is_module_squashed`, `find_children`, `find_descendants`, `find_modules_directly_imported_by`, `find_modules_that_directly_import` and `nominate_cycle_breakers`; `ModuleNotPresent`, `Module <module> is not present in the graph.`, of `direct_import_exists`, `find_upstream_modules`, `find_downstream_modules`, `chain_exists` and `find_shortest_chains`; and `ValueError` in those words of `find_shortest_chain`. `get_import_details` of an absent module is an empty list, as grimp's is. The children or descendants of a squashed module raise `ValueError`, `Cannot find children of a squashed module.` or `Cannot find descendants of a squashed module.`; two ends or packages that share a module, `ValueError`, `Modules have shared descendants.`; a container that the graph does not hold, `NoSuchContainer`, `Container <container> does not exist.`; layers that name a module twice, `ValueError`, naming each such module once; and an expression of another form than grimp's (7.18 of [`compat.md`](compat.md)), `InvalidModuleExpression` or `InvalidImportExpression`. A name or an expression that holds a lone surrogate raises `UnicodeEncodeError`, as grimp's does, save of a layer's name, at which grimp raises pyo3's `PanicException`.
6. A graph never changes: grimp's methods that change one, `add_module`, `remove_module`, `squash_module`, `add_import` and `remove_import`, are absent; no attribute of a graph may be set; and `copy.copy` and `copy.deepcopy` of a graph return the graph itself.
7. Where grimp's meaning differs, `ordy.grimp` answers as the compatible reading does (section 1 of [`compat.md`](compat.md)), and says so here:
   - an import is an edge of the graph followed at its point, a possible one as certain (7.2 of [`compat.md`](compat.md)), where grimp reads the statements alone;
   - `get_import_details` gives one item for an import, at its least line (7.16 of [`compat.md`](compat.md)), with `line_contents` and `is_lazy` `None`: the graph keeps no text of a statement, nor whether it is lazy;
   - of chains equally short, `find_shortest_chain` and a dependency's routes are the first by path (7.9 of [`compat.md`](compat.md)), the same on every call, where grimp's choice is not fixed; it is one that grimp may give;
   - the packages are found on the roots that the profile used, not on the path of the Python that calls, and the files are those of the repository's working tree, which leaves out what git ignores;
   - a graph built from a tree holds the root packages named and every package between each and its modules, so its hierarchy has no gap below a module that it holds, though a namespace package above a root package is not held, and it is never empty; an external package's module imports nothing;
   - a package whose name stands below one that the roots do not hold, as `nothing.here`, raises the `ValueError` of 6.3, where grimp raises the `ModuleNotFoundError` of Python's importer: grimp has Python import the package above to find it, and `ordy.grimp` imports nothing;
   - a `cache_dir` that cannot be written keeps nothing, and the graph is built all the same, where grimp raises the `OSError`: what the program's cache holds, and whether it can be written, changes the time of a run alone;
   - a module imports itself only as 7.17 of [`compat.md`](compat.md) says: a statement that names its own module gives no import;
   - `SourceSyntaxError` is never raised: a file that does not parse is read as `profile` reads it;
   - `NamespacePackageEncountered`, a name that grimp keeps only to warn that it is gone, is not held;
   - each exception of grimp's that `ordy.grimp` raises, `ValueError` among them, is also an `ordy.Refused` (3.1), made, and read as text, as grimp's is, from grimp's words; its reason names the condition, with its code: `absent` (`not_found`), a module that the graph does not hold; `squashed` (`refused`), what stands below a squashed module; `shared` (`invalid_input`), ends, packages or layers that share a module; `no_container` (`not_found`), a container absent; `two_layers` (`invalid_input`), a module that two layers name; `invalid_module_expression` and `invalid_import_expression` (`invalid_input`), an expression of another form; `not_a_package` and `inside_package` (`invalid_input`), a root package that is a module, or that stands inside a regular package; `unknown_package` (`not_found`), one that the roots do not hold; `truncated_roots` (`refused`), a list of roots used cut short; `unbuilt_module_graph` (`generic`), modules that make no graph, a fault of the program; and `no_parent` (`not_found`), the parent of a top-level `Module`. Where grimp raises a `ValueError`, the exception is of a class that derives from `ValueError` and `ordy.Refused`: `isinstance(error, ValueError)` holds, and `type(error) is ValueError` does not.

## 7. The questions of a graph

1. A graph answers the questions of the program's commands as the commands answer them of the same files: `Graph.why(start, end)` as `ordy why <start> --to <end>`, `Graph.reach(start)` as `ordy reach <start>`, and `Graph.dependents(end)` as `ordy dependents <end>` (sections 2 and 3 of [`questions.md`](questions.md)). Each takes `when`, `avoiding`, `only` and `exclude` by keyword alone, as the command takes the option of that name; `None`, the default, is an option not given.
2. Each set is given as a selector (section 8 of [`selector.md`](selector.md)), its relative paths read from the repository's top, whatever the current folder is.
3. `Graph.select(selector)` returns the set that a selector names, as one asked outside a rule is read (3.9 of [`selector.md`](selector.md)). A member is `certain` where the selector's lenient reading names it too, and `possible` where its strict reading alone does, as a breach is (5.1 and 5.3 of [`rules.md`](rules.md)). The `selector` of the answer is the canonical form of the one given, and its `when` is `mentioned`, the point of each call in it that gives none. A missing name (1.16 of [`selector.md`](selector.md)) is no file and no package, and is not listed.
4. An answer holds the fields of its command's result, under their names, but for the three that say what wrote a line and of which files, `format_version`, `producer` and `revision`, since the graph's own `revision` says that (1.6), and the two that say how a line cut a list (7.5). A field that the result leaves out is `None`, a list is a tuple, and no attribute may be set. Where no route joins the two sets of `why`, its `witness` is `None`. An answer is truthy whatever it holds, so whoever asserts that there is no route asserts `graph.why(start, end).witness is None`.

| Class | Given by | Fields |
|---|---|---|
| `ordy.Chain` | `why` | `from_`, the result's `from`, a word that Python keeps for itself; `to`; `when`; `avoiding`; `witness`, an `ordy.Witness` |
| `ordy.Witness` | an `ordy.Chain`, where there is one | `certainty`; `weakest`; `start`; `end`; `hops`, each an `ordy.Hop` |
| `ordy.Hop` | a witness | `file`; `line`; `imports`; `edge`; `when`; `mechanism` |
| `ordy.Set` | `select`, `reach` and `dependents` | `selector`; `when`; `files` and `packages`, each an `ordy.Members` |
| `ordy.Members` | a set | `total`; `certain`; `members`, each an `ordy.File` or an `ordy.Package` |
| `ordy.File` | the members of `files` | `path`; `certainty` |
| `ordy.Package` | the members of `packages` | `name`; `certainty` |

5. `members` lists every member of its sort, in the order in which the command lists the first of them (3.3 of [`questions.md`](questions.md)): the command's bound is a printed line's. So `total` is how many `members` lists, `certain` how many of those are certain, and an `ordy.Members` has neither the `count` nor the `truncated` of the result, which say how a line was cut.
6. A question refused raises `ordy.Refused` with the reason, the code, the message, the details and the fix of the command's line: `invalid_point`, `invalid_selector` or `names_nothing`, in that order (section 4 of [`questions.md`](questions.md)). Its `details["option"]` names the part as the command's template writes it: `<from>` for `start`, `--to` for the `end` of `why`, `<to>` for that of `dependents`, the option of a keyword, as `--only`, and `<selector>` for what `select` is given. After `names_nothing`, `nearest` holds the sets that the command's next actions offer in place of the one refused, the nearest first, and none where they offer none (5.5 of [`questions.md`](questions.md)). It parts from the line where a text of Python's is no word of a command line. Where a word of an action would hold a control character, as the path of a near file may, the command does not offer it (section 5 there), and `nearest` holds its set all the same. An empty text is a text as any other, a set that no selector writes, `invalid_selector`, or a point that is none, `invalid_point`, where the command's line has no value there, `missing_option` or `invalid_option_use` (section 4 there). And a text that opens with `-`, as the set `-y.py`, is a text as any other, where the command reads a word that opens so as an option, `unknown_option` (5.3 of [`output.md`](output.md)).
7. A text that holds a lone surrogate, which no file's path and no line holds, raises `UnicodeEncodeError`, and a value that is no text `TypeError`, as Python's own functions raise them.
8. `Graph.files(module)` returns the paths of the files that bear the module name `module` (1.10 and 1.11 of [`graph.md`](graph.md)), in their order: several where several files bear it, and none where no file does, as for a package with no file. `Graph.unnamed()` returns those of the files that have no module name, since no import statement names them, as `0001_initial.py`, a file of a folder `my-scripts`, or one that stands under no root. So each file of a graph bears one module name or is unnamed. The graph of section 6 may hold an unnamed file all the same, as a module of the name that its path reads as, `migrations.0001_initial`, since grimp's finder asks no more of a name.

In a repository whose `app.py` imports `shop.cart` on its line 1, `shop/cart.py` the package `httpx` on its line 1, and `my-scripts/run.py` `app`:

```pycon
>>> import ordy
>>> graph = ordy.Graph.open()
>>> chain = graph.why("app.py", "ext:httpx")
>>> [(hop.file, hop.line, hop.imports) for hop in chain.witness.hops]
[('app.py', 1, 'shop/cart.py'), ('shop/cart.py', 1, 'ext:httpx')]
>>> [file.path for file in graph.dependents("shop/cart.py", exclude="shop").files.members]
['app.py', 'my-scripts/run.py']
>>> graph.select("**/cart.py").files
Members(total=1, certain=1, members=(File(path='shop/cart.py', certainty='certain'),))
>>> graph.files("shop.cart"), graph.unnamed()
(('shop/cart.py',), ('my-scripts/run.py',))
>>> try:
...     graph.reach("shop/crat.py")
... except ordy.Refused as refused:
...     print(refused.reason, refused.nearest[0])
names_nothing //shop/cart.py

```

## 5. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2, 1.6 | `python/tests/test_graph.py`, for the words that the program is given, the distribution found first on Python's path, with no revision and with one, the file gone once the graph is opened, and the revision read; for a program installed for one user; and for programs named `ordy`, `ordy.bat`, `ordy.cmd` and `ordy.exe` in the folder asked of, which is the current one and on `PATH`, none of which runs; that the record's file is `ordy.exe` on Windows, the code alone |
| 1.3, 3.1 | `python/tests/test_graph.py`, for a refusal of the program's, and a refusal of another form with the exit `1`; `python/tests/test_refused.py`, for a line read as it states it, and a line of another form, and for a refusal pickled and read back |
| 1.4 | `python/tests/test_graph.py`, for a profile of another version whose file holds no snapshot, refused for its version and not for its file |
| 1.5 | `python/tests/test_graph.py`, for each of the three, and an answer that wrote no file; `crates/contexts/engine/application/run/src/opened/tests.rs`, for the same bytes in the engine's own words |
| 2.1 | `python/tests/test_graph.py`; `crates/hosts/ordy/tests/it/profile/snapshot.rs`, for the file that the program writes, opened by the reader that the extension module composes |
| 2.2, 2.3 | `python/tests/test_graph.py` |
| 2.4 to 2.6 | `python/tests/test_graph.py`, for the digest and a call given as the profile gives them, a profile without its digest refused, and a repository's graph, whose digest and calls are those of the program's own line |
| 3.2 | `python/tests/test_graph.py`, for each reason; `python/tests/test_refused.py`, for the codes and the fix of `no_program` and `other_version` |
| 6.1, 6.4 of the parameters, 6.6 | `python/tests/grimp/test_face.py`, for each name, each reading method's parameters and defaults, and `build_graph`'s; each method that changes a graph absent, and an attribute set; `python/tests/grimp/test_copy.py`, for each copy |
| 6.2, 6.3 | `python/tests/grimp/test_build_and_use_graph.py`, grimp's own test package committed and built, with the imports for type checking kept and excluded; `python/tests/grimp/test_face.py`, for a package that the tree does not hold, a list of roots cut short, a relative `cache_dir`, `None` and none given, one that reads as false, and one that is no `str`; `python/tests/grimp/test_refusals.py`, for a root package that is a module, inside a regular package or not held, at the top or below another; `crates/contexts/engine/application/compat/tests/it/queries/table.rs`, for 7.1 to 7.3 of `compat.md` |
| 6.4, 6.5 | `python/tests/grimp/`, grimp 3.20's own tests of these methods written again over trees drawn as files, each named in `upstream/ledger.toml`, with grimp's answers and exceptions; `python/tests/grimp/test_refusals.py`, for a lone surrogate in a name or an expression of each query; `crates/contexts/engine/application/compat/tests/it/queries/agreed.rs`, for layers whose dependencies are the breaches of a `layers` contract where both readings apply |
| 6.7 | `python/tests/grimp/test_direct_imports.py`, for an import's details and a module's import of itself; `python/tests/grimp/test_chains.py` and `test_layers.py`, for a choice among chains equally short that is one of grimp's, the same on each call; `python/tests/grimp/test_hierarchy.py`, for the packages above a module, matched; `python/tests/grimp/test_exceptions.py`, for grimp's exceptions none of which is a `ValueError`, each an `ordy.Refused`; `python/tests/grimp/test_refusals.py`, for each reason, caught by grimp's class and by `ordy.Refused`, on the Python that runs the tests and on the oldest that the package supports, and pickled, and for a root package below one that is not held; `python/tests/grimp/test_face.py`, for a `cache_dir` that cannot be written |
| 7.1, 7.4 | `python/tests/test_graph.py`, for each question with each keyword, its answer held field for field to the line that the program prints of it, and for a witness, a reach and dependents written out; `python/tests/test_questions.py`, for each class read field by field, no attribute of which may be set; `crates/contexts/engine/application/run/src/spell/tests/opened.rs`, for each question in the engine's own words |
| 7.2 | `python/tests/test_graph.py`, for a graph opened from a folder below its top |
| 7.3 | `python/tests/test_graph.py`, for a folder less a file, a reach, a set less a possible reach, and the missing names; `crates/contexts/engine/application/run/src/question/tests/selected.rs`, for the same two readings and a name that names nothing |
| 7.5 | `python/tests/test_graph.py`, for a reach and a set of 102 files, the first 100 held to the program's line; `crates/contexts/engine/application/run/src/spell/tests/opened.rs`, for a reach, dependents and a set of 152 files, with 150 packages |
| 7.6 | `python/tests/test_graph.py`, for each reason and each part, its refusal held to the program's line and its nearest sets to that line's next actions, and for `select`; for a near file whose path holds a line feed, and such a set to avoid, beside the line's offers; and for an empty text as each set, as the point and as each other keyword, and for a set that opens with `-`, beside the line's refusal; `crates/contexts/engine/application/run/src/spell/tests/opened.rs`, for each question's name of its part |
| 7.7 | `python/tests/test_graph.py`, for a lone surrogate as a set and as a keyword, and a number; `python/tests/test_questions.py`, for an error that states no refusal, raised again |
| 7.8 | `python/tests/test_graph.py`, for a module of two projects, a package with no file and a file with no name; `crates/contexts/engine/application/run/src/opened/tests.rs`, for a name that gives a file of another name |
| the example of section 7 | `python/tests/test_graph.py`, which runs it as it is written |
