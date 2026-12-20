// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cases of the pin written by hand, each for a reading of linking that no drawn codebase meets.

use std::num::NonZeroU32;

use facts::{
    Anchor, Body, Catches, Catching, Clause, Defined, Definition, Enclosure, Facts, Folded, Guard,
    Import, Imported, Literal, Origin, Place, Pragma, Values, Within,
};
use model::recorded::Text;
use ordy_graph::{LazyMode, StatedRoot, States};

use super::Input;
use crate::recorded::facts_of;

mod called;

use called::of_calls;

/// Returns the facts of a file that holds `imports`, each at the top level
/// on a line of its own from the first, and `defined`, each a name with
/// what defines it and whether it stands under `if TYPE_CHECKING:`.
fn holding(imports: &[Imported], defined: &[(Defined, &str, bool)]) -> Facts {
    let mut facts = facts_of(&Text::Nothing);
    for (line, imported) in (0..).zip(imports) {
        facts.imports.push(Import {
            imported: imported.clone(),
            place: Place {
                line: NonZeroU32::MIN.saturating_add(line),
                column: NonZeroU32::MIN,
            },
            within: None,
            lazy: false,
            used_while_loading: None,
        });
    }
    for (defined, name, checking) in defined {
        let within = u32::try_from(facts.enclosures.len())
            .ok()
            .filter(|_| *checking);
        if *checking {
            facts.enclosures.push(Enclosure {
                within: Within::Guard(Guard::TypeChecking),
                inside: None,
            });
        }
        facts.definitions.push(Definition {
            defined: *defined,
            name: (*name).to_owned(),
            place: Place {
                line: NonZeroU32::MIN,
                column: NonZeroU32::MIN,
            },
            within,
        });
    }
    facts
}

/// Returns `import <module>`.
fn module(module: &str) -> Imported {
    Imported::Module {
        module: module.to_owned(),
        alias: None,
    }
}

/// Returns `from <module> import <name>`.
fn from(module: &str, name: &str) -> Imported {
    Imported::Name {
        origin: Origin::Absolute {
            module: module.to_owned(),
        },
        name: name.to_owned(),
        alias: None,
    }
}

/// Returns the input of the files `files`, by their paths with their facts, under the roots `given`, or of the projects `projects` where none is given.
fn case(files: Vec<(&str, Facts)>, given: &[&str], projects: Vec<(&str, States)>) -> Input {
    Input {
        paths: files.iter().map(|(path, _)| (*path).to_owned()).collect(),
        facts: files.into_iter().map(|(_, facts)| facts).collect(),
        given: given.iter().map(|root| (*root).to_owned()).collect(),
        projects: projects
            .into_iter()
            .map(|(folder, states)| (folder.to_owned(), states))
            .collect(),
        lazy: LazyMode::Normal,
    }
}

/// Returns the facts of a package's file that binds `core` on its first
/// line and again on its second, and imports `core` from itself on the
/// first: the name is made by the import's line.
fn bound_twice() -> Facts {
    let core = (Defined::Assignment, "core", false);
    let mut facts = holding(&[from("pkg", "core")], &[core, core]);
    if let Some(second) = facts.definitions.last_mut() {
        second.place.line = NonZeroU32::MIN.saturating_add(1);
    }
    facts
}

/// Returns the facts of a file that holds `imports`, as [`holding`] gives
/// them, its first in a `try` clause whose statement catches an import's
/// failure.
fn caught_first(imports: &[Imported]) -> Facts {
    let mut facts = holding(imports, &[]);
    let attempt = u32::try_from(facts.enclosures.len()).unwrap_or(u32::MAX);
    facts.enclosures.push(Enclosure {
        within: Within::Guard(Guard::Try(Clause::Try { finally: false })),
        inside: None,
    });
    if let Some(first) = facts.imports.first_mut() {
        first.within = Some(attempt);
    }
    facts.catching.push(Catching {
        clause: attempt,
        catches: Catches::ImportError,
    });
    facts
}

/// Returns the cases written by hand of names, each for a reading that no
/// drawn codebase meets: a package's file that defines `__path__` by a
/// function, beside a portion of its package under another root; names that
/// a package's file defines under `if TYPE_CHECKING:` alone, imported from
/// it; `pkg.__init__` imported as a module and as a name, beside a folder
/// `__init__`; a package's file that binds a name twice and imports it
/// from itself between, beside the module of that name; and a folder named
/// as a package of the standard library, with no `__init__.py`, which
/// lacks the module that an import names under it.
fn of_names() -> Vec<Input> {
    let none = || holding(&[], &[]);
    vec![
        case(
            vec![
                (
                    "a/pkg/__init__.py",
                    holding(&[], &[(Defined::Function, "__path__", false)]),
                ),
                ("b/pkg/sub.py", none()),
                ("a/main.py", holding(&[module("pkg.sub")], &[])),
            ],
            &["a", "b"],
            Vec::new(),
        ),
        case(
            vec![
                (
                    "a/pkg/__init__.py",
                    holding(
                        &[],
                        &[
                            (Defined::Assignment, "thing", true),
                            (Defined::Function, "other", true),
                        ],
                    ),
                ),
                ("a/pkg/thing.py", none()),
                ("b/pkg/other.py", none()),
                (
                    "a/main.py",
                    holding(&[from("pkg", "thing"), from("pkg", "other")], &[]),
                ),
            ],
            &["a", "b"],
            Vec::new(),
        ),
        case(
            vec![
                ("pkg/__init__.py", none()),
                ("pkg/__init__/x.py", none()),
                (
                    "main.py",
                    holding(
                        &[
                            module("pkg.__init__"),
                            from("pkg", "__init__"),
                            module("pkg.__init__.x"),
                        ],
                        &[],
                    ),
                ),
            ],
            &["."],
            Vec::new(),
        ),
        case(
            vec![
                ("pkg/__init__.py", bound_twice()),
                ("pkg/core.py", none()),
                ("user.py", holding(&[from("pkg", "core")], &[])),
            ],
            &["."],
            Vec::new(),
        ),
        case(
            vec![
                ("xml/own.py", none()),
                ("main.py", holding(&[module("xml.etree.ElementTree")], &[])),
            ],
            &["."],
            Vec::new(),
        ),
    ]
}

/// Returns the cases written by hand of roots, each for a reading that no
/// drawn codebase meets: projects inside projects, a `src` folder in the
/// innermost; a root judged by a file; a root that two projects give; and
/// a root beside a folder whose name opens with the root's, which holds a
/// package that binds a name and imports it from itself.
fn of_roots() -> Vec<Input> {
    let none = || holding(&[], &[]);
    vec![
        case(
            vec![
                ("lib/inner/src/pkg/__init__.py", none()),
                ("lib/inner/src/pkg/m.py", holding(&[module("pkg")], &[])),
                ("lib/x.py", holding(&[module("pkg.m")], &[])),
                ("main.py", holding(&[module("x"), module("pkg.m")], &[])),
            ],
            &[],
            vec![
                (".", States::Nothing),
                ("lib", States::Nothing),
                ("lib/inner", States::Nothing),
            ],
        ),
        case(
            vec![
                ("src/app.py", holding(&[module("x")], &[])),
                ("x.py", none()),
            ],
            &[],
            vec![(
                ".",
                States::Roots(
                    StatedRoot::judged_by("src", "src/app.py")
                        .into_iter()
                        .collect(),
                ),
            )],
        ),
        case(
            vec![
                ("lib/a.py", holding(&[module("b")], &[])),
                ("lib/b.py", none()),
            ],
            &[],
            vec![
                (".", States::Roots(vec![StatedRoot::itself("lib")])),
                ("lib", States::Nothing),
            ],
        ),
        case(
            vec![
                ("lib/a.py", holding(&[module("_extra.m")], &[])),
                ("lib_extra/m.py", none()),
                (
                    "lib_extra/pkg/__init__.py",
                    holding(
                        &[from("lib_extra.pkg", "core")],
                        &[(Defined::Assignment, "core", false)],
                    ),
                ),
                ("lib_extra/pkg/core.py", none()),
                ("user.py", holding(&[from("lib_extra.pkg", "core")], &[])),
            ],
            &[".", "lib"],
            Vec::new(),
        ),
    ]
}

/// Returns the case written by hand of how missing imports fail: two
/// missing imports of one file, one in a `try` clause that catches its
/// failure and one looked up in a module.
fn of_failing() -> Input {
    let none = || holding(&[], &[]);
    case(
        vec![
            ("pkg/__init__.py", none()),
            ("pkg/mod.py", none()),
            (
                "app.py",
                caught_first(&[module("pkg.lost"), module("pkg.mod.gone")]),
            ),
        ],
        &["."],
        Vec::new(),
    )
}

/// Returns the case written by hand of a file on the way that reaches
/// one that installs names (2.62): the package `reg`, whose file loads
/// `reg.tools` at import, which installs names, and the package `plain`;
/// `app.py` imports `reg.virt` and `plain.lost`, and the first alone is
/// installed.
fn of_installing() -> Input {
    let mut tools = holding(&[], &[]);
    tools.installs = true;
    case(
        vec![
            ("reg/__init__.py", holding(&[module("reg.tools")], &[])),
            ("reg/tools.py", tools),
            ("plain/__init__.py", holding(&[], &[])),
            (
                "app.py",
                holding(&[module("reg.virt"), module("plain.lost")], &[]),
            ),
        ],
        &["."],
        Vec::new(),
    )
}

/// Returns the case written by hand of what pytest loads (2.63 to 2.67):
/// a package `pkg` whose folder `tests` is a package with a conftest, a
/// helper and a test module, which imports the helper, and whose packages
/// pytest loads on the way; and a test module in a folder of `tests` that
/// holds no `__init__.py`, which loads them too.
fn of_pytest() -> Input {
    let none = || holding(&[], &[]);
    case(
        vec![
            ("pkg/__init__.py", none()),
            ("pkg/tests/__init__.py", none()),
            ("pkg/tests/conftest.py", none()),
            ("pkg/tests/helpers.py", none()),
            (
                "pkg/tests/test_a.py",
                holding(&[module("pkg.tests.helpers")], &[]),
            ),
            ("pkg/tests/deep/test_b.py", none()),
        ],
        &["."],
        Vec::new(),
    )
}

/// Returns the case written by hand of what strings and declarations
/// load (2.69 to 2.76): a package `pkg` of plugins, a file that holds a
/// literal, the open start of a folded string, a declaration of loads that
/// lists a name of the package and one that names nothing, one of loads
/// in a function's body, and one of another verb; and a folded string's known value after each anchor:
/// `__name__` in a package's file, `__package__` in a module, and the
/// names that `import lib.sub`, `import lib.sub as sub` and
/// `from lib import sub` bind, each naming a file of `lib` of its own.
fn of_strings() -> Input {
    let none = || holding(&[], &[]);
    let place = |line| Place {
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
        column: NonZeroU32::MIN,
    };
    let aliased = Imported::Module {
        module: "lib.sub".to_owned(),
        alias: Some("sub".to_owned()),
    };
    let imports = [module("lib.sub"), aliased, from("lib", "sub")];
    let mut app = holding(&imports, &[]);
    let after = |anchor, value: &str, line| Folded {
        start: Some(anchor),
        value: Values::Known(vec![value.to_owned()]),
        place: place(line),
        within: None,
    };
    for (at, value) in (0..).zip([".c", ".d", ".e"]) {
        app.folded.push(after(Anchor::Imported(at), value, 6 + at));
    }
    app.strings.push(Literal {
        text: "pkg.plugins.a.Thing".to_owned(),
        place: place(2),
        within: None,
    });
    app.folded.push(Folded {
        start: None,
        value: Values::Open {
            prefix: "pkg.plugins.".to_owned(),
            suffix: String::new(),
        },
        place: place(3),
        within: None,
    });
    let declare = |verb: &str, arguments: &[&str], line| Pragma {
        tool: "ordy".to_owned(),
        verb: verb.to_owned(),
        arguments: arguments.iter().map(|one| (*one).to_owned()).collect(),
        place: place(line),
    };
    app.pragmas
        .push(declare("loads", &["pkg.plugins.b", "pkg.typo"], 4));
    app.pragmas.push(declare("load", &["pkg.plugins.b"], 5));
    let body = u32::try_from(app.enclosures.len()).ok();
    app.enclosures.push(Enclosure {
        within: Within::Body(Body::Function {
            name: "load".to_owned(),
        }),
        inside: None,
    });
    app.pragmas.push(declare("loads", &["pkg.plugins.a"], 10));
    app.pragmas_within = vec![None, None, body];
    let mut plugins = none();
    plugins.folded.push(after(Anchor::Module, ".a", 1));
    let mut module = none();
    module.folded.push(after(Anchor::Package, ".f", 1));
    case(
        vec![
            ("pkg/__init__.py", none()),
            ("pkg/plugins/__init__.py", plugins),
            ("pkg/plugins/a.py", none()),
            ("pkg/plugins/b.py", none()),
            ("lib/__init__.py", none()),
            ("lib/c.py", none()),
            ("lib/sub/__init__.py", none()),
            ("lib/sub/d.py", none()),
            ("lib/sub/e.py", none()),
            ("lib/sub/f.py", none()),
            ("lib/sub/m.py", module),
            ("app.py", app),
        ],
        &["."],
        Vec::new(),
    )
}

/// Returns the case written by hand of what a statement imports through
/// pytest's basedirs (2.77 to 2.81): under the root `src`, two folders of
/// tests with no `__init__.py`, each with a conftest and a test module,
/// the first with a helper that imports another by its bare name, and its
/// test importing the helper, a conftest and a package's module of its
/// basedir by their bare names, and `app` of the root.
fn of_basedirs() -> Input {
    let none = || holding(&[], &[]);
    let test = [
        module("helpers"),
        module("conftest"),
        module("pkg.data"),
        module("app"),
    ];
    case(
        vec![
            ("src/app/__init__.py", none()),
            ("a/tests/conftest.py", none()),
            ("a/tests/helpers.py", holding(&[module("fakes")], &[])),
            ("a/tests/fakes.py", none()),
            ("a/tests/pkg/__init__.py", none()),
            ("a/tests/pkg/data.py", none()),
            ("a/tests/test_a.py", holding(&test, &[])),
            ("b/tests/conftest.py", none()),
            ("b/tests/test_b.py", none()),
        ],
        &["src"],
        Vec::new(),
    )
}

/// Returns the cases written by hand, of names, of roots, of how missing
/// imports fail, of what pytest loads, of what strings, declarations and
/// calls load and of what a statement imports through pytest's basedirs.
pub(super) fn cases() -> Vec<Input> {
    let mut cases = of_names();
    cases.extend(of_roots());
    cases.push(of_failing());
    cases.push(of_installing());
    cases.push(of_pytest());
    cases.push(of_strings());
    cases.push(of_calls());
    cases.push(of_basedirs());
    cases
}
