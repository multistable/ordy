// SPDX-License-Identifier: MIT OR Apache-2.0
//! The code that a program runs: `exec`'s, the builtin's, of what
//! `compile` is given where `exec` runs it, or a program's `-c`, read as
//! the modules that it imports; `textwrap.dedent` of it folded first; and
//! a program whose code is not worked out or loads by a name any string.

use facts::{Call, Callee, Facts, Values};

use crate::given::read;

/// Returns any string, the value of a program that is not worked out.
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

/// Returns each call of `facts` as its callee, what is called, its line
/// and its value, in the order of where they start.
fn programs(facts: &Facts) -> Vec<(Callee, Option<String>, u32, Values)> {
    facts
        .calls
        .iter()
        .map(|call: &Call| {
            let called = call.called.clone();
            (
                call.callee,
                called,
                call.place.line.get(),
                call.value.clone(),
            )
        })
        .collect()
}

/// `exec`, the builtin's, by its name alone where nothing binds it or `builtins` does, or after `builtins`, given code is kept as a program of the modules that it imports, the code that `compile` is given where `exec` runs what it compiles; `compile` alone runs nothing and is not kept; code not worked out, or that imports by a relative name, which `exec` reads from its caller's package, is any string; code that does not parse runs nothing; `exec` and `compile` imported from another module are other functions.
///
/// Scenario: a file writes `exec("import pkg.a")`, `compile("from pkg import b", "<b>", "exec")`, `exec(compile("import pkg.c", "<c>", "exec"))` and `builtins.exec("import pkg.d")` on lines 2 to 5, and in a function given `code`, `exec(code)`, `exec("from . import x")` and `exec("import (")` on lines 7 to 9; another imports `compile` from `re` and `exec` from `mylib` and calls `compile("import pkg.e")` and `exec("import pkg.f")`; a third imports `exec` from `builtins` and calls `exec("import pkg.g")`.
///
/// Expected behavior:
/// - the first file keeps `exec` of `pkg.a`, of `pkg.c` and, as `builtins.exec`, of `pkg.d`; of any string on lines 7 and 8; and of no module on line 9;
/// - the second keeps nothing;
/// - the third keeps `exec` of `pkg.g`.
#[test]
fn exec_given_code_keeps_the_modules_that_it_imports_and_compile_alone_runs_nothing() {
    let source = "import builtins\nexec(\"import pkg.a\")\ncompile(\"from pkg import b\", \"<b>\", \"exec\")\nexec(compile(\"import pkg.c\", \"<c>\", \"exec\"))\nbuiltins.exec(\"import pkg.d\")\ndef run(code):\n    exec(code)\n    exec(\"from . import x\")\n    exec(\"import (\")\n";
    let other = "from re import compile\nfrom mylib import exec\ncompile(\"import pkg.e\")\nexec(\"import pkg.f\")\n";
    let builtin = "from builtins import exec\nexec(\"import pkg.g\")\n";

    let facts = read(source);
    let others = read(other);
    let builtins = read(builtin);

    let exec = |line, value: Values| (Callee::Program, Some("exec".to_owned()), line, value);
    assert_eq!(
        programs(&facts),
        [
            exec(2, known(&["pkg.a"])),
            exec(4, known(&["pkg.c"])),
            (
                Callee::Program,
                Some("builtins.exec".to_owned()),
                5,
                known(&["pkg.d"])
            ),
            exec(7, any()),
            exec(8, any()),
            exec(9, known(&[])),
        ]
    );
    let none: [(Callee, Option<String>, u32, Values); 0] = [];
    assert_eq!(programs(&others), none);
    assert_eq!(programs(&builtins), [exec(2, known(&["pkg.g"]))]);
}

/// A program whose code is not worked out, or that loads a module by its name otherwise than by an import statement or runs a program of its own, is any string, which linking reads as unresolved; code that does not parse runs nothing.
///
/// Scenario: in a function given `code`, a file writes on lines 3 to 7 `[sys.executable, "-c", code]`, `[sys.executable, "-c", "import ("]`, `[sys.executable, "-c", "import importlib; importlib.import_module('pkg.a')"]`, `[sys.executable, "-c", textwrap.dedent(code)]` and `[sys.executable, "-c", "import subprocess, sys; subprocess.run([sys.executable, '-c', 'import pkg.b'])"]`.
///
/// Expected behavior:
/// - line 4 is kept as a program of no module;
/// - lines 3, 5, 6 and 7 as programs of any string.
#[test]
fn a_program_whose_code_is_not_worked_out_or_loads_by_name_is_any_string() {
    let source = "import importlib, sys, textwrap\ndef run(code):\n    [sys.executable, \"-c\", code]\n    [sys.executable, \"-c\", \"import (\"]\n    [sys.executable, \"-c\", \"import importlib; importlib.import_module('pkg.a')\"]\n    [sys.executable, \"-c\", textwrap.dedent(code)]\n    [sys.executable, \"-c\", \"import subprocess, sys; subprocess.run([sys.executable, '-c', 'import pkg.b'])\"]\n";

    let facts = read(source);

    let program = |line, value| (Callee::Program, None, line, value);
    assert_eq!(
        programs(&facts),
        [
            program(3, any()),
            program(4, known(&[])),
            program(5, any()),
            program(6, any()),
            program(7, any()),
        ]
    );
}

/// `textwrap.dedent` of a known string, or `dedent` that the file imports from `textwrap`, is folded to each text that the string may be with the margin that its lines share taken off, so that a program's indented code is read as Python reads it; a function of another module's is not.
///
/// Scenario: a file binds `ONE` to `textwrap.dedent` of code indented by four spaces that imports `pkg.a` and `from pkg import b`, and `TWO` to `dedent`, imported from `textwrap`, of code indented by eight that imports `pkg.c` and, under an `if`, `pkg.d`, with a blank line between; then writes `[sys.executable, "-c", ONE]`, `[sys.executable, "-c", TWO]` and `[sys.executable, "-c", other("    import pkg.e")]` on lines 14 to 16, `other` the `dedent` of `mylib`.
///
/// Expected behavior:
/// - line 14 is kept as a program of `pkg.a` and `pkg.b`, line 15 of `pkg.c` and `pkg.d`;
/// - line 16 as a program of any string.
#[test]
fn dedent_of_a_known_string_is_read_without_the_margin_that_its_lines_share() {
    let source = "import sys, textwrap\nfrom textwrap import dedent\nfrom mylib import dedent as other\nONE = textwrap.dedent(\"\"\"\n    import pkg.a\n    from pkg import b\n\"\"\")\nTWO = dedent(\"\"\"\n        import pkg.c\n\n        if True:\n            import pkg.d\n\"\"\")\n[sys.executable, \"-c\", ONE]\n[sys.executable, \"-c\", TWO]\n[sys.executable, \"-c\", other(\"    import pkg.e\")]\n";

    let facts = read(source);

    let program = |line, value| (Callee::Program, None, line, value);
    assert_eq!(
        programs(&facts),
        [
            program(14, known(&["pkg.a", "pkg.b"])),
            program(15, known(&["pkg.c", "pkg.d"])),
            program(16, any()),
        ]
    );
}

/// Code is a `str`, whose declaration of an encoding Python does not read: code that declares one is read as its text, by `exec` and by `-c`.
///
/// Scenario: a file calls `exec("# -*- coding: latin-1 -*-\nimport pkg.a")` on line 2, and writes `[sys.executable, "-c", "# coding: nonesuch\nimport pkg.b"]` on line 3.
///
/// Expected behavior:
/// - line 2 is kept as `exec` of `pkg.a`, line 3 as a program of `pkg.b`.
#[test]
fn code_that_declares_an_encoding_is_read_as_its_text() {
    let source = "import sys\nexec(\"# -*- coding: latin-1 -*-\\nimport pkg.a\")\n[sys.executable, \"-c\", \"# coding: nonesuch\\nimport pkg.b\"]\n";

    let facts = read(source);

    assert_eq!(
        programs(&facts),
        [
            (
                Callee::Program,
                Some("exec".to_owned()),
                2,
                known(&["pkg.a"])
            ),
            (Callee::Program, None, 3, known(&["pkg.b"])),
        ]
    );
}

/// `exec` given globals built in place whose `__builtins__` is an empty dict loads nothing: its import statements find no `__import__`, as `CPython` 3.15.2 raises `ImportError: __import__ not found`. Globals with `**`, a starred argument, whose `__builtins__` holds anything, or with another key whose folding may be `__builtins__`, which gives them again, are read as before; a key that `+=` grows from `"_fn"` never is.
///
/// Scenario: a file calls on lines 2 to 5 `exec("import pkg.a", {"__builtins__": {}})`, `exec("import pkg.b", {"__builtins__": {}, "x": 1}, {})`, `exec("import pkg.c", {"__builtins__": {}, **extra})` and `exec("import pkg.d", globals={"__builtins__": {"__import__": __import__}})`; binds `KEY = "__builtins__"` and calls `exec("import pkg.e", {"__builtins__": {}, KEY: __builtins__})` on line 7 and `exec("import pkg.f", {"__builtins__": {}, f"__builtins__": __builtins__})` on line 8; calls `exec(*SOURCE, {"__builtins__": {}})` on line 10, `SOURCE` holding the code and globals of its own; and in a function binds `fn_name = "_fn"`, grows it by `fn_name += "_"` in a loop, and calls `exec("import pkg.h", {"__builtins__": {}, fn_name: fn})` on line 15.
///
/// Expected behavior:
/// - lines 2, 3 and 15 are kept as `exec` of no module;
/// - lines 4, 5, 7 and 8 as `exec` of `pkg.c`, `pkg.d`, `pkg.e` and `pkg.f`;
/// - line 10 as `exec` of any string.
#[test]
fn exec_given_no_builtins_loads_nothing() {
    let source = "extra = {}\nexec(\"import pkg.a\", {\"__builtins__\": {}})\nexec(\"import pkg.b\", {\"__builtins__\": {}, \"x\": 1}, {})\nexec(\"import pkg.c\", {\"__builtins__\": {}, **extra})\nexec(\"import pkg.d\", globals={\"__builtins__\": {\"__import__\": __import__}})\nKEY = \"__builtins__\"\nexec(\"import pkg.e\", {\"__builtins__\": {}, KEY: __builtins__})\nexec(\"import pkg.f\", {\"__builtins__\": {}, f\"__builtins__\": __builtins__})\nSOURCE = (\"import pkg.g\", {})\nexec(*SOURCE, {\"__builtins__\": {}})\ndef wrap(fn, parameters):\n    fn_name = \"_fn\"\n    while fn_name in parameters:\n        fn_name += \"_\"\n    exec(\"import pkg.h\", {\"__builtins__\": {}, fn_name: fn})\n";

    let facts = read(source);

    let exec =
        |line, names: &[&str]| (Callee::Program, Some("exec".to_owned()), line, known(names));
    let any = (
        Callee::Program,
        Some("exec".to_owned()),
        10,
        Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        },
    );
    assert_eq!(
        programs(&facts),
        [
            exec(2, &[]),
            exec(3, &[]),
            exec(4, &["pkg.c"]),
            exec(5, &["pkg.d"]),
            exec(7, &["pkg.e"]),
            exec(8, &["pkg.f"]),
            any,
            exec(15, &[]),
        ]
    );
}

/// A key of `exec`'s globals that may be `__builtins__` gives the code its builtins again, so the code is read as before: a name that `+=` grows from a start that `__builtins__` begins with, one that an import or a loop binds, and one bound plainly and also by a walrus or a `with`, each read by every way that binds it. `CPython` 3.15.2 loads `pkg.a` for the grown key and `pkg.d` for the walrus, which make `__builtins__`.
///
/// Scenario: a file binds `KEY = "__built"` and grows it by `KEY += "ins__"`, then calls `exec("import pkg.a", {"__builtins__": {}, KEY: __builtins__})` on line 5; imports `KEY2` from `names` and calls the same of `pkg.b` given it on line 6; in a loop over `("__builtins__",)` as `K`, of `pkg.c` given `K` on line 8; binds `V = "_v"` and then `(V := "__builtins__")`, and calls the same of `pkg.d` given `V` on line 11; and binds `W = "_w"` and then `with names.key() as W:`, in whose body it calls the same of `pkg.e` given `W` on line 14.
///
/// Expected behavior:
/// - lines 5, 6, 8, 11 and 14 are kept as `exec` of `pkg.a`, `pkg.b`, `pkg.c`, `pkg.d` and `pkg.e`.
#[test]
fn a_key_that_may_be_builtins_gives_the_code_its_builtins_again() {
    let source = "import names\nfrom names import KEY2\nKEY = \"__built\"\nKEY += \"ins__\"\nexec(\"import pkg.a\", {\"__builtins__\": {}, KEY: __builtins__})\nexec(\"import pkg.b\", {\"__builtins__\": {}, KEY2: __builtins__})\nfor K in (\"__builtins__\",):\n    exec(\"import pkg.c\", {\"__builtins__\": {}, K: __builtins__})\nV = \"_v\"\n(V := \"__builtins__\")\nexec(\"import pkg.d\", {\"__builtins__\": {}, V: __builtins__})\nW = \"_w\"\nwith names.key() as W:\n    exec(\"import pkg.e\", {\"__builtins__\": {}, W: __builtins__})\n";

    let facts = read(source);

    let exec = |line, name: &str| {
        (
            Callee::Program,
            Some("exec".to_owned()),
            line,
            known(&[name]),
        )
    };
    assert_eq!(
        programs(&facts),
        [
            exec(5, "pkg.a"),
            exec(6, "pkg.b"),
            exec(8, "pkg.c"),
            exec(11, "pkg.d"),
            exec(14, "pkg.e"),
        ]
    );
}

/// Code given no builtins drops only its own import statements, where it never names `__builtins__`; it is otherwise read as code run in its caller's module is. Code that stores a loader into `__builtins__` imports as before, a loader that it is handed and calls makes it any string, the last `"__builtins__"` of the globals is the one read, and `%=` grows no key. `CPython` 3.15.2 loads `pkg.c`, `pkg.a` twice, `pkg.b`, `pkg.x` and `pkg.y`, and raises `__import__ not found` for `pkg.w`.
///
/// Scenario: a file calls `exec` on line 2 of code that stores the `imp` that it is given into `__builtins__` and then imports `pkg.c`; on line 3 of `__import__('pkg.a')` given `__import__` among its globals, and on line 4 among its locals; on line 5 of `importlib.import_module('pkg.b')` given `importlib`; on line 6 of `import pkg.x` given an empty `__builtins__` and then one holding `__import__`, and on line 7 of `import pkg.w` given the two the other way round; binds `KEY = "%s"`, grows it by `KEY %= "__builtins__"`, and on line 10 calls `exec` of `import pkg.y` given `KEY: __builtins__` beside an empty `__builtins__`.
///
/// Expected behavior:
/// - line 2 is kept as `exec` of `pkg.c`, line 6 of `pkg.x`, line 10 of `pkg.y`, and line 7 of no module;
/// - lines 3, 4 and 5 as `exec` of any string.
#[test]
fn code_given_no_builtins_drops_only_its_own_imports() {
    let source = "import importlib\nexec(\"__builtins__['__import__'] = imp\\nimport pkg.c\", {\"__builtins__\": {}, \"imp\": __import__})\nexec(\"__import__('pkg.a')\", {\"__builtins__\": {}, \"__import__\": __import__})\nexec(\"__import__('pkg.a')\", {\"__builtins__\": {}}, {\"__import__\": __import__})\nexec(\"importlib.import_module('pkg.b')\", {\"__builtins__\": {}, \"importlib\": importlib})\nexec(\"import pkg.x\", {\"__builtins__\": {}, \"__builtins__\": {\"__import__\": __import__}})\nexec(\"import pkg.w\", {\"__builtins__\": {\"__import__\": __import__}, \"__builtins__\": {}})\nKEY = \"%s\"\nKEY %= \"__builtins__\"\nexec(\"import pkg.y\", {\"__builtins__\": {}, KEY: __builtins__})\n";

    let facts = read(source);

    let exec =
        |line, names: &[&str]| (Callee::Program, Some("exec".to_owned()), line, known(names));
    let any = |line| {
        let open = Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        };
        (Callee::Program, Some("exec".to_owned()), line, open)
    };
    assert_eq!(
        programs(&facts),
        [
            exec(2, &["pkg.c"]),
            any(3),
            any(4),
            any(5),
            exec(6, &["pkg.x"]),
            exec(7, &[]),
            exec(10, &["pkg.y"]),
        ]
    );
}
