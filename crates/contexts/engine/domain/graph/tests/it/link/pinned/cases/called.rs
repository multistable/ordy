// SPDX-License-Identifier: MIT OR Apache-2.0
//! The case of the pin written by hand of what calls that name modules
//! load.

use std::num::NonZeroU32;

use facts::{Anchor, Call, Callee, Defined, Facts, Place, Values};

use super::super::Input;
use super::{case, from, holding, module};

/// Returns `facts` with a call of each callee of `calls`, after its anchor
/// and of its value, one to a line from line 3.
fn calling(mut facts: Facts, calls: Vec<(Callee, Option<Anchor>, Values)>) -> Facts {
    for (line, (callee, start, value)) in (2..).zip(calls) {
        let line = NonZeroU32::MIN.saturating_add(line);
        facts.calls.push(Call {
            callee,
            called: None,
            start,
            value,
            place: Place {
                line,
                column: NonZeroU32::MIN,
            },
            last: line,
            within: None,
        });
    }
    facts
}

/// Returns the case written by hand of what calls that name modules load
/// (2.83 to 2.86): `app` lists the modules of `pkg.plugins` by
/// `walk_packages` on the path of the package that it imports and by
/// `iter_modules` on an open prefix, and imports `pkg.models` by
/// `import_module`, `patch`, `patch` of a target with a `:` and
/// `resolve_name`, and a plugin by an open name, and imports the module of
/// a name that is no identifier, `pkg.0001-x`, which a file bears, and
/// `pkg.no-file`, which none does, unresolved; it runs a program by `-m`
/// of `pkg.plugins`, whose `__main__` no file holds, and a child pytest of
/// `tests/test_app.py`; it calls `resolve_name`, imported from
/// `pkg.models`, which defines it itself, and so loads nothing by it;
/// `pkg.plugins.a` imports `pkg.models` by `__import__` of a relative name,
/// and by another a name above the top of its package, unresolved.
pub(super) fn of_calls() -> Input {
    let none = || holding(&[], &[]);
    let known = |text: &str| Values::Known(vec![text.to_owned()]);
    let open = || Values::Open {
        prefix: "pkg.plugins.".to_owned(),
        suffix: String::new(),
    };
    let mut app = calling(
        holding(
            &[module("pkg.plugins"), from("pkg.models", "resolve_name")],
            &[],
        ),
        vec![
            (Callee::WalkPackages, Some(Anchor::Imported(0)), known(".")),
            (Callee::IterModules, None, open()),
            (Callee::ImportModule, None, known("pkg.models")),
            (Callee::ImportModule, None, open()),
            (Callee::Patch, None, known("pkg.models.Thing")),
            (Callee::Patch, None, known("pkg.models:Thing.attribute")),
            (Callee::ResolveName, None, known("pkg.models:Thing")),
            (Callee::ImportModule, None, known("pkg.0001-x")),
            (Callee::ImportModule, None, known("pkg.no-file")),
            (Callee::Program, None, known("pkg.plugins.__main__")),
            (Callee::Pytest, None, known("tests/test_app.py")),
        ],
    );
    let line = NonZeroU32::MIN.saturating_add(13);
    app.calls.push(Call {
        callee: Callee::ResolveName,
        called: Some("resolve_name".to_owned()),
        start: None,
        value: Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        },
        place: Place {
            line,
            column: NonZeroU32::MIN,
        },
        last: line,
        within: None,
    });
    let plugin = calling(
        none(),
        vec![
            (Callee::Import, None, known("..models")),
            (Callee::Import, None, known("...")),
        ],
    );
    case(
        vec![
            ("pkg/__init__.py", none()),
            (
                "pkg/models.py",
                holding(&[], &[(Defined::Function, "resolve_name", false)]),
            ),
            ("pkg/0001-x.py", none()),
            ("pkg/plugins/__init__.py", none()),
            ("pkg/plugins/a.py", plugin),
            ("tests/test_app.py", none()),
            ("app.py", app),
        ],
        &["."],
        Vec::new(),
    )
}
