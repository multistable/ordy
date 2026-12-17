# SPDX-License-Identifier: MIT OR Apache-2.0
"""Puts the import statement of one file of a tree to this interpreter, on one order of the tree's roots.

The recorder, `examples/record.rs`, starts it once for each tree, isolated
(`-I -S -B`), in an empty folder, with the tree's folder as its one argument,
and writes one question to a line of its standard input: the file's path from
the tree's top, and then each root of the order, with a tab between them. It
holds nothing of the tree itself: each question is answered in a child of its
own, so that nothing loaded for one answer reaches the next.

For one question it takes the file's name under each root of the order that
holds the file, and asks `importlib.util.find_spec` whether the path gives that
file for that name. Where it does, the child imports the module by that name,
which runs the file's one import statement as that module's, with whatever
other statement stands beside it, as an assignment to `__path__` does in an
`__init__.py`. Where no name gives the
file, one more child runs it by its path, as a script is run. Each run is one
line of standard output: the module's name, or `-`; a tab; what `sys.modules`
then holds for each prefix of the name that the statement asks for, in the
name's order and up to the first that it lacks, each as its file's path from
the tree's top, or `-` for a package with no file, and last, for `from a.b
import c`, the file of `a.b.c` where `sys.modules` holds it; a tab; and where
the statement raised, the error as Python names it: `ModuleNotFoundError` and
its `name`, `ImportError` with its `name` and its `name_from`, or `ImportError`
and its message between double quotes where it carries no name. A line of one
dot ends the question's answers.

A tree that it cannot answer for ends the whole recording, with a line on
standard error: an error raised in another file of the tree than the one
asked, any other error, and a module that is no file of the tree.
"""

import ast
import importlib
import importlib.util
import os
import runpy
import sys

TREE = os.path.realpath(sys.argv[1])
OWN = list(sys.path)


class Unanswerable(Exception):
    """A tree that this recorder does not record."""


def from_top(path):
    """Returns `path` from the tree's top, or refuses a path outside it."""
    real = os.path.realpath(path)
    if not real.startswith(TREE + os.sep):
        raise Unanswerable(f"{path} is no file of the tree")
    return os.path.relpath(real, TREE).replace(os.sep, "/")


def names(file, roots):
    """Returns the name of `file` under each root that holds it, in the roots' order."""
    found = []
    for root in roots:
        inside = file if root == "." else file.removeprefix(root + "/")
        if root != "." and inside == file:
            continue
        parts = inside.removesuffix(".py").split("/")
        if parts[-1] == "__init__":
            parts.pop()
        if parts and ".".join(parts) not in found:
            found.append(".".join(parts))
    return found


def failure(error, full):
    """Returns the error of the file's own statement as Python names it."""
    trace = error.__traceback__
    while trace is not None:
        code = os.path.realpath(trace.tb_frame.f_code.co_filename)
        if code.startswith(TREE + os.sep) and code != full:
            raise Unanswerable(f"{from_top(code)} raised while it loaded: {error!r}")
        trace = trace.tb_next
    if isinstance(error, ModuleNotFoundError):
        return f"ModuleNotFoundError {error.name}"
    if error.name is not None and error.name_from is not None:
        return f"ImportError {error.name} {error.name_from}"
    return f'ImportError "{error}"'


def given(name, full):
    """Returns whether the path gives the file at `full` for `name`."""
    try:
        spec = importlib.util.find_spec(name)
    except ImportError as error:
        failure(error, full)
        return False
    return spec is not None and spec.origin is not None and os.path.realpath(spec.origin) == full


def asked(full, package):
    """Returns the dotted name that the file's one import statement asks for, and the name imported from it."""
    with open(full, encoding="utf-8") as text:
        body = ast.parse(text.read()).body
    (statement,) = [one for one in body if isinstance(one, (ast.Import, ast.ImportFrom))]
    if isinstance(statement, ast.Import):
        (alias,) = statement.names
        return alias.name, None
    (alias,) = statement.names
    written = "." * statement.level + (statement.module or "")
    try:
        return importlib.util.resolve_name(written, package or ""), alias.name
    except ImportError:
        return None, alias.name


def held(name, module, file):
    """Returns what `sys.modules` holds for `name`: a path from the top, `-`, or nothing."""
    if name == module:
        return file
    loaded = sys.modules.get(name)
    if loaded is None:
        return None
    where = getattr(loaded, "__file__", None)
    return "-" if where is None else from_top(where)


def run(file, module):
    """Runs `file` as `module`, or by its path, and returns the line of what it loaded."""
    full = os.path.join(TREE, file)
    raised = None
    try:
        if module is None:
            runpy.run_path(full, run_name="__main__")
        else:
            importlib.import_module(module)
    except ImportError as error:
        raised = failure(error, full)
    package = None
    if module is not None:
        package = module if file.endswith("/__init__.py") else module.rpartition(".")[0]
    name, imported = asked(full, package)
    chain = []
    parts = name.split(".") if name else []
    for count in range(1, len(parts) + 1):
        where = held(".".join(parts[:count]), module, file)
        if where is None:
            break
        chain.append(where)
    else:
        if imported not in (None, "*"):
            where = held(f"{name}.{imported}", module, file)
            if where is not None:
                chain.append(where)
    words = [f"[{module or '-'}]", *chain]
    if raised is not None:
        words += ["!", raised]
    return " ".join(words)


def child(file, roots, module):
    """Answers one question in a child of its own, and returns its line, or nothing."""
    read_end, write_end = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.close(read_end)
        status = 0
        try:
            sys.path[:] = [os.path.normpath(os.path.join(TREE, root)) for root in roots] + OWN
            full = os.path.realpath(os.path.join(TREE, file))
            line = ""
            if module is None or given(module, full):
                line = run(file, module)
            os.write(write_end, line.encode())
        # Whatever the child raises ends the recording: its parent reads the status.
        except BaseException as error:
            os.write(2, f"{file} on {' '.join(roots)}: {error!r}\n".encode())
            status = 1
        os._exit(status)
    os.close(write_end)
    with os.fdopen(read_end) as answer:
        line = answer.read()
    _, status = os.waitpid(pid, 0)
    if status != 0:
        raise SystemExit(2)
    return line


def main():
    """Answers each question of standard input."""
    for question in sys.stdin:
        file, *roots = question.rstrip("\n").split("\t")
        lines = [line for name in names(file, roots) if (line := child(file, roots, name))]
        if not lines:
            lines = [child(file, roots, None)]
        sys.stdout.write("".join(line + "\n" for line in lines) + ".\n")
        sys.stdout.flush()


main()
