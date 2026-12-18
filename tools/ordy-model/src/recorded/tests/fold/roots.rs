// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's own order of roots, a root that two projects give, and where there is no fold.

use super::super::super::{Failing, Policy};
use super::{answered, fold, gives, held};

/// Of two `__init__.py` of one namespace package under two roots of one project, the earlier root's is certain, wherever another project stands.
///
/// Scenario: One project gives two roots, `one/src` and then `one/lib`, and each holds a package `ns` whose `__init__.py` extends its path, the earlier root's with a module `x`; a file of a second project, whose root stands last on every recorded order, asks `import ns.x`. With `one/src` first Python runs that root's `__init__.py`, and with `one/lib` first the other's; either way it loads the one `x`. The fold is taken with the own project first, which the two `__init__.py`, both under roots that the one project alone gives, leave first, and with the projects in any order.
///
/// Expected behavior:
/// - with the own project first, one order is allowed and counts, the second project before the first, answered by the recorded order that has `one/src` before `one/lib`;
/// - with the projects in any order, two are, the second project before the first and after it, each answered by that recorded order;
/// - under either, the edges to the earlier root's `__init__.py` and to `x` are certain, and the later root's `__init__.py` gets no edge.
#[test]
fn of_two_init_files_under_two_roots_of_one_project_the_earlier_root_s_is_certain() {
    let recorded = answered(
        "one/src one/lib",
        "two",
        &[("one", "one/src one/lib"), ("two", "two")],
        &[
            ("one/src/ns/__init__.py", "path plain"),
            ("one/src/ns/x.py", ""),
            ("one/lib/ns/__init__.py", "path plain"),
            ("two/u.py", "import ns.x"),
        ],
        &[(
            "two/u.py",
            &[
                (
                    "one/src>one/lib",
                    "[u] one/src/ns/__init__.py one/src/ns/x.py",
                ),
                (
                    "one/lib>one/src",
                    "[u] one/lib/ns/__init__.py one/src/ns/x.py",
                ),
            ],
        )],
    );

    let own_first = fold(&recorded, "two/u.py", &Policy::OwnFirst);
    let any_order = fold(&recorded, "two/u.py", &Policy::AnyOrder);

    let earlier = || gives("u", "one/src/ns/__init__.py one/src/ns/x.py", "", "", "");
    assert_eq!(own_first, Some(held(earlier(), Failing::OnNone, 1, 1)));
    assert_eq!(any_order, Some(held(earlier(), Failing::OnNone, 2, 2)));
}

/// A root that two projects give stands once in an order, where the first of the two projects puts it.
///
/// Scenario: The top's project gives the roots `lib` and then `inner/src`, and a project inside it gives `inner/src` alone; each root holds a module `p` and, at its top, a file that asks `import p`. Python loads the module of whichever root stands first. The fold of each file is taken with its own project first, and that of the top's with the projects in any order.
///
/// Expected behavior:
/// - with its own project first, the top's file has a certain edge to the module of `lib`, the first root that its project gives, over one order;
/// - the inner project's file, whose project gives `inner/src` first, has a certain edge to that root's module;
/// - with the projects in any order, each module is a possible edge of the top's file, over two orders.
#[test]
fn a_root_that_two_projects_give_stands_once_where_the_first_of_them_puts_it() {
    let recorded = answered(
        "lib inner/src",
        "",
        &[(".", "lib inner/src"), ("inner", "inner/src")],
        &[
            ("lib/p.py", ""),
            ("lib/u1.py", "import p"),
            ("inner/src/p.py", ""),
            ("inner/src/u2.py", "import p"),
        ],
        &[
            (
                "lib/u1.py",
                &[
                    ("lib>inner/src", "[u1] lib/p.py"),
                    ("inner/src>lib", "[u1] inner/src/p.py"),
                ],
            ),
            (
                "inner/src/u2.py",
                &[
                    ("lib>inner/src", "[u2] lib/p.py"),
                    ("inner/src>lib", "[u2] inner/src/p.py"),
                ],
            ),
        ],
    );

    let of_the_top = fold(&recorded, "lib/u1.py", &Policy::OwnFirst);
    let of_the_inner = fold(&recorded, "inner/src/u2.py", &Policy::OwnFirst);
    let in_any_order = fold(&recorded, "lib/u1.py", &Policy::AnyOrder);

    assert_eq!(
        of_the_top,
        Some(held(
            gives("u1", "lib/p.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    assert_eq!(
        of_the_inner,
        Some(held(
            gives("u2", "inner/src/p.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    let each = gives("u1", "", "inner/src/p.py lib/p.py", "", "");
    assert_eq!(in_any_order, Some(held(each, Failing::OnNone, 2, 2)));
}

/// The fold gives nothing for a file that is not asked, and nothing where an allowed order has no recorded answer.
///
/// Scenario: Two places, each a project, each hold a module `p`; a file at the top of the first asks `import p`, and its answer is recorded on the order that has its own place first alone. The fold is asked for that file with its own project first and with the projects in any order, and for a file that is not asked.
///
/// Expected behavior:
/// - with the own project first, the fold is the one recorded answer's;
/// - with the projects in any order, there is no fold, since the other order has no answer;
/// - for the file that is not asked, there is no fold.
#[test]
fn the_fold_gives_nothing_for_a_file_not_asked_and_for_an_order_with_no_answer() {
    let recorded = answered(
        "a b",
        "",
        &[],
        &[("a/p.py", ""), ("b/p.py", ""), ("a/u.py", "import p")],
        &[("a/u.py", &[("a>b", "[u] a/p.py")])],
    );

    let own_first = fold(&recorded, "a/u.py", &Policy::OwnFirst);
    let any_order = fold(&recorded, "a/u.py", &Policy::AnyOrder);
    let not_asked = fold(&recorded, "b/p.py", &Policy::OwnFirst);

    assert_eq!(
        own_first,
        Some(held(
            gives("u", "a/p.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    assert_eq!(any_order, None);
    assert_eq!(not_asked, None);
}
