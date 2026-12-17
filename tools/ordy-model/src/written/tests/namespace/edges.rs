// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a part that a namespace package lacks, named as an external package by its dotted name, and of a statement with a level under a namespace package (2.23 and 2.26 of `docs/spec/graph.md`).

use crate::graph::IMPORT_STATEMENT;
use crate::written::{Import, Imported, Origin, PARENT_PACKAGE, read};

use super::super::reading::{module, name, relative};
use super::{certain, given};

/// A part that a namespace package lacks names an external package by the dotted name down to that part, and a part that a regular package lacks is a missing import.
///
/// Scenario: under the top, `zope` is a folder with no `__init__.py` that holds the regular package `zope/interface`. `main.py` holds `import zope.event.tests`, `from zope import event`, `from zope.event import notify`, `from zope.event import *`, `import zope`, and `import zope.interface.gone`.
///
/// Expected behavior:
/// - the four statements that name `zope.event` or something under it give one edge into the one external package `zope.event`, named down to the first part that the codebase lacks, later parts dropped;
/// - `import zope`, a package with no file, gives nothing;
/// - `import zope.interface.gone` writes the one missing import, `zope.interface.gone`, names no file and loads the regular package's `__init__.py` on the way, by a parent package, the one edge between files.
#[test]
fn a_part_that_a_namespace_package_lacks_names_an_external_package_by_its_dotted_name() {
    let init = "zope/interface/__init__.py";
    let star = Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: "zope.event".to_owned(),
            },
        },
        ..module("zope")
    };
    let imports = [
        module("zope.event.tests"),
        name("zope", "event"),
        name("zope.event", "notify"),
        star,
        module("zope"),
        module("zope.interface.gone"),
    ]
    .map(|import| ("main.py", import));

    let read = read(&given(&[init, "main.py"], &["."], &imports, &[]));

    assert_eq!(
        read.packages().into_iter().collect::<Vec<_>>(),
        ["zope.event"]
    );
    assert_eq!(read.external.len(), 1);
    let missing: Vec<&str> = read
        .missing
        .iter()
        .map(|missing| missing.name.as_str())
        .collect();
    assert_eq!(missing, ["zope.interface.gone"]);
    assert_eq!(read.edges, [certain("main.py", init, PARENT_PACKAGE)]);
}

/// A statement with a level under a namespace package names a module of another portion, and names from the top the external package of a part that the package lacks.
///
/// Scenario: under the given roots `r1` and `r2`, the folder `ns` has no `__init__.py`: `r1/ns/a.py` and `r2/ns/b.py`. `a.py` holds `from . import b`, `from . import ext` and `from .sub import x`.
///
/// Expected behavior:
/// - `from . import b` gives a certain edge to `r2/ns/b.py`, in the other portion;
/// - the other two name the external packages `ns.ext` and `ns.sub`, by their names from the top and not by their dots;
/// - no missing import is written.
#[test]
fn a_relative_name_under_a_namespace_package_is_named_from_the_top() {
    let (a, b) = ("r1/ns/a.py", "r2/ns/b.py");
    let imports = [
        relative(1, "", "b"),
        relative(1, "", "ext"),
        relative(1, "sub", "x"),
    ]
    .map(|import| (a, import));

    let read = read(&given(&[a, b], &["r1", "r2"], &imports, &[]));

    assert_eq!(read.edges, [certain(a, b, IMPORT_STATEMENT)]);
    assert_eq!(
        read.packages().into_iter().collect::<Vec<_>>(),
        ["ns.ext", "ns.sub"]
    );
    assert_eq!(read.missing.len(), 0);
}
