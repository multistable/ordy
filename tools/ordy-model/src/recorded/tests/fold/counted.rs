// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which of the allowed orders count, by the name under which the file ran, and what is folded of a statement that fails on every order or on some.

use super::super::super::{Failing, Policy, Recorded};
use super::{NO_PACKAGE, answered, fold, gives, held};

/// Only the orders on which Python runs the file under its module name count.
///
/// Scenario: One place holds a regular package `p` with a module `x`; another holds a package `p` whose `__init__.py` extends its path, with a module `x` and a file `r.py` that asks `from . import x`. With the second place first, Python runs that file as `p.r` and loads its own place's `__init__.py` and `x`; with the first place first, `p` is the regular package, the file is no module of it, and run by its path its statement raises for want of a package. The fold is taken with the own project first: the name passes through a namespace package of two `__init__.py`, so both orders are allowed.
///
/// Expected behavior:
/// - the file's module name is `p.r`, two orders are allowed and one counts;
/// - its edges to its own place's `__init__.py` and `x` are certain, and it writes nothing, since the order on which it is no module is not counted.
#[test]
fn only_the_orders_on_which_the_file_runs_under_its_module_name_count() {
    let failed = format!("[-] {NO_PACKAGE}");
    let recorded = answered(
        "b c",
        "",
        &[],
        &[
            ("b/p/__init__.py", ""),
            ("b/p/x.py", ""),
            ("c/p/__init__.py", "path plain"),
            ("c/p/x.py", ""),
            ("c/p/r.py", "from . import x"),
        ],
        &[(
            "c/p/r.py",
            &[
                ("b>c", failed.as_str()),
                ("c>b", "[p.r] c/p/__init__.py c/p/x.py"),
            ],
        )],
    );

    let folded = fold(&recorded, "c/p/r.py", &Policy::OwnFirst);

    let own = "c/p/__init__.py c/p/x.py";
    assert_eq!(
        folded,
        Some(held(gives("p.r", own, "", "", ""), Failing::OnNone, 2, 1))
    );
}

/// A project gives its roots in its own order, and a file that no allowed order names is read on every allowed order as a file with no package.
///
/// Scenario: One project gives two roots, `one/src` and then `one/lib`, and each holds a regular package `p`; the later root's holds `y.py`, a file `r.py` that asks `from . import y`, and a file `t.py` that asks `import p`. With `one/src` first, `p` is that root's package, and Python runs the two files of the later root by their paths: the first raises for want of a package, and the second loads the earlier root's package. The order that has `one/lib` first is recorded too, and there both run as modules of `p`. The fold is taken with the own project first and with the projects in any order.
///
/// Expected behavior:
/// - one order is allowed under each, the project's own, and it counts;
/// - neither file has a module name;
/// - the statement with a level writes the missing import `.y` and gives no edge;
/// - the statement from the top gives a certain edge to the earlier root's package, and none to the later root's.
#[test]
fn a_file_that_no_allowed_order_names_is_read_as_a_file_with_no_package() {
    let failed = format!("[-] {NO_PACKAGE}");
    let recorded = answered(
        "one/src one/lib",
        "",
        &[("one", "one/src one/lib")],
        &[
            ("one/src/p/__init__.py", ""),
            ("one/lib/p/__init__.py", ""),
            ("one/lib/p/y.py", ""),
            ("one/lib/p/r.py", "from . import y"),
            ("one/lib/p/t.py", "import p"),
        ],
        &[
            (
                "one/lib/p/r.py",
                &[
                    ("one/src>one/lib", failed.as_str()),
                    (
                        "one/lib>one/src",
                        "[p.r] one/lib/p/__init__.py one/lib/p/y.py",
                    ),
                ],
            ),
            (
                "one/lib/p/t.py",
                &[
                    ("one/src>one/lib", "[-] one/src/p/__init__.py"),
                    ("one/lib>one/src", "[p.t] one/lib/p/__init__.py"),
                ],
            ),
        ],
    );

    for policy in [Policy::OwnFirst, Policy::AnyOrder] {
        let with_a_level = fold(&recorded, "one/lib/p/r.py", &policy);
        let from_the_top = fold(&recorded, "one/lib/p/t.py", &policy);

        assert_eq!(
            with_a_level,
            Some(held(gives("", "", "", "", ".y"), Failing::OnEvery, 1, 1)),
            "{policy:?}"
        );
        let earlier = gives("", "one/src/p/__init__.py", "", "", "");
        assert_eq!(
            from_the_top,
            Some(held(earlier, Failing::OnNone, 1, 1)),
            "{policy:?}"
        );
    }
}

/// A file that the roots give two names has the name of fewest parts, the one under the deeper root, and is read by the answers under it.
///
/// Scenario: A project stands inside the top's project, and each gives its own folder as its root: `inner/pkg/t.py` is `inner.pkg.t` under the top and `pkg.t` under `inner`, and Python runs it under each name on each order. It asks `from .. import m`: as `inner.pkg.t` the two dots name the folder `inner`, a package with no file, and Python loads `inner/m.py`; as `pkg.t` they name nothing above `pkg`, and the statement raises. The fold is taken with the own project first.
///
/// Expected behavior:
/// - the file's module name is `pkg.t`;
/// - the statement writes the missing import `..m`, and gives no edge to `inner/m.py`, which the answers under the other name alone load;
/// - one order is allowed, the one that has the inner project first, and it counts.
#[test]
fn a_file_of_two_names_is_read_under_the_name_of_the_deeper_root() {
    let beyond = "[pkg.t] ! ImportError \"attempted relative import beyond top-level package\"";
    let recorded = answered(
        ". inner",
        "",
        &[(".", "."), ("inner", "inner")],
        &[
            ("inner/m.py", ""),
            ("inner/pkg/__init__.py", ""),
            ("inner/pkg/t.py", "from .. import m"),
        ],
        &[(
            "inner/pkg/t.py",
            &[
                (".>inner", "[inner.pkg.t] - inner/m.py"),
                (".>inner", beyond),
                ("inner>.", "[inner.pkg.t] - inner/m.py"),
                ("inner>.", beyond),
            ],
        )],
    );

    let folded = fold(&recorded, "inner/pkg/t.py", &Policy::OwnFirst);

    assert_eq!(
        folded,
        Some(held(
            gives("pkg.t", "", "", "", "..m"),
            Failing::OnEvery,
            1,
            1
        ))
    );
}

/// A statement that fails on every order names an external package where one order at least fails under namespace packages alone, writes a missing import where none does, and writes nothing where some order does not fail.
///
/// Scenario: Three trees of three places, each a project, the first place holding a file that asks and nothing asked for, so that its own project first leaves the two orders of the others. In the first tree the second place holds a module `p` and the third a package `p` whose `__init__.py` extends its path, and the file asks `import p.onlya`: under the module the name fails closed, and under the package it fails where a folder outside the codebase may hold the part. In the second tree the second place holds such a package with a module `x`, the third a module `p`, and the file asks `import p.x`: one order loads the package and its module, and the other fails under the module. In the third tree two places each hold a module `p`, and two files ask `import p.x`, which fails under either, and `import zz`, of which no place holds anything.
///
/// Expected behavior:
/// - failing on both orders, closed on one and open on the other, the first statement names the external package `p.onlya`, writes no missing import, and has the module and the package's file as possible edges;
/// - failing on one order of two, the second writes nothing, and each file that either order loads is a possible edge, the module under which the other fails among them;
/// - failing closed on both, the third writes the missing import `p.x`, with each module a possible edge;
/// - failing on both with nothing found, the fourth names the external package `zz`.
#[test]
fn a_statement_that_fails_is_folded_by_whether_every_order_fails_and_whether_one_fails_open() {
    let places = "a b c";
    let one_open = answered(
        places,
        "",
        &[],
        &[
            ("b/p.py", ""),
            ("c/p/__init__.py", "path plain"),
            ("a/u.py", "import p.onlya"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b>c", "[u] b/p.py ! ModuleNotFoundError p.onlya"),
                ("a>c>b", "[u] c/p/__init__.py ! ModuleNotFoundError p.onlya"),
            ],
        )],
    );
    let one_fails = answered(
        places,
        "",
        &[],
        &[
            ("b/p/__init__.py", "path plain"),
            ("b/p/x.py", ""),
            ("c/p.py", ""),
            ("a/u.py", "import p.x"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b>c", "[u] b/p/__init__.py b/p/x.py"),
                ("a>c>b", "[u] c/p.py ! ModuleNotFoundError p.x"),
            ],
        )],
    );
    let both_fail = answered(
        places,
        "",
        &[],
        &[
            ("b/p.py", ""),
            ("c/p.py", ""),
            ("a/u.py", "import p.x"),
            ("a/v.py", "import zz"),
        ],
        &[
            (
                "a/u.py",
                &[
                    ("a>b>c", "[u] b/p.py ! ModuleNotFoundError p.x"),
                    ("a>c>b", "[u] c/p.py ! ModuleNotFoundError p.x"),
                ],
            ),
            (
                "a/v.py",
                &[
                    ("a>b>c", "[v] ! ModuleNotFoundError zz"),
                    ("a>c>b", "[v] ! ModuleNotFoundError zz"),
                ],
            ),
        ],
    );

    let open_on_one = fold(&one_open, "a/u.py", &Policy::OwnFirst);
    let failing_on_one = fold(&one_fails, "a/u.py", &Policy::OwnFirst);
    let closed_on_both = fold(&both_fail, "a/u.py", &Policy::OwnFirst);
    let open_on_both = fold(&both_fail, "a/v.py", &Policy::OwnFirst);

    let either = gives("u", "", "b/p.py c/p/__init__.py", "p.onlya", "");
    assert_eq!(open_on_one, Some(held(either, Failing::OnEvery, 2, 2)));
    let loaded = gives("u", "", "b/p/__init__.py b/p/x.py c/p.py", "", "");
    assert_eq!(failing_on_one, Some(held(loaded, Failing::OnSome, 2, 2)));
    let modules = gives("u", "", "b/p.py c/p.py", "", "p.x");
    assert_eq!(closed_on_both, Some(held(modules, Failing::OnEvery, 2, 2)));
    assert_eq!(
        open_on_both,
        Some(held(gives("v", "", "", "zz", ""), Failing::OnEvery, 2, 2))
    );
}

/// A statement that fails on one order where a folder outside the codebase may hold the name, and loads what it names on another, names no external package.
///
/// Scenario: Of three places, each a project, the first holds a file that asks `from p import made`; the second holds a package `p` whose `__init__.py` extends its path and makes no such name; and the third a regular package `p` whose `__init__.py` binds `made`. With the second place before the third, Python runs the file that extends its path, finds no `made` in it and no module of that name, and raises for the name; with the third before the second, it runs the file that binds it, and raises nothing. The fold is taken with the own project first: the name passes through a namespace package of which two places hold an `__init__.py`, so the six orders of the three places are allowed.
///
/// Expected behavior:
/// - the statement fails on three of the six orders that count, and the fold names no external package and writes no missing import;
/// - each `__init__.py` is a possible edge.
#[test]
fn a_statement_that_fails_open_on_one_order_and_not_on_another_names_no_external_package() {
    let recorded = answered(
        "a b c",
        "",
        &[],
        &[
            ("b/p/__init__.py", "path plain"),
            ("c/p/__init__.py", "binds made"),
            ("a/u.py", "from p import made"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b>c", "[u] b/p/__init__.py ! ImportError p made"),
                ("a>c>b", "[u] c/p/__init__.py"),
                ("b>a>c", "[u] b/p/__init__.py ! ImportError p made"),
                ("b>c>a", "[u] b/p/__init__.py ! ImportError p made"),
                ("c>a>b", "[u] c/p/__init__.py"),
                ("c>b>a", "[u] c/p/__init__.py"),
            ],
        )],
    );

    let folded = fold(&recorded, "a/u.py", &Policy::OwnFirst);

    let either = gives("u", "", "b/p/__init__.py c/p/__init__.py", "", "");
    assert_eq!(folded, Some(held(either, Failing::OnSome, 6, 6)));
}

/// Returns the tree of a file that an order with another project first
/// gives a name under a deeper root, with `more` files beside it and
/// with `answers`, what Python answered the file on each of the six
/// orders of the three roots. The project `a` gives its own folder, and
/// the project `b` its own and then `a/sub`, a folder of `a`. Each of
/// `a` and `b` holds a package `ns` whose `__init__.py` extends its
/// path. `a/sub/m.py` asks `import ns`: it is `sub.m` under `a` and `m`
/// under `a/sub`, and a module `m` stands at the top of `a`.
pub(in crate::recorded::tests) fn under_a_deeper_root(
    more: &[(&str, &str)],
    answers: &[(&str, &str)],
) -> Recorded {
    let files = [
        ("a/m.py", ""),
        ("a/sub/m.py", "import ns"),
        ("a/ns/__init__.py", "path plain"),
        ("b/ns/__init__.py", "path plain"),
    ];
    answered(
        "a b a/sub",
        "",
        &[("a", "a"), ("b", "b a/sub")],
        &[files.as_slice(), more].concat(),
        &[("a/sub/m.py", answers)],
    )
}

/// What Python answered `a/sub/m.py` of [`under_a_deeper_root`] on each
/// order of the three roots: as `sub.m` on every order, and as `m` too
/// where `a/sub` stands before `a`.
pub(in crate::recorded::tests) const OF_TWO_NAMES: [(&str, &str); 9] = [
    ("a>b>a/sub", "[sub.m] a/ns/__init__.py"),
    ("a>a/sub>b", "[sub.m] a/ns/__init__.py"),
    ("b>a>a/sub", "[sub.m] b/ns/__init__.py"),
    ("b>a/sub>a", "[m] b/ns/__init__.py"),
    ("b>a/sub>a", "[sub.m] b/ns/__init__.py"),
    ("a/sub>a>b", "[m] a/ns/__init__.py"),
    ("a/sub>a>b", "[sub.m] a/ns/__init__.py"),
    ("a/sub>b>a", "[m] b/ns/__init__.py"),
    ("a/sub>b>a", "[sub.m] b/ns/__init__.py"),
];

/// What Python answered the same file with a module `sub` at the top of
/// `a`, which hides the folder `a/sub` from the name `sub.m`: by its
/// path where `a` stands before `a/sub`, and as `m` where it stands
/// after.
pub(in crate::recorded::tests) const OF_ONE_NAME: [(&str, &str); 6] = [
    ("a>b>a/sub", "[-] a/ns/__init__.py"),
    ("a>a/sub>b", "[-] a/ns/__init__.py"),
    ("b>a>a/sub", "[-] b/ns/__init__.py"),
    ("b>a/sub>a", "[m] b/ns/__init__.py"),
    ("a/sub>a>b", "[m] a/ns/__init__.py"),
    ("a/sub>b>a", "[m] b/ns/__init__.py"),
];

/// A file's module name is the one that the orders with its own project first give it, also for a statement for which the projects stand in any order.
///
/// Scenario: The project `a` gives its own folder as its root, and the project `b` gives its own and then `a/sub`, a folder of `a`. `a/sub/m.py` is of the project `a`: its name is `sub.m` under `a` and `m` under the deeper root `a/sub`, and a module `m` stands at the top of `a`. Each project holds a package `ns` whose `__init__.py` extends its path, and the file asks `import ns`. On each of the six orders of the three roots, `CPython` 3.15.2, asked through the repository's asker, ran the file as `sub.m`, and as `m` too where `a/sub` stands before `a`, and loaded the `__init__.py` of whichever of `a` and `b` stands first. The fold is taken with the own project first, and with the projects in any order.
///
/// Expected behavior:
/// - with the own project first, the file's module name is `sub.m`: on the one order that has `a` first, the name `m` gives the module at the top of `a`;
/// - the name `ns` passes through a namespace package of two `__init__.py` that two projects give, so both orders of the projects are allowed, and both count, each giving the file for `sub.m`;
/// - each `__init__.py` is a possible edge, and none is certain;
/// - with the projects in any order as what is known, the name of fewest parts on those orders is `m`, the one order that has `b` first counts, and the `__init__.py` of `b` is a certain edge.
#[test]
fn a_file_keeps_the_name_of_its_own_project_s_orders_where_the_projects_stand_in_any_order() {
    let recorded = under_a_deeper_root(&[], &OF_TWO_NAMES);

    let own_first = fold(&recorded, "a/sub/m.py", &Policy::OwnFirst);
    let any_order = fold(&recorded, "a/sub/m.py", &Policy::AnyOrder);

    let each = gives("sub.m", "", "a/ns/__init__.py b/ns/__init__.py", "", "");
    assert_eq!(own_first, Some(held(each, Failing::OnNone, 2, 2)));
    let of_b = gives("m", "b/ns/__init__.py", "", "", "");
    assert_eq!(any_order, Some(held(of_b, Failing::OnNone, 2, 1)));
}

/// A file that no order with its own project first names has no module name, though an order with another project first gives it one, and every allowed order counts.
///
/// Scenario: The same tree holds a module `sub` at the top of `a` beside the folder `a/sub`, so that the name `sub.m` gives nothing on any order, and `a/sub/m.py` is a module only where `a/sub` stands before `a`, as `m`. On each of the six orders of the three roots, `CPython` 3.15.2, asked through the repository's asker, ran the file by its path where `a` stands before `a/sub` and as `m` where it stands after, and loaded the `__init__.py` of whichever of `a` and `b` stands first. The fold is taken with the own project first, and with the projects in any order.
///
/// Expected behavior:
/// - with the own project first, the file has no module name: the one order that has `a` first gives it by no name;
/// - both orders of the projects are allowed, and both count, the one that has `b` first by the one answer recorded on it;
/// - each `__init__.py` is a possible edge, and none is certain;
/// - with the projects in any order as what is known, the file's name is `m`, the one order that has `b` first counts, and the `__init__.py` of `b` is a certain edge.
#[test]
fn a_file_that_its_own_project_s_orders_do_not_name_has_no_name_on_another_project_s_order() {
    let recorded = under_a_deeper_root(&[("a/sub.py", "")], &OF_ONE_NAME);

    let own_first = fold(&recorded, "a/sub/m.py", &Policy::OwnFirst);
    let any_order = fold(&recorded, "a/sub/m.py", &Policy::AnyOrder);

    let each = gives("", "", "a/ns/__init__.py b/ns/__init__.py", "", "");
    assert_eq!(own_first, Some(held(each, Failing::OnNone, 2, 2)));
    let of_b = gives("m", "b/ns/__init__.py", "", "", "");
    assert_eq!(any_order, Some(held(of_b, Failing::OnNone, 2, 1)));
}

/// A name passes through a namespace package of several `__init__.py` also where a package with no file stands above it.
///
/// Scenario: Two projects each hold a folder `ns` with no `__init__.py`, and in it a package `sub` whose `__init__.py` extends its path. A file at the top of the first asks `import ns.sub`. `CPython` 3.15.2 answered through the repository's asker: with the first project's root first, its own `__init__.py`, and with the second's first, the other. Two roots hold an `__init__.py` of `ns.sub`, two projects give them, and what stands above is a package with no file.
///
/// Expected behavior:
/// - with the own project first as what is known, the projects stand in any order: both orders are allowed and count, and each `__init__.py` is a possible edge;
/// - the model reads the tree so with no root given.
#[test]
fn a_name_passes_through_several_inits_also_under_a_package_with_no_file() {
    let recorded = answered(
        "a b",
        "",
        &[],
        &[
            ("a/ns/sub/__init__.py", "path plain"),
            ("b/ns/sub/__init__.py", "path plain"),
            ("a/u.py", "import ns.sub"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] - a/ns/sub/__init__.py"),
                ("b>a", "[u] - b/ns/sub/__init__.py"),
            ],
        )],
    );

    let folded = fold(&recorded, "a/u.py", &Policy::OwnFirst);
    let model = super::super::modelled_by_projects(&recorded.tree).remove("a/u.py");

    let each = gives("u", "", "a/ns/sub/__init__.py b/ns/sub/__init__.py", "", "");
    assert_eq!(folded, Some(held(each.clone(), Failing::OnNone, 2, 2)));
    assert_eq!(model, Some(each));
}
