// SPDX-License-Identifier: MIT OR Apache-2.0
//! A function that loads modules, called by its name alone: the library's
//! where the file imports the name, from whatever module, through `global`
//! and `nonlocal` too, or binds it nowhere, and another function where the
//! file defines it itself, or imports it only from a module that holds
//! another function by that name (2.83); and an argument that is an item
//! looked up in a mapping that the module binds once (2.69).

use facts::{Callee, Facts, Values};

use crate::given::read;

/// Returns any string, the value of an argument that is not worked out.
fn any() -> Values {
    Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    }
}

/// Returns the known strings `strings`.
fn known(strings: &[&str]) -> Values {
    Values::Known(strings.iter().map(|text| (*text).to_owned()).collect())
}

/// Returns each call of `facts` as its callee, what is called and its
/// value, in the order of where they start.
fn calls(facts: &Facts) -> Vec<(Callee, Option<&str>, &Values)> {
    facts
        .calls
        .iter()
        .map(|call| (call.callee, call.called.as_deref(), &call.value))
        .collect()
}

/// A function called by its name alone is the library's where the file binds the name by an import, from whatever module, as from one that re-exports it, or where nothing binds it, as a builtin's name is.
///
/// Scenario: a file writes `from pkgutil import resolve_name`, `from mylib import import_module`, `from .helpers import find_spec`, and a `try` of `from unittest.mock import patch` whose `except ImportError:` defines `patch` itself, then calls `resolve_name("pkg.a:b")`, `import_module("pkg.c")`, `find_spec("pkg.f")`, `patch("pkg.d.e")`, `__import__("pkg.g")` and `importorskip("numpy")`; and in a function that binds `from helpers.listing import iter_modules`, calls `iter_modules(path, "pkg.i.")`.
///
/// Expected behavior:
/// - each of the seven calls is kept, with its one known string: the module that the name is imported from is not read.
#[test]
fn a_function_that_the_file_imports_from_any_module_is_the_library_s() {
    let source = "from pkgutil import resolve_name\nfrom mylib import import_module\nfrom .helpers import find_spec\ntry:\n    from unittest.mock import patch\nexcept ImportError:\n    def patch(target):\n        pass\nresolve_name(\"pkg.a:b\")\nimport_module(\"pkg.c\")\nfind_spec(\"pkg.f\")\npatch(\"pkg.d.e\")\n__import__(\"pkg.g\")\nimportorskip(\"numpy\")\ndef listed(path):\n    from helpers.listing import iter_modules\n    iter_modules(path, \"pkg.i.\")\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [
            (
                Callee::ResolveName,
                Some("resolve_name"),
                &known(&["pkg.a:b"])
            ),
            (
                Callee::ImportModule,
                Some("import_module"),
                &known(&["pkg.c"])
            ),
            (Callee::FindSpec, Some("find_spec"), &known(&["pkg.f"])),
            (Callee::Patch, Some("patch"), &known(&["pkg.d.e"])),
            (Callee::Import, Some("__import__"), &known(&["pkg.g"])),
            (
                Callee::ImportOrSkip,
                Some("importorskip"),
                &known(&["numpy"])
            ),
            (
                Callee::IterModules,
                Some("iter_modules"),
                &known(&["pkg.i."])
            ),
        ]
    );
}

/// A function called by its name alone that the file defines itself, by a `def`, a class, an assignment, a parameter or a loop, and binds by no import, is another function: it is not kept.
///
/// Scenario: a file writes `def patch(target): ...`, `class find_spec: ...` and `import_module = make()`, then calls `patch("pkg.d.e")`, `find_spec("pkg.f")`, `import_module("pkg.c")` and `__import__("pkg.g")`; in a function whose parameter is `walk_packages`, calls `walk_packages(path, "pkg.h.")`; in a loop over `loaders` as `resolve_name`, calls `resolve_name("pkg.a:b")`; and in a function that defines its own `importorskip`, beside the module's `from pytest import importorskip`, calls `importorskip("numpy")`.
///
/// Expected behavior:
/// - `__import__`, which nothing binds, is kept;
/// - the other five calls are not.
#[test]
fn a_function_that_the_file_defines_itself_is_another_function() {
    let source = "from pytest import importorskip\ndef patch(target):\n    pass\nclass find_spec:\n    pass\nimport_module = make()\npatch(\"pkg.d.e\")\nfind_spec(\"pkg.f\")\nimport_module(\"pkg.c\")\n__import__(\"pkg.g\")\ndef walk(walk_packages, path):\n    walk_packages(path, \"pkg.h.\")\nfor resolve_name in loaders:\n    resolve_name(\"pkg.a:b\")\ndef skipped():\n    def importorskip(name):\n        pass\n    importorskip(\"numpy\")\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [(Callee::Import, Some("__import__"), &known(&["pkg.g"]))]
    );
}

/// `resolve_name` imported from `importlib.util`, which holds a function by that name that reads a relative name and imports nothing, is another function; imported from `pkgutil` too, it may be `pkgutil`'s.
///
/// Scenario: a file writes `from importlib.util import resolve_name` and calls `resolve_name(".sub", "pkg")` and `resolve_name(name, package)`; another writes a `try` of `from pkgutil import resolve_name` whose `except ImportError:` writes `from importlib.util import resolve_name`, and calls `resolve_name("pkg.a:b")`.
///
/// Expected behavior:
/// - the first file keeps no call, and so none that linking reads as unresolved;
/// - the second keeps `resolve_name` of `pkg.a:b`.
#[test]
fn resolve_name_imported_from_importlib_util_is_another_function() {
    let relative = read(
        "from importlib.util import resolve_name\nresolve_name(\".sub\", \"pkg\")\ndef absolute(name, package):\n    return resolve_name(name, package)\n",
    );
    let either = read(
        "try:\n    from pkgutil import resolve_name\nexcept ImportError:\n    from importlib.util import resolve_name\nresolve_name(\"pkg.a:b\")\n",
    );

    assert_eq!(calls(&relative), []);
    assert_eq!(
        calls(&either),
        [(
            Callee::ResolveName,
            Some("resolve_name"),
            &known(&["pkg.a:b"])
        )]
    );
}

/// A function that the file imports in a function under `global` or `nonlocal` is bound so in the module's scope or the enclosing function's, as an import still: it is the library's.
///
/// Scenario: a file defines `_setup()`, which declares `global import_module` and writes `from importlib import import_module`, calls it, and then calls `import_module("helpers")` and, in a function given `name`, `import_module(name)`; another defines `outer()`, which binds `find_spec = None` and holds `inner()`, which declares `nonlocal find_spec` and writes `from importlib.util import find_spec`, and then calls `inner()` and `find_spec("helpers")`.
///
/// Expected behavior:
/// - the first file keeps `import_module` of `helpers` and of any string, which linking reads as unresolved;
/// - the second keeps `find_spec` of `helpers`.
#[test]
fn a_function_imported_under_global_or_nonlocal_is_the_library_s() {
    let global = read(
        "def _setup():\n    global import_module\n    from importlib import import_module\n_setup()\nimport_module(\"helpers\")\ndef load(name):\n    return import_module(name)\n",
    );
    let nonlocal = read(
        "def outer():\n    find_spec = None\n    def inner():\n        nonlocal find_spec\n        from importlib.util import find_spec\n    inner()\n    find_spec(\"helpers\")\nouter()\n",
    );

    assert_eq!(
        calls(&global),
        [
            (
                Callee::ImportModule,
                Some("import_module"),
                &known(&["helpers"])
            ),
            (Callee::ImportModule, Some("import_module"), &any()),
        ]
    );
    assert_eq!(
        calls(&nonlocal),
        [(Callee::FindSpec, Some("find_spec"), &known(&["helpers"]))]
    );
}

/// A name declared `nonlocal` lands in the nearest function around that binds it itself, as Python finds it, and is bound there alone: a function beyond it, that defines the name itself, keeps its own.
///
/// Scenario: a file defines `outer()`, which defines its own `import_module` and holds `middle()`, which binds `import_module = None` and holds `inner()`, which declares `nonlocal import_module` and writes `from importlib import import_module`; `middle()` calls `inner()` and then `import_module("a_mod")`, and `outer()` calls `middle()` and then `import_module("helpers")`. `CPython` 3.15.2 ran it with both modules beside it and loaded `a_mod` alone.
///
/// Expected behavior:
/// - `middle()`'s call is kept, as `import_module` of `a_mod`;
/// - `outer()`'s own function's call is not kept.
#[test]
fn a_name_declared_nonlocal_is_bound_only_where_it_lands() {
    let source = "def outer():\n    def import_module(name):\n        return name\n    def middle():\n        import_module = None\n        def inner():\n            nonlocal import_module\n            from importlib import import_module\n        inner()\n        import_module(\"a_mod\")\n    middle()\n    import_module(\"helpers\")\nouter()\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [(
            Callee::ImportModule,
            Some("import_module"),
            &known(&["a_mod"])
        )]
    );
}

/// An item looked up in a mapping that the module binds once, at its top, to a dict written in place, and that the file changes nowhere, reads as each of its values, `.get`'s default too, and an element at a place of each value that is a tuple with no starred element up to it; a mapping that the file changes, a value that is no string, and a tuple with a starred element up to the place, are not worked out. `CPython` 3.15.2 loads the one value looked up: `pkg.row_d` for `SPREAD["a"][1]`, whose star holds nothing.
///
/// Scenario: a file binds `HOMES = {"deal": "pkg.deal", "lead": "pkg.lead"}`, `ROWS` to two tuples whose first elements are `"pkg.row_a"` and `"pkg.row_b"` and second `"pkg.alt_a"` and `"pkg.alt_b"`, `SPREAD` to one tuple `(*PREFIX, "pkg.row_c", "pkg.row_d")`, `STORED` and then `STORED["y"] = "pkg.y"`, `GROWN` and then `GROWN.update(w="pkg.w")`, and `MIXED`, one of whose values is `2`; in a function given `kind` it calls `importlib.import_module` given `HOMES[kind]`, `HOMES.get(kind, "pkg.default")`, `HOMES.get(kind)`, `ROWS[kind][0]`, `ROWS[kind][1]`, `ROWS.get(kind, ("pkg.none", "", False))[0]`, `SPREAD[kind][1]`, `STORED[kind]`, `GROWN[kind]`, `MIXED[kind]`, and `home` bound to `HOMES[kind]`.
///
/// Expected behavior:
/// - `HOMES[kind]`, `HOMES.get(kind)` and `home` are each `pkg.deal` and `pkg.lead`, the default `pkg.default` with them;
/// - `ROWS[kind][0]` is `pkg.row_a` and `pkg.row_b`, the default's `pkg.none` with them, and `ROWS[kind][1]` is `pkg.alt_a` and `pkg.alt_b`;
/// - `SPREAD`'s, `STORED`'s, `GROWN`'s and `MIXED`'s are any string.
#[test]
fn an_item_of_a_mapping_that_the_file_changes_nowhere_is_each_of_its_values() {
    let source = "import importlib\nfrom unittest.mock import patch\nHOMES = {\"deal\": \"pkg.deal\", \"lead\": \"pkg.lead\"}\nROWS = {\"a\": (\"pkg.row_a\", \"pkg.alt_a\", False), \"b\": (\"pkg.row_b\", \"pkg.alt_b\", True)}\nPREFIX = ()\nSPREAD = {\"a\": (*PREFIX, \"pkg.row_c\", \"pkg.row_d\")}\nSTORED = {\"x\": \"pkg.x\"}\nSTORED[\"y\"] = \"pkg.y\"\nGROWN = {\"z\": \"pkg.z\"}\nGROWN.update(w=\"pkg.w\")\nMIXED = {\"m\": \"pkg.m\", \"n\": 2}\ndef load(kind):\n    importlib.import_module(HOMES[kind])\n    importlib.import_module(HOMES.get(kind, \"pkg.default\"))\n    importlib.import_module(HOMES.get(kind))\n    importlib.import_module(ROWS[kind][0])\n    importlib.import_module(ROWS[kind][1])\n    importlib.import_module(ROWS.get(kind, (\"pkg.none\", \"\", False))[0])\n    importlib.import_module(SPREAD[kind][1])\n    importlib.import_module(STORED[kind])\n    importlib.import_module(GROWN[kind])\n    importlib.import_module(MIXED[kind])\n    home = HOMES[kind]\n    importlib.import_module(home)\n";

    let facts = read(source);

    let values: Vec<&Values> = calls(&facts)
        .into_iter()
        .map(|(_, _, value)| value)
        .collect();
    assert_eq!(
        values,
        [
            &known(&["pkg.deal", "pkg.lead"]),
            &known(&["pkg.deal", "pkg.default", "pkg.lead"]),
            &known(&["pkg.deal", "pkg.lead"]),
            &known(&["pkg.row_a", "pkg.row_b"]),
            &known(&["pkg.alt_a", "pkg.alt_b"]),
            &known(&["pkg.none", "pkg.row_a", "pkg.row_b"]),
            &any(),
            &any(),
            &any(),
            &any(),
            &known(&["pkg.deal", "pkg.lead"]),
        ]
    );
}

/// The files of [`a_mapping_that_another_name_or_object_may_change_is_not_read`], each by a name, that change the mapping that they look up, or look it up by a starred `.get`.
const CHANGED: [(&str, &str); 17] = [
    (
        "chained",
        "import importlib\nM = N = {\"a\": \"pkg.a\"}\nN[\"b\"] = \"pkg.b\"\ndef load(kind):\n    importlib.import_module(M[kind])\n",
    ),
    (
        "held",
        "import importlib\nM = holder.table = {\"a\": \"pkg.a\"}\nholder.table[\"b\"] = \"pkg.b\"\ndef load(kind):\n    importlib.import_module(M[kind])\n",
    ),
    (
        "imported",
        "import importlib\nimport pkg.alias as me\nM = {\"a\": \"pkg.a\"}\nme.M[\"b\"] = \"pkg.b\"\ndef load(kind):\n    importlib.import_module(M[kind])\n",
    ),
    (
        "own",
        "import importlib, sys\nX = \"pkg.x\"\nM = {\"a\": \"pkg.a\"}\nsys.modules[__name__].M[\"b\"] = \"pkg.b\"\ndef load(kind):\n    importlib.import_module(M[kind])\n    importlib.import_module(X)\n",
    ),
    (
        "starred",
        "import importlib\nY = {\"a\": \"pkg.a\"}\nARGS = (\"zz\", \"pkg.default\")\nimportlib.import_module(Y.get(*ARGS))\n",
    ),
    (
        "self_update",
        "import importlib\nimport pkg.own as me\nM = {\"a\": \"pkg.a\"}\nme.M.update({\"b\": \"pkg.b\"})\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "self_ior",
        "import importlib\nimport pkg.own as me\nM = {\"a\": \"pkg.a\"}\nme.M |= {\"b\": \"pkg.b\"}\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "self_rebind",
        "import importlib\nimport pkg.own as me\nM = {\"a\": \"pkg.a\"}\nme.M = {\"a\": \"pkg.a\", \"b\": \"pkg.b\"}\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "getattr_self",
        "import importlib\nimport pkg.own as me\nM = {\"a\": \"pkg.a\"}\ngetattr(me, \"M\")[\"b\"] = \"pkg.b\"\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "self_dict",
        "import importlib\nimport pkg.own as me\nM = {\"a\": \"pkg.a\"}\nme.__dict__[\"M\"][\"b\"] = \"pkg.b\"\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "self_passed",
        "import importlib\nimport pkg.own as me\nM = {\"a\": \"pkg.a\"}\ndef grow(table):\n    table[\"b\"] = \"pkg.b\"\ngrow(me.M)\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "from_self",
        "import importlib\nM = {\"a\": \"pkg.a\"}\nfrom pkg.own import M as N\nN[\"b\"] = \"pkg.b\"\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "self_from_relative",
        "import importlib\nM = {\"a\": \"pkg.a\"}\nfrom .own import M as N\nN[\"b\"] = \"pkg.b\"\ndef load(kind):\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "sysmod_update",
        "import importlib, sys\nX = \"pkg.x\"\nM = {\"a\": \"pkg.a\"}\nsys.modules[__name__].M.update(b=\"pkg.b\")\ndef load(kind):\n    importlib.import_module(X)\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "sysmod_setdefault",
        "import importlib, sys\nX = \"pkg.x\"\nM = {\"a\": \"pkg.a\"}\nsys.modules[__name__].M.setdefault(\"b\", \"pkg.b\")\ndef load(kind):\n    importlib.import_module(X)\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "sysmod_alias_read",
        "import importlib, sys\nX = \"pkg.x\"\nM = {\"a\": \"pkg.a\"}\nN = sys.modules[__name__].M\nN[\"b\"] = \"pkg.b\"\ndef load(kind):\n    importlib.import_module(X)\n    return importlib.import_module(M[kind])\n",
    ),
    (
        "mangled",
        "import importlib\nimport pkg.own as me\n_C__M = {\"a\": \"pkg.a\"}\nclass C:\n    me.__M[\"b\"] = \"pkg.b\"\ndef load(kind):\n    return importlib.import_module(_C__M[kind])\n",
    ),
];

/// A mapping that the file may change otherwise than through its own name's reads is not read: a name assigned with another, `M = N = {...}`; a name that the file writes in another role than its binding and the reads of it, as an attribute of any object, as a class's private name renames it, as the literal name given to a bare `getattr` and its kin, or as a name that a `from` import takes, through which the module itself may change it; and `.get` given a starred argument, which may hold the default. Any attribute of the module that `sys.modules` gives, and any `__dict__`, may bind every name of the module. `CPython` 3.15.2 loads `pkg.b` in each file that changes the mapping, and `pkg.default` for the starred `.get`.
///
/// Scenario: files that call `importlib.import_module(M[kind])` where `M = N = {"a": "pkg.a"}` and then `N["b"] = "pkg.b"`, or `M = holder.table = {...}` and then `holder.table["b"] = "pkg.b"`; where `import pkg.alias as me` and then `me.M["b"] = "pkg.b"`; where `sys.modules[__name__].M["b"] = "pkg.b"`, beside `import_module(X)` of `X = "pkg.x"`; a file that calls `import_module(Y.get(*ARGS))`; and the files that import their own module `pkg.own` as `me` and then call `me.M.update(...)`, write `me.M |= {...}`, `me.M = {...}`, `getattr(me, "M")["b"] = ...` or `me.__dict__["M"]["b"] = ...`, or pass `me.M` to a function that sets an item; that take `M` from `pkg.own`, or from `.own`, as `N`, and set `N["b"]`; that call `sys.modules[__name__].M.update(...)` or `.setdefault(...)`, or bind `N = sys.modules[__name__].M`, beside `import_module(X)`; and whose class `C` sets `me.__M["b"]`, read as `_C__M`, the mapping looked up.
///
/// Expected behavior:
/// - each call is kept as `import_module` of any string;
/// - the mapping is refused where it is assigned with another name (`chained`, `held`), where its name is an attribute (`imported`, `self_update`, `self_ior`, `self_rebind`, `self_passed`, and `mangled` as `C` renames `__M`), the literal name given to `getattr` (`getattr_self`), or a name that a `from` import takes (`from_self`, `self_from_relative`), and where `.get` is given a starred argument (`starred`);
/// - the module's names, `X` among them, are any string where the file reads an attribute of the module that `sys.modules` gives (`own`, `sysmod_update`, `sysmod_setdefault`, `sysmod_alias_read`) or a `__dict__` (`self_dict`).
#[test]
fn a_mapping_that_another_name_or_object_may_change_is_not_read() {
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };

    for (name, source) in CHANGED {
        let facts = read(source);
        let values: Vec<&Values> = calls(&facts)
            .into_iter()
            .map(|(_, _, value)| value)
            .collect();
        assert!(!values.is_empty(), "{name}");
        assert!(
            values.iter().all(|value| **value == any),
            "{name}: {values:?}"
        );
    }
}

/// A lookup joins the mapping's values once, spending the fuel that they weigh once, so that the file's other strings are still folded after it.
///
/// Scenario: a file binds a mapping `M` of sixty values `pkg.mod_000` to `pkg.mod_059`, and in a function calls `importlib.import_module(M[kind])` and then `importlib.import_module("pkg.later")`.
///
/// Expected behavior:
/// - the first call is kept as `import_module` of the sixty values;
/// - the second as `import_module` of `pkg.later`.
#[test]
fn a_large_mapping_looked_up_leaves_the_fuel_for_the_file_s_other_strings() {
    let entries: Vec<String> = (0..60)
        .map(|at| format!("\"k{at:03}\": \"pkg.mod_{at:03}\""))
        .collect();
    let entries = entries.join(", ");
    let source = format!(
        "import importlib\nM = {{{entries}}}\ndef load(kind):\n    importlib.import_module(M[kind])\n    importlib.import_module(\"pkg.later\")\n"
    );
    let names: Vec<String> = (0..60).map(|at| format!("pkg.mod_{at:03}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();

    let facts = read(&source);

    let values: Vec<&Values> = calls(&facts)
        .into_iter()
        .map(|(_, _, value)| value)
        .collect();
    assert_eq!(values, [&known(&names), &known(&["pkg.later"])]);
}

/// A lookup reads at most a width's values, 100: past them it is any string.
///
/// Scenario: a file binds a mapping `M` of 101 values and calls `importlib.import_module(M[kind])` in a function.
///
/// Expected behavior:
/// - the call is kept as `import_module` of any string.
#[test]
fn a_lookup_of_more_than_a_width_s_values_is_any_string() {
    let entries: Vec<String> = (0..101)
        .map(|at| format!("\"k{at:03}\": \"pkg.mod_{at:03}\""))
        .collect();
    let entries = entries.join(", ");
    let source = format!(
        "import importlib\nM = {{{entries}}}\ndef load(kind):\n    importlib.import_module(M[kind])\n"
    );
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };

    let facts = read(&source);

    let values: Vec<&Values> = calls(&facts)
        .into_iter()
        .map(|(_, _, value)| value)
        .collect();
    assert_eq!(values, [&any]);
}
