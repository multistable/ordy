// SPDX-License-Identifier: MIT OR Apache-2.0
//! The programs that a file runs by their arguments: a list or a tuple,
//! lists and tuples joined by `+`, or a call that passes them one by one or
//! as a list, that runs Python by `-c` and its code, `-m` and a module or
//! `-m pytest` and its items; each kept with what it loads, as `CPython`
//! 3.15 reads its options.

use std::fmt::Write as _;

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

/// Returns each call of `facts` as its callee, its line and its value, in
/// the order of where they start.
fn programs(facts: &Facts) -> Vec<(Callee, u32, Values)> {
    facts
        .calls
        .iter()
        .map(|call: &Call| (call.callee, call.place.line.get(), call.value.clone()))
        .collect()
}

/// Returns a program on `line` of the modules `names`.
fn program(line: u32, names: &[&str]) -> (Callee, u32, Values) {
    (Callee::Program, line, known(names))
}

/// Arguments whose interpreter is Python, `sys.executable` however the file binds it, a name bound to it, a string that names Python, or a program not worked out, and that run code by `-c` after Python's options, `-X` and `-W` with their values, are kept as a program of the modules that the code imports; arguments whose program is named as another, or that run a script by its path, are not; lists joined by `+` are read as one.
///
/// Scenario: a file imports `sys`, `sys` as `s` and `executable` from `sys`, binds `PYTHON = sys.executable` and `CODE` to code that imports `pkg.b`, then writes, one to a line from line 6: `[sys.executable, "-c", ...]` of code that imports `pkg.a`, `from pkg.b import c, d`, `from pkg.e import *` and `from . import x`; `("python3.15", "-I", "-c", CODE)`; `[PYTHON, "-X", "importtime", "-W", "error::RuntimeWarning", "-c", "import pkg.f"]`; `["uv", "run", "python", "-c", "import pkg.g"]`; `[executable, "-c", "import pkg.h"]`; `[s.executable, "-c", "import pkg.i"]`; `[sys.executable] + ["-c", "import pkg.j"]`; then `["git", "-c", ...]`, `["sh", "-c", "python -c 'import pkg.k'"]`, `["node", "-c", "import pkg.l"]` and `[sys.executable, "run.py", "-c", "import pkg.m"]`; and in a function given `interpreter` and `python=sys.executable`, `[interpreter, "-c", "import pkg.n"]` and `[python, "-c", "import pkg.o"]` on line 18, and `["git", "tag", interpreter, "-m", "pkg.p"]` on line 19.
///
/// Expected behavior:
/// - lines 6 to 12 are kept as programs: of `pkg.a`, `pkg.b.c`, `pkg.b.d` and `pkg.e`, the relative import loading nothing; then of `pkg.b`, `pkg.f`, `pkg.g`, `pkg.h`, `pkg.i` and `pkg.j`;
/// - lines 13 to 16 are not kept;
/// - line 18 keeps two programs, of `pkg.n` and of `pkg.o`;
/// - line 19, whose program is named as another and whose later item is not worked out, is not kept.
#[test]
fn a_list_that_runs_python_by_c_keeps_the_modules_that_its_code_imports() {
    let source = "import subprocess, sys\nimport sys as s\nfrom sys import executable\nPYTHON = sys.executable\nCODE = \"import pkg.b\"\n[sys.executable, \"-c\", \"import pkg.a\\nfrom pkg.b import c, d\\nfrom pkg.e import *\\nfrom . import x\"]\n(\"python3.15\", \"-I\", \"-c\", CODE)\n[PYTHON, \"-X\", \"importtime\", \"-W\", \"error::RuntimeWarning\", \"-c\", \"import pkg.f\"]\n[\"uv\", \"run\", \"python\", \"-c\", \"import pkg.g\"]\n[executable, \"-c\", \"import pkg.h\"]\n[s.executable, \"-c\", \"import pkg.i\"]\n[sys.executable] + [\"-c\", \"import pkg.j\"]\n[\"git\", \"-c\", \"user.name=x\", \"commit\"]\n[\"sh\", \"-c\", \"python -c 'import pkg.k'\"]\n[\"node\", \"-c\", \"import pkg.l\"]\n[sys.executable, \"run.py\", \"-c\", \"import pkg.m\"]\ndef run(interpreter, python=sys.executable):\n    return [interpreter, \"-c\", \"import pkg.n\"], [python, \"-c\", \"import pkg.o\"]\n    [\"git\", \"tag\", interpreter, \"-m\", \"pkg.p\"]\n";

    let facts = read(source);

    assert_eq!(
        programs(&facts),
        [
            program(6, &["pkg.a", "pkg.b.c", "pkg.b.d", "pkg.e"]),
            program(7, &["pkg.b"]),
            program(8, &["pkg.f"]),
            program(9, &["pkg.g"]),
            program(10, &["pkg.h"]),
            program(11, &["pkg.i"]),
            program(12, &["pkg.j"]),
            program(18, &["pkg.n"]),
            program(18, &["pkg.o"]),
        ]
    );
}

/// Python's options are read as Python reads them: a group of letters as each letter, `-m` or `-c` with its module or its code written after it in the option, an item that is a name folded to its text, and the standard input or `--version` running no program that is read; an option that is not worked out leaves the program any string.
///
/// Scenario: a file binds `ISO = "-s"` and `FLAG = "-c"` and writes, one to a line from line 4, `[sys.executable, "-sm", "pkg.c"]`, `[sys.executable, "-mpkg.d"]`, `[sys.executable, "-scimport pkg.e"]`, `[sys.executable, ISO, "-c", "import pkg.f"]`, `[sys.executable, FLAG, "import pkg.g"]`, `[sys.executable, "-Wd", "-Xdev", "-c", "import pkg.h"]`, `[sys.executable, "-", "-c", "import pkg.i"]` and `[sys.executable, "--version", "-c", "import pkg.j"]`; in a function given `option`, `[sys.executable, option, "import pkg.k"]` on line 13; and `[sys.executable, "--check-hash-based-pycs", "always", "-c", "import pkg.l"]` on line 14.
///
/// Expected behavior:
/// - lines 4 to 9 are kept as programs, of `pkg.c.__main__`, `pkg.d.__main__`, `pkg.e`, `pkg.f`, `pkg.g` and `pkg.h`;
/// - lines 10 and 11 are not kept;
/// - line 13 is kept as a program of any string;
/// - line 14, `--check-hash-based-pycs` taking its value, as a program of `pkg.l`.
#[test]
fn python_s_options_are_read_as_python_reads_them() {
    let source = "import sys\nISO = \"-s\"\nFLAG = \"-c\"\n[sys.executable, \"-sm\", \"pkg.c\"]\n[sys.executable, \"-mpkg.d\"]\n[sys.executable, \"-scimport pkg.e\"]\n[sys.executable, ISO, \"-c\", \"import pkg.f\"]\n[sys.executable, FLAG, \"import pkg.g\"]\n[sys.executable, \"-Wd\", \"-Xdev\", \"-c\", \"import pkg.h\"]\n[sys.executable, \"-\", \"-c\", \"import pkg.i\"]\n[sys.executable, \"--version\", \"-c\", \"import pkg.j\"]\ndef run(option):\n    return [sys.executable, option, \"import pkg.k\"]\n[sys.executable, \"--check-hash-based-pycs\", \"always\", \"-c\", \"import pkg.l\"]\n";

    let facts = read(source);

    assert_eq!(
        programs(&facts),
        [
            program(4, &["pkg.c.__main__"]),
            program(5, &["pkg.d.__main__"]),
            program(6, &["pkg.e"]),
            program(7, &["pkg.f"]),
            program(8, &["pkg.g"]),
            program(9, &["pkg.h"]),
            (Callee::Program, 13, any()),
            program(14, &["pkg.l"]),
        ]
    );
}

/// A call that passes a program's arguments one by one, `asyncio.create_subprocess_exec`, `os.spawnl` or `os.execl` and their kin, or `pytester.run`, or as a list after the program's path, `os.execv` or `os.spawnv` and their kin, has them read as a list of them is, the program's own name after its path passed over whatever it is; one that is not worked out leaves the program any string, and one named as another program is not read.
///
/// Scenario: in a function given `pytester`, `command` and `argv`, a file calls on lines 3 to 13 `asyncio.create_subprocess_exec(sys.executable, "-c", "import pkg.a")`, `os.spawnl(os.P_WAIT, sys.executable, sys.executable, "-c", "import pkg.b")`, `os.execl(sys.executable, sys.executable, "-m", "pkg.c")`, `pytester.run(sys.executable, "-m", "pytest", "tests/test_x.py")`, `asyncio.create_subprocess_exec(*command)`, `asyncio.create_subprocess_exec("git", "status")`, `os.spawnl(os.P_WAIT, sys.executable, "child", "-c", "import pkg.d")`, `os.execv(sys.executable, ["worker", "-c", "import pkg.e"])`, `os.execl(sys.executable, "worker", "-m", "pkg.f")`, `os.spawnv(os.P_WAIT, sys.executable, ["worker"] + ["-c", "import pkg.g"])` and `os.execv(sys.executable, argv)`.
///
/// Expected behavior:
/// - lines 3 to 5 are kept as programs of `pkg.a`, `pkg.b` and `pkg.c.__main__`;
/// - line 6 as pytest of `tests/test_x.py`;
/// - line 7 as a program of any string;
/// - line 8 is not kept;
/// - lines 9 to 12 are kept as programs of `pkg.d`, `pkg.e`, `pkg.f.__main__` and `pkg.g`, whatever the program's own name;
/// - line 13, whose list is not written in place, as a program of any string.
#[test]
fn a_call_that_passes_a_program_s_arguments_one_by_one_is_read_as_a_list_of_them() {
    let source = "import asyncio, os, sys\nasync def run(pytester, command, argv):\n    await asyncio.create_subprocess_exec(sys.executable, \"-c\", \"import pkg.a\")\n    os.spawnl(os.P_WAIT, sys.executable, sys.executable, \"-c\", \"import pkg.b\")\n    os.execl(sys.executable, sys.executable, \"-m\", \"pkg.c\")\n    pytester.run(sys.executable, \"-m\", \"pytest\", \"tests/test_x.py\")\n    await asyncio.create_subprocess_exec(*command)\n    await asyncio.create_subprocess_exec(\"git\", \"status\")\n    os.spawnl(os.P_WAIT, sys.executable, \"child\", \"-c\", \"import pkg.d\")\n    os.execv(sys.executable, [\"worker\", \"-c\", \"import pkg.e\"])\n    os.execl(sys.executable, \"worker\", \"-m\", \"pkg.f\")\n    os.spawnv(os.P_WAIT, sys.executable, [\"worker\"] + [\"-c\", \"import pkg.g\"])\n    os.execv(sys.executable, argv)\n";

    let facts = read(source);

    assert_eq!(
        programs(&facts),
        [
            program(3, &["pkg.a"]),
            program(4, &["pkg.b"]),
            program(5, &["pkg.c.__main__"]),
            (Callee::Pytest, 6, known(&["tests/test_x.py"])),
            (Callee::Program, 7, any()),
            program(9, &["pkg.d"]),
            program(10, &["pkg.e"]),
            program(11, &["pkg.f.__main__"]),
            program(12, &["pkg.g"]),
            (Callee::Program, 13, any()),
        ]
    );
}

/// `-m` and a module is kept as a program of the module's `__main__`, which linking reads as the module where it is no package; `-m` and a module that is `pytest`, written or folded, as pytest run as a program, of each item after it that is no option, a test's node cut to its file, and `--doctest-modules`; and of any string where an item is not worked out or none but options is given.
///
/// Scenario: a file binds `PT = "pytest"` and `TARGETS = ("tests/b",)` and writes, one to a line from line 4, `[sys.executable, "-m", "pkg.tool", "--flag"]`, `[sys.executable, "-m", "pytest", "tests/unit/test_x.py::test_y", "-q", "-p", "no:cacheprovider", "tests/integration/", "testing"]`, `[sys.executable, "-m", PT, "--doctest-modules", "app/"]`, `[sys.executable, "-mpytest", "tests"]`, `[sys.executable, "-m", "pytest", "-q"]` and `[sys.executable, "-m", "pytest", *TARGETS]`.
///
/// Expected behavior:
/// - line 4 is a program of `pkg.tool.__main__`;
/// - line 5 is pytest of `no:cacheprovider`, `testing`, `tests/integration` and `tests/unit/test_x.py`; line 6 of `--doctest-modules` and `app`; line 7 of `tests`;
/// - lines 8 and 9 are pytest of any string.
#[test]
fn python_m_keeps_the_module_s_main_and_a_child_pytest_its_items() {
    let source = "import sys\nPT = \"pytest\"\nTARGETS = (\"tests/b\",)\n[sys.executable, \"-m\", \"pkg.tool\", \"--flag\"]\n[sys.executable, \"-m\", \"pytest\", \"tests/unit/test_x.py::test_y\", \"-q\", \"-p\", \"no:cacheprovider\", \"tests/integration/\", \"testing\"]\n[sys.executable, \"-m\", PT, \"--doctest-modules\", \"app/\"]\n[sys.executable, \"-mpytest\", \"tests\"]\n[sys.executable, \"-m\", \"pytest\", \"-q\"]\n[sys.executable, \"-m\", \"pytest\", *TARGETS]\n";

    let facts = read(source);

    let pytest = |line, items: &[&str]| (Callee::Pytest, line, known(items));
    assert_eq!(
        programs(&facts),
        [
            program(4, &["pkg.tool.__main__"]),
            pytest(
                5,
                &[
                    "no:cacheprovider",
                    "testing",
                    "tests/integration",
                    "tests/unit/test_x.py"
                ]
            ),
            pytest(6, &["--doctest-modules", "app"]),
            pytest(7, &["tests"]),
            (Callee::Pytest, 8, any()),
            (Callee::Pytest, 9, any()),
        ]
    );
}

/// What an item is as the program to run is read once for each name, and a name met again while its own bindings are read is not worked out: names bound to each other end at once.
///
/// Scenario: a file binds `A = B` and `B = A`, each twice, and `V = W` and `W = V`, then calls `subprocess.run([A, "-c", "import pkg.a"])` on line 8 and `subprocess.run(["git", "-c", V, "status"])` on line 9; the file is read on a thread of its own, given ten seconds.
///
/// Expected behavior:
/// - the reading ends within the ten seconds;
/// - line 8 is kept as a program of `pkg.a`, its program `A` not worked out and so read as Python;
/// - line 9, whose program is `git`, is not kept.
#[test]
fn names_bound_to_each_other_are_read_once_as_a_program_and_the_reading_ends_at_once() {
    let source = "import subprocess, sys\nA = B\nA = B\nB = A\nB = A\nV = W\nW = V\nsubprocess.run([A, \"-c\", \"import pkg.a\"])\nsubprocess.run([\"git\", \"-c\", V, \"status\"])\n";
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let _ = sender.send(programs(&read(source)));
    });

    let kept = receiver.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(kept, Ok(vec![program(8, &["pkg.a"])]));
}

/// In the `l` and `v` forms of `os.exec*` and `os.spawn*`, an argument at or before the program's own name's place that is starred, a list's first item written in place among them, leaves the program not worked out whatever it holds, since the path or the own name may stand anywhere in it; a star after the own name's place, and a list given to `subprocess`, read as written.
///
/// Scenario: a file binds `PY = [sys.executable]`, `CMD = [sys.executable, "py"]`, `OPTS = [sys.executable, "py", "-c"]`, `MODE = [os.P_WAIT]` and `NAME = ["py", "-c", "import pkg.b"]`, then on lines 7 to 19 calls `os.execl(*CMD, "-c", "import pkg.a")`, `os.spawnl(os.P_WAIT, *CMD, …)`, `os.execl`, `os.execlp`, `os.execle`, `os.execlpe`, `os.spawnl`, `os.spawnle` and `os.spawnlp` with `*PY` before `"worker"`, `os.spawnl(*MODE, sys.executable, "worker", …)`, `os.execl(*OPTS, "import pkg.a")`, `os.execl(sys.executable, *NAME, "-c", "import pkg.a")` and `os.execv(sys.executable, [*NAME, "-c", "import pkg.a"])`, and on line 20 `subprocess.run([*CMD, "-c", "import pkg.d"])`; in a function given `prefix` and `rest`, it calls `os.execlp(*prefix, "worker", "-m", "pkg.a")`, `os.spawnlp(os.P_WAIT, *prefix, …)`, `os.spawnl(*prefix)` and `os.execl(sys.executable, "worker", "-c", "import pkg.c", *rest)` on lines 22 to 25.
///
/// Expected behavior:
/// - lines 7 to 19 and 22 to 24 are kept as programs of any string;
/// - line 19's list, read as a list written in the file, is kept too, as a program of `pkg.a`;
/// - line 20 is kept as a program of `pkg.d`, line 25 as one of `pkg.c`.
#[test]
fn a_starred_argument_up_to_the_program_s_own_name_leaves_it_not_worked_out() {
    let source = "import os, subprocess, sys\nPY = [sys.executable]\nCMD = [sys.executable, \"py\"]\nOPTS = [sys.executable, \"py\", \"-c\"]\nMODE = [os.P_WAIT]\nNAME = [\"py\", \"-c\", \"import pkg.b\"]\nos.execl(*CMD, \"-c\", \"import pkg.a\")\nos.spawnl(os.P_WAIT, *CMD, \"-c\", \"import pkg.a\")\nos.execl(*PY, \"worker\", \"-c\", \"import pkg.a\")\nos.execlp(*PY, \"worker\", \"-c\", \"import pkg.a\")\nos.execle(*PY, \"worker\", \"-c\", \"import pkg.a\", {})\nos.execlpe(*PY, \"worker\", \"-c\", \"import pkg.a\", {})\nos.spawnl(os.P_WAIT, *PY, \"worker\", \"-c\", \"import pkg.a\")\nos.spawnle(os.P_WAIT, *PY, \"worker\", \"-c\", \"import pkg.a\", {})\nos.spawnlp(os.P_WAIT, *PY, \"worker\", \"-m\", \"pkg.a\")\nos.spawnl(*MODE, sys.executable, \"worker\", \"-c\", \"import pkg.a\")\nos.execl(*OPTS, \"import pkg.a\")\nos.execl(sys.executable, *NAME, \"-c\", \"import pkg.a\")\nos.execv(sys.executable, [*NAME, \"-c\", \"import pkg.a\"])\nsubprocess.run([*CMD, \"-c\", \"import pkg.d\"])\ndef run(prefix, rest):\n    os.execlp(*prefix, \"worker\", \"-m\", \"pkg.a\")\n    os.spawnlp(os.P_WAIT, *prefix, \"worker\", \"-m\", \"pkg.a\")\n    os.spawnl(*prefix)\n    os.execl(sys.executable, \"worker\", \"-c\", \"import pkg.c\", *rest)\n";

    let facts = read(source);

    let unresolved = |line| (Callee::Program, line, any());
    let mut expected: Vec<_> = (7..=19).map(unresolved).collect();
    expected.extend([
        program(19, &["pkg.a"]),
        program(20, &["pkg.d"]),
        unresolved(22),
        unresolved(23),
        unresolved(24),
        program(25, &["pkg.c"]),
    ]);
    assert_eq!(programs(&facts), expected);
}

/// A name is read once as a program however many bindings reach it: a chain of names each bound twice to the next ends at once.
///
/// Scenario: a file binds `X0` to `X39` each twice to the next name, `X40 = sys.executable`, and calls `subprocess.run([X0, "-c", "import pkg.a"])` on line 83; the file is read on a thread of its own, given ten seconds.
///
/// Expected behavior:
/// - the reading ends within the ten seconds;
/// - line 83 is kept as a program of `pkg.a`.
#[test]
fn a_chain_of_names_each_bound_twice_is_read_once_each_as_a_program() {
    let mut chain = String::new();
    for name in 0..40 {
        let next = name + 1;
        let _ = write!(chain, "X{name} = X{next}\nX{name} = X{next}\n");
    }
    let source = format!(
        "import subprocess, sys\n{chain}X40 = sys.executable\nsubprocess.run([X0, \"-c\", \"import pkg.a\"])\n"
    );
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let _ = sender.send(programs(&read(&source)));
    });

    let kept = receiver.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(kept, Ok(vec![program(83, &["pkg.a"])]));
}

/// A name is read as a program as the scope that binds it binds it: a module's `PY` that names another program does not answer for a function's own `PY`.
///
/// Scenario: a file binds `PY = "git"` and `G = PY`, and in a function binds `PY = sys.executable` and calls `subprocess.run([G, PY, "-c", "import pkg.a"])` on line 6.
///
/// Expected behavior:
/// - line 6 is kept as a program of `pkg.a`, the function's `PY` its interpreter.
#[test]
fn a_program_s_name_is_read_as_the_scope_that_binds_it_binds_it() {
    let source = "import subprocess, sys\nPY = \"git\"\nG = PY\ndef run():\n    PY = sys.executable\n    subprocess.run([G, PY, \"-c\", \"import pkg.a\"])\n";

    let facts = read(source);

    assert_eq!(programs(&facts), [program(6, &["pkg.a"])]);
}

/// A call that passes a program's arguments as a list turns the folding on by its name alone.
///
/// Scenario: a file that names nothing else that turns the folding on calls, in a function given `argv` and `env`, `os.execvpe(argv[0], argv, env)` on line 3.
///
/// Expected behavior:
/// - line 3 is kept as a program of any string.
#[test]
fn a_call_that_passes_a_program_s_arguments_as_a_list_turns_the_folding_on() {
    let source = "import os\ndef run(argv, env):\n    os.execvpe(argv[0], argv, env)\n";

    let facts = read(source);

    assert_eq!(programs(&facts), [(Callee::Program, 3, any())]);
}

/// A program run as `__file__`, where the file binds that name nowhere and nothing may bind its names unseen, runs the file itself as a script, which loads what the file loads: it is not kept, and is no unresolved call. A parameter named `__file__`, a class's body that binds it, and a file whose names `globals()` may bind, read it as any other value. `CPython` 3.15.2's child runs `pkg.b` and, after `globals()["__file__"] = "-c"`, `pkg.a`.
///
/// Scenario: a file writes `[sys.executable, __file__]` on line 2 and `[sys.executable, __file__, "-c", "import pkg.a"]` on line 3, calls `os.execv(sys.executable, [sys.executable, __file__])` on line 4 and `os.execl(sys.executable, sys.executable, __file__, "--serve")` on line 5, in a function given `__file__` returns `[sys.executable, __file__]` on line 7, and in a class's body that binds `__file__ = "-c"` writes `[sys.executable, __file__, "import pkg.b"]` on line 10; another file writes `globals()["__file__"] = "-c"` and then calls `subprocess.run([sys.executable, __file__, "import pkg.a"])` on line 3.
///
/// Expected behavior:
/// - lines 2 to 5 of the first are not kept, the script coming before `-c` on line 3 as `CPython` 3.15.2 reads it;
/// - lines 7 and 10, whose `__file__` a parameter or the class's body binds, are kept as programs of any string;
/// - the second file's line 3 is kept as a program of any string.
#[test]
fn a_program_run_as_the_file_itself_loads_nothing_more() {
    let source = "import os, sys\n[sys.executable, __file__]\n[sys.executable, __file__, \"-c\", \"import pkg.a\"]\nos.execv(sys.executable, [sys.executable, __file__])\nos.execl(sys.executable, sys.executable, __file__, \"--serve\")\ndef again(__file__):\n    return [sys.executable, __file__]\nclass Runner:\n    __file__ = \"-c\"\n    [sys.executable, __file__, \"import pkg.b\"]\n";
    let unseen = "import subprocess, sys\nglobals()[\"__file__\"] = \"-c\"\nsubprocess.run([sys.executable, __file__, \"import pkg.a\"])\n";

    let kept = programs(&read(source));
    let rebound = programs(&read(unseen));

    assert_eq!(
        kept,
        [(Callee::Program, 7, any()), (Callee::Program, 10, any())]
    );
    assert_eq!(rebound, [(Callee::Program, 3, any())]);
}
