// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which orders the fold goes over: the one given, the own project first, and the projects in any order for a name that passes through a namespace package of which several projects give a root that holds an `__init__.py`.

use super::super::super::{Failing, Policy, Recorded};
use super::{answered, fold, gives, held, words};

/// Under given roots the fold is what the one order given answers, whatever another order answers.
///
/// Scenario: Two places each hold a regular package `p`, and the first alone holds `p/x.py`; a file of a fourth root asks `import p.x`. With the first place first, Python loads its package and its module; with the second first, it loads that one's package and finds no `p.x`. The fold is taken with the roots given in each of the two orders.
///
/// Expected behavior:
/// - with the first place first, the edges to its package's file and to its module are certain, nothing is written, and one order is allowed and counts;
/// - with the second place first, the one edge is to that place's package's file, certain, and the statement writes the missing import `p.x`, on every order.
#[test]
fn under_given_roots_the_fold_is_what_the_one_order_given_answers() {
    let recorded = answered(
        "a b",
        "d",
        &[],
        &[
            ("a/p/__init__.py", ""),
            ("a/p/x.py", ""),
            ("b/p/__init__.py", ""),
            ("d/u.py", "import p.x"),
        ],
        &[(
            "d/u.py",
            &[
                ("a>b", "[u] a/p/__init__.py a/p/x.py"),
                ("b>a", "[u] b/p/__init__.py ! ModuleNotFoundError p.x"),
            ],
        )],
    );

    let first = fold(&recorded, "d/u.py", &Policy::Given(words("a b d")));
    let second = fold(&recorded, "d/u.py", &Policy::Given(words("b a d")));

    assert_eq!(
        first,
        Some(held(
            gives("u", "a/p/__init__.py a/p/x.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    assert_eq!(
        second,
        Some(held(
            gives("u", "b/p/__init__.py", "", "", "p.x"),
            Failing::OnEvery,
            1,
            1
        ))
    );
}

/// A regular package that the file's own project and another both hold is the own project's where the own project stands first, and either's where the projects stand in any order.
///
/// Scenario: Two places, each a project, each hold a regular package `p`; a file at the top of the first asks `import p`, and so does a file at the top of a third place, which holds nothing of `p`. Python loads the package of whichever of the two places stands first. The fold of each file is taken with the own project first, and that of the first with the projects in any order.
///
/// Expected behavior:
/// - with its own project first, the first place's file has a certain edge to its own place's package and none to the other's: two orders are allowed, those that have its place first;
/// - with the projects in any order, each package is a possible edge of that file, over six orders;
/// - the third place's file, whose own project holds no `p`, has each as a possible edge with its own project first too.
#[test]
fn a_regular_package_of_two_projects_is_the_own_project_s_where_that_one_stands_first() {
    let of_a: &[(&str, &str)] = &[
        ("a>b>c", "[ua] a/p/__init__.py"),
        ("a>c>b", "[ua] a/p/__init__.py"),
        ("b>a>c", "[ua] b/p/__init__.py"),
        ("b>c>a", "[ua] b/p/__init__.py"),
        ("c>a>b", "[ua] a/p/__init__.py"),
        ("c>b>a", "[ua] b/p/__init__.py"),
    ];
    let of_c: &[(&str, &str)] = &[
        ("c>a>b", "[uc] a/p/__init__.py"),
        ("c>b>a", "[uc] b/p/__init__.py"),
    ];
    let recorded = answered(
        "a b c",
        "",
        &[],
        &[
            ("a/p/__init__.py", ""),
            ("b/p/__init__.py", ""),
            ("a/ua.py", "import p"),
            ("c/uc.py", "import p"),
        ],
        &[("a/ua.py", of_a), ("c/uc.py", of_c)],
    );

    let own_first = fold(&recorded, "a/ua.py", &Policy::OwnFirst);
    let any_order = fold(&recorded, "a/ua.py", &Policy::AnyOrder);
    let of_neither = fold(&recorded, "c/uc.py", &Policy::OwnFirst);

    assert_eq!(
        own_first,
        Some(held(
            gives("ua", "a/p/__init__.py", "", "", ""),
            Failing::OnNone,
            2,
            2
        ))
    );
    let either = "a/p/__init__.py b/p/__init__.py";
    assert_eq!(
        any_order,
        Some(held(gives("ua", "", either, "", ""), Failing::OnNone, 6, 6))
    );
    assert_eq!(
        of_neither,
        Some(held(gives("uc", "", either, "", ""), Failing::OnNone, 2, 2))
    );
}

/// A name that passes through a namespace package of which two projects each give a root that holds an `__init__.py` is read with the projects in any order, though the own project is taken to stand first.
///
/// Scenario: Two places, each a project, each hold a package `p` whose `__init__.py` extends its path; a file at the top of the first asks `import p`. Python runs the `__init__.py` of whichever place stands first. The fold is taken with the own project first.
///
/// Expected behavior:
/// - each `__init__.py` is a possible edge and none is certain, over both orders of the two places.
#[test]
fn a_name_through_a_namespace_package_of_two_init_files_is_read_in_any_order_of_the_projects() {
    let recorded = answered(
        "a b",
        "",
        &[],
        &[
            ("a/p/__init__.py", "path plain"),
            ("b/p/__init__.py", "path plain"),
            ("a/u.py", "import p"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] a/p/__init__.py"),
                ("b>a", "[u] b/p/__init__.py"),
            ],
        )],
    );

    let folded = fold(&recorded, "a/u.py", &Policy::OwnFirst);

    let each = "a/p/__init__.py b/p/__init__.py";
    assert_eq!(
        folded,
        Some(held(gives("u", "", each, "", ""), Failing::OnNone, 2, 2))
    );
}

/// A namespace package of which one portion alone holds an `__init__.py`, and one that stands inside a regular package, leave the own project first.
///
/// Scenario: Two trees of two places, each a project, with a file at the top of the first place. In the one, the first place holds a package `p` whose `__init__.py` extends its path, and the second a folder `p` with a module and no `__init__.py`; the file asks `import p`, and Python runs the one `__init__.py` on either order. In the other, each place holds a regular package `r` and, inside it, a package `p` whose `__init__.py` extends its path; the file asks `import r.p`, and Python loads the two files of whichever place stands first. The fold of each is taken with the own project first.
///
/// Expected behavior:
/// - of the first tree, the one `__init__.py` is a certain edge, and one order is allowed, the one that has the own project first;
/// - of the second, the own place's two files are certain edges and the other place's get none, over that one order.
#[test]
fn one_init_file_alone_and_a_regular_package_above_leave_the_own_project_first() {
    let one_init = answered(
        "a b",
        "",
        &[],
        &[
            ("a/p/__init__.py", "path plain"),
            ("b/p/x.py", ""),
            ("a/u.py", "import p"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] a/p/__init__.py"),
                ("b>a", "[u] a/p/__init__.py"),
            ],
        )],
    );
    let inside = answered(
        "a b",
        "",
        &[],
        &[
            ("a/r/__init__.py", ""),
            ("a/r/p/__init__.py", "path plain"),
            ("b/r/__init__.py", ""),
            ("b/r/p/__init__.py", "path plain"),
            ("a/u.py", "import r.p"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] a/r/__init__.py a/r/p/__init__.py"),
                ("b>a", "[u] b/r/__init__.py b/r/p/__init__.py"),
            ],
        )],
    );

    let alone = fold(&one_init, "a/u.py", &Policy::OwnFirst);
    let above = fold(&inside, "a/u.py", &Policy::OwnFirst);

    assert_eq!(
        alone,
        Some(held(
            gives("u", "a/p/__init__.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    let own = "a/r/__init__.py a/r/p/__init__.py";
    assert_eq!(
        above,
        Some(held(gives("u", own, "", "", ""), Failing::OnNone, 1, 1))
    );
}

/// The files of the tree of two roots of one project that each hold an
/// `__init__.py` of one namespace package, beside a second project: the
/// later root's portion and the second project's folder each hold `y`.
const OF_ONE_PROJECT: [(&str, &str); 5] = [
    ("one/src/ns/__init__.py", "path plain"),
    ("one/lib/ns/__init__.py", "path plain"),
    ("one/lib/ns/y.py", ""),
    ("two/ns/y.py", ""),
    ("two/u.py", "import ns.y"),
];

/// Returns the tree of [`OF_ONE_PROJECT`] with a file at the top of
/// `one/src` that asks the same, and what Python answered each of the two
/// files on each of the six orders of the three roots.
pub(in crate::recorded::tests) fn of_one_project() -> Recorded {
    let of_two: &[(&str, &str)] = &[
        (
            "one/src>one/lib>two",
            "[u] one/src/ns/__init__.py one/lib/ns/y.py",
        ),
        (
            "one/src>two>one/lib",
            "[u] one/src/ns/__init__.py two/ns/y.py",
        ),
        (
            "one/lib>one/src>two",
            "[u] one/lib/ns/__init__.py one/lib/ns/y.py",
        ),
        (
            "one/lib>two>one/src",
            "[u] one/lib/ns/__init__.py one/lib/ns/y.py",
        ),
        (
            "two>one/src>one/lib",
            "[u] one/src/ns/__init__.py two/ns/y.py",
        ),
        (
            "two>one/lib>one/src",
            "[u] one/lib/ns/__init__.py one/lib/ns/y.py",
        ),
    ];
    let of_one: &[(&str, &str)] = &[
        (
            "one/src>one/lib>two",
            "[v] one/src/ns/__init__.py one/lib/ns/y.py",
        ),
        (
            "one/src>two>one/lib",
            "[v] one/src/ns/__init__.py two/ns/y.py",
        ),
        (
            "one/lib>one/src>two",
            "[v] one/lib/ns/__init__.py one/lib/ns/y.py",
        ),
        (
            "one/lib>two>one/src",
            "[v] one/lib/ns/__init__.py one/lib/ns/y.py",
        ),
        (
            "two>one/src>one/lib",
            "[v] one/src/ns/__init__.py two/ns/y.py",
        ),
        (
            "two>one/lib>one/src",
            "[v] one/lib/ns/__init__.py one/lib/ns/y.py",
        ),
    ];
    let files = [
        OF_ONE_PROJECT.as_slice(),
        &[("one/src/v.py", "import ns.y")],
    ]
    .concat();
    answered(
        "one/src one/lib two",
        "",
        &[("one", "one/src one/lib"), ("two", "two")],
        &files,
        &[("two/u.py", of_two), ("one/src/v.py", of_one)],
    )
}

/// Two `__init__.py` of one namespace package under two roots of one project leave the own project first, for a file of another project and for a file of that one.
///
/// Scenario: One project gives two roots, `one/src` and then `one/lib`, and each holds a package `ns` whose `__init__.py` extends its path, the later root's with a module `y`; a second project holds a folder `ns` with a module `y` and no `__init__.py`. A file at the top of the second project asks `import ns.y`, and so does a file at the top of `one/src`. On each of the six orders of the three roots, Python runs the `__init__.py` of whichever of the two roots stands first, and loads the `y` of that file's own portion, or else of the first root that holds one. The fold of each file is taken with its own project first.
///
/// Expected behavior:
/// - the second project's file is read on the one order that has its project first and then the first project's roots in their order: the earlier root's `__init__.py` and its own project's `y` are certain edges, and it has no other;
/// - the first project's file is read on the one order that has its project's roots first, in their order: the earlier root's `__init__.py` and the later root's `y` are certain edges, and it has no other.
#[test]
fn two_init_files_under_two_roots_of_one_project_leave_the_own_project_first() {
    let recorded = of_one_project();

    let of_another = fold(&recorded, "two/u.py", &Policy::OwnFirst);
    let of_its_own = fold(&recorded, "one/src/v.py", &Policy::OwnFirst);

    let another = gives("u", "one/src/ns/__init__.py two/ns/y.py", "", "", "");
    assert_eq!(of_another, Some(held(another, Failing::OnNone, 1, 1)));
    let its_own = gives("v", "one/lib/ns/y.py one/src/ns/__init__.py", "", "", "");
    assert_eq!(of_its_own, Some(held(its_own, Failing::OnNone, 1, 1)));
}

/// An `__init__.py` of a third project, beside those under two roots of one project, puts the projects in any order.
///
/// Scenario: The tree of two roots of one project that each hold an `__init__.py` of `ns`, beside a second project whose file asks `import ns.y`, gains a third project, whose root holds a package `ns` with an `__init__.py` that extends its path too. The answers are Python's on the six orders in which each project gives its roots together, the first project's in its own order. The fold is taken with the own project first.
///
/// Expected behavior:
/// - six orders are allowed and count, the three projects in any order, since two projects each give a root that holds an `__init__.py` of `ns`;
/// - the `__init__.py` of the first project's earlier root and the third project's are possible edges, and so is each `y`; no edge is certain, and the later root's `__init__.py` gets none.
#[test]
fn an_init_file_of_a_third_project_puts_the_projects_in_any_order() {
    let files = [
        OF_ONE_PROJECT.as_slice(),
        &[("three/ns/__init__.py", "path plain")],
    ]
    .concat();
    let recorded = answered(
        "one/src one/lib two three",
        "",
        &[
            ("one", "one/src one/lib"),
            ("two", "two"),
            ("three", "three"),
        ],
        &files,
        &[(
            "two/u.py",
            &[
                (
                    "one/src>one/lib>two>three",
                    "[u] one/src/ns/__init__.py one/lib/ns/y.py",
                ),
                (
                    "one/src>one/lib>three>two",
                    "[u] one/src/ns/__init__.py one/lib/ns/y.py",
                ),
                (
                    "two>one/src>one/lib>three",
                    "[u] one/src/ns/__init__.py two/ns/y.py",
                ),
                (
                    "two>three>one/src>one/lib",
                    "[u] three/ns/__init__.py two/ns/y.py",
                ),
                (
                    "three>one/src>one/lib>two",
                    "[u] three/ns/__init__.py one/lib/ns/y.py",
                ),
                (
                    "three>two>one/src>one/lib",
                    "[u] three/ns/__init__.py two/ns/y.py",
                ),
            ],
        )],
    );

    let folded = fold(&recorded, "two/u.py", &Policy::OwnFirst);

    let each = "one/lib/ns/y.py one/src/ns/__init__.py three/ns/__init__.py two/ns/y.py";
    assert_eq!(
        folded,
        Some(held(gives("u", "", each, "", ""), Failing::OnNone, 6, 6))
    );
}

/// Two `__init__.py` under two roots of one project, one of them a root that a second project gives too, put the projects in any order.
///
/// Scenario: The top's project gives the roots `src` and then `inner/lib`, and a project inside it gives `inner/lib` alone; each root holds a package `ns` whose `__init__.py` extends its path, and a file at the top of `src` asks `import ns`. Python runs the `__init__.py` of whichever root stands first. A second tree is the same without the `__init__.py` of `src`: Python runs the one of `inner/lib` on either order. The fold of each is taken with the own project first.
///
/// Expected behavior:
/// - of the first tree, two orders are allowed and count, the top's project first and the inner project first, since two projects give a root that holds one of the two `__init__.py`;
/// - each `__init__.py` is a possible edge there, and none is certain;
/// - of the second tree, one order is allowed, the top's project first, and the one `__init__.py` is a certain edge: no other root holds one, though two projects give its root.
#[test]
fn two_init_files_of_which_a_second_project_gives_one_s_root_put_the_projects_in_any_order() {
    let recorded = answered(
        "src inner/lib",
        "",
        &[(".", "src inner/lib"), ("inner", "inner/lib")],
        &[
            ("src/ns/__init__.py", "path plain"),
            ("inner/lib/ns/__init__.py", "path plain"),
            ("src/u.py", "import ns"),
        ],
        &[(
            "src/u.py",
            &[
                ("src>inner/lib", "[u] src/ns/__init__.py"),
                ("inner/lib>src", "[u] inner/lib/ns/__init__.py"),
            ],
        )],
    );

    let one_init = answered(
        "src inner/lib",
        "",
        &[(".", "src inner/lib"), ("inner", "inner/lib")],
        &[
            ("inner/lib/ns/__init__.py", "path plain"),
            ("src/u.py", "import ns"),
        ],
        &[(
            "src/u.py",
            &[
                ("src>inner/lib", "[u] inner/lib/ns/__init__.py"),
                ("inner/lib>src", "[u] inner/lib/ns/__init__.py"),
            ],
        )],
    );

    let folded = fold(&recorded, "src/u.py", &Policy::OwnFirst);
    let alone = fold(&one_init, "src/u.py", &Policy::OwnFirst);

    let each = "inner/lib/ns/__init__.py src/ns/__init__.py";
    assert_eq!(
        folded,
        Some(held(gives("u", "", each, "", ""), Failing::OnNone, 2, 2))
    );
    let one = gives("u", "inner/lib/ns/__init__.py", "", "", "");
    assert_eq!(alone, Some(held(one, Failing::OnNone, 1, 1)));
}

/// The projects that give the roots count, and not those whose files the `__init__.py` are: two `__init__.py` of one project, under two roots of which a second project gives one too, put the projects in any order.
///
/// Scenario: The top's project gives the roots `src` and then `lib`, and a project `tools` gives its own folder and then `lib` too. Each of `src` and `lib` holds a package `ns` whose `__init__.py` extends its path, with a module `m`; both `__init__.py` are files of the top's project. A file at the top of `src` asks `import ns.m`, and so does a file of `tools`. On the two orders in which each project gives its roots together, Python runs the `__init__.py` of whichever of `src` and `lib` stands first, and loads the `m` beside it. The fold of each file is taken with its own project first.
///
/// Expected behavior:
/// - the top's file is read on both orders, the top's project first and `tools` first: each `__init__.py` and each `m` is a possible edge, and none is certain;
/// - the file of `tools` is read on both orders too, and gives the same.
#[test]
fn the_projects_that_give_the_roots_count_and_not_those_whose_files_the_init_files_are() {
    let of_the_top: &[(&str, &str)] = &[
        ("src>lib>tools", "[u] src/ns/__init__.py src/ns/m.py"),
        ("tools>lib>src", "[u] lib/ns/__init__.py lib/ns/m.py"),
    ];
    let of_tools: &[(&str, &str)] = &[
        ("src>lib>tools", "[t] src/ns/__init__.py src/ns/m.py"),
        ("tools>lib>src", "[t] lib/ns/__init__.py lib/ns/m.py"),
    ];
    let recorded = answered(
        "src lib tools",
        "",
        &[(".", "src lib"), ("tools", "tools lib")],
        &[
            ("src/ns/__init__.py", "path plain"),
            ("src/ns/m.py", ""),
            ("lib/ns/__init__.py", "path plain"),
            ("lib/ns/m.py", ""),
            ("src/u.py", "import ns.m"),
            ("tools/t.py", "import ns.m"),
        ],
        &[("src/u.py", of_the_top), ("tools/t.py", of_tools)],
    );

    let top = fold(&recorded, "src/u.py", &Policy::OwnFirst);
    let tools = fold(&recorded, "tools/t.py", &Policy::OwnFirst);

    let each = "lib/ns/__init__.py lib/ns/m.py src/ns/__init__.py src/ns/m.py";
    let possible = |module| held(gives(module, "", each, "", ""), Failing::OnNone, 2, 2);
    assert_eq!(top, Some(possible("u")));
    assert_eq!(tools, Some(possible("t")));
}
