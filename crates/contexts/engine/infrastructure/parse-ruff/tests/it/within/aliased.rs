// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard for types only where its test reads `TYPE_CHECKING` from a
//! name that an import binds to `typing` or `typing_extensions` under
//! another name, as `import typing as t`, or from the name that an
//! assignment of `False` binds. Each expected answer is read off the source
//! by Python's own rule: the module's `TYPE_CHECKING` is false while the
//! module loads, and so is `False`, so such a branch never runs, and any
//! other test, or a name bound again, may run its branch.

use facts::{Guard, Within};

use super::within;
use crate::given::{function, guard, read, stands};

/// Returns what the import of `a` in `source` stands in, from the outside in.
fn stood(source: &str) -> Vec<(String, Vec<Within>)> {
    stands(&read(source))
        .into_iter()
        .filter(|(name, _)| name == "a")
        .collect()
}

/// The attribute `TYPE_CHECKING` of a name that an import binds to `typing` or `typing_extensions` under another name is the guard, as is the name that an assignment of `False` binds.
///
/// Scenario: the members are six files that each import `a` under the test: `if t.TYPE_CHECKING:` after `import typing as t`; `if te.TYPE_CHECKING:` after `import typing_extensions as te`; an `elif t.TYPE_CHECKING:` after `import typing as t`; the test in a function `f` after the alias's import at the top, and in a function `f` that imports the alias itself; and `if TYPE_CHECKING:` after `TYPE_CHECKING = False`.
///
/// Expected behavior:
/// - at the top, `a` stands in `TypeChecking` alone;
/// - in `f`, it stands in `f` and `TypeChecking`.
#[test]
fn the_attribute_of_a_name_bound_to_typing_under_another_name_is_the_guard() {
    let checking = vec![guard(Guard::TypeChecking)];
    let in_f = vec![function("f"), guard(Guard::TypeChecking)];
    let members = [
        (
            "import typing as t\nif t.TYPE_CHECKING:\n    import a\n",
            &checking,
        ),
        (
            "import typing_extensions as te\nif te.TYPE_CHECKING:\n    import a\n",
            &checking,
        ),
        (
            "import typing as t\nif x:\n    pass\nelif t.TYPE_CHECKING:\n    import a\n",
            &checking,
        ),
        (
            "import typing as t\ndef f():\n    if t.TYPE_CHECKING:\n        import a\n",
            &in_f,
        ),
        (
            "def f():\n    import typing as t\n    if t.TYPE_CHECKING:\n        import a\n",
            &in_f,
        ),
        (
            "TYPE_CHECKING = False\nif TYPE_CHECKING:\n    import a\n",
            &checking,
        ),
    ];

    for (source, expected) in members {
        assert_eq!(stood(source), [within("a", expected.clone())], "{source:?}");
    }
}

/// A test that is not, whole, the attribute of a name still bound to the module is no guard for types only, and its branch is read as one that runs.
///
/// Scenario: the members are five files that each import `a` under the test. Four first `import typing as t`: `if not t.TYPE_CHECKING:`; `if t.TYPE_CHECKING and x:`; `if t.TYPE_CHECKING:` after `t = other`, which binds the name again; and the test in a function `f` whose parameter is `t`. The fifth writes `TYPE_CHECKING = False`, then `TYPE_CHECKING = True`, then `if TYPE_CHECKING:`.
///
/// Expected behavior:
/// - at the top, `a` stands in an `if` alone, and in `f` in `f` and an `if`.
#[test]
fn a_test_that_is_not_the_attribute_of_a_name_still_bound_to_the_module_is_no_guard() {
    let runs = vec![guard(Guard::If)];
    let in_f = vec![function("f"), guard(Guard::If)];
    let members = [
        (
            "import typing as t\nif not t.TYPE_CHECKING:\n    import a\n",
            &runs,
        ),
        (
            "import typing as t\nif t.TYPE_CHECKING and x:\n    import a\n",
            &runs,
        ),
        (
            "import typing as t\nt = other\nif t.TYPE_CHECKING:\n    import a\n",
            &runs,
        ),
        (
            "import typing as t\ndef f(t):\n    if t.TYPE_CHECKING:\n        import a\n",
            &in_f,
        ),
        (
            "TYPE_CHECKING = False\nTYPE_CHECKING = True\nif TYPE_CHECKING:\n    import a\n",
            &runs,
        ),
    ];

    for (source, expected) in members {
        assert_eq!(stood(source), [within("a", expected.clone())], "{source:?}");
    }
}
