// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a `from` statement of a package's own file that finds the name made by its line, each against 2.24 of `docs/spec/graph.md`.

use std::num::NonZeroU32;

use crate::graph::{Certainty, Loads};
use crate::written::{Bound, Codebase, Found, Import, Imported, Origin, read};

use super::super::owned;
use super::super::reading::{module, name, relative};

/// The file of the package `pkg`.
const INIT: &str = "pkg/__init__.py";

/// The file of the module `pkg.core`.
const CORE: &str = "pkg/core.py";

/// Returns how sure the edge from `from` to `pkg/core.py` is, where
/// `user.py` holds `from pkg import core` and `pkg/__init__.py` holds the
/// imports `own`, each on its line, and binds each name of `made` on the
/// line given with it; `other.py`, which binds `core`, and `pkg/d.py`
/// stand beside them.
pub(super) fn to_core(from: &str, own: &[Import], made: &[(&str, u32)]) -> Certainty {
    let line = |line: u32| NonZeroU32::new(line).unwrap();
    let asks = ("user.py".to_owned(), name("pkg", "core").binding("core"));
    let own = own.iter().map(|import| (INIT.to_owned(), import.clone()));
    let made = made.iter();
    let made = made.map(|&(name, at)| Bound::on_line(INIT, name, line(at)));
    let codebase = Codebase {
        files: owned(&["other.py", INIT, CORE, "pkg/d.py", "user.py"]),
        found: Found::Given(owned(&["."])),
        imports: own.chain([asks]).collect(),
        binds: made
            .chain([Bound::on_line("other.py", "core", line(1))])
            .collect(),
        installs: Vec::new(),
    };
    let edges = read(&codebase).edges;
    let to_core = |edge: &&crate::graph::Edge| edge.from == from && edge.to == CORE;
    edges.iter().find(to_core).unwrap().certainty
}

/// Returns how sure the edges to `pkg/core.py` are, of `user.py` and of
/// `pkg/__init__.py`, in that order, read as `to_core` reads them.
fn of_both(own: &[Import], made: &[(&str, u32)]) -> (Certainty, Certainty) {
    (to_core("user.py", own, made), to_core(INIT, own, made))
}

/// One file `pkg/__init__.py`: its imports, and each name that it binds
/// with the line on which it binds it.
type Member = (Vec<Import>, &'static [(&'static str, u32)]);

/// Returns `from other import *`, standing at import on the first line.
fn star() -> Import {
    Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: "other".to_owned(),
            },
        },
        loads: Loads::AtImport,
        statement: None,
        line: NonZeroU32::MIN,
        binds: None,
        caught: crate::written::Caught::Nothing,
    }
}

/// A `from` statement of the package's own file that names the module loads it only where the file has not made the name by that statement's line.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core`. The members are 13 files `pkg/__init__.py` of two lines. In eight the name is made first: `core = 1`, then `from . import core`; `from other import core`, then `from . import core`; `core = 1`, then `from pkg import core`; a function `__getattr__`, then `from . import core`; `from other import *`, then `from . import core`; `core = 1; from . import core` on one line; `lazy from other import core`, then `from . import core`; and `core = 1`, then `from . import core as z`. In five the module is loaded first, or whatever is bound: `from . import core`, then `core = 1`; `from . import core`, then `from other import core`; `from . import core`, then a function `__getattr__`; `from . import core`, then `from other import *`; and `core = 1`, then `import pkg.core`. `CPython` 3.15, asked with `user.py` on the one order, holds `pkg/core.py` among its modules after none of the first eight, where `__getattr__` answers for every name, and after each of the five.
///
/// Expected behavior:
/// - with each of the first eight, the edge from `user.py` to `pkg/core.py` is possible, and so is the edge from `pkg/__init__.py` to it: the statement of the package's file finds the name on the module and loads nothing;
/// - with each of the five, both edges are certain.
#[test]
fn a_from_statement_of_the_package_s_file_loads_the_module_only_where_the_name_is_not_made_first() {
    let second = NonZeroU32::MIN.saturating_add(1);
    let own = || relative(1, "", "core").binding("core");
    let elsewhere = || name("other", "core").binding("core");
    let lazy = Import::name("other", "core", Loads::Later).binding("core");
    let renamed = relative(1, "", "core").binding("z");
    let absolute = name("pkg", "core").binding("core");
    let whole = module("pkg.core").binding("pkg");
    let made_first: [Member; 8] = [
        (vec![own().on_line(second)], &[("core", 1)]),
        (vec![elsewhere(), own().on_line(second)], &[]),
        (vec![absolute.on_line(second)], &[("core", 1)]),
        (vec![own().on_line(second)], &[("__getattr__", 1)]),
        (vec![star(), own().on_line(second)], &[]),
        (vec![own()], &[("core", 1)]),
        (vec![lazy, own().on_line(second)], &[]),
        (vec![renamed.on_line(second)], &[("core", 1)]),
    ];
    let loaded_first: [Member; 5] = [
        (vec![own()], &[("core", 2)]),
        (vec![own(), elsewhere().on_line(second)], &[]),
        (vec![own()], &[("__getattr__", 2)]),
        (vec![own(), star().on_line(second)], &[]),
        (vec![whole.on_line(second)], &[("core", 1)]),
    ];

    for (member, (imports, made)) in made_first.iter().enumerate() {
        let possible = (Certainty::Possible, Certainty::Possible);
        assert_eq!(
            of_both(imports, made),
            possible,
            "made first, member {member}"
        );
    }
    for (member, (imports, made)) in loaded_first.iter().enumerate() {
        let certain = (Certainty::Certain, Certainty::Certain);
        assert_eq!(
            of_both(imports, made),
            certain,
            "loaded first, member {member}"
        );
    }
}

/// An import that binds `__getattr__` makes every name, as a definition of that function does: lazy or not, under another name or its own, and by its line.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core` and defines a `__getattr__` that answers for every name, bound as `h` too. The members are 5 files `pkg/__init__.py`: one that holds `from other import __getattr__` alone; three that hold `from . import core` under an import that binds `__getattr__`, which is `from other import __getattr__`, `from other import h as __getattr__` and `lazy from other import __getattr__`; and one that holds `from . import core` above `from other import __getattr__`. Asked with `user.py` on each, `CPython` 3.15.2 held `pkg/core.py` among its modules with the fifth alone.
///
/// Expected behavior:
/// - with the first, the edge from `user.py` to `pkg/core.py` is possible;
/// - with each of the three, that edge is possible, and so is the edge from `pkg/__init__.py` to `pkg/core.py`;
/// - with the fifth, both edges are certain.
#[test]
fn an_import_that_binds_getattr_makes_every_name_as_a_definition_of_it_does() {
    let second = NonZeroU32::MIN.saturating_add(1);
    let own = || relative(1, "", "core").binding("core");
    let answers = || name("other", "__getattr__").binding("__getattr__");
    let renamed = name("other", "h").binding("__getattr__");
    let lazy = Import::name("other", "__getattr__", Loads::Later).binding("__getattr__");
    let possible = (Certainty::Possible, Certainty::Possible);

    let alone = to_core("user.py", &[answers()], &[]);
    let above = of_both(&[answers(), own().on_line(second)], &[]);
    let renamed_above = of_both(&[renamed, own().on_line(second)], &[]);
    let lazy_above = of_both(&[lazy, own().on_line(second)], &[]);
    let below = of_both(&[own(), answers().on_line(second)], &[]);

    assert_eq!(alone, Certainty::Possible);
    assert_eq!(above, possible);
    assert_eq!(renamed_above, possible);
    assert_eq!(lazy_above, possible);
    assert_eq!(below, (Certainty::Certain, Certainty::Certain));
}

/// A name is made from the first line that binds it, and what binds it on the line of the `from` statement itself is read as standing before that statement.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py`, `pkg/d.py` and `other.py`, which binds `core` and a `__getattr__`. The members are 6 files `pkg/__init__.py`. Two bind the name above the statement and again under it: `core = 1`, `from . import core`, `core = 2` on three lines; and `from other import *`, `from . import core`, `from other import *`. Three hold the statement and a binder on one line: `core = 1; from . import core`, `from other import core; from . import core` and `from other import __getattr__; from . import core`. The sixth binds the name in the statement's own list: `from . import d as core, core`. Asked with `user.py` on each, `CPython` 3.15.2 held `pkg/core.py` among its modules with the sixth alone: a `from` statement imports every name of its list before it binds one of them.
///
/// Expected behavior:
/// - with each of the first five, the edge from `user.py` to `pkg/core.py` is possible, and so is the edge from `pkg/__init__.py` to it;
/// - with the sixth, both edges are possible where Python loads the module: 2.24 reads a name that another import binds on the statement's line as made by that line, and section 5 of the page says so of a statement's own list.
#[test]
fn a_name_is_made_from_its_first_line_and_a_binder_on_the_statement_s_line_stands_before_it() {
    let line = |line: u32| NonZeroU32::new(line).unwrap();
    let own = || relative(1, "", "core").binding("core");
    let elsewhere = name("other", "core").binding("core");
    let answers = name("other", "__getattr__").binding("__getattr__");
    let listed = relative(1, "", "d").binding("core");
    let members: [Member; 6] = [
        (vec![own().on_line(line(2))], &[("core", 1), ("core", 3)]),
        (
            vec![star(), own().on_line(line(2)), star().on_line(line(3))],
            &[],
        ),
        (vec![own()], &[("core", 1)]),
        (vec![elsewhere, own()], &[]),
        (vec![answers, own()], &[]),
        (vec![listed, own()], &[]),
    ];

    for (member, (imports, made)) in members.iter().enumerate() {
        let possible = (Certainty::Possible, Certainty::Possible);
        assert_eq!(of_both(imports, made), possible, "member {member}");
    }
}
