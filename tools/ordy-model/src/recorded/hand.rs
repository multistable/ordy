// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trees made by hand, which the grid does not hold: two roots of one project, a root that two projects give, a project inside a project, a namespace package of two `__init__.py` inside a regular package that two projects hold, a root that two projects give beside one that holds the name as another thing, a package two levels down under an `__init__.py` of another root, each level of a relative name, each form of statement, what an `__init__.py` makes, each place of an assignment to `__path__`, a namespace package inside a regular one and at the top, and an `__init__.py` that extends its path and makes a name.

use super::tree::{Text, Tree};

/// One file of a tree made by hand: its path, and what it holds as
/// [`Text::read`] reads it, two statements with `; ` between, nothing for
/// an empty file, with `? ` before the statement of a file that is asked.
type File = (&'static str, &'static str);

/// Returns the tree `name` of `files`, under `roots` in every order and
/// then `last`, with the `projects` that give those roots; none where
/// what a file is said to hold cannot be read, so that a description
/// typed wrongly makes no tree, and the census misses it.
pub(super) fn made(
    name: &str,
    roots: &[&str],
    last: &[&str],
    projects: &[(&str, &[&str])],
    files: &[File],
) -> Option<Tree> {
    let owned = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
    let mut asked = Vec::new();
    let mut held = Vec::new();
    for (path, written) in files {
        let statement = written.strip_prefix("? ");
        asked.extend(statement.map(|_| (*path).to_owned()));
        let written = statement.unwrap_or(written);
        let text = if written.is_empty() {
            Text::Nothing
        } else {
            Text::read(written)?
        };
        held.push(((*path).to_owned(), text));
    }
    held.sort();
    Some(Tree {
        name: name.to_owned(),
        roots: owned(roots),
        last: owned(last),
        projects: projects
            .iter()
            .map(|(folder, gives)| ((*folder).to_owned(), owned(gives)))
            .collect(),
        files: held,
        asked,
    })
}

/// Returns the trees of several roots and projects.
fn of_projects() -> Vec<Option<Tree>> {
    vec![
        made(
            "two-roots-of-one-project",
            &["one/src", "one/lib"],
            &["two"],
            &[("one", &["one/src", "one/lib"]), ("two", &["two"])],
            &[
                ("one/src/p/__init__.py", ""),
                ("one/src/p/x.py", ""),
                ("one/src/p/r.py", "? from . import x"),
                ("one/lib/p/__init__.py", ""),
                ("one/lib/p/y.py", ""),
                ("one/lib/p/r.py", "? from . import y"),
                ("one/src/m.py", ""),
                ("one/lib/m.py", ""),
                ("one/lib/n.py", ""),
                ("one/src/ns/__init__.py", "path plain"),
                ("one/src/ns/x.py", ""),
                ("one/lib/ns/__init__.py", "path plain"),
                ("one/lib/ns/y.py", ""),
                ("two/u1.py", "? import p.x"),
                ("two/u2.py", "? import p.y"),
                ("two/u3.py", "? import m"),
                ("two/u4.py", "? import n"),
                ("two/u5.py", "? import ns.x"),
                ("two/u6.py", "? import ns.y"),
            ],
        ),
        made(
            "a-root-that-two-projects-give",
            &["lib", "inner/src"],
            &[],
            &[(".", &["lib", "inner/src"]), ("inner", &["inner/src"])],
            &[
                ("lib/p.py", ""),
                ("lib/u1.py", "? import p"),
                ("inner/src/p.py", ""),
                ("inner/src/u2.py", "? import p"),
            ],
        ),
        made(
            "a-project-inside-a-project",
            &[".", "inner"],
            &[],
            &[(".", &["."]), ("inner", &["inner"])],
            &[
                ("top.py", "? import inner.m"),
                ("inner/m.py", ""),
                ("inner/n.py", "? import m"),
                ("inner/pkg/__init__.py", ""),
                ("inner/pkg/s.py", ""),
                ("inner/pkg/r.py", "? from . import s"),
                ("inner/pkg/t.py", "? from .. import m"),
            ],
        ),
    ]
}

/// Returns the trees in which what a name gives turns on an order that
/// the first three do not show: a namespace package of two `__init__.py`
/// inside a regular package that two projects hold; a root that two
/// projects give, which holds a name as a package, beside a root of one
/// of them that holds it as a module; and a package two levels down,
/// under an `__init__.py` of another root than its own.
fn of_orders() -> Vec<Option<Tree>> {
    vec![
        made(
            "several-inits-inside-a-regular-package",
            &["a", "b"],
            &["d"],
            &[],
            &[
                ("a/top/__init__.py", ""),
                ("a/top/ns/__init__.py", "path plain"),
                ("a/top/ns/x.py", ""),
                ("b/top/__init__.py", ""),
                ("b/top/ns/__init__.py", "path plain"),
                ("b/top/ns/y.py", ""),
                ("a/u1.py", "? import top.ns.y"),
                ("d/u2.py", "? import top.ns.y"),
                ("d/u3.py", "? import top.ns.zz"),
            ],
        ),
        made(
            "a-root-of-two-projects-and-a-name-as-two-things",
            &["lib", "inner/src", "other"],
            &[],
            &[
                (".", &["lib", "inner/src"]),
                ("inner", &["inner/src"]),
                ("other", &["other"]),
            ],
            &[
                ("lib/p.py", ""),
                ("inner/src/p/__init__.py", "path plain"),
                ("inner/src/p/x.py", ""),
                ("lib/u1.py", "? import p.x"),
                ("inner/src/u2.py", "? import p.x"),
                ("other/u3.py", "? import p.x"),
            ],
        ),
        made(
            "a-package-two-levels-down",
            &["r0", "r1", "r2"],
            &[],
            &[],
            &[
                ("r2/ns/__init__.py", "path plain"),
                ("r1/ns/sub/__init__.py", "path plain"),
                ("r0/ns/sub/x.py", ""),
                ("r2/ns/sub/x.py", ""),
                ("r0/u.py", "? import ns.sub.x"),
            ],
        ),
    ]
}

/// Returns the trees of the forms of a statement: each level of a
/// relative name, and each form from the top.
fn of_forms() -> Vec<Option<Tree>> {
    vec![
        made(
            "levels",
            &["a"],
            &[],
            &[],
            &[
                ("a/x.py", ""),
                ("a/t.py", "? from . import x"),
                ("a/p/__init__.py", ""),
                ("a/p/x.py", ""),
                ("a/p/q/__init__.py", ""),
                ("a/p/q/x.py", ""),
                ("a/p/q/r/__init__.py", ""),
                ("a/p/q/r/x.py", ""),
                ("a/p/q/r/m.py", ""),
                ("a/p/q/r/l1.py", "? from . import x"),
                ("a/p/q/r/l2.py", "? from .. import x"),
                ("a/p/q/r/l3.py", "? from ... import x"),
                ("a/p/q/r/l4.py", "? from .... import x"),
                ("a/p/q/r/l5.py", "? from .m import x"),
                ("a/p/q/r/l6.py", "? from .zz import x"),
                ("a/p/q/r/l7.py", "? from ..x import y"),
                ("a/p/q/r/l8.py", "? from .m import *"),
                ("a/p/q/r/l9.py", "? from ... import zz"),
                ("a/p/i/__init__.py", "? from . import x"),
                ("a/p/i/x.py", ""),
                ("a/p/j/__init__.py", "? from .. import x"),
                ("a/p/k/__init__.py", "? from ...x import y"),
            ],
        ),
        made(
            "forms",
            &["a"],
            &["d"],
            &[],
            &[
                ("a/mod.py", ""),
                ("a/p/__init__.py", ""),
                ("a/p/m.py", ""),
                ("a/p/sub/__init__.py", ""),
                ("a/p/sub/n.py", ""),
                ("d/u01.py", "? import mod"),
                ("d/u02.py", "? import p.sub.n"),
                ("d/u03.py", "? from p import m"),
                ("d/u04.py", "? from p import sub"),
                ("d/u05.py", "? from p.sub import n"),
                ("d/u06.py", "? from p import zz"),
                ("d/u07.py", "? from p.m import zz"),
                ("d/u08.py", "? from p.zz import n"),
                ("d/u09.py", "? from p import *"),
                ("d/u10.py", "? from p.sub import *"),
                ("d/u11.py", "? from mod import *"),
                ("d/u12.py", "? from zz import *"),
                ("d/u13.py", "? from zz import y"),
                ("d/u14.py", "? import zz.y"),
                ("d/u15.py", "? import mod.y"),
                ("d/u16.py", "? import p.__init__"),
            ],
        ),
    ]
}

/// Returns the trees of what a package's file holds: a name that it
/// makes, and an assignment to `__path__` in each place.
fn of_a_package_file() -> Vec<Option<Tree>> {
    vec![
        made(
            "what-an-init-makes",
            &["a"],
            &["d"],
            &[],
            &[
                ("a/c.py", ""),
                ("a/p/__init__.py", "binds c"),
                ("a/p/c.py", ""),
                ("a/q/__init__.py", "from . import c"),
                ("a/q/c.py", ""),
                ("a/s/__init__.py", "from .t import *"),
                ("a/s/t.py", ""),
                ("a/s/c.py", ""),
                ("a/g/__init__.py", "defines __getattr__"),
                ("a/g/c.py", ""),
                ("a/w/__init__.py", "defines c"),
                ("a/w/c.py", ""),
                ("a/v/__init__.py", "import c"),
                ("a/v/c.py", ""),
                ("d/u1.py", "? from p import c"),
                ("d/u2.py", "? from q import c"),
                ("d/u3.py", "? from s import c"),
                ("d/u4.py", "? from s import zz"),
                ("d/u5.py", "? from g import c"),
                ("d/u6.py", "? from g import zz"),
                ("d/u7.py", "? from w import c"),
                ("d/u8.py", "? from v import c"),
                ("d/u9.py", "? import p.c"),
            ],
        ),
        made(
            "path-assigned",
            &["a", "b"],
            &["d"],
            &[],
            &[
                ("a/plain/__init__.py", "path plain"),
                ("b/plain/only.py", ""),
                ("d/u01.py", "? import plain.only"),
                ("a/annotated/__init__.py", "path annotated"),
                ("b/annotated/only.py", ""),
                ("d/u02.py", "? import annotated.only"),
                ("a/augmented/__init__.py", "path augmented"),
                ("b/augmented/only.py", ""),
                ("d/u03.py", "? import augmented.only"),
                ("a/in_try/__init__.py", "path try"),
                ("b/in_try/only.py", ""),
                ("d/u04.py", "? import in_try.only"),
                ("a/in_except/__init__.py", "path except"),
                ("b/in_except/only.py", ""),
                ("d/u05.py", "? import in_except.only"),
                ("a/in_if/__init__.py", "path if"),
                ("b/in_if/only.py", ""),
                ("d/u06.py", "? import in_if.only"),
                ("a/in_def/__init__.py", "path def"),
                ("b/in_def/only.py", ""),
                ("d/u07.py", "? import in_def.only"),
                ("a/in_class/__init__.py", "path class"),
                ("b/in_class/only.py", ""),
                ("d/u08.py", "? import in_class.only"),
                ("a/in_typing/__init__.py", "path typing"),
                ("b/in_typing/only.py", ""),
                ("d/u09.py", "? import in_typing.only"),
                ("a/itself/__init__.py", "path itself"),
                ("b/itself/only.py", ""),
                ("d/u10.py", "? import itself.only"),
            ],
        ),
    ]
}

/// Returns the tree of a part that a namespace package lacks: inside a
/// regular package, and at the top.
fn of_a_part_lacking() -> Option<Tree> {
    made(
        "inside-a-regular-package",
        &["a", "b"],
        &["d"],
        &[],
        &[
            ("a/r/__init__.py", ""),
            ("a/r/ns/x.py", ""),
            ("b/r/ns/y.py", ""),
            ("a/r/e/__init__.py", "path plain"),
            ("a/r/e/x.py", ""),
            ("b/r/e/only.py", ""),
            ("a/n/x.py", ""),
            ("b/n/y.py", ""),
            ("d/u01.py", "? import r.ns.x"),
            ("d/u02.py", "? import r.ns.y"),
            ("d/u03.py", "? from r.ns import zz"),
            ("d/u04.py", "? import r.e.only"),
            ("d/u05.py", "? from r.e import zz"),
            ("d/u06.py", "? import n.y"),
            ("d/u07.py", "? import n.zz"),
            ("d/u08.py", "? from n import zz"),
            ("d/u09.py", "? from n import x"),
            ("d/u10.py", "? import n.x.zz"),
            ("d/u11.py", "? from n.x import zz"),
        ],
    )
}

/// Returns the tree of two packages whose one `__init__.py` extends its
/// path, so that each is a namespace package of two portions, and makes
/// a name under that: `ns` by an assignment to the name `made`, and `gs`
/// by a `__getattr__` that answers for no name. A name that the file
/// makes is asked of each, and of `ns` one that it does not make and
/// that no portion holds, and a module of its other portion (2.21).
fn of_a_namespace_file() -> Option<Tree> {
    made(
        "what-a-namespace-init-makes",
        &["a", "b"],
        &["d"],
        &[],
        &[
            ("a/ns/__init__.py", "path plain; binds made"),
            ("b/ns/other.py", ""),
            ("a/gs/__init__.py", "path plain; defines __getattr__"),
            ("b/gs/other.py", ""),
            ("d/u1.py", "? from ns import made"),
            ("d/u2.py", "? from ns import lacks"),
            ("d/u3.py", "? from ns import other"),
            ("d/u4.py", "? from gs import lacks"),
        ],
    )
}

/// Returns the trees made by hand, in the order in which their file
/// holds them.
#[must_use]
pub fn hand() -> Vec<Tree> {
    let mut trees = of_projects();
    trees.extend(of_orders());
    trees.extend(of_forms());
    trees.extend(of_a_package_file());
    trees.push(of_a_part_lacking());
    trees.push(of_a_namespace_file());
    trees.into_iter().flatten().collect()
}
