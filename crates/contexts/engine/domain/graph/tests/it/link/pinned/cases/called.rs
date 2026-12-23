// SPDX-License-Identifier: MIT OR Apache-2.0
//! The case of the pin written by hand of what calls that name modules
//! load.

use std::num::NonZeroU32;

use facts::{Anchor, Call, Callee, Facts, Place, Pragma, Values};

use super::super::Input;
use super::{case, holding, module};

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
/// `tests/test_app.py`, and programs by `-m` of `pkg.0001-x` and of
/// `pkg.no-file`, neither unresolved; and it imports twice a module of any
/// name, on line 16 beside a declaration that lists `pkg.plugins.a` and an
/// outside package, which settles the call, and on line 17 beside one that
/// lists `pkg.models` and `pkg.typo`, which gives nothing, and leaves it
/// unresolved; it imports a module of `httpx` by its name, patches a name of
/// `requests` and looks `ujson` up, none of which the codebase holds; it
/// gives `resolve_name` and `patch` each a text that Python refuses for what
/// follows its `:`, which loads nothing;
/// `pkg.plugins.a` imports `pkg.models` by
/// `__import__` of a relative name, and by another a name above the top of
/// its package, unresolved.
pub(super) fn of_calls() -> Input {
    let none = || holding(&[], &[]);
    let known = |text: &str| Values::Known(vec![text.to_owned()]);
    let open = || Values::Open {
        prefix: "pkg.plugins.".to_owned(),
        suffix: String::new(),
    };
    let any = || Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };
    let mut app = calling(
        holding(&[module("pkg.plugins")], &[]),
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
            (Callee::Program, None, known("pkg.0001-x.__main__")),
            (Callee::Program, None, known("pkg.no-file.__main__")),
            (Callee::ImportModule, None, any()),
            (Callee::ImportModule, None, any()),
            (Callee::ImportModule, None, known("httpx.client")),
            (Callee::Patch, None, known("requests.get")),
            (Callee::FindSpec, None, known("ujson")),
            (Callee::ResolveName, None, known("pkg.models:8000/x")),
            (Callee::Patch, None, known("https://a.b/c.d")),
        ],
    );
    let declare = |arguments: [&str; 2], line: u32| Pragma {
        tool: "ordy".to_owned(),
        verb: "loads".to_owned(),
        arguments: arguments.map(str::to_owned).into(),
        place: Place {
            line: NonZeroU32::MIN.saturating_add(line - 1),
            column: NonZeroU32::MIN,
        },
    };
    app.pragmas = vec![
        declare(["pkg.plugins.a", "yaml"], 16),
        declare(["pkg.models", "pkg.typo"], 17),
    ];
    app.pragmas_within = vec![None; 2];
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
            ("pkg/models.py", none()),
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
