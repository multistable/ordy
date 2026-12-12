// SPDX-License-Identifier: MIT OR Apache-2.0
//! The programs that a file runs: a list or a tuple of a program's
//! arguments that runs Python by `-c` and its code, `-m` and a module or
//! `-m pytest` and its paths, and the code that `exec` runs or `compile`
//! compiles; each kept with what it loads, as `CPython` 3.15 reads its
//! options.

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
fn programs(facts: &Facts) -> Vec<(Callee, Option<&str>, u32, &Values)> {
    facts
        .calls
        .iter()
        .map(|call: &Call| {
            (
                call.callee,
                call.called.as_deref(),
                call.place.line.get(),
                &call.value,
            )
        })
        .collect()
}

/// A list or a tuple whose interpreter is Python, `sys.executable`, a name bound to it, or a string that names Python, and that runs code by `-c`, after Python's options, a value after `-X`, a group that ends in `c` or the code written in the option, is kept as a program of the modules that its code imports; one whose program is no Python, or a script by its path, is not.
///
/// Scenario: a file binds `PYTHON = sys.executable` and `CODE` to code that imports `pkg.b`, then writes, one to a line, `[sys.executable, "-c", "import pkg.a\nfrom pkg.b import c, d\nfrom pkg.e import *\nfrom . import x"]`, `("python3.15", "-I", "-c", CODE)`, `[PYTHON, "-X", "importtime", "-c", "import pkg.f"]`, `["uv", "run", "python", "-c", "import pkg.g"]`, `[sys.executable, "-cimport pkg.h"]` and `[sys.executable, "-Ic", "import pkg.i"]`; then `["git", "-c", "user.name=x", "commit"]`, `["sh", "-c", "python -c 'import pkg.j'"]`, `[sys.executable, "run.py", "-c", "import pkg.k"]` and, in a function given `interpreter`, `[interpreter, "-c", "import pkg.l"]`.
///
/// Expected behavior:
/// - the first six are kept as programs, with nothing called as written: the first of `pkg.a`, `pkg.b.c`, `pkg.b.d` and `pkg.e`, its relative import loading nothing; then of `pkg.b`, `pkg.f`, `pkg.g`, `pkg.h` and `pkg.i`;
/// - the last four are not kept.
#[test]
fn a_list_that_runs_python_by_c_keeps_the_modules_that_its_code_imports() {
    let source = "import subprocess, sys\nPYTHON = sys.executable\nCODE = \"import pkg.b\"\n[sys.executable, \"-c\", \"import pkg.a\\nfrom pkg.b import c, d\\nfrom pkg.e import *\\nfrom . import x\"]\n(\"python3.15\", \"-I\", \"-c\", CODE)\n[PYTHON, \"-X\", \"importtime\", \"-c\", \"import pkg.f\"]\n[\"uv\", \"run\", \"python\", \"-c\", \"import pkg.g\"]\n[sys.executable, \"-cimport pkg.h\"]\n[sys.executable, \"-Ic\", \"import pkg.i\"]\n[\"git\", \"-c\", \"user.name=x\", \"commit\"]\n[\"sh\", \"-c\", \"python -c 'import pkg.j'\"]\n[sys.executable, \"run.py\", \"-c\", \"import pkg.k\"]\ndef run(interpreter):\n    return [interpreter, \"-c\", \"import pkg.l\"]\n";

    let facts = read(source);

    let program = |line, names: &[&str]| (Callee::Program, None, line, known(names));
    let expected = [
        program(4, &["pkg.a", "pkg.b.c", "pkg.b.d", "pkg.e"]),
        program(5, &["pkg.b"]),
        program(6, &["pkg.f"]),
        program(7, &["pkg.g"]),
        program(8, &["pkg.h"]),
        program(9, &["pkg.i"]),
    ];
    let kept: Vec<_> = programs(&facts)
        .into_iter()
        .map(|(callee, called, line, value)| (callee, called, line, value.clone()))
        .collect();
    assert_eq!(kept, expected);
}

/// A program whose code is not worked out, does not parse whole, or loads a module by its name otherwise than by an import statement is any string, which linking reads as unresolved.
///
/// Scenario: in a function given `code`, a file writes `[sys.executable, "-c", code]`, `[sys.executable, "-c", "import ("]`, `[sys.executable, "-c", "import importlib; importlib.import_module('pkg.a')"]`, `[sys.executable, "-c", textwrap.dedent(code)]` and `[sys.executable, "-c", "import subprocess, sys; subprocess.run([sys.executable, '-c', 'import pkg.b'])"]`.
///
/// Expected behavior:
/// - each of the five is kept as a program of any string.
#[test]
fn a_program_whose_code_is_not_worked_out_or_loads_by_name_is_any_string() {
    let source = "import sys, textwrap\ndef run(code):\n    [sys.executable, \"-c\", code]\n    [sys.executable, \"-c\", \"import (\"]\n    [sys.executable, \"-c\", \"import importlib; importlib.import_module('pkg.a')\"]\n    [sys.executable, \"-c\", textwrap.dedent(code)]\n    [sys.executable, \"-c\", \"import subprocess, sys; subprocess.run([sys.executable, '-c', 'import pkg.b'])\"]\n";

    let facts = read(source);

    let any = any();
    let expected: Vec<_> = (3..=7)
        .map(|line| (Callee::Program, None, line, &any))
        .collect();
    assert_eq!(programs(&facts), expected);
}

/// `-m` and a module is kept as a program of the module's `__main__`, which linking reads as the module where it is no package; `-m pytest` as pytest run as a program, of each path among its arguments, a test's node cut to its file, and any string where an argument is not worked out or none is a path.
///
/// Scenario: a file binds `TARGETS = ("tests/b",)` and writes `[sys.executable, "-m", "pkg.tool", "--flag"]`, `[sys.executable, "-m", "pytest", "tests/unit/test_x.py::test_y", "-q", "-p", "no:cacheprovider", "tests/integration/"]`, `[sys.executable, "-m", "pytest", "-q"]` and `[sys.executable, "-m", "pytest", *TARGETS]`.
///
/// Expected behavior:
/// - the first is a program of `pkg.tool.__main__`;
/// - the second is pytest of `tests/integration` and `tests/unit/test_x.py`;
/// - the third and the fourth are pytest of any string.
#[test]
fn python_m_keeps_the_module_s_main_and_a_child_pytest_its_paths() {
    let source = "import sys\nTARGETS = (\"tests/b\",)\n[sys.executable, \"-m\", \"pkg.tool\", \"--flag\"]\n[sys.executable, \"-m\", \"pytest\", \"tests/unit/test_x.py::test_y\", \"-q\", \"-p\", \"no:cacheprovider\", \"tests/integration/\"]\n[sys.executable, \"-m\", \"pytest\", \"-q\"]\n[sys.executable, \"-m\", \"pytest\", *TARGETS]\n";

    let facts = read(source);

    let any = any();
    assert_eq!(
        programs(&facts),
        [
            (Callee::Program, None, 3, &known(&["pkg.tool.__main__"])),
            (
                Callee::Pytest,
                None,
                4,
                &known(&["tests/integration", "tests/unit/test_x.py"])
            ),
            (Callee::Pytest, None, 5, &any),
            (Callee::Pytest, None, 6, &any),
        ]
    );
}

/// `exec` and `compile`, the builtins', given code are kept as programs of the modules that it imports, as written; `exec` of a `compile` is read as the `compile`; code not worked out, or that imports by a relative name, which `exec` reads from its caller's package, is any string; `re.compile` and a file's own `compile` are other functions.
///
/// Scenario: a file writes `exec("import pkg.a")`, `compile("from pkg import b", "<b>", "exec")`, `exec(compile("import pkg.c", "<c>", "exec"))`, `builtins.exec("import pkg.d")`, and in a function given `code`, `exec(code)`, `exec("from . import x")` and `re.compile("x")`; another file defines its own `compile` and calls `compile("import pkg.e")`.
///
/// Expected behavior:
/// - the first file keeps, in order, `exec` of `pkg.a`, `compile` of `pkg.b`, the inner `compile` of `pkg.c`, `builtins.exec` of `pkg.d`, and `exec` of any string twice;
/// - the second keeps nothing.
#[test]
fn exec_and_compile_given_code_keep_the_modules_that_it_imports() {
    let source = "import builtins, re\nexec(\"import pkg.a\")\ncompile(\"from pkg import b\", \"<b>\", \"exec\")\nexec(compile(\"import pkg.c\", \"<c>\", \"exec\"))\nbuiltins.exec(\"import pkg.d\")\ndef run(code):\n    exec(code)\n    exec(\"from . import x\")\n    re.compile(\"x\")\n";
    let own = "def compile(code):\n    pass\ncompile(\"import pkg.e\")\n";

    let facts = read(source);
    let mine = read(own);

    let any = any();
    assert_eq!(
        programs(&facts),
        [
            (Callee::Program, Some("exec"), 2, &known(&["pkg.a"])),
            (Callee::Program, Some("compile"), 3, &known(&["pkg.b"])),
            (Callee::Program, Some("compile"), 4, &known(&["pkg.c"])),
            (
                Callee::Program,
                Some("builtins.exec"),
                5,
                &known(&["pkg.d"])
            ),
            (Callee::Program, Some("exec"), 7, &any),
            (Callee::Program, Some("exec"), 8, &any),
        ]
    );
    let none: [(Callee, Option<&str>, u32, &Values); 0] = [];
    assert_eq!(programs(&mine), none);
}
