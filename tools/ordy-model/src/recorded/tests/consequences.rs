// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each consequence of the one rule over the allowed orders, on a tree small enough to work by hand: what the model reads with no root given is written out, and is what the fold of Python's own answers gives, those of a recorded tree, or of a tree made here whose answers are lines of the recorded text.

use super::super::{Gives, Policy, Recorded, folded};
use super::fold::answered;
use super::{gives, modelled, modelled_by_projects, recording};

/// Returns, for the file `file` asked of the recorded tree `tree` of
/// the family `family`: what the model reads with no root given, and
/// what the fold of Python's recorded answers gives with the own project
/// first.
fn of_a_recorded_tree(family: &str, tree: &str, file: &str) -> (Gives, Gives) {
    let recording = recording(family);
    let named = |recorded: &&Recorded| recorded.tree.name == tree;
    both(recording.trees.iter().find(named).unwrap(), file)
}

/// Returns, for the file `file` asked of the tree of `recorded`: what
/// the model reads with no root given, and what the fold of Python's
/// answers gives with the own project first.
fn both(recorded: &Recorded, file: &str) -> (Gives, Gives) {
    let model = modelled_by_projects(&recorded.tree).remove(file).unwrap();
    let python = folded(recorded, file, &Policy::OwnFirst).unwrap().gives;
    (model, python)
}

/// Each `__init__.py` of a namespace package is possible, for a file of a project that holds one as for a file of another, and a module that one portion alone holds is certain.
///
/// Scenario: Two recorded trees hold a package `p` whose `__init__.py` extends its path in each of two projects, `a` with a module `onlya` and `b` with none of that name. In the first a file of a third project asks `import p` and another `import p.onlya`; in the second a file of `a` itself asks `import p`. The name passes through a namespace package of two `__init__.py` that two projects give, so the projects stand in any order, and Python runs whichever `__init__.py` its path has first.
///
/// Expected behavior:
/// - `import p` from the third project gives a possible edge to each `__init__.py`, and so it does from the project `a`, whose own `__init__.py` is no more than possible;
/// - `import p.onlya` gives a certain edge to the one module, which every order finds, beside the possible edge to each `__init__.py`;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn each_init_of_a_namespace_package_is_possible_and_a_module_of_one_portion_certain() {
    let inits = "a/p/__init__.py b/p/__init__.py";

    let (package, of_package) = of_a_recorded_tree("first", "first-EE0", "d/u1.py");
    let (own, of_own) = of_a_recorded_tree("own-first", "own-first-EE0", "a/ua1.py");
    let (module, of_module) = of_a_recorded_tree("first", "first-EE0", "d/u3.py");

    assert_eq!(package, gives("u1", "", inits, "", ""));
    assert_eq!(own, gives("ua1", "", inits, "", ""));
    assert_eq!(module, gives("u3", "a/p/onlya.py", inits, "", ""));
    assert_eq!((of_package, of_own, of_module), (package, own, module));
}

/// Where one `__init__.py` bears a namespace package's name, a module that several portions hold is the one beside that file, for every importing file.
///
/// Scenario: Two recorded trees hold a package `p` whose one `__init__.py`, in the project `a`, extends its path, beside a folder `p` with no `__init__.py` in the project `b`, each with a module `x`. A file of a third project asks `import p.x`, and so does a file of `b`. On every order Python runs the one `__init__.py` and searches its folder first.
///
/// Expected behavior:
/// - for the third project's file, the `__init__.py` and the module beside it are certain, and the module of `b` gets no edge;
/// - for the file of `b`, whose own project holds a module of that name, the same two are certain, and its own project's module gets no edge;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn the_module_beside_the_one_init_is_taken_whatever_the_importing_file_s_project_holds() {
    let (third, of_third) = of_a_recorded_tree("first", "first-EF0", "d/u2.py");
    let (own, of_own) = of_a_recorded_tree("own-first", "own-first-EF0", "b/ub2.py");

    assert_eq!(third, gives("u2", "a/p/__init__.py a/p/x.py", "", "", ""));
    assert_eq!(own, gives("ub2", "a/p/__init__.py a/p/x.py", "", "", ""));
    assert_eq!((of_third, of_own), (third, own));
}

/// Where several `__init__.py` bear a namespace package's name, a module beside each is possible, and one in a portion that no order searches first gets no edge.
///
/// Scenario: A recorded tree holds a package `p` whose `__init__.py` extends its path in the projects `a` and `b`, and a folder `p` with no `__init__.py` in `c`, each of the three with a module `x`. A file of a fourth project asks `import p.x`. Python runs the `__init__.py` that its path has first and finds the module beside it; on no order does it reach the module of `c`.
///
/// Expected behavior:
/// - each `__init__.py` and the module beside each get a possible edge;
/// - the module of `c` gets no edge;
/// - that is what the fold of Python's recorded answers gives.
#[test]
fn a_module_beside_each_of_several_inits_is_possible_and_one_that_no_order_reaches_has_no_edge() {
    let (model, python) = of_a_recorded_tree("first", "first-EEF", "d/u2.py");

    let possible = "a/p/__init__.py a/p/x.py b/p/__init__.py b/p/x.py";
    assert_eq!(model, gives("u2", "", possible, "", ""));
    assert_eq!(python, model);
}

/// A module that two portions of a package with no file hold is the importing file's own project's, and each is possible for a file of a project that holds none.
///
/// Scenario: A recorded tree holds a folder `p` with no `__init__.py` in the projects `a` and `b`, each with a module `x`. A file of `a` asks `import p.x`, and so does a file of a third project. No `__init__.py` bears the name, so the importing file's own project stands first, and the others in any order.
///
/// Expected behavior:
/// - for the file of `a`, its own project's module is certain, and the module of `b` gets no edge;
/// - for the third project's file, each module is possible;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn a_module_of_two_portions_with_no_init_is_the_own_project_s_or_each_possible() {
    let (own, of_own) = of_a_recorded_tree("own-first", "own-first-FF0", "a/ua2.py");
    let (third, of_third) = of_a_recorded_tree("own-first", "own-first-FF0", "c/uc2.py");

    assert_eq!(own, gives("ua2", "a/p/x.py", "", "", ""));
    assert_eq!(third, gives("uc2", "", "a/p/x.py b/p/x.py", "", ""));
    assert_eq!((of_own, of_third), (own, third));
}

/// A folder with no `__init__.py` inside a namespace package is searched as that package's path is: the folder beside the one `__init__.py` first.
///
/// Scenario: A recorded tree holds a package `ns` whose one `__init__.py`, in the project `a`, extends its path, and a folder `ns` in the project `b`; each holds a folder `sub` with no `__init__.py` and a module `x` in it. A file of a third project asks `import ns.sub.x`. Python makes the path of `ns.sub` from the path of `ns`, which has the folder of the `__init__.py` first.
///
/// Expected behavior:
/// - the `__init__.py` and the module under its own folder are certain, and the module of `b` gets no edge;
/// - that is what the fold of Python's recorded answers gives.
#[test]
fn a_folder_inside_a_namespace_package_takes_the_order_of_that_package_s_path() {
    let (model, python) = of_a_recorded_tree("under-1", "under-iF.oF.o0", "d/u2.py");

    assert_eq!(
        model,
        gives("u2", "a/ns/__init__.py a/ns/sub/x.py", "", "", "")
    );
    assert_eq!(python, model);
}

/// A regular package that two projects hold is the importing file's own project's, whole and certain, and each one's is possible for a file of a third project.
///
/// Scenario: A recorded tree holds a regular package `p` in the projects `a` and `b`, each with a module `x` and a module of its own, `onlya` and `onlyb`. Files of `a` ask `import p.x` and `import p.onlyb`, and files of a third project ask those two and `import p.zz`. Python takes the package that its path has first, whole, and never looks into the other.
///
/// Expected behavior:
/// - for a file of `a`, its own package and its module are certain, and no edge goes into the package of `b`;
/// - a module that only the package of `b` holds is a missing import for a file of `a`, which names its own package's file;
/// - for a file of the third project, each package's file and each module `x` are possible;
/// - a module that one of the two holds is possible there, with each package's file, and nothing is written, since one order finds it;
/// - a module that neither holds is a missing import there, and each package's file is possible;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn a_regular_package_of_two_projects_is_the_own_project_s_whole_or_each_possible() {
    let asked = |file: &str| of_a_recorded_tree("own-first", "own-first-RR0", file);
    let inits = "a/p/__init__.py b/p/__init__.py";

    let ((own, of_own), (lacking, of_lacking)) = (asked("a/ua2.py"), asked("a/ua4.py"));
    let ((third, of_third), (one, of_one)) = (asked("c/uc2.py"), asked("c/uc4.py"));
    let (neither, of_neither) = asked("c/uc6.py");

    assert_eq!(own, gives("ua2", "a/p/__init__.py a/p/x.py", "", "", ""));
    assert_eq!(lacking, gives("ua4", "a/p/__init__.py", "", "", "p.onlyb"));
    let each = "a/p/__init__.py a/p/x.py b/p/__init__.py b/p/x.py";
    assert_eq!(third, gives("uc2", "", each, "", ""));
    let found = "a/p/__init__.py b/p/__init__.py b/p/onlyb.py";
    assert_eq!(one, gives("uc4", "", found, "", ""));
    assert_eq!(neither, gives("uc6", "", inits, "", "p.zz"));
    assert_eq!(
        (of_own, of_lacking, of_third, of_one, of_neither),
        (own, lacking, third, one, neither)
    );
}

/// Under given roots a name is read on the one order given: the first place that holds a package or a module decides, and every edge is certain.
///
/// Scenario: A recorded tree holds a package `p` whose `__init__.py` extends its path in the roots `a` and `b`, the first with a module `onlya`, and a regular package `p` in the root `c`; a file of a fourth root asks `import p.onlya`. The model reads the tree under the roots given with `a` first and then with `c` first, and the fold is taken of Python's answer on each of those orders.
///
/// Expected behavior:
/// - with `a` first, the `__init__.py` of `a` and its module are certain, and no other file gets an edge;
/// - with `c` first, the regular package closes the name: its file is named, for certain, and the statement writes a missing import;
/// - each is what Python's recorded answer on that order gives.
#[test]
fn under_given_roots_a_name_is_read_on_the_order_given() {
    let recording = recording("first");
    let recorded = recording
        .trees
        .iter()
        .find(|one| one.tree.name == "first-EER");
    let recorded = recorded.unwrap();
    let order = |roots: &str| -> Vec<String> { roots.split(' ').map(str::to_owned).collect() };
    let read = |roots: &str| {
        let model = modelled(&recorded.tree, &order(roots)).remove("d/u3.py");
        let python = folded(recorded, "d/u3.py", &Policy::Given(order(roots)));
        (model.unwrap(), python.unwrap().gives)
    };

    let (first, of_first) = read("a b c d");
    let (closed, of_closed) = read("c a b d");

    assert_eq!(
        first,
        gives("u3", "a/p/__init__.py a/p/onlya.py", "", "", "")
    );
    assert_eq!(closed, gives("u3", "c/p/__init__.py", "", "", "p.onlya"));
    assert_eq!((of_first, of_closed), (first, closed));
}

/// Of two roots that one project gives, the earlier root's module, and the earlier root's `__init__.py` of a namespace package, is taken on every allowed order.
///
/// Scenario: A recorded tree holds one project that gives two roots, `one/src` and then `one/lib`. Each holds a module `m` and a package `ns` whose `__init__.py` extends its path, the first with a module `x` and the second with a module `y`. Files of a second project ask `import m`, `import ns.x` and `import ns.y`. A project gives its roots together and in its own order, so every allowed order has `one/src` before `one/lib`.
///
/// Expected behavior:
/// - the module of the earlier root is certain, and the later root's gets no edge;
/// - the `__init__.py` of the earlier root is certain for both names, and the later root's gets no edge;
/// - the module `y`, which the later root's portion alone holds, is certain;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn of_two_roots_of_one_project_the_earlier_root_s_is_taken_on_every_order() {
    let asked = |file: &str| of_a_recorded_tree("hand", "two-roots-of-one-project", file);

    let ((module, of_module), (first, of_first)) = (asked("two/u3.py"), asked("two/u5.py"));
    let (second, of_second) = asked("two/u6.py");

    assert_eq!(module, gives("u3", "one/src/m.py", "", "", ""));
    assert_eq!(
        first,
        gives("u5", "one/src/ns/__init__.py one/src/ns/x.py", "", "", "")
    );
    assert_eq!(
        second,
        gives("u6", "one/lib/ns/y.py one/src/ns/__init__.py", "", "", "")
    );
    assert_eq!((of_module, of_first, of_second), (module, first, second));
}

/// A part that is lacking on every order names an external package where one order fails open, and a statement that fails on some orders alone writes nothing.
///
/// Scenario: Two recorded trees hold a package `p` whose `__init__.py` extends its path in the projects `a` and `b`; in the second the project `c` holds a regular package `p` too. A file of a fourth project asks `import p.zz`, which no place holds, in each tree, and in the second another asks `import p.onlya`, which the project `a` alone holds. Under an `__init__.py` that extends its path a folder outside the codebase may hold the part; under the regular package none may.
///
/// Expected behavior:
/// - where every order fails open, the statement names the external package `p.zz`, and each `__init__.py` is possible;
/// - where two orders fail open and one closed, it names the external package still and writes no missing import, and each of the three files is possible;
/// - where one order fails and the others find the module, it writes neither, and the module and each of the three files are possible;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn a_statement_that_fails_on_every_order_is_external_where_one_fails_open() {
    let (open, of_open) = of_a_recorded_tree("first", "first-EE0", "d/u6.py");
    let (mixed, of_mixed) = of_a_recorded_tree("first", "first-EER", "d/u6.py");
    let (some, of_some) = of_a_recorded_tree("first", "first-EER", "d/u3.py");

    let three = "a/p/__init__.py b/p/__init__.py c/p/__init__.py";
    assert_eq!(
        open,
        gives("u6", "", "a/p/__init__.py b/p/__init__.py", "p.zz", "")
    );
    assert_eq!(mixed, gives("u6", "", three, "p.zz", ""));
    assert_eq!(
        some,
        gives("u3", "", &format!("{three} a/p/onlya.py"), "", "")
    );
    assert_eq!((of_open, of_mixed, of_some), (open, mixed, some));
}

/// Where the places hold a name as different things, each order says what it is: a module of one project and a namespace package of another are each possible, with what each order then loads.
///
/// Scenario: A recorded tree holds `p` as a package whose `__init__.py` extends its path in the project `a`, as a module in `b`, and as a folder with no `__init__.py` and a module `onlyc` in `c`. A file of a fourth project asks `import p.onlyc`. With `a` before `b` Python takes the package, whose path reaches the folder of `c`, and loads the module; with `b` before `a` it takes the module `p`, in which nothing is looked up.
///
/// Expected behavior:
/// - the `__init__.py`, the module `p` and the module `onlyc` each get a possible edge;
/// - no missing import is written, since one order finds the module;
/// - that is what the fold of Python's recorded answers gives.
#[test]
fn a_name_held_as_different_things_is_what_each_order_takes_it_for() {
    let (model, python) = of_a_recorded_tree("first", "first-EMF", "d/u5.py");

    assert_eq!(
        model,
        gives("u5", "", "a/p/__init__.py b/p.py c/p/onlyc.py", "", "")
    );
    assert_eq!(python, model);
}

/// No edge goes from one `__init__.py` of a namespace package to another: on the order on which the first is the package's file, Python never runs the other.
///
/// Scenario: A tree made here holds a package `ns` in two projects, and a third project whose file asks `import ns`. The `__init__.py` of `a` extends its path and then holds `from . import m`; that of `b` extends its path, beside a module `m`. The answers are those that `CPython` 3.15.2 gave through the repository's asker. Asked of the third project's file on both orders, it took the `__init__.py` of whichever project stands first. Asked of the `__init__.py` of `a` with `a` first, the one order whose path gives that file by a name, it ran the file as `ns` and loaded `ns.m` from the portion of `b`. The model reads the tree with no root given, and under the roots given with `b` first.
///
/// Expected behavior:
/// - with no root given, the `__init__.py` of `a` bears the name `ns`, its edge to the module of `b` is certain, and no edge goes to the `__init__.py` of `b`, which is what Python's answer gives on the order that has `a` first;
/// - under the roots given with `b` first, the model gives the file no module name, so that this order does not count for it;
/// - the third project's file has a possible edge to each `__init__.py`, as the fold of Python's two answers gives: where `b` stands first, the package's file is that of `b`.
#[test]
fn no_edge_goes_from_one_init_of_a_namespace_package_to_another() {
    let of_the_init: &[(&str, &str)] = &[("a>b", "[ns] a/ns/__init__.py b/ns/m.py")];
    let of_another: &[(&str, &str)] = &[
        ("a>b", "[u] a/ns/__init__.py"),
        ("b>a", "[u] b/ns/__init__.py"),
    ];
    let recorded = answered(
        "a b",
        "d",
        &[],
        &[
            ("a/ns/__init__.py", "path plain; from . import m"),
            ("b/ns/__init__.py", "path plain"),
            ("b/ns/m.py", ""),
            ("d/u.py", "import ns"),
        ],
        &[("a/ns/__init__.py", of_the_init), ("d/u.py", of_another)],
    );
    let order = |roots: &str| -> Vec<String> { roots.split(' ').map(str::to_owned).collect() };
    let init = "a/ns/__init__.py";

    let model = modelled_by_projects(&recorded.tree).remove(init).unwrap();
    let first = folded(&recorded, init, &Policy::Given(order("a b d")));
    let hidden = modelled(&recorded.tree, &order("b a d"))
        .remove(init)
        .unwrap();
    let (another, of_both) = both(&recorded, "d/u.py");

    assert_eq!(model, gives("ns", "b/ns/m.py", "", "", ""));
    assert_eq!(first.map(|fold| fold.gives), Some(model));
    assert_eq!(hidden.module, None);
    let inits = "a/ns/__init__.py b/ns/__init__.py";
    assert_eq!(another, gives("u", "", inits, "", ""));
    assert_eq!(of_both, another);
}

/// A namespace package of several `__init__.py` inside a regular package that two projects hold is read with the importing file's own project first: the regular package closes the name.
///
/// Scenario: A recorded tree holds a regular package `top` in the projects `a` and `b`, each with a package `ns` inside it whose `__init__.py` extends its path, and a module `y` in that of `b` alone. A file of `a` asks `import top.ns.y`, and files of a third project ask that and `import top.ns.zz`. Two roots hold an `__init__.py` of `top.ns`, but a regular package stands above it, so its path is that package's one folder.
///
/// Expected behavior:
/// - for the file of `a`, its own project's two files are certain, and the module is a missing import, though the package of `b` holds it;
/// - for the third project's file, the files of both projects and the module are possible, and nothing is written;
/// - a module that neither holds is a missing import there, never an external package's;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn several_inits_inside_a_regular_package_leave_the_own_project_first() {
    let tree = "several-inits-inside-a-regular-package";
    let asked = |file: &str| of_a_recorded_tree("hand", tree, file);

    let ((first, of_first), (each, of_each)) = (asked("a/u1.py"), asked("d/u2.py"));
    let (lacking, of_lacking) = asked("d/u3.py");

    let inits = "a/top/__init__.py a/top/ns/__init__.py b/top/__init__.py b/top/ns/__init__.py";
    let own = "a/top/__init__.py a/top/ns/__init__.py";
    assert_eq!(first, gives("u1", own, "", "", "top.ns.y"));
    let found = format!("{inits} b/top/ns/y.py");
    assert_eq!(each, gives("u2", "", &found, "", ""));
    assert_eq!(lacking, gives("u3", "", inits, "", "top.ns.zz"));
    assert_eq!((of_first, of_each, of_lacking), (first, each, lacking));
}

/// Where a root that two projects give holds a name as a package, and a root that one of them alone gives holds it as a module, each project's file reads the name as its own project's order has it.
///
/// Scenario: A recorded tree has a top project that gives the roots `lib` and then `inner/src`, a project inside it that gives `inner/src` alone, and a third project. `lib` holds a module `p`, and `inner/src` a package `p` whose `__init__.py` extends its path, with a module `x`. A file of each project asks `import p.x`.
///
/// Expected behavior:
/// - for the top's file, `lib` stands before `inner/src`: the module `p` is named, for certain, and the statement writes a missing import;
/// - for the inner project's file, `inner/src` stands first: the package's file and its module are certain;
/// - for the third project's file, the two stand in either order: each of the three files is possible, and nothing is written;
/// - each is what the fold of Python's recorded answers gives.
#[test]
fn a_root_of_two_projects_stands_where_each_importing_file_s_project_has_it() {
    let tree = "a-root-of-two-projects-and-a-name-as-two-things";
    let asked = |file: &str| of_a_recorded_tree("hand", tree, file);

    let ((first, of_first), (second, of_second)) = (asked("lib/u1.py"), asked("inner/src/u2.py"));
    let (third, of_third) = asked("other/u3.py");

    let package = "inner/src/p/__init__.py inner/src/p/x.py";
    assert_eq!(first, gives("u1", "lib/p.py", "", "", "p.x"));
    assert_eq!(second, gives("u2", package, "", "", ""));
    let each = format!("{package} lib/p.py");
    assert_eq!(third, gives("u3", "", &each, "", ""));
    assert_eq!((of_first, of_second, of_third), (first, second, third));
}

/// Under given roots, the folders of a package's path keep the order of the path above them, the folder of an `__init__.py` that ran standing before the roots' order.
///
/// Scenario: A recorded tree has three roots. The third holds a package `ns` whose `__init__.py` extends its path; the second a package `ns.sub` whose `__init__.py` extends its path; and the first and the third each a module `x` under their folder `ns/sub`. A file of the first root asks `import ns.sub.x`. Python puts the third root's folder first on the path of `ns`, and so, after the folder of the `__init__.py` of `ns.sub`, on the path of `ns.sub`. The model reads the tree under the roots given with the first root first.
///
/// Expected behavior:
/// - the two `__init__.py` are certain, and so is the module of the third root, which stands before the first root's on the path of `ns.sub`;
/// - the module of the first root gets no edge, though its root stands first;
/// - that is what Python's recorded answer on that order gives.
#[test]
fn under_given_roots_a_package_two_levels_down_keeps_the_order_of_the_path_above() {
    let recording = recording("hand");
    let named = |one: &&Recorded| one.tree.name == "a-package-two-levels-down";
    let recorded = recording.trees.iter().find(named).unwrap();
    let order: Vec<String> = ["r0", "r1", "r2"].map(str::to_owned).to_vec();

    let model = modelled(&recorded.tree, &order).remove("r0/u.py").unwrap();
    let python = folded(recorded, "r0/u.py", &Policy::Given(order))
        .unwrap()
        .gives;

    let loaded = "r1/ns/sub/__init__.py r2/ns/__init__.py r2/ns/sub/x.py";
    assert_eq!(model, gives("u", loaded, "", "", ""));
    assert_eq!(python, model);
}
