// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the engine's own words: the order that a cycle, the cycles of a profile, each list of what was not read and each list of what was left out hold, with the order of the list by project and the packages of the standard library counted over every package.

use ports::Revision;

use super::{
    Cycle, Dropped, Files, Imports, LeftOut, NotThrough, Passed, Profile, Project, Root, Roots,
    Source, Unread, Why,
};

/// Returns the paths of `names` as owned texts, in the order given.
fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns each package of `imports` as its name, how many statements name it and whether it is of the standard library, in the order held.
fn packages(imports: &Imports) -> Vec<(&str, u64, bool)> {
    imports
        .packages()
        .iter()
        .map(|package| {
            (
                package.name.as_str(),
                package.statements,
                package.standard_library,
            )
        })
        .collect()
}

/// Returns the cycle of the files at `names`, which a test gives two or more of.
fn cycle(names: &[&str]) -> Cycle {
    Cycle::of(paths(names)).unwrap()
}

/// A cycle holds its files each once, in the order of their paths, whatever order they are given in.
///
/// Scenario: a cycle is made of three paths given out of order, one of them twice, among them one that opens with a capital and one with a letter past ASCII.
///
/// Expected behavior:
/// - its files are `Z.py`, `a/b.py` and `é.py`, in that order, which is the order of the paths by code point;
/// - its size is 3, the path given twice counted once.
#[test]
fn a_cycle_holds_its_files_each_once_in_the_order_of_their_paths() {
    let cycle = cycle(&["é.py", "a/b.py", "Z.py", "a/b.py"]);

    assert_eq!(cycle.files(), ["Z.py", "a/b.py", "é.py"]);
    assert_eq!(cycle.size(), 3);
}

/// Fewer than two files make no cycle.
///
/// Scenario: a cycle is asked of no path, of one path, and of one path given twice.
///
/// Expected behavior:
/// - none of the three is a cycle;
/// - two different paths are one, of size 2.
#[test]
fn fewer_than_two_files_make_no_cycle() {
    assert_eq!(Cycle::of(paths(&[])), None);
    assert_eq!(Cycle::of(paths(&["a.py"])), None);
    assert_eq!(Cycle::of(paths(&["a.py", "a.py"])), None);
    assert_eq!(
        Cycle::of(paths(&["a.py", "b.py"])).map(|two| two.size()),
        Some(2)
    );
}

/// A profile holds its cycles the largest first, and cycles of one size in the order of their files' paths.
///
/// Scenario: a profile is made of four cycles given out of order: one of two files that opens `m.py`, one of three, one of two that opens `b.py`, and the one of three again.
///
/// Expected behavior:
/// - its cycles are the one of three files, then the one that opens `b.py`, then the one that opens `m.py`;
/// - the cycle given twice is held once.
#[test]
fn a_profile_holds_its_cycles_the_largest_first_and_then_by_their_files_paths() {
    let cycles = vec![
        cycle(&["m.py", "n.py"]),
        cycle(&["x.py", "y.py", "z.py"]),
        cycle(&["b.py", "q.py"]),
        cycle(&["z.py", "y.py", "x.py"]),
    ];

    let profile = Profile::working([0; 32], Files::default(), cycles, Unread::default());

    assert_eq!(
        profile.cycles(),
        [
            cycle(&["x.py", "y.py", "z.py"]),
            cycle(&["b.py", "q.py"]),
            cycle(&["m.py", "n.py"]),
        ]
    );
    assert_eq!(profile.cycles().len(), 3);
}

/// What was not read holds each list by path, each path once, and the profile holds its counts and its revision as given.
///
/// Scenario: a profile of the revision `r1`, of 5 source files and 2 test files, is made with two files that are not admitted, given out of order and one twice, and two files past a cap, given out of order and one twice, as a file that met two caps is given.
///
/// Expected behavior:
/// - the files not admitted are `a.py` and `b.py`, in that order, and the files past a cap `deep.py` and `nest.py`, in that order, each once;
/// - the files are 5 source and 2 test;
/// - the revision is the fixed one, `r1`.
#[test]
fn what_was_not_read_holds_each_list_by_path_and_each_path_once() {
    let unread = Unread::new(
        paths(&["b.py", "a.py", "b.py"]),
        paths(&["nest.py", "deep.py", "nest.py"]),
    );

    let profile = Profile::fixed(
        "r1",
        [0; 32],
        Files {
            source: 5,
            test: 2,
            through_links: 0,
        },
        Vec::new(),
        unread,
    );

    assert_eq!(profile.unread().not_admitted(), ["a.py", "b.py"]);
    assert_eq!(profile.unread().capped(), ["deep.py", "nest.py"]);
    assert_eq!(
        profile.files(),
        Files {
            source: 5,
            test: 2,
            through_links: 0
        }
    );
    assert_eq!(profile.revision(), &Revision::Fixed("r1".to_owned()));
}

/// What was left out holds each list by written path, each path once, and is none unless it is given.
///
/// Scenario: what was not read is made with nothing left out; then with the links `venv`, as leading outside, and `build`, as leading to nothing, `venv` given twice, the nested tree `vendor/lib`, and the files whose paths are written `z\xff.py` and `a\xfe.py`; and it is then said to be cut at the bound.
///
/// Expected behavior:
/// - what was not read with nothing given leaves out nothing, and is not cut at the bound;
/// - the links are `build`, as leading to nothing, and `venv`, as leading outside, in that order, each once;
/// - what is said to be cut at the bound says so;
/// - the nested trees are `vendor/lib`;
/// - the files whose path is no text are `a\xfe.py` and `z\xff.py`, in that order.
#[test]
fn what_was_left_out_holds_each_list_by_written_path_and_each_path_once() {
    let none = Unread::new(Vec::new(), Vec::new());
    let left_out = LeftOut::new(
        [
            ("venv".to_owned(), NotThrough::Outside),
            ("build".to_owned(), NotThrough::Nothing),
            ("venv".to_owned(), NotThrough::Outside),
        ],
        paths(&["vendor/lib"]),
        paths(&["z\\xff.py", "a\\xfe.py"]),
    );

    let unread = none.clone().with_left_out(left_out);

    assert_eq!(none.left_out(), &LeftOut::default());
    assert!(!none.cut_at_bound());
    assert_eq!(
        unread.left_out().links(),
        [
            ("build".to_owned(), NotThrough::Nothing),
            ("venv".to_owned(), NotThrough::Outside)
        ]
    );
    assert!(unread.clone().cut_at_the_bound().cut_at_bound());
    assert_eq!(unread.left_out().nested(), ["vendor/lib"]);
    assert_eq!(unread.left_out().not_text(), ["a\\xfe.py", "z\\xff.py"]);
}

/// The projects passed over are held each once and in the order of their files' paths, the roots dropped in the order of their files' paths and of one file as given, the roots in the order given, and the external packages the most named first.
///
/// Scenario: roots are made with `src`, stated by `pyproject.toml`, and the top, inferred; with the projects passed over by `pyproject.toml`, for a form that is not read, `lib/pyproject.toml`, for an invalid file, and `lib/pyproject.toml` again, in that order; and with the roots dropped `x`, of `pyproject.toml`, `a/y`, of `a/pyproject.toml`, and `b`, of `pyproject.toml`, in that order. Imports are made with 7 statements into the packages `yaml` by 2, `attr` by 2 and `requests` by 5, and 3 statements writing 4 missing imports.
///
/// Expected behavior:
/// - the roots are `src` and then the top, as given;
/// - the projects passed over are `lib/pyproject.toml` and then `pyproject.toml`, each once;
/// - the roots dropped are `a/y`, and then `x` and `b`, of `pyproject.toml`, in the order given;
/// - the packages are `requests`, then `attr` and `yaml`, in the order of their names, each with its count, and none of the standard library;
/// - the counts of statements and of names are as given.
#[test]
fn the_roots_and_the_imports_hold_their_own_order() {
    let root = |folder: &str, source: Source| Root {
        folder: folder.to_owned(),
        source,
    };
    let passed = |file: &str, why: Why| Passed {
        file: file.to_owned(),
        why,
    };
    let dropped = |folder: &str, file: &str| Dropped {
        folder: folder.to_owned(),
        file: file.to_owned(),
        judged: None,
    };
    let used = vec![
        root("src", Source::Stated("pyproject.toml".to_owned())),
        root(".", Source::Inferred),
    ];

    let roots = Roots::new(
        used.clone(),
        [
            passed("pyproject.toml", Why::Form("its backend".to_owned())),
            passed("lib/pyproject.toml", Why::Invalid("no TOML".to_owned())),
            passed("lib/pyproject.toml", Why::Invalid("no TOML".to_owned())),
        ],
    )
    .with_dropped([
        dropped("x", "pyproject.toml"),
        dropped("a/y", "a/pyproject.toml"),
        dropped("b", "pyproject.toml"),
    ]);
    let named = |name: &str, count: u64| (name.to_owned(), count);
    let imports = Imports::new(
        7,
        [named("yaml", 2), named("attr", 2), named("requests", 5)],
        3,
        4,
    );

    assert_eq!(roots.used(), used);
    assert_eq!(
        roots.passed(),
        [
            passed("lib/pyproject.toml", Why::Invalid("no TOML".to_owned())),
            passed("pyproject.toml", Why::Form("its backend".to_owned())),
        ]
    );
    assert_eq!(
        roots.dropped(),
        [
            dropped("a/y", "a/pyproject.toml"),
            dropped("x", "pyproject.toml"),
            dropped("b", "pyproject.toml"),
        ]
    );
    assert_eq!(
        packages(&imports),
        [
            ("requests", 5, false),
            ("attr", 2, false),
            ("yaml", 2, false)
        ]
    );
    assert_eq!(
        (
            imports.external(),
            imports.missing_statements(),
            imports.missing_names()
        ),
        (7, 3, 4)
    );
}

/// Each external package is marked where its import root is of the standard library, and the mark changes no count and no order.
///
/// Scenario: imports are made with 18 statements into six packages, given in this order: `os` by 2, `attr` by 2, `requests` by 5, `typing` by 7, `distutils` by 1 and `OS` by 1. Of the six names, `CPython`'s lists hold `os` and `typing`, for Python 3.11 to Python 3.15, and `distutils`, for Python 3.11 alone.
///
/// Expected behavior:
/// - the packages stand the most named first, and those named by as many in the order of their names: `typing`, `requests`, `attr`, `os`, `OS`, `distutils`, each with the count given;
/// - `typing`, `os` and `distutils` are of the standard library, and `requests`, `attr` and `OS` are not;
/// - 18 statements name an external package, as given.
#[test]
fn each_package_is_marked_where_its_import_root_is_of_the_standard_library_and_keeps_its_place() {
    let named = |name: &str, count: u64| (name.to_owned(), count);

    let imports = Imports::new(
        18,
        [
            named("os", 2),
            named("attr", 2),
            named("requests", 5),
            named("typing", 7),
            named("distutils", 1),
            named("OS", 1),
        ],
        0,
        0,
    );

    assert_eq!(
        packages(&imports),
        [
            ("typing", 7, true),
            ("requests", 5, false),
            ("attr", 2, false),
            ("os", 2, true),
            ("OS", 1, false),
            ("distutils", 1, true),
        ]
    );
    assert_eq!(imports.external(), 18);
}

/// The packages of the standard library are counted over every package, whichever a list would name, and the statements that name one are those given.
///
/// Scenario: imports are made of 203 statements into 103 packages, `p000` to `p099` by 2 statements each and `json`, `os` and `sys` by 1 each, so that the three of the standard library stand last; then they are given 3 as the statements that name a package of the standard library.
///
/// Expected behavior:
/// - before any is given, three packages are of the standard library, and no statement is counted as naming one;
/// - once given, 3 statements name one, and the packages and their order are as they were.
#[test]
fn the_packages_of_the_standard_library_are_counted_past_the_hundredth() {
    let others = (0..100).map(|at| (format!("p{at:03}"), 2));
    let library = ["json", "os", "sys"].map(|name| (name.to_owned(), 1));

    let made = Imports::new(203, others.chain(library), 0, 0);
    let given = made.clone().with_standard_library(3);

    assert_eq!(
        (
            made.standard_library_packages(),
            made.standard_library_statements()
        ),
        (3, 0)
    );
    assert_eq!(
        (
            given.standard_library_packages(),
            given.standard_library_statements()
        ),
        (3, 3)
    );
    assert_eq!(packages(&given), packages(&made));
    assert_eq!(
        packages(&given)[100..],
        [("json", 1, true), ("os", 1, true), ("sys", 1, true)]
    );
}

/// The list by project holds the top first and then the projects in the order of their folders, whatever order they are given in.
///
/// Scenario: roots are given their projects out of order: those of `a/b/pyproject.toml`, `a-x/pyproject.toml`, `a/pyproject.toml` and the top's `pyproject.toml`, each with one inferred root; and, for a second value, the same less the top's, with a project that has no file.
///
/// Expected behavior:
/// - the first holds the top's project, then `a`'s, `a-x`'s and `a/b`'s: a folder before the folders under it, and not the order of the files' paths;
/// - the second holds the project with no file first.
#[test]
fn the_projects_hold_the_codebase_s_order_whatever_order_they_are_given_in() {
    let of = |file: Option<&str>| Project {
        file: file.map(str::to_owned),
        used: vec![Root {
            folder: ".".to_owned(),
            source: Source::Inferred,
        }],
        dropped: Vec::new(),
        why: None,
    };
    let nested = [
        "a/b/pyproject.toml",
        "a-x/pyproject.toml",
        "a/pyproject.toml",
    ];
    let listed = |roots: &Roots| -> Vec<Option<String>> {
        roots
            .by_project()
            .iter()
            .map(|project| project.file.clone())
            .collect()
    };

    let with_top = Roots::new(Vec::new(), Vec::new()).with_by_project(
        nested
            .iter()
            .copied()
            .chain(["pyproject.toml"])
            .map(|file| of(Some(file))),
    );
    let without = Roots::new(Vec::new(), Vec::new())
        .with_by_project(nested.iter().map(|file| of(Some(file))).chain([of(None)]));

    let some = |file: &str| Some(file.to_owned());
    assert_eq!(
        listed(&with_top),
        [
            some("pyproject.toml"),
            some("a/pyproject.toml"),
            some("a-x/pyproject.toml"),
            some("a/b/pyproject.toml"),
        ]
    );
    assert_eq!(
        listed(&without),
        [
            None,
            some("a/pyproject.toml"),
            some("a-x/pyproject.toml"),
            some("a/b/pyproject.toml"),
        ]
    );
}

/// A `pyproject.toml` at a path through a link stands in the list by project by its own folder, and after the top where the top is its folder, whatever order the list is given in.
///
/// Scenario: roots are made with a list by project given out of its order: the entry of `vendor/pyproject.toml`, at a path through a link; the project of `lib/pyproject.toml`; the entry of `pyproject.toml`, at the path of a link at the top; and the top that holds no file.
///
/// Expected behavior:
/// - the list holds the top first, with no file, then `pyproject.toml`, then `lib/pyproject.toml`, then `vendor/pyproject.toml`.
#[test]
fn a_pyproject_toml_at_a_path_through_a_link_stands_by_its_folder_and_after_the_top() {
    let entry = |file: Option<&str>, linked: bool| Project {
        file: file.map(str::to_owned),
        used: Vec::new(),
        dropped: Vec::new(),
        why: linked.then(|| Why::Link("conf/pyproject.toml".to_owned())),
    };
    let given = [
        entry(Some("vendor/pyproject.toml"), true),
        entry(Some("lib/pyproject.toml"), false),
        entry(Some("pyproject.toml"), true),
        entry(None, false),
    ];

    let roots = Roots::new(Vec::new(), Vec::new()).with_by_project(given);

    let files: Vec<Option<&str>> = roots
        .by_project()
        .iter()
        .map(|project| project.file.as_deref())
        .collect();
    assert_eq!(
        files,
        [
            None,
            Some("pyproject.toml"),
            Some("lib/pyproject.toml"),
            Some("vendor/pyproject.toml")
        ]
    );
}
