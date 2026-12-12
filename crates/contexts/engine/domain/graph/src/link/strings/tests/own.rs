// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that name the codebase's own function, by hand: a name that
//! its file imports from a module of the codebase that defines it itself
//! loads nothing by its name, and any other binding of the name, in the
//! module or in the caller, leaves the call as the library's (2.83 and
//! 2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{
    Body, Call, Callee, Clause, Defined, Definition, Enclosure, Facts, Guard, Import, Imported,
    Origin, Within,
};

use super::{at, built, nothing, open};
use crate::UnresolvedCall;

/// Returns `from <module> import <name>`, in the enclosure at `within`.
fn from(module: &str, name: &str, within: Option<u32>) -> Import {
    Import {
        imported: Imported::Name {
            origin: Origin::Absolute {
                module: module.to_owned(),
            },
            name: name.to_owned(),
            alias: None,
        },
        place: at(1),
        within,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns a definition of `name` by `defined`, in the enclosure at
/// `within`.
fn defines(name: &str, defined: Defined, within: Option<u32>) -> Definition {
    Definition {
        defined,
        name: name.to_owned(),
        place: at(1),
        within,
    }
}

/// Returns the facts of `pkg/models.py`: a `def` at its top of each name
/// of `NAMES`, `import_one` also imported from `importlib` at its top,
/// `import_two` in a `try`, `import_three` bound by an assignment under an
/// `if`, and `import_four` imported in a function.
fn models() -> Facts {
    let mut models = nothing();
    models.enclosures = [
        Within::Guard(Guard::Try(Clause::Try { finally: false })),
        Within::Guard(Guard::If),
        Within::Body(Body::Function {
            name: "late".to_owned(),
        }),
    ]
    .into_iter()
    .map(|within| Enclosure {
        within,
        inside: None,
    })
    .collect();
    models.definitions = NAMES
        .into_iter()
        .chain(["patch", "late"])
        .map(|name| defines(name, Defined::Function, None))
        .chain([defines("import_three", Defined::Assignment, Some(1))])
        .collect();
    models.imports = vec![
        from("importlib", "import_one", None),
        from("importlib", "import_two", Some(0)),
        from("importlib", "import_four", Some(2)),
    ];
    models
}

/// The names that `app.py` imports from `pkg.models`.
const NAMES: [&str; 6] = [
    "resolve_name",
    "import_one",
    "import_two",
    "import_three",
    "import_four",
    "import_five",
];

/// A call by a name alone that its file binds by imports alone, every one from a module of the codebase whose file defines the name itself, by a `def` or a `class` at its top, and binds it no other way, names the codebase's own function and loads nothing by its name: it is not unresolved and asks for nothing. Any other binding of the name rules that out, in the module, under a guard, in a function, by an import or an assignment, and in the caller: `CPython` 3.15.2 then runs the library's function, which loads the name that it is given.
///
/// Scenario: `pkg/models.py` defines at its top `resolve_name`, `patch`, `import_one`, `import_two`, `import_three`, `import_four` and `import_five` by a `def`; it also imports `import_one` from `importlib` at its top, imports `import_two` from `importlib` in a `try`, binds `import_three` by an assignment under an `if`, and imports `import_four` from `importlib` in a function. `pkg/plugins/a.py` binds `patch` by an assignment. `app.py` imports from `pkg.models` `resolve_name`, `import_one`, `import_two`, `import_three`, `import_four` and `import_five`, which it also binds itself by an assignment, `patch` from `pkg.plugins.a` and `import_module` from `importlib`, and calls each given any string, on lines 3 to 10. Its graph is linked beside the files of `FILES`.
///
/// Expected behavior:
/// - the calls of lines 4 to 10 are unresolved;
/// - the call of line 3, `resolve_name`, is not.
#[test]
fn a_call_of_the_codebase_s_own_function_named_as_the_library_s_loads_nothing() {
    let mut plugin = nothing();
    plugin.definitions = vec![defines("patch", Defined::Assignment, None)];
    let mut app = nothing();
    app.imports = NAMES
        .into_iter()
        .map(|name| from("pkg.models", name, None))
        .chain([
            from("pkg.plugins.a", "patch", None),
            from("importlib", "import_module", None),
        ])
        .collect();
    app.definitions = vec![defines("import_five", Defined::Assignment, None)];
    let called: Vec<&str> = NAMES
        .into_iter()
        .chain(["patch", "import_module"])
        .collect();
    app.calls = called
        .iter()
        .zip(3..)
        .map(|(name, line)| {
            let line = NonZeroU32::new(line).unwrap();
            Call {
                callee: Callee::ImportModule,
                called: Some((*name).to_owned()),
                start: None,
                value: open(""),
                place: at(line.get()),
                last: line,
                within: None,
            }
        })
        .collect();

    let found = built(
        &app,
        &[("pkg/models.py", &models()), ("pkg/plugins/a.py", &plugin)],
    )
    .unresolved_calls();

    let expected: Vec<UnresolvedCall> = called
        .iter()
        .zip(3..)
        .skip(1)
        .map(|(name, line)| UnresolvedCall {
            file: "app.py".to_owned(),
            line: NonZeroU32::new(line).unwrap(),
            called: (*name).to_owned(),
        })
        .collect();
    assert_eq!(found, expected);
}
