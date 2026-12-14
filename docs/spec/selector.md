# The selector

What a selector names, the law of each of its operators, and the text that a selector is written as. A selector names a set of the files, the external packages or the units of one graph, as [`graph.md`](graph.md) states a graph, and the rules of [`rules.md`](rules.md) are written with selectors. The questions of [`questions.md`](questions.md) read selectors from their command lines (section 1 there). Section 6 names what holds each statement.

## 1. Sets

1. A **selector** names a **set**, of one of two sorts: a **set of files**, some of the files of the graph that it is asked of, some of the external packages that its files name (2.26 of [`graph.md`](graph.md)) and some of the missing names that its files write (1.16); or a **set of units**, some of the graph's units. A set holds each of these at most once.
2. A **path** names the file at that path, where the graph has one. A list of paths names the files that its paths name.
3. A **unit**, by its name, names the set of units that holds that unit alone, and no unit where the graph has none of that name; where files are asked for, it stands for the unit's files (7.5).
4. A selector is a path, a list of paths, a unit, a kind, an external package or missing names, or is built from selectors by the operators of sections 2, 3 and 7, or is one of the two names of section 4. It holds nothing else: no other name, no loop and no arithmetic.
5. A selector names the same set whatever order the graph's files, edges and units, and the selector's own paths, were given in.
6. A **kind**, `kind:source` or `kind:test`, names the graph's files of that kind (1.5 of [`graph.md`](graph.md)), and no file where the graph has none.
7. A selector asked inside a rule names only files that the rule judges (1.10 of [`rules.md`](rules.md)), and one asked outside a rule names files of either kind, as does the selector by which a rule names its universe (1.18 of [`rules.md`](rules.md)), which is asked before any file is judged: so inside a rule that says nothing of tests, `kind:test` and the path of a test file name no file.
8. A path names as well each file that stands **under** it: each whose path begins with the path's parts, part by whole part. So `shop` names `shop/a.py` and `shop/cart/b.py`, and not `shopping.py`.
9. A **glob** is a path that has a `*`. In a part, `*` stands for any run of characters, the empty one among them, and never for a `/`.
10. A part that is `**` stands for any number of whole parts, none among them.
11. A glob names each file that some path which it stands for names (1.2, 1.8). So `shop/*` names every file under `shop`, and `**/test_*.py` each file of such a name, at the top too.
12. No character of a path but `*` and `/` stands for anything but itself.
13. A unit may be given by a glob in place of its name: it names each unit whose whole name the glob stands for (1.9, 1.10), a name's parts being what its `/` join. A unit's name names no unit whose name begins with it.
14. An **external package**, by `ext:` and a dotted name, names the external package of that name and each whose dotted name begins with that name's parts, and no package where the graph's files name none of them. So `ext:google` names `google` and `google.cloud`, and not `googleapis`.
15. A path, a unit and a kind name no external package and no missing name; an external package names no missing name, and missing names name no external package.
16. A file **writes** a **missing name** where it writes a missing import (2.27 of [`graph.md`](graph.md)) that is not caught (2.60 of [`graph.md`](graph.md)), whose missing part is not looked up in a module (2.61 of [`graph.md`](graph.md)), that is not installed (2.62 of [`graph.md`](graph.md)), and the file has a module name (1.10 of [`graph.md`](graph.md)): the missing name is the import's name, as the graph keeps it. What a `try` catches, what a module may make of itself as it loads, a name that a file on the way may install, and a file that no import names, as a script or an example whose relative names turn on how it is run, write none. What is left is a failure that the code decides, as far as this version reads it: a name installed from outside the codebase, by a file reached later or off the lookup's way, or by a write that 2.62 does not read, is not seen (section 5 of [`graph.md`](graph.md)), and a file that writes such a name writes a missing name. A missing import that is ignored (2.68 of [`graph.md`](graph.md)), whose file would stand at a path that the repository's own ignore rules ignore, writes its missing name on the possible graph alone: a rule's strict reading finds it and its lenient reading does not (5.1 of [`rules.md`](rules.md)), since a build may write that file. The graph keeps every missing import, and this narrows them.
17. **Missing names**, by `missing:` and a dotted name, name each missing name that a file of the graph writes and that is that name or whose dotted name begins with that name's parts; `missing:` alone names every missing name that a file of the graph writes, and none where no file writes one. So `missing:pkg.a` names `pkg.a` and `pkg.a.b`, and not `pkg.ab`; and a missing name with dots in front, as `.x` for `from . import x`, is named by `missing:` alone.
18. Missing names are no pattern ([`rules.md`](rules.md) 1.23): like a kind, they name what the graph holds, so a codebase whose files write no missing name raises no finding of the declarations for them.
19. A missing name is reached by no route: no edge goes to it or leaves it (2.27 of [`graph.md`](graph.md)), and this version asks no reach of one. So missing names are read in one place alone, the second set of a forbid with `direct = true` ([`rules.md`](rules.md) 1.37), and there outside the argument of reach, dependents, imports and importers. A rule that holds them anywhere else is refused, as [`rules.md`](rules.md) 1.38 says.

## 2. Union, intersection and difference

1. The **union** of two sets holds all that is in the first and all that is in the second, and nothing else.
2. The **intersection** of two sets holds what is in both.
3. The **difference** of two sets holds what is in the first and not in the second.
4. The union and the intersection of two sets are each the same set whichever of the two comes first.
5. The union, the intersection and the difference of two sets of units are sets of units.
6. Where one of the two sets is a set of files, a set of units beside it stands for its files (7.5), and the three are sets of files.

## 3. Reach and dependents, imports and importers

1. The operator **reach**, given a set, names the reach of the set on the graph (3.3 of [`graph.md`](graph.md)), and the operator **dependents** its dependents (3.4).
2. Each holds its argument: all that is in a set is in its reach and in its dependents.
3. Each, given no set to avoid (3.21), is closed: the reach of the reach of a set is the reach of the set, and the dependents of its dependents are its dependents.
4. Each grows with what it is given: the reach of a larger set holds the reach of the smaller, and on a graph with more edges between the same files, the reach of a set holds its reach on the graph with fewer. So do the dependents.
5. Each is the union of its parts: the reach of the union of two sets is the union of their reaches, and so are the dependents.
6. The two are a **mirror pair**: the reach of a first set meets a second set exactly when the first set meets the dependents of the second, where two sets **meet** when something is in both.
7. Reach and dependents may each be given a point, by the key `when`, and a set of mechanisms (2.8 and 2.9 of [`graph.md`](graph.md)). Each follows the edges up to its own point, or, where it is given none, the point of the rule that holds it (1.9 of [`rules.md`](rules.md)), and `mentioned` outside a rule; and of its own mechanisms, or, where it names none, those of the rule that holds it, and every mechanism outside a rule. So inside a rule that names mechanisms, a reach or a dependents may follow the edges up to another point than the rule's, and never of every mechanism: naming none, it follows the rule's.
8. Each grows with its point: the reach of a set followed up to a later point holds its reach up to an earlier one, of the same mechanisms and avoiding the same set (3.21), and so do the dependents.
9. A selector asked outside a rule is read as a rule's strict reading reads (5.1 of [`rules.md`](rules.md)): the possible graph at a positive place, and the certain graph at a negative one, the second part of a difference or a set to avoid (3.26). So a selection misses no file that the graph may reach.
10. The operator **imports**, given a set, names the files that some file of the set names (2.12 of [`graph.md`](graph.md)), and the operator **importers** the files that name some file of the set.
11. Each is one hop, by the edges by an import statement alone, whatever mechanisms a rule follows (2.16 of [`graph.md`](graph.md)), and each may be given a point of its own, by the key `when`, as reach may (3.7): it follows the edges up to its own point, or, where it is given none, the point of the rule that holds it, and `mentioned` outside a rule. It is given no mechanisms.
12. Neither holds its argument: a file of a set is in its imports only where a file of the set names it, and in its importers only where it names a file of the set.
13. Each grows with what it is given, and is the union of its parts, as reach and dependents are (3.4, 3.5).
14. The two are a mirror pair, as reach and dependents are (3.6): the imports of a first set meet a second set exactly when the first set meets the importers of the second.
15. What a set names, it reaches: its imports are in its reach, and its importers in its dependents, where the two are asked up to one point and the reach and the dependents follow the edges by an import statement, as they do outside a rule (3.7).
16. Each grows with its point, as reach and dependents do (3.8): the imports of a set up to a later point hold its imports up to an earlier one, and so do its importers.
17. Reach, dependents, imports and importers follow an edge into an external package as a certain edge by an import statement, with the edge's own hop word (2.26 of [`graph.md`](graph.md)).
18. The reach of a set holds each external package into which a file of the reach has an edge that it follows.
19. Nothing is reached from an external package but itself.
20. The dependents of an external package hold it, each file that has an edge into it that they follow, and that file's dependents; the imports of a set hold each external package that a file of the set names by an import statement, and the importers of an external package are the files that name it so.
21. Reach and dependents may each be given a **set to avoid**, by the key `avoiding`. They then follow only the routes no **step** of which is in that set, a step being a file or an external package of the route that stands between its first and its last.
22. A file of the set to avoid is reached where a route's last is that file, and a file of the argument that is in the set to avoid is in the reach and starts its own routes. So where `a.py` imports `door.py` and `door.py` imports `b.py`, the reach of `a.py` avoiding `door.py` holds `a.py` and `door.py`, and the reach of `door.py` avoiding `door.py` holds `door.py` and `b.py`.
23. A set to avoid that holds nothing avoids nothing: the reach and the dependents are those of 3.1.
24. Given one set to avoid, reach and dependents keep 3.2, 3.5 and 3.6, and each grows with its argument and with the graph's edges as 3.4 says.
25. Each shrinks as the set to avoid grows: the reach of a set avoiding a larger set is held by its reach avoiding a smaller one, and so are the dependents.
26. A set to avoid stands at a negative place (3.9).
27. A reach, a dependents, an imports or an importers inside a set to avoid takes nothing of what the reach or the dependents that avoids it is given: where it is given no point and no mechanism, it takes the rule's, or every edge outside a rule (3.7, 3.11).
28. Imports and importers are given no set to avoid.

## 4. `self` and `siblings(self)`

1. A rule judges each **member** of its subject in turn, as section 1 of [`rules.md`](rules.md) states. Inside the rule, **`self`** names the files of the member in hand.
2. **`siblings(self)`** names the files of every other member of the same subject.
3. A selector that holds `self` or `siblings(self)` names a set only where a rule has a member in hand: in the second set of a forbid, and in the count of a bound that has a subject. Anywhere else it names none, and the rule that holds it is an error, judged on no graph.

## 7. Units and files

1. The operator **units**, given a set of files, names the units that hold a file of the set.
2. Given a set of units, it names that set.
3. The operator **files**, given a set of units, names the files of those units.
4. Given a set of files, it names the set's files, and none of its external packages or missing names.
5. A set of units **stands for its files**, the files of its units, wherever files are asked for: where it is the argument of reach, dependents, imports or importers, or a set to avoid (3.21); beside a set of files in a union, an intersection or a difference (2.6), whose set is a set of files; and wherever a rule asks for a set, but as the subject of a rule that a configuration declares, whose sort is the rule's grain (1.3 of [`rules.md`](rules.md)). So a declared rule whose subject is a union of units and files is judged file by file.
6. Each of units and files grows with what it is given, and is the union of its parts, as reach is (3.4, 3.5).
7. Neither reads an edge.
8. The units of the files of a set of units hold each unit of the set that holds a file, and, where units nest (4.2 of [`graph.md`](graph.md)), the units around and within them that hold one of those files too. The files of the units of a set hold each file of the set that is in a unit.

## 8. The written form

1. A selector is **written** as text.
2. An **operation** is a selector, then one of the words `union`, `intersect` and `except`, then a selector: the union, the intersection or the difference of the two.
3. A selector in parentheses is that selector.
4. One operator repeated reads from the left: `a except b except c` is `(a except b) except c`.
5. Two different operators side by side, with no parentheses that say which is read first, are refused: the refusal holds both readings, each in its canonical form (8.25).
6. A **call** is one of the words of this table, then `(`, a selector, each of its **options**, and `)`.

| Call | What it names | Its options |
|---|---|---|
| `reach` | the reach of the set (3.1) | `when`, `avoiding` |
| `dependents` | the dependents of the set (3.1) | `when`, `avoiding` |
| `imports` | the imports of the set (3.10) | `when` |
| `importers` | the importers of the set (3.10) | `when` |
| `units` | the units of the set (7.1) | none |
| `files` | the files of the set (7.3) | none |

7. An option is a `,`, its key, `=` and its value; the options of a call stand in any order.
8. A call is given each option once at most: an option given again is refused.
9. The value of `when` is a point, `at-import`, `loaded` or `mentioned`.
10. The value of `avoiding` is a selector.
11. An option that the call does not take is refused.
12. A unit is written `unit:` and its name or its glob, an external package `ext:` and its dotted name, missing names `missing:` and their dotted name, or `missing:` alone for every one, and a kind `kind:source` or `kind:test`. A name after `ext:` or `missing:` that is no dotted name, one of whose parts is empty, as in `ext:google.`, is refused.
13. The member in hand is written `self`, and the others `siblings(self)` (section 4).
14. Any other word is a path.
15. A path that begins with `//` is read from the codebase's top, and `//` alone names every file.
16. A path that does not begin with `//` is read from the selector's **home**: the folder its relative paths are read from, a folder of the codebase that is given with the text. The home's parts are read as 8.17 reads a path's.
17. A part `.` and an empty part of a path add nothing, and a part `..` takes away the part before it.
18. Refused are a path that climbs above the codebase's top, a path read from a home that climbs above it, a path that begins with one `/`, and a path whose `..` would take away a part that holds `*`.
19. A word is ended by a space, a tab, an end of a line, `(`, `)`, `,` or `=`. A path, or what follows `unit:`, `ext:` or `missing:`, that holds one of them is written in double quotes, and what stands in double quotes is never a word of the form.
20. A path may be written with `./` before it, so that it is no word of the form: `./union` is the path `union`, read from the home. So is a path whose first part holds a `:`, which would else be read as a prefix.
21. Spaces, tabs and ends of lines between words are not read, and the words of the form are read in small letters alone.
22. Text that is no selector is **refused**. The refusal says the byte at which the text is refused, counted from 0, and why.
23. A refusal of a word that is not known in its place, a call, an operator, an option, a point, a kind or a prefix, names the word, and the nearest of the words known there, where one is near.
24. The prefixes `tag:` and `changed:` are kept for a later version: each is refused, the refusal saying that this version does not read it. `changed:` belongs to the command line alone, which is given the change: a selector that a rule or a page writes never holds it.
25. Each selector that is written has one **canonical form**. A path is written from the top, with `//`; one space stands before and after an operator and after a `,`, and no other space; the options stand in the order `when`, `avoiding`; and a path or a name is in double quotes only where 8.19 asks for them.
26. In a canonical form, parentheses stand around an operation that is the second operand of an operation, and around one that is the first operand of an operation by another operator, and nowhere else.
27. A selector's canonical form is read, from any home, as a selector that has that canonical form.
28. A selector and what its canonical form is read as name one set on every graph.
29. Parentheses that stand within each other 65 deep or deeper are refused: a call's own parentheses count among them, those of `siblings(self)` too.

## 5. What is not promised

- Which file gives a selector to be read, and which folder is the home of each (8.16): a command line's are read as section 1 of [`questions.md`](questions.md) says.
- How the mechanisms of reach and dependents are written, and a list of paths that is no union of its paths, such as one of none.
- What an atom `tag:` and an atom `changed:` name, such as the units that a project marks with a word or the files that a change touches (8.24); and any other atom than those of section 1.
- What a rule whose subject or count holds an external package judges, and one that names its universe with one ([`rules.md`](rules.md) section 9); a forbid's second set that holds one is judged as 1.30 and 1.31 of that page say.
- How sure an edge into an external package is where the orders of the roots differ ([`graph.md`](graph.md) section 5).
- What a selector asked outside a rule names where it holds `missing:` (1.19): a question reaches no missing name.
- How a bound counts a set of units.
- The wording of a refusal, what else it says, which of several refusals of one text is given, and how near a word is when it is named (8.23).
- A path that holds a `"`, which no text writes; a file whose own path holds a `*`, which no path names alone; and how a selector is quoted on a command line, beyond 8.19.
- Which of the test files of a set hold tests that a run collects, as against a conftest or another file kept with the tests.
- The order of the files of a set, and how a set is found.

## 6. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.4 | the code alone: the closed sums `Set` of `tools/model/src/selector/named.rs` and `Selector` of `tools/model/src/selector/set.rs`, and in the engine `Set` and `Selector` of `crates/contexts/engine/domain/graph/src/select/`, whose rows of bits hold each place once |
| 1.2, 1.3 | `tools/model/src/selector/tests.rs`; `tools/model/src/selector/tests/grains.rs`, for the sort of a unit; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 1.5 | the property `no_answer_depends_on_order`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it, whose rules hold their selectors' paths in another order; the property `a_set_depends_on_no_order`, in `tools/model/src/laws/tests/laws/sets.rs`, for external packages, units and paths, on the model and on an implementation wrong for it |
| 1.6, 1.7 | `tools/model/src/selector/tests/naming.rs`; for the selector by which a rule names its universe, which names files of either kind, `tools/model/src/rules/tests/universes.rs`; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 1.2, on graphs with test files and rules of each universe, the reading red where the model judges the tests of a rule that says nothing of them; the cases `docs/spec/cases/u05-selection.md`, `docs/spec/cases/u08-bounds-for-each-member.md`, `docs/spec/cases/u10-the-widest-hub.md` and `docs/spec/cases/u11-two-agents.md`, judged by `tools/replay/tests/it/canonical.rs`; for 1.6 in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 1.8 to 1.13 | `tools/model/src/selector/tests/atoms.rs`; `tools/model/src/laws/tests/caught.rs`, where what the model lists of a rule that holds folders and globs is held equal to the pages' definitions read by brute force, what a path stands for among them; for 1.9 to 1.11 in a rule's declaration, `tools/model/src/rules/tests/wider.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, `crates/contexts/engine/domain/graph/src/select/tests/paths.rs`, where what a glob stands for is held equal to the model's, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 1.14, 1.15 | `tools/model/src/selector/tests/atoms.rs`; the property `sets_that_hold_packages_are_an_algebra`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on two implementations wrong for it; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, `crates/contexts/engine/domain/graph/src/select/tests/paths.rs`, where what a glob stands for is held equal to the model's, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 1.16, 1.17 | `tools/model/src/selector/tests/missing.rs`, for the missing names that files write, each narrowing apart, a prefix and none, a name with dots in front, and the operators over them; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/missing.rs`, for each narrowing apart and a name that a missing name's text starts with and that is no part under it, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn graphs with missing imports; for an ignored missing import, `tools/model/src/rules/tests/missing.rs`, where its name is written on the possible graph alone, and the property `the_model_lists_the_breaches_that_the_pages_define`, in `tools/model/src/laws/tests/caught.rs`, whose brute force reads missing names on each graph, one drawn missing import in four ignored |
| 1.18 | `tools/model/src/rules/tests/missing.rs` and, in the engine, `crates/contexts/engine/domain/rules/tests/it/missing.rs`, for a rule into `missing:` on a graph that writes no missing name, with no finding of the declarations |
| 1.19 | `tools/model/src/rules/tests/missing.rs` and, in the engine, `crates/contexts/engine/domain/rules/tests/it/missing.rs`, for `missing:` refused in each place but the second set of a forbid with `direct = true`, outside a reach |
| 2.1 to 2.3 | `tools/model/src/selector/tests.rs`; the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; in the engine, `crates/contexts/engine/domain/graph/src/row/tests.rs`, where a row of ids is held equal to the set of its places, `crates/contexts/engine/domain/graph/src/select/tests/sets.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 2.4 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 2.5, 2.6 | `tools/model/src/selector/tests/grains.rs`; the property `units_and_files_go_there_and_back`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on an implementation whose union of two sets of units is one of files; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/sets.rs` |
| 3.1 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; in the engine, `crates/contexts/engine/domain/graph/src/algo/tests.rs` and `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 3.2 to 3.6 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it; with external packages, the property `sets_that_hold_packages_are_an_algebra`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on an implementation whose reach holds no package; for 3.3 of a set to avoid, `tools/model/src/selector/tests/avoiding.rs` |
| 3.7 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force, on selectors whose reach and dependents are given a point, a set of mechanisms, both or neither, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; the case `docs/spec/cases/u09-import-time-budget.md`, judged by `tools/replay/tests/it/canonical.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees, of a point and of mechanisms that the signs name |
| 3.8 | the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for its reach alone and one wrong for its dependents alone |
| 3.9 | `tools/model/src/selector/tests.rs`; the case `docs/spec/cases/u05-selection.md`, judged by `tools/replay/tests/it/canonical.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees, at each sign |
| 3.10 to 3.12 | `tools/model/src/selector/tests/naming.rs`; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 3.1, the reading red where the model takes a parent package for a name or its names ignore a rule's point; the cases `docs/spec/cases/u03-moved-contracts.md` and `docs/spec/cases/u08-bounds-for-each-member.md`, judged by `tools/replay/tests/it/canonical.rs`; in the engine, `crates/contexts/engine/domain/graph/src/algo/tests.rs` and `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 3.13, 3.14 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation whose importers are the imports, wrong for the mirror pair |
| 3.15 | the property `what_a_file_names_it_reaches`, in `tools/model/src/laws/tests/laws.rs`, on the model, on an implementation whose imports are the importers and on one whose importers are the imports |
| 3.16 | the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for its imports alone and one wrong for its importers alone |
| 3.17 to 3.20 | `tools/model/src/selector/tests/outside.rs`; the property `sets_that_hold_packages_are_an_algebra`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model, on an implementation whose reach holds no package and on one by whose importers no package is imported; in the engine, `crates/contexts/engine/domain/graph/src/algo/tests.rs` and `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 3.21 to 3.25 | `tools/model/src/selector/tests/avoiding.rs`; the property `a_route_passes_nothing_of_the_set_that_it_avoids`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on three implementations wrong for it, which avoid nothing, leave out an avoided last and start at no avoided file; in the engine, `crates/contexts/engine/domain/graph/src/algo/tests.rs` and `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 3.26, 3.27 | `tools/model/src/selector/tests/avoiding.rs`; for 3.26, the property `a_rule_of_wider_sets_holds_where_its_sign_says`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on an implementation whose sign reads no set to avoid, and the brute-force reading of `tools/model/src/laws/tests/caught.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 3.28 | the code alone: `Imports` and `Importers` of `tools/model/src/selector/set.rs` hold a point and no set to avoid; and, as text, the rows of 8.11 |
| 4.1, 4.2 | `tools/model/src/selector/tests.rs`; `tools/model/src/rules/tests/forms.rs`, for `siblings(self)` at the grain of units; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees, with a member in hand that differs at the two signs |
| 4.3 | `tools/model/src/selector/tests.rs`, and `tools/model/src/selector/tests/naming.rs` for `self` named through imports and importers; `tools/model/src/rules/tests/forms.rs`, for a rule that is an error; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, where `self` with no member in hand names no set |
| 7.1 to 7.4, 7.8 | `tools/model/src/selector/tests/grains.rs`; the property `units_and_files_go_there_and_back`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on three implementations wrong for it, whose units are files, whose units of units are none and whose files keep the packages; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/asked.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/asked.rs`, where the engine's sets are held equal to the model's on drawn trees |
| 7.5 | `tools/model/src/selector/tests/grains.rs`; `tools/model/src/selector/tests/avoiding.rs`, for a set to avoid; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/sets.rs`, beside a set of files |
| 7.6 | the property `units_and_files_go_there_and_back`, in `tools/model/src/laws/tests/laws/sets.rs` |
| 7.7 | the code alone: `units` and `files` of `tools/model/src/selector/named.rs` read the graph's units and no edge; for a rule's sign and its universe, `tools/model/src/rules/tests/wider.rs` |
| 8.1 to 8.4, 8.6, 8.7, 8.9, 8.10, 8.12 to 8.17, 8.19 to 8.21 | `tools/model/src/selector/spelled/tests/reading.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/reading.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/reading.rs`, where what it reads is held equal to the model's on drawn selectors spelled in other ways and on broken texts |
| 8.5, 8.8, 8.11, 8.12, 8.16, 8.18, 8.22, 8.24 | `tools/model/src/selector/spelled/tests/refusing.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/refusals.rs`, and `crates/contexts/engine/domain/graph/tests/it/select/reading.rs`, where each refusal is held equal to the model's, its byte and its reason, on broken texts |
| 8.23 | `crates/contexts/engine/domain/graph/src/select/tests/refusals.rs`; for the word alone, `tools/model/src/selector/spelled/tests/refusing.rs`, since the model finds no nearest word |
| 8.25, 8.26 | `tools/model/src/selector/spelled/tests/canonical.rs`; the property `the_written_form_reads_back`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on an implementation that reads a relative path from the top; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/reading.rs` and `crates/contexts/engine/domain/graph/tests/it/select/reading.rs` |
| 8.27, 8.28 | the property `the_written_form_reads_back`, in `tools/model/src/laws/tests/laws/sets.rs`, on the model and on four implementations wrong for it, which swap what they read, write no parentheses, read no set to avoid and write no point; for 8.27 in the engine, `crates/contexts/engine/domain/graph/tests/it/select/reading.rs` |
| 8.29 | `tools/model/src/selector/spelled/tests/reading.rs` and `tools/model/src/selector/spelled/tests/refusing.rs`; in the engine, `crates/contexts/engine/domain/graph/src/select/tests/reading.rs` and `crates/contexts/engine/domain/graph/src/select/tests/refusals.rs` |
