// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file that may bind names where its text does not say: the names of
//! its module's scope and of a class's body, or of every scope, read as any
//! string.

use super::{known, values};

/// The module that each test changes: a module's name, a class's and a function's, each read in a folded string.
const BASE: &str = "import sys\nimport builtins\nA = \"a.b\"\nf\"{A}.c\"\nclass K:\n    C = \"k.c\"\n    D = f\"{C}.d\"\ndef f():\n    L = \"l.m\"\n    return f\"{L}.n\"\n";

/// Returns the folded strings of [`BASE`] with `line` written before it.
fn with(line: &str) -> Vec<(Option<facts::Anchor>, facts::Values)> {
    values(&format!("{line}\n{BASE}"))
}

/// A file that may bind its module's names where the text does not say reads each name of its module's scope and of a class's body as any string, and a function's names as before.
///
/// Scenario: the module `BASE`, which imports `sys` and `builtins`, assigns `A = "a.b"` and writes `f"{A}.c"`, holds a class `K` that assigns `C = "k.c"` and writes `f"{C}.d"`, and a function `f` that assigns `L = "l.m"` and returns `f"{L}.n"`; then the same with one line before it, each a way that may bind names unseen: `globals()["A"] = x`, `from star import *`, `exec(code)`, `exec(code, None)`, `exec(code, globals=None)`, `eval(text, namespace)`, `setattr(sys.modules[__name__], "A", x)`, `sys.modules[__name__].A = x`, `sys.modules[__name__].__dict__["A"] = x`, `sys._getframe().f_globals["A"] = x`, `f.__globals__["A"] = x`, `builtins.exec(code)`, `builtins.globals()["A"] = x`, `import sys as s` and then `s.modules[__name__].A = x`, `sys.modules.get(__name__).A = x`, `delattr(sys.modules[__name__], "A")`, `from sys import modules as m` and then `m[__name__].A = x`, and in a class's body `locals()["C"] = x`; and lines that read `sys.modules` and write nothing through a module that it gives, `sys.modules[__name__]`, `sys.modules[__name__].A`, `sys.modules.get(__name__).A`, `"m" in sys.modules`, `sys.modules.pop("m", None)`, `patch.dict(sys.modules, {})`, `monkeypatch.setitem(sys.modules, "m", x)` and `from sys import modules`, and three that give the code a namespace built in place: `exec(code, {})`, `eval(text, {"x": 1})` and `builtins.exec(code, globals={})`.
///
/// Expected behavior:
/// - with no line, with each line that writes nothing through a module that `sys.modules` gives, and with each namespace built in place, the three strings are kept: `a.b.c`, `k.c.d` and `l.m.n`;
/// - with each other line, the module's and the class's names are any string, and `f`'s `l.m.n` alone is kept.
#[test]
fn a_file_that_may_bind_its_names_unseen_reads_its_module_s_and_its_classes_names_as_any_string() {
    let unseen = [
        "globals()[\"A\"] = x",
        "from star import *",
        "exec(code)",
        "exec(code, None)",
        "exec(code, globals=None)",
        "eval(text, namespace)",
        "setattr(sys.modules[__name__], \"A\", x)",
        "sys.modules[__name__].A = x",
        "sys.modules[__name__].__dict__[\"A\"] = x",
        "sys._getframe().f_globals[\"A\"] = x",
        "f.__globals__[\"A\"] = x",
        "builtins.exec(code)",
        "builtins.globals()[\"A\"] = x",
        "import sys as s\ns.modules[__name__].A = x",
        "sys.modules.get(__name__).A = x",
        "delattr(sys.modules[__name__], \"A\")",
        "from sys import modules as m\nm[__name__].A = x",
        "class J:\n    locals()[\"C\"] = x",
    ];
    let apart = [
        "sys.modules[__name__]",
        "sys.modules[__name__].A",
        "sys.modules.get(__name__).A",
        "\"m\" in sys.modules",
        "sys.modules.pop(\"m\", None)",
        "patch.dict(sys.modules, {})",
        "monkeypatch.setitem(sys.modules, \"m\", x)",
        "from sys import modules",
        "exec(code, {})",
        "eval(text, {\"x\": 1})",
        "builtins.exec(code, globals={})",
    ];

    let plain = with("");
    let hidden: Vec<_> = unseen.iter().map(|line| (*line, with(line))).collect();
    let given: Vec<_> = apart.iter().map(|line| (*line, with(line))).collect();

    let all = vec![
        (None, known(&["a.b.c"])),
        (None, known(&["k.c.d"])),
        (None, known(&["l.m.n"])),
    ];
    let local = vec![(None, known(&["l.m.n"]))];
    assert_eq!(plain, all);
    for (line, found) in hidden {
        assert_eq!(found, local, "{line}");
    }
    for (line, found) in given {
        assert_eq!(found, all, "{line}");
    }
}

/// A frame's `f_locals`, which writes through to a function's names, makes every scope's names any string.
///
/// Scenario: the module `BASE` with a function `g` before it that writes `sys._getframe(1).f_locals["L"] = x`, and the same with `sys._getframe(1).f_back` read in its place.
///
/// Expected behavior:
/// - with `f_locals`, no string is kept, not even `f`'s `l.m.n`;
/// - with `f_back`, which writes nothing, the three are kept.
#[test]
fn a_frame_s_locals_make_every_scope_s_names_any_string() {
    let written = with("import sys\ndef g():\n    sys._getframe(1).f_locals[\"L\"] = x");
    let read = with("import sys\ndef g():\n    sys._getframe(1).f_back");

    assert_eq!(written, []);
    assert_eq!(
        read,
        [
            (None, known(&["a.b.c"])),
            (None, known(&["k.c.d"])),
            (None, known(&["l.m.n"])),
        ]
    );
}

/// `vars(x)` of a class or an instance binds no module's names, so the file's names stay as they are written; given nothing, or given anything else, which may be the module itself, it may bind them unseen, as before. `x` is a class or an instance where it is a name bound once by a `class` statement, or plainly to a call of a class that the file defines, or the first parameter of a function defined directly in a class's body. `CPython` 3.15.2's `vars` of a class is its read-only mapping, of an instance the instance's own, and of the module given any other way the module's own names: `TARGET` is then what was stored.
///
/// Scenario: the module `BASE` with one line before it: a class `Box` and `vars(Box)`, `box = Box()` and `vars(box)["y"] = 1`, and a class whose method given `self` calls `vars(self).update(z=1)`; and `vars()["A"] = x`, `import os` and `vars(os)["A"] = x`, `from pkg import thing` and `vars(thing)`, `vars(sys.modules[__name__])["A"] = x`, `vars(importlib.import_module(name))`, `vars(unknown)`, a function given `module` that calls `vars(module)["A"] = x`, `box = make()` and `vars(box)`, `vars(inspect.getmodule(f))["A"] = x`, a function that binds `me` under `global` and calls `vars(me)`, `vars(me := sys.modules[__name__])`, a `match` whose `case me:` calls `vars(me)`, `vars(sys.modules.setdefault(__name__, None))`, a loop over `mods` that calls `vars(m)`, and `m = sys.modules[__name__]` and `vars(m)`.
///
/// Expected behavior:
/// - with each of the first three, the three strings are kept: `a.b.c`, `k.c.d` and `l.m.n`;
/// - with each other line, the module's and the class's names are any string, and `f`'s `l.m.n` alone is kept.
#[test]
fn vars_of_a_class_or_an_instance_binds_no_module_s_names() {
    let objects = [
        "class Box:\n    pass\nvars(Box)",
        "class Box:\n    pass\nbox = Box()\nvars(box)[\"y\"] = 1",
        "class Holder:\n    def keep(self):\n        vars(self).update(z=1)",
    ];
    let modules = [
        "vars()[\"A\"] = x",
        "import os\nvars(os)[\"A\"] = x",
        "from pkg import thing\nvars(thing)",
        "vars(sys.modules[__name__])[\"A\"] = x",
        "vars(importlib.import_module(name))",
        "vars(unknown)",
        "def g(module):\n    vars(module)[\"A\"] = x",
        "box = make()\nvars(box)",
        "vars(inspect.getmodule(f))[\"A\"] = x",
        "def g():\n    global me\n    me = sys.modules[__name__]\n    vars(me)",
        "vars(me := sys.modules[__name__])",
        "match thing:\n    case me:\n        vars(me)",
        "vars(sys.modules.setdefault(__name__, None))",
        "for m in mods:\n    vars(m)",
        "m = sys.modules[__name__]\nvars(m)",
    ];

    let all = vec![
        (None, known(&["a.b.c"])),
        (None, known(&["k.c.d"])),
        (None, known(&["l.m.n"])),
    ];
    let local = vec![(None, known(&["l.m.n"]))];
    for line in objects {
        assert_eq!(with(line), all, "{line}");
    }
    for line in modules {
        assert_eq!(with(line), local, "{line}");
    }
}
