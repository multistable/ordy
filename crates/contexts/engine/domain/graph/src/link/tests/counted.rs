// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lookups held, by counts and no clock, to asking few questions of the order on a tree whose orders no program could go over, a name that passes through a package of many `__init__.py`; and to questions, files visited and prefixes read that grow with a codebase's projects as they are said to (2.36, 2.54, 2.57 and 2.59 of `docs/spec/graph.md`); and a file whose names give no file to reading nothing of its own name (2.72); and the lookups that pieces of a codebase linked apart read through, kept, to being read and asked again by no piece.

use super::super::lookup::Lookup;
use super::super::order::{NOTHING, counted};
use super::super::walk::Lookups;
use super::super::{Codebase, IMPORT_STATEMENT, LazyMode, PARENT_PACKAGE, Written, link};
use super::{defines, from, loaded, may, module, says, stated, sure};
use crate::{Graph, Head, Kind, Loads, Means};
use facts::{Call, Callee, Facts, Place, Values};
use std::num::NonZeroU32;

mod pieces;

/// A name that passes through a package of 112 `__init__.py` is read with a few hundred questions of the order, and no order is gone over.
///
/// Scenario: A codebase of 112 projects is made, each of one root that holds a package `air` whose `__init__.py` binds `__path__`. Three of them hold a package `air.providers` that binds it too, and the first of those its module `x`. A file of a fourth project holds `import air.providers.x`, with no root given. The first project also holds a regular package `air.providers.reg`, whose file binds `y` and holds `import air.providers.reg.y`, beside the module `y`; and a file of a fifth project holds `from air.providers.reg import y`, so that whether the package's file loads the module is asked of a way that came through every `__init__.py` above it. A last project holds no `air`, and a file that asks for nothing. The questions that the lookups put of the order, one for each way and each holder that it is asked to take first, are counted: while the name is read with that file's own project first, and with the last project first, up to the prefix at which it passes through a package of several `__init__.py`; while it is read with the projects in any order, the ways that are alike as one and then each apart; and while the whole codebase is linked.
///
/// Expected behavior:
/// - with the file's own project first the name passes at its first part, after no question: that project gives a root that holds `air`, which stands before the 111 others on each order that has it first;
/// - with the last project first it passes there too, after 112 questions: that project gives no root that holds `air`, so that any of the 112 may stand before the others, and each is asked once, of the one way that the name of no part has;
/// - with the projects in any order it is read with 439 more: 112 for `air`, and three for each of the 109 ways whose `__init__.py` of `air` stands beside no `air.providers`;
/// - the ways are 330 where each is kept apart, one for each of the three `__init__.py` of both packages that may run first and three for each of the 109 others, and one where those that are alike are one, which gives the module;
/// - the file has a possible edge by a parent package to each of the 112 `__init__.py` of `air` and of the three of `air.providers`, and a certain edge by an import statement to the module;
/// - the file of the fifth project names the module `y` for certain, with the regular package's file on the way for certain;
/// - linking the whole codebase, each file's module name and every name that gives something among it, puts 13,310 questions, where the projects stand in more than 10 to the 182 orders, as follows. With a project first, the 112 projects that hold `air` put none, and the last project puts its 112. With the projects in any order, `air` and `air.providers` are read on every order with the 439 questions above, and then on the orders that count for the files that ask first, those of the first project. For its `__init__.py` of `air` those are the orders of the one way that gives that file, which assume one thing, its root first among the 112: 112 questions for `air`, and none for `air.providers`, which its own folder holds first. For its `__init__.py` of `air.providers` they are the orders of each way that gives that file: the way through the first `__init__.py` of `air`, and, for each of the 109 `__init__.py` of `air` that stand beside no `air.providers`, the way that took it and then the first of the three `air.providers`: 110 things assumed, so 112 questions for each at `air`, 12,320, and three at `air.providers` for each of the 109 ways that then choose, 327. So 112 + 439 + 112 + 12,320 + 327. The total was first seen from a run, and each term then followed through the code. What was read on every order is read on no fewer for any other project, and the one way that the ways to the regular package are made is asked on the orders that the name was read on, and not once more for each of the 330 things that those ways assume.
#[test]
fn a_name_through_a_package_of_many_init_files_is_read_with_few_questions_of_the_order() {
    let folder = |at: usize| format!("p{at:03}");
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let mut files = Vec::new();
    for at in 0..112 {
        files.push((format!("{}/air/__init__.py", folder(at)), extending()));
    }
    for at in 0..3 {
        let init = format!("{}/air/providers/__init__.py", folder(at));
        files.push((init, extending()));
    }
    files.push(("p000/air/providers/x.py".to_owned(), says(vec![], vec![])));
    let asks = says(vec![module("air.providers.x")], vec![]);
    files.push(("p005/u.py".to_owned(), asks));
    let regular = says(vec![module("air.providers.reg.y")], vec![defines("y", &[])]);
    files.push(("p000/air/providers/reg/__init__.py".to_owned(), regular));
    files.push((
        "p000/air/providers/reg/y.py".to_owned(),
        says(vec![], vec![]),
    ));
    let through = says(vec![from("air.providers.reg", "y")], vec![]);
    files.push(("p006/v.py".to_owned(), through));
    files.push(("p112/w.py".to_owned(), says(vec![], vec![])));
    let folders: Vec<String> = (0..113).map(folder).collect();
    let roots: Vec<[&str; 1]> = folders.iter().map(|name| [name.as_str()]).collect();
    let projects: Vec<(&str, &[&str])> = folders
        .iter()
        .zip(&roots)
        .map(|(name, roots)| (name.as_str(), roots.as_slice()))
        .collect();
    let found = stated(&projects);
    let mut written = Vec::new();
    for (path, facts) in &files {
        written.push(Written {
            path,
            kind: Kind::Source,
            facts,
        });
    }
    let codebase = Codebase {
        files: written,
        found: &found,
        lazy: LazyMode::Normal,
    };
    let (index, orders) = Lookup::of(&codebase);
    let mut lookups = Lookups::new(&index, orders);
    counted::taken();

    let own_first = lookups.imported_own_first((5, NOTHING), None, "air.providers.x", None);
    let of_the_own_first = counted::taken();
    let last_first = lookups.imported_own_first((112, NOTHING), None, "air.providers.x", None);
    let of_the_last_first = counted::taken();
    let as_one = lookups.look_up(None, NOTHING, "air.providers.x");
    let in_any_order = counted::taken();
    let apart = lookups.each_way(None, NOTHING, "air.providers.x");
    counted::taken();
    let snapshot = link(&codebase).unwrap().freeze().unwrap();
    let of_the_codebase = counted::taken();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!((own_first.is_none(), of_the_own_first), (true, 0));
    assert_eq!((last_first.is_none(), of_the_last_first), (true, 112));
    assert_eq!(in_any_order, 112 + 109 * 3);
    let x = index.first("p000/air/providers/x.py");
    let ways = lookups.ways(as_one);
    assert_eq!((lookups.ways(apart).len(), ways.len()), (330, 1));
    assert!(ways.iter().all(|way| way.gives() == x));
    let edges = loaded(&graph, "p005/u.py");
    let air = (0..112).map(|at| format!("{}/air/__init__.py", folder(at)));
    let providers = (0..3).map(|at| format!("{}/air/providers/__init__.py", folder(at)));
    let inits: Vec<String> = air.chain(providers).collect();
    let mut expected: Vec<_> = inits.iter().map(|init| may(init, PARENT_PACKAGE)).collect();
    expected.push(sure("p000/air/providers/x.py", IMPORT_STATEMENT));
    expected.sort_unstable();
    assert_eq!(edges, expected);
    let through = loaded(&graph, "p006/v.py");
    assert!(through.contains(&sure("p000/air/providers/reg/__init__.py", PARENT_PACKAGE)));
    assert!(through.contains(&sure("p000/air/providers/reg/y.py", IMPORT_STATEMENT)));
    let any_order = 112 + 109 * 3;
    let on_fewer = 112 + 110 * 112 + 109 * 3;
    assert_eq!(of_the_codebase, 112 + any_order + on_fewer);
}

/// The files of a made codebase, each with its path, and the projects, each with its folder and its roots.
type Made = (Vec<(String, Facts)>, Vec<(String, Vec<String>)>);

/// Returns a codebase of `projects` projects, each of one root, its own folder, that holds the package `a` and in it the package `a.b`, each `__init__.py` of which binds `__path__`; and in `a.b` a module of the project's own, which imports the next project's module by name and from the package.
fn stacked(projects: usize) -> Made {
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let (mut files, mut stating) = (Vec::new(), Vec::new());
    for at in 0..projects {
        let next = (at + 1) % projects;
        let asks = vec![
            module(&format!("a.b.m{next}")),
            from("a.b", &format!("m{next}")),
        ];
        files.push((format!("p{at:03}/a/__init__.py"), extending()));
        files.push((format!("p{at:03}/a/b/__init__.py"), extending()));
        files.push((format!("p{at:03}/a/b/m{at}.py"), says(asks, vec![])));
        stating.push((format!("p{at:03}"), vec![format!("p{at:03}")]));
    }
    (files, stating)
}

/// Returns a codebase of `projects` projects, each of two roots: its own `src`, which holds a package `company` whose `__init__.py` binds `__path__`, with a module of the project's own that imports `company.common`; and the folder `shared`, which every project lists and none holds, with such a package too and its module `common`.
fn beside_a_shared_root(projects: usize) -> Made {
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let mut files = vec![
        ("shared/company/__init__.py".to_owned(), extending()),
        ("shared/company/common.py".to_owned(), says(vec![], vec![])),
    ];
    let mut stating = Vec::new();
    for at in 0..projects {
        let company = format!("p{at:03}/src/company");
        let asks = says(vec![module("company.common")], vec![]);
        files.push((format!("{company}/__init__.py"), extending()));
        files.push((format!("{company}/own{at}.py"), asks));
        let roots = vec![format!("p{at:03}/src"), "shared".to_owned()];
        stating.push((format!("p{at:03}"), roots));
    }
    (files, stating)
}

/// Returns what `read` gives of the codebase `made`.
fn over<T>(made: &Made, read: impl FnOnce(&Codebase<'_>) -> T) -> T {
    let (files, stating) = made;
    let roots: Vec<Vec<&str>> = stating
        .iter()
        .map(|(_, roots)| roots.iter().map(String::as_str).collect())
        .collect();
    let projects: Vec<(&str, &[&str])> = stating
        .iter()
        .zip(&roots)
        .map(|((folder, _), roots)| (folder.as_str(), roots.as_slice()))
        .collect();
    let found = stated(&projects);
    let written = files.iter().map(|(path, facts)| Written {
        path,
        kind: Kind::Source,
        facts,
    });
    read(&Codebase {
        files: written.collect(),
        found: &found,
        lazy: LazyMode::Normal,
    })
}

/// Linking asks the order of a package that every project holds as many questions as it has holders, and no more for each project that stands first.
///
/// Scenario: the members are two shapes of codebase, each of 8, 16 and 32 projects. In the first each project holds the packages `a` and `a.b`, whose `__init__.py` bind `__path__`, and a module of its own in them. In the second each project holds such a package `company` and lists a shared folder that holds it too. Each project so gives a root that holds the package that its files import through, and 8, 16 or 32 roots hold it in the first shape, 9, 17 or 33 in the second. The questions put of the order while the whole codebase is linked are counted.
///
/// Expected behavior:
/// - the first shape puts 16, 32 and 64 questions, two for each holder of `a`: each is asked once on every order, and once on those that count for the first project's two `__init__.py`, which are the same orders. A project first asks none, since it gives a holder, and `a.b` none, since the folder of the `__init__.py` that ran holds it and stands first;
/// - the second puts 18, 34 and 66, two for each holder of `company`: each is asked once on every order, and once on those that count for the shared folder's `__init__.py`, which no project holds. A project first asks none, since its own folder holds the package.
#[test]
fn linking_asks_of_the_holders_of_a_package_once_and_not_once_for_each_project_first() {
    let questions = |made: Made| {
        over(&made, |codebase| {
            counted::taken();
            link(codebase).unwrap();
            counted::taken()
        })
    };

    let of_the_stacked = [8, 16, 32].map(|size| questions(stacked(size)));
    let of_the_shared = [8, 16, 32].map(|size| questions(beside_a_shared_root(size)));

    assert_eq!(of_the_stacked, [2 * 8, 2 * 16, 2 * 32]);
    assert_eq!(of_the_shared, [2 * 9, 2 * 17, 2 * 33]);
}

/// A portion of a namespace package whose one call imports a module of the standard library is linked with no more questions of the order than one that calls nothing, and one more prefix read for each project.
///
/// Scenario: the members are two codebases of 32 projects that each hold the packages `a` and `a.b`, whose `__init__.py` bind `__path__`, and a module of their own in them: as they are, and with each `__init__.py` calling `__import__("pkgutil")` on line 2 as well, as a portion that extends its path through `pkgutil` does. That name gives no file of the codebase. Each codebase is linked, and the questions put of the order and the prefixes read are counted.
///
/// Expected behavior:
/// - the codebase whose `__init__.py` call puts as many questions as the one whose `__init__.py` do not, and reads 32 prefixes more: `pkgutil`, once with each project first. A file reads its own module name only where one of its names gives a file, so that no `__init__.py` reads its own on the orders that count for it, its root first among the 32;
/// - the graph of the one that calls is that of the other with one thing more: from each `__init__.py`, a possible edge at import into the external package `pkgutil`, by the call, on line 2.
#[test]
fn a_portion_whose_call_gives_no_file_reads_nothing_of_its_own_name() {
    let calling = |mut made: Made| {
        let call = Call {
            callee: Callee::Import,
            called: Some("__import__".to_owned()),
            start: None,
            value: Values::Known(vec!["pkgutil".to_owned()]),
            place: Place {
                line: NonZeroU32::new(2).unwrap(),
                column: NonZeroU32::MIN,
            },
            last: NonZeroU32::new(2).unwrap(),
            within: None,
        };
        for (path, facts) in &mut made.0 {
            if path.ends_with("__init__.py") {
                facts.calls.push(call.clone());
            }
        }
        made
    };
    let linked = |made: &Made| {
        over(made, |codebase| {
            counted::taken();
            counted::prefixes();
            let snapshot = link(codebase).unwrap().freeze().unwrap();
            let counts = (counted::taken(), counted::prefixes());
            (counts, snapshot.as_bytes().to_vec())
        })
    };

    let (plain, of_the_plain) = linked(&stacked(32));
    let (called, of_the_called) = linked(&calling(stacked(32)));
    let given = over(&stacked(32), |codebase| {
        let mut builder = link(codebase).unwrap();
        let by_the_call = (Loads::AtImport, Means::Call);
        for file in &codebase.files {
            if file.path.ends_with("__init__.py") {
                builder.external_by(file.path, "pkgutil", by_the_call, NonZeroU32::new(2));
            }
        }
        builder.freeze().unwrap().as_bytes().to_vec()
    });

    assert_eq!(called, (plain.0, plain.1 + 32));
    assert!(of_the_called == given, "the two graphs differ");
    assert!(of_the_called != of_the_plain, "the call gives no edge");
}

/// Ways that are alike are made one by a visit of each file that each of them met, and by one reading of each way's files.
///
/// Scenario: the members are the codebases of 8, 16 and 32 projects that each hold the packages `a` and `a.b`, whose `__init__.py` bind `__path__`, and a module of their own in them. The first project's module is read with the projects in any order, and then the whole codebase is linked; the files visited where ways are made one are counted for each, and, while the module is read, the readings of the files that every order of a way loads, which are read through one door that counts. A way of `a.b` is of one `__init__.py` of `a` and the one of `a.b` beside it, so that no two are alike; the ways of a module are, one for each project, and each met three files: those two and the module.
///
/// Expected behavior:
/// - the one module is read with three visits for each project, 24, 48 and 96, and with four readings of a way's files for each project, 32, 64 and 128;
/// - the whole codebase is linked with three visits for each project and each of its modules, each read in any order once: three times the square of the projects, 192, 768 and 3,072.
#[test]
fn ways_are_made_one_by_one_visit_of_each_file_that_each_of_them_met() {
    let visits = |size: usize| {
        over(&stacked(size), |codebase| {
            let (index, orders) = Lookup::of(codebase);
            let mut lookups = Lookups::new(&index, orders);
            counted::visited();
            counted::looked();
            lookups.look_up(None, NOTHING, "a.b.m0");
            let of_a_module = (counted::visited(), counted::looked());
            link(codebase).unwrap();
            (of_a_module, counted::visited())
        })
    };

    let of_8 = visits(8);
    let of_16 = visits(16);
    let of_32 = visits(32);

    assert_eq!(of_8, ((3 * 8, 4 * 8), 3 * 8 * 8));
    assert_eq!(of_16, ((3 * 16, 4 * 16), 3 * 16 * 16));
    assert_eq!(of_32, ((3 * 32, 4 * 32), 3 * 32 * 32));
}

/// Returns a codebase of `projects` projects, each of one root, its own folder, that holds one package of its own, with a module in it, and shares no name with another.
fn apart(projects: usize) -> Made {
    let empty = || says(vec![], vec![]);
    let (mut files, mut stating) = (Vec::new(), Vec::new());
    for at in 0..projects {
        let package = format!("p{at:03}/pkg{at}");
        files.push((format!("{package}/__init__.py"), empty()));
        files.push((format!("{package}/mod.py"), empty()));
        stating.push((format!("p{at:03}"), vec![format!("p{at:03}")]));
    }
    (files, stating)
}

/// The names of projects that share none are read once, and not once for each project that stands first.
///
/// Scenario: the members are the codebases of 8, 16 and 32 projects that each hold one package of their own, with one module in it, which no other holds. The whole codebase, in which no file imports another, is linked, and the prefixes read are counted: one for each prefix of a name, the name of no part among them, and each project that it is read with first.
///
/// Expected behavior:
/// - with each project first, the name of no part, its package and its module are read for the names of its own files, three for each project; with the first one, the package and the module of each other project too, two for each other; and with no other project is another's package or module read again: 38, 78 and 158 prefixes, as many as five for each project less two.
#[test]
fn names_that_one_folder_alone_holds_are_read_once_for_all_the_projects() {
    let prefixes = |size: usize| {
        over(&apart(size), |codebase| {
            counted::prefixes();
            link(codebase).unwrap();
            counted::prefixes()
        })
    };

    let read = [8, 16, 32].map(prefixes);

    let expected = [8, 16, 32].map(|size| 3 * size + 2 * (size - 1));
    assert_eq!(read, expected);
    assert_eq!(read, [38, 78, 158]);
}

/// A package that every project lists among its roots is walked once for them all, and not once for each project.
///
/// Scenario: A codebase of six projects is made beside the top. Each project `proj/pN` states three roots: its own `src`, which holds a package `appN` with a `main.py`, and the two shared folders `shared/s0` and `shared/s1`, each of which holds a package `company` whose `__init__.py` binds `__path__`, and under it ten packages `libN`, each with a module `m.py`. Each `main.py` holds `import company.lib0.m`. The whole codebase is linked, and the names that the walk of the names goes below are counted: one for each name that it keeps to read what stands under it.
///
/// Expected behavior:
/// - each `main.py` loads `shared/s0/company/lib0/m.py` for certain;
/// - the walk goes below fewer than 150 names: the 40 names under the shared package, met again under the one folder that each is on every order, are not walked again for each of the six projects, which would be more than 300.
#[test]
fn a_package_that_every_project_lists_is_walked_once_for_them_all() {
    let empty = || says(vec![], vec![]);
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let mut files = Vec::new();
    for shared in 0..2 {
        let company = format!("shared/s{shared}/company");
        files.push((format!("{company}/__init__.py"), extending()));
        for lib in 0..10 {
            let folder = format!("{company}/lib{}", shared * 10 + lib);
            files.push((format!("{folder}/__init__.py"), empty()));
            files.push((format!("{folder}/m.py"), empty()));
        }
    }
    for at in 0..6 {
        let app = format!("proj/p{at}/src/app{at}");
        let main = says(vec![module("company.lib0.m")], vec![]);
        files.push((format!("{app}/__init__.py"), empty()));
        files.push((format!("{app}/main.py"), main));
    }
    let folders: Vec<String> = (0..6).map(|at| format!("proj/p{at}")).collect();
    let sources: Vec<String> = folders
        .iter()
        .map(|folder| format!("{folder}/src"))
        .collect();
    let roots: Vec<[&str; 3]> = sources
        .iter()
        .map(|source| [source.as_str(), "shared/s0", "shared/s1"])
        .collect();
    let mut projects: Vec<(&str, &[&str])> = vec![(".", &["."])];
    let stating = folders.iter().zip(&roots);
    projects.extend(stating.map(|(folder, roots)| (folder.as_str(), roots.as_slice())));
    let found = stated(&projects);
    let mut written = Vec::new();
    for (path, facts) in &files {
        written.push(Written {
            path,
            kind: Kind::Source,
            facts,
        });
    }
    let codebase = Codebase {
        files: written,
        found: &found,
        lazy: LazyMode::Normal,
    };
    counted::walked();

    let snapshot = link(&codebase).unwrap().freeze().unwrap();
    let of_the_shared = counted::walked();

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    for at in 0..6 {
        let edges = loaded(&graph, &format!("proj/p{at}/src/app{at}/main.py"));
        let module = sure("shared/s0/company/lib0/m.py", IMPORT_STATEMENT);
        assert!(edges.contains(&module), "{at}");
    }
    assert!(of_the_shared < 150, "{of_the_shared}");
}

/// A name below the roots that one folder alone holds is asked whether one way alone gives it once, and not once for each project that stands first.
///
/// Scenario: the members are the codebases of 8, 16 and 32 projects that each hold one package of their own, with one module in it, which no other holds. The whole codebase, in which no file imports another, is linked, and the names asked whether one way alone gives them under one folder are counted.
///
/// Expected behavior:
/// - each project's package is asked once, by the first project that stands first, and each package's module once, as its package is walked: two for each project, 16, 32 and 64, where asking each package for each project that stands first gives the square of the projects and their number again.
#[test]
fn a_name_below_the_roots_that_one_folder_alone_holds_is_asked_of_once() {
    let asked = |size: usize| {
        over(&apart(size), |codebase| {
            counted::asked_alone();
            link(codebase).unwrap();
            counted::asked_alone()
        })
    };

    let of_each = [8, 16, 32].map(asked);

    assert_eq!(of_each, [2 * 8, 2 * 16, 2 * 32]);
}

/// A file's edges into the many files of one name are given to the builder as one group, each edge once.
///
/// Scenario: codebases of 8, 16 and 32 projects, each of one root, its own folder, that holds the package `a` and in it the package `a.b`, each `__init__.py` of which binds `__path__`, so that every project's two `__init__.py` files bear `a` and `a.b`; and in `a.b` a module of the project's own that imports the next project's module by name, `import a.b.m…`, and from the package, `from a.b import m…`. Each is linked, and the groups that the builder was given are counted beside the edges of the frozen graph.
///
/// Expected behavior:
/// - the builder is given 2 groups for each project, one for each edge row of its module: the edges into the `__init__.py` files of `a` and of `a.b`, every project's, as one group, and the edge into the next module as another, each on the first statement's line, since the second statement gives the same edges again and a file's edges are given once;
/// - the builder keeps n + 1 sets of files: the one set of every package's `__init__.py` file, which every group into them goes to, once, and each module;
/// - the graph holds 2n² + n edges for n projects, 2n from each module into the packages' files and one into the next module, each once however many statements give it: 136, 528 and 2,080.
#[test]
fn a_file_s_edges_into_the_many_files_of_one_name_are_given_as_one_group_each_edge_once() {
    let mut counted = Vec::new();
    for projects in [8, 16, 32] {
        counted.push(over(&stacked(projects), |codebase| {
            let builder = link(codebase).unwrap();
            let (groups, sets) = (builder.groups(), builder.sets());
            let snapshot = builder.freeze().unwrap();
            let graph: Graph<'_, Head> = Graph::of(&snapshot);
            (groups, sets, graph.edge_count())
        }));
    }

    assert_eq!(
        counted,
        [
            (2 * 8, 8 + 1, 136),
            (2 * 16, 16 + 1, 528),
            (2 * 32, 32 + 1, 2_080)
        ]
    );
}
