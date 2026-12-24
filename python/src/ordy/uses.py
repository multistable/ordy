# SPDX-License-Identifier: MIT OR Apache-2.0
"""What a run of tests uses: each path, with who opened, loaded, listed or checked it.

Python tells an audit hook of each file that it opens, each folder that it
lists, each module whose code it runs and each program that it starts. It
tells of no check that a path exists, and of no import of a module that is
loaded already, so the functions that make those are wrapped.

Each process that it starts is learned by its id: a child interpreter hears
its own uses, by the start-up files, and writes them as it ends, and they are
credited to whoever started it. Every other is taken as one that used every
file, and so is each that lives on while a later test runs.

All of this is done while a test runs, which may have put a function of its
own in the place of one of Python's. So this module names `os` only to wrap
its functions, and asks the system by `ordy._system`.
"""

import builtins
import functools
import importlib
import os
import subprocess
import sys
from collections import defaultdict
from collections.abc import Callable, Generator, Iterator, Mapping
from contextlib import contextmanager, suppress
from json import JSONDecoder, JSONEncoder
from stat import S_ISDIR, S_ISREG
from threading import get_ident
from types import CodeType, FrameType, FunctionType, ModuleType
from typing import Final, Literal, NamedTuple, cast, get_args
from urllib.parse import unquote, urlsplit

from ordy._system import FRAME, OPEN, system

Use = Literal["checked", "listed", "loaded", "opened"]
"""What an actor did with a path, in the words of a recording."""

Actor = tuple[Literal["file", "run", "test"], str]
"""Who used a path: a test, a file of the repository, or the run as a whole, whose text is empty."""

ENCODE: Final = JSONEncoder(separators=(",", ":")).encode
"""Writes a line of a child's file. `json.dumps` makes an encoder by a name that a test replaces."""

DECODE: Final = JSONDecoder().decode
"""Reads a line of a child's file, as `ENCODE` wrote it."""

RUN: Final[Actor] = ("run", "")
"""The run as a whole: what no test and no file of the repository did."""

STARTS: Final = frozenset(
    {
        "_winapi.CreateProcess",
        "cpython.PyInterpreterState_New",
        "os.exec",
        "os.fork",
        "os.forkpty",
        "os.posix_spawn",
        "os.spawn",
        "os.startfile",
        "os.system",
        "pty.spawn",
        "subprocess.Popen",
    }
)
"""The audit events of a program, or of an interpreter, that starts and that nothing here hears."""

PLUMBING: Final = frozenset(
    {
        "codecs",
        "genericpath",
        "glob",
        "inspect",
        "io",
        "ntpath",
        "os",
        "pathlib",
        "posixpath",
        "tokenize",
    }
)
"""The standard library's modules that reach a file for whoever called them."""

EXISTENCE: Final = frozenset(
    {
        "exists",
        "is_dir",
        "is_file",
        "is_junction",
        "is_mount",
        "is_symlink",
        "isdir",
        "isfile",
        "isjunction",
        "islink",
        "ismount",
        "lexists",
    }
)
"""The functions of `PLUMBING` that ask whether a path is there, and nothing of what it holds."""

RESOLVERS: Final = frozenset({"_joinrealpath", "realpath", "resolve"})
"""The functions of `PLUMBING` that follow a path's links: the path is named, and not used yet."""

IMPORTERS: Final = (
    "_frozen_importlib",
    "_pytest.assertion.rewrite",
    "hypothesis.internal.constants_ast",
    "importlib._bootstrap",
)
"""The modules that read a module's text because it is loaded: that its code runs is what is told.

Hypothesis' reads the constants of each module that is loaded, to draw its examples from.
"""

INSTALLED: Final = ("importlib.metadata", "importlib_metadata", "pkg_resources")
"""The modules that look in the folders of Python's path for what is installed there."""

RUNNER: Final = ("_pytest", "pluggy")
"""Pytest itself, which walks the folders that it collects and looks for its own files."""

FINDERS: Final = (*IMPORTERS, *INSTALLED, *RUNNER)
"""The modules whose listing of a folder, or check of a path, finds a file and uses none."""

Function = Callable[..., object]
"""A function of Python's that is wrapped, or what wraps it."""

USES: Final[dict[str, Use]] = {use: use for use in get_args(Use)}
"""Each use, by its name, as a child writes it."""


class Program(NamedTuple):
    """What a process was started to run, as it was found before the process began."""

    file: str
    """The file that runs first in it, a whole path: the program's own, or the one that the first
    line of a script names."""
    words: tuple[str, ...]
    """What that file is given after its own name: the words after the first, and before them the
    script, where the program is one."""
    options: tuple[str, ...] = ()
    """What a script's first line gives that file before those words, each word on its own."""
    search: str | None = None
    """The path on which `env` looks for that file, where a script's first line has it look."""


Asked = Callable[[tuple[object, ...], dict[str, object]], Program | None]
"""What reads, from what a function that starts a process is given, what the process runs."""

Heard = tuple[list[tuple[Use, str, set[Actor]]], set[Actor] | None, set[str]]
"""What a child wrote of itself: each use, with the files that made it; the files that started a
process it did not hear, where it started one; and the files loaded before it heard."""


class Child:
    """A process that this one started: who started it, and what it was asked to run."""

    def __init__(self, actors: set[Actor], program: Program | None, birth: int) -> None:
        """Keeps a process, the `birth`-th that was learned, where nothing may run before Python.

        Its `program` is nothing where something else may run in it first: the
        process that a fork made, or Python code that runs in it before the
        program does, or a file that it opens before it; or where no file that
        may run was found for it.
        """
        self.actors = actors
        self.program = program
        self.birth = birth


class Uses:
    """Each use of a path beneath a folder that this process makes, with its actors.

    A use is credited to the test in hand, and to every file of the repository
    whose code is on the stack. A value that such a file keeps, as a cached
    function or a fixture of a conftest does, is read once for whichever test
    asks first, and each test that reaches the file may depend on it.
    """

    def __init__(self, top: str, folder: str | None = None) -> None:
        """Starts with no use of a path beneath `top`, a folder with no link on the way to it.

        `folder` is where the child interpreters that this process starts
        write what they used, each by its process's id.
        """
        self.test: str | None = None
        self.shared = False
        self.fault: str | None = None
        self.made: defaultdict[Use, defaultdict[str, set[Actor]]] = defaultdict(
            lambda: defaultdict(set)
        )
        self.starters: set[Actor] = set()
        self.before: set[str] = set()
        """The files beneath the folder whose code was loaded before the uses were heard."""
        self.children: dict[int, Child] = {}
        """Each process that was started, by its id, until what it used is read."""
        self.processes: set[int] = set()
        """The id of each process that was started and was not seen to end."""
        self._folder = folder
        self._births = 0
        self._quiet: set[int] = set()
        """The threads in a call that starts a process and learns it once it returns."""
        self._top = top
        self._hearing = False
        self._ran: set[str] = set()
        self._restore: list[Callable[[], None]] = []
        self._began: dict[str, object] = {}
        """How this process began, as `lines` writes it: what it runs may change each since."""
        # Of the files of code alone, which are few and are asked for again and again:
        # a stack is long, and a library may import millions of times, in a function.
        self._file = functools.cache(self.path)
        self._events: dict[str, Callable[[tuple[object, ...], FrameType | None], None]] = {
            "exec": self._run,
            "open": self._open,
            "os.listdir": self._list,
            "os.scandir": self._list,
            "sqlite3.connect": self._connect,
            **dict.fromkeys(STARTS, self._start),
        }

    def path(self, named: object) -> str | None:
        """Returns `named` as a path from the top, or nothing where no commit can hold it there.

        Nor is there one where nobody can tell where it leads, as `_place` says.
        """
        with suppress(OSError):
            return self._place(named)
        return None

    def _place(self, named: object) -> str | None:
        """Returns `named` as a path from the top, or nothing where no commit can hold it there.

        Raises:
            OSError: it is relative, and the system does not name the current
                folder, which is gone, or beneath a folder that may not be read.

        """
        if not isinstance(named, str | bytes | system.PathLike):
            return None
        # What Python tells of a use has no type.
        text = system.fsdecode(named)  # pyright: ignore[reportUnknownArgumentType]
        # The name of code that stands in no file, and one that no file can have.
        if text.startswith("<") or "\0" in text:
            return None
        # A link within the repository is kept, which `realpath` would follow.
        whole = system.path.abspath(text)
        # A text that holds what no path does is the name of no file.
        with suppress(ValueError):
            return beneath(self._top, whole)
        return None

    def _used(self, named: object, frame: FrameType | None) -> str | None:
        """Returns the path that the code of `frame` used, or nothing where no commit can hold it.

        Where nobody can tell where it leads, as `_place` says, it may lead to
        any file, as `../a` does from a folder that is gone: whoever used it
        is taken for one that used every file.
        """
        try:
            return self._place(named)
        except OSError:
            self.starters |= self._actors(frame)
            return None

    def credit(self, use: Use, path: str, frame: FrameType | None) -> None:
        """Credits a use of `path`, made by the code of `frame`, to each of its actors."""
        self.made[use][path].update(self._actors(frame) - {("file", path), ("test", path)})

    def _actors(self, frame: FrameType | None) -> set[Actor]:
        actors: set[Actor] = set()
        importing = False
        while frame is not None:
            path = self._file(frame.f_code.co_filename)
            if path is not None and path != self.test:
                actors.add(("file", path))
                importing = importing or frame.f_code.co_name == "<module>"
            frame = frame.f_back
        # What no file of the repository did is every test's where no test is
        # in hand, and where a fixture is made that later tests are given too.
        # So is what a hook of a conftest did then, which acts on the whole run.
        if (not actors and (self.test is None or self.shared)) or (
            self.test is None and not importing
        ):
            actors.add(RUN)
        if self.test is not None:
            actors.add(("test", self.test))
        return actors

    def start(self) -> None:
        """Hears each use from now on, and credits what is loaded already to the run."""
        for module in list(sys.modules.values()):
            path = self.path(getattr(module, "__file__", None))
            if path is not None:
                self.made["loaded"][path].add(RUN)
                self.before.add(path)
        self._wrap(builtins, "__import__", self._imported)
        self._wrap(importlib, "import_module", self._imported_by_name)
        self._wrap(os, "stat", self._looked_up)
        self._wrap(os, "lstat", self._looked_up)
        self._wrap(os, "access", self._accessed)
        program = self._learns(_returned, _forked_into)
        with suppress(ImportError):
            # `multiprocessing` starts a program by this function, and no event tells of it.
            posix = importlib.import_module("_posixsubprocess")
            self._wrap(posix, "fork_exec", program)
        if getattr(subprocess, "_fork_exec", None) is not None:
            # `subprocess` holds that function under a name of its own, taken as it was imported.
            self._wrap(subprocess, "_fork_exec", program)
        # `subprocess` tells of a program before it starts one, and holds its id once it has.
        self._wrap(subprocess.Popen, "_execute_child", self._learns(_its_own, None))
        for name, asked in (("posix_spawn", _spawned), ("posix_spawnp", _spawned_by_name)):
            if hasattr(os, name):
                self._wrap(os, name, self._learns(_returned, asked))
        if hasattr(os, "fork"):
            self._wrap(os, "fork", self._learns(_returned, None))
        if hasattr(os, "forkpty"):
            self._wrap(os, "forkpty", self._learns(_first, None))
        # A process of `multiprocessing` begins here, by each start method: the
        # forkserver forks one for a message over a socket, which nothing tells of.
        process = importlib.import_module("multiprocessing.process")
        self._wrap(process.BaseProcess, "start", self._learns(_its_own, None))
        self._began = {
            "argv": list(sys.orig_argv),
            "executable": sys.executable,
            "search": system.environ.get("PATH"),
        }
        sys.addaudithook(self._hook)
        self._hearing = True

    def stop(self) -> None:
        """Hears nothing from now on, and puts back each function that was wrapped."""
        self._hearing = False
        while self._restore:
            self._restore.pop()()

    def _wrap(
        self, holder: ModuleType | type, name: str, wrap: Callable[[Function], Function]
    ) -> None:
        original: Function = getattr(holder, name)
        wrapper = functools.update_wrapper(wrap(original), original)
        setattr(holder, name, wrapper)
        self._restore.append(lambda: setattr(holder, name, original))
        for able in (os.supports_dir_fd, os.supports_fd, os.supports_follow_symlinks):
            if original in able:
                able.add(wrapper)
                self._restore.append(functools.partial(able.discard, wrapper))

    # A fault here must not reach the code that is heard, and must not pass for
    # a use that nobody made: it is kept, and the run then gives no recording.
    @contextmanager
    def _kept(self) -> Generator[None]:
        try:
            yield
        # Whatever it is, the suite's own code must not meet it.
        except Exception as error:  # noqa: BLE001
            self.fault = self.fault or repr(error)

    def _hook(self, event: str, args: tuple[object, ...]) -> None:
        hear = self._events.get(event) if self._hearing else None
        if hear is not None:
            with self._kept():
                hear(args, _caller())

    def _open(self, args: tuple[object, ...], frame: FrameType | None) -> None:
        if frame is not None and frame.f_globals is globals():
            # What this module reads itself, as a script's first line, is nobody's use.
            return
        named, mode, flags = args
        path = None if _written(mode, flags) else self._used(named, frame)
        if path is None or path.endswith(".pyc"):
            return
        if path.endswith(".py"):
            asker, _ = _asker(frame)
            if asker.startswith(IMPORTERS) or (asker == "linecache" and path in self._ran):
                return
        self.credit("opened", path, frame)

    def _connect(self, args: tuple[object, ...], frame: FrameType | None) -> None:
        named = args[0]
        if isinstance(named, str) and named.startswith("file:"):
            named = unquote(urlsplit(named).path)
        path = self._used(named, frame)
        if path is not None:
            self.credit("opened", path, frame)

    def _run(self, args: tuple[object, ...], frame: FrameType | None) -> None:
        code = args[0]
        if not isinstance(code, CodeType) or code.co_name != "<module>":
            return
        path = self._used(code.co_filename, frame)
        if path is not None:
            self._ran.add(path)
            self._load(path, frame)

    def _load(self, path: str, frame: FrameType | None) -> None:
        actors = self._actors(frame) - {("file", path), ("test", path)}
        if RUN in actors and _for_conftest(frame):
            # That pytest loads a conftest, and each package on the way to it, for
            # the tests beneath it is an edge of the graph.
            actors.discard(RUN)
        self.made["loaded"][path] |= actors

    def _list(self, args: tuple[object, ...], frame: FrameType | None) -> None:
        if _asker(frame)[0].startswith(FINDERS):
            return
        path = self._used("." if args[0] is None else args[0], frame)
        if path is not None:
            self.credit("listed", path, frame)

    def _start(self, _: tuple[object, ...], frame: FrameType | None) -> None:
        if get_ident() not in self._quiet:
            self.starters |= self._actors(frame)

    @contextmanager
    def _starting(self) -> Generator[None]:
        """Takes no start that an event tells of in this thread for the block, which learns it."""
        thread = get_ident()
        if thread in self._quiet:
            yield
            return
        self._quiet.add(thread)
        try:
            yield
        finally:
            self._quiet.discard(thread)

    def _learns(
        self, pid: Callable[[object, tuple[object, ...]], object], program: Asked | None
    ) -> Callable[[Function], Function]:
        """Returns what wraps a function that starts a process, to learn the process by its id.

        `pid` reads the id from what the function returns and what it is given,
        and `program` what the process is asked to run, where it runs one, before
        it runs: it may move or write anew what it was started from.
        """

        def wrap(original: Function) -> Function:
            def learned(*args: object, **kwargs: object) -> object:
                hearing = self._hearing
                births = self._births
                actors: set[Actor] = set()
                asked: Program | None = None
                if hearing:
                    with self._kept():
                        actors = self._actors(_caller())
                        asked = None if program is None else program(args, kwargs)
                try:
                    if not hearing:
                        return original(*args, **kwargs)
                    with self._starting():
                        made = original(*args, **kwargs)
                except BaseException as error:
                    # A start that failed on its way may have run something all the same.
                    self.starters |= actors
                    _unseen(error)
                    raise
                with self._kept():
                    self._learn(pid(made, args), actors, asked, births)
                return made

            return learned

        return wrap

    def _learn(self, pid: object, actors: set[Actor], program: Program | None, births: int) -> None:
        """Keeps a process that was started by its id, with who started it and what it runs.

        A process that the call learned already, as `subprocess` learns the one
        whose program it runs, gains the actors. Id 0 is the copy that a fork
        makes, in which this runs too; a start that gives no id is not heard.
        """
        if not isinstance(pid, int) or isinstance(pid, bool):
            self.starters |= actors
            return
        if pid == 0:
            return
        child = self.children.get(pid)
        if child is not None and child.birth > births:
            child.actors |= actors
            return
        if child is not None:
            # A process that ended, whose id is given again: what it used is not read.
            self.starters |= child.actors
        self._births += 1
        self.children[pid] = Child(set(actors), program, self._births)
        self.processes.add(pid)
        if self._folder is not None:
            # What another process of that id wrote is nobody's that this one knows.
            with suppress(FileNotFoundError):
                system.unlink(system.path.join(self._folder, f"{pid}.jsonl"))

    def lives(self) -> bool:
        """Says whether a process that was started may live still, and forgets each that ended.

        Each is asked by the signal 0, which reaps nothing, as a wait would: a
        process is its starter's to wait for. One that ended, and that nobody
        waited for yet, answers as one that lives.
        """
        self.processes -= {pid for pid in self.processes if not _lives(pid)}
        return bool(self.processes)

    def fold(self) -> None:
        """Credits what each child used to whoever started it, and takes each other for a starter.

        A child is heard where it ran Python before anything else, as it was
        asked to, and wrote what it used whole, as it ended: each use is then
        credited to whoever started it, and to each file of the child's that
        made it. Every other process, and one that lives still, used what
        nobody heard.
        """
        while self.children:
            pid, child = self.children.popitem()
            heard = self._heard(pid, child.program)
            if heard is None:
                self.starters |= child.actors
                continue
            made, started, before = heard
            for use, path, files in made:
                self.made[use][path] |= child.actors | files
            if started is not None:
                self.starters |= child.actors | started
            self.before |= before

    def _heard(self, pid: int, program: Program | None) -> Heard | None:
        """Returns what the child of `pid` wrote of itself, where it is heard: it is read once."""
        if self._folder is None:
            return None
        file = system.path.join(self._folder, f"{pid}.jsonl")
        try:
            with OPEN(file, encoding="utf-8") as opened:
                text = opened.read()
            system.unlink(file)
        except OSError:
            return None
        try:
            return _read(text, program)
        except (KeyError, TypeError, ValueError):
            # A file that a child wrote in part, as it was ended, is no whole one.
            return None

    def lines(self) -> Iterator[str]:
        """Returns what this process used, as a child writes it for the process that started it.

        The first line holds the words that Python was given, the file that it
        runs as, the path that its process began to look for programs on, the
        files loaded before the uses were heard and, where it started a process
        that it did not hear, the files that did; each next line a use, with
        the files that made it; and the last says that the lines are whole.
        What no file made is its starter's, not named here.
        """
        head = {**self._began, "before": sorted(self.before)}
        if self.starters:
            head["started"] = _files(self.starters)
        yield _line(head)
        for use, paths in sorted(self.made.items()):
            for path, actors in sorted(paths.items()):
                yield _line({"use": use, "path": path, "files": _files(actors)})
        yield _line({"whole": True})

    def _look(self, named: object, frame: FrameType | None, *, held: bool) -> None:
        """Credits a path that was asked for: `held`, where the answer tells of its contents."""
        asker, through = _asker(frame)
        if through & RESOLVERS or asker.startswith(FINDERS):
            return
        path = self._used(named, frame)
        if path is not None:
            asked = held and not through & EXISTENCE and _is_file(f"{self._top}/{path}")
            self.credit("opened" if asked else "checked", path, frame)

    def _looked_up(self, original: Function) -> Function:
        def looked_up(path: object, *args: object, **kwargs: object) -> object:
            try:
                return original(path, *args, **kwargs)
            except BaseException as error:
                _unseen(error)
                raise
            finally:
                if self._hearing and kwargs.get("dir_fd") is None:
                    with self._kept():
                        # A time or a size moves with what the file holds.
                        self._look(path, _caller(), held=True)

        return looked_up

    def _accessed(self, original: Function) -> Function:
        def accessed(path: object, *args: object, **kwargs: object) -> object:
            if self._hearing and kwargs.get("dir_fd") is None:
                with self._kept():
                    self._look(path, _caller(), held=False)
            try:
                return original(path, *args, **kwargs)
            except BaseException as error:
                _unseen(error)
                raise

        return accessed

    def _imported(self, original: Function) -> Function:
        def imported(name: str, *args: object, **kwargs: object) -> object:
            try:
                module = original(name, *args, **kwargs)
            except BaseException as error:
                _unseen(error)
                raise
            # The four after the name: `globals`, `locals`, `fromlist` and `level`.
            level = args[3] if len(args) > 3 else kwargs.get("level", 0)  # noqa: PLR2004
            if self._hearing and level == 0:
                with self._kept():
                    self._name(name, _caller())
            return module

        return _as_the_import_system(imported)

    def _imported_by_name(self, original: Function) -> Function:
        def imported_by_name(name: str, package: str | None = None) -> object:
            try:
                module = original(name, package)
            except BaseException as error:
                _unseen(error)
                raise
            if self._hearing:
                with self._kept():
                    self._name(getattr(module, "__name__", name), _caller())
            return module

        return _as_the_import_system(imported_by_name)

    def _name(self, name: str, frame: FrameType | None) -> None:
        """Credits the load of a module that a name gave, and of each package above it.

        A module that is loaded already runs no code as it is imported again.
        An import statement of a module's own is an edge of the graph.
        """
        if (
            frame is not None
            and frame.f_code.co_name == "<module>"
            and self._file(frame.f_code.co_filename) is not None
        ):
            return
        while name:
            path = self._file(getattr(sys.modules.get(name), "__file__", None))
            if path is not None:
                self._load(path, frame)
            name = name.rpartition(".")[0]


def _unseen(error: BaseException) -> None:
    """Takes the frame of the wrapper that `error` is leaving from its traceback.

    Python puts a frame at the head of an error's traceback as the error
    enters it, after whatever the error held, as one that is raised again
    holds where it was raised before; so in the handler of a wrapper, around
    its call of what it wraps, the head is the wrapper's own. A bare `raise`
    adds no frame as it leaves, and the caller then puts its own before what
    the wrapped function gave, as it does where nothing wraps it.
    """
    held = error.__traceback__
    if held is not None:
        error.__traceback__ = held.tb_next


def _as_the_import_system(function: FunctionType) -> FunctionType:
    """Returns `function`, its code named as a file of the import system's.

    Python's warnings pass over the frames of the import system, by the name
    of their file, to say which line imported a module: so a module that
    warns of who imported it names the line that it names unheard.
    """
    function.__code__ = function.__code__.replace(co_filename="<frozen importlib._bootstrap>")
    return function


def _caller() -> FrameType | None:
    """Returns the frame that called the function that asks, or none where Python's own C did.

    No variable here holds this function's own frame: that would be a cycle,
    which keeps what each caller holds until Python next collects its garbage.
    An interpreter tells of the code that it is given to run, as `-c`'s, from
    no frame.
    """
    with suppress(ValueError):
        return FRAME(2)
    return None


@functools.cache
def beneath(top: str, path: str) -> str | None:
    """Returns the absolute `path` from `top`, or nothing where no commit can hold it there.

    A path that lies elsewhere may lead there by a link, as `/tmp` does on a
    Mac: so each is followed, once.
    """
    if path != top and not path.startswith(top + system.sep):
        path = system.path.realpath(path)
        if path != top and not path.startswith(top + system.sep):
            return None
    names = path[len(top) :].split(system.sep)[1:]
    return None if {".git", "__pycache__"} & set(names) else "/".join(names) or "."


def _is_file(path: str) -> bool:
    try:
        return not S_ISDIR(system.stat(path).st_mode)
    except (OSError, ValueError):
        return False


def _written(mode: object, flags: object) -> bool:
    """Says whether a file is opened to be written alone, anew or added to, and not read."""
    if isinstance(mode, str):
        return bool(set("wx") & set(mode)) or ("a" in mode and "+" not in mode)
    if not isinstance(flags, int):
        return False
    return flags & system.O_ACCMODE == system.O_WRONLY or bool(flags & system.O_TRUNC)


def _for_conftest(frame: FrameType | None) -> bool:
    """Says whether pytest is importing a conftest, and not a plugin that a conftest names."""
    while frame is not None:
        if frame.f_globals.get("__name__") == "_pytest.config":
            if frame.f_code.co_name == "import_plugin":
                return False
            if frame.f_code.co_name == "_importconftest":
                return True
        frame = frame.f_back
    return False


def _asker(frame: FrameType | None) -> tuple[str, frozenset[str]]:
    """Returns the module that asked, past `PLUMBING`, and the functions of it on the way."""
    through: set[str] = set()
    while frame is not None:
        module = str(frame.f_globals.get("__name__", ""))
        # A function that another `Uses` wrapped asks for whoever called it.
        if module != __name__ and module.partition(".")[0] not in PLUMBING:
            return module, frozenset(through)
        through.add(frame.f_code.co_name)
        frame = frame.f_back
    return "", frozenset(through)


def _returned(made: object, _: tuple[object, ...]) -> object:
    """The id of a process, as the function that started it returns it."""
    return made


def _first(made: object, _: tuple[object, ...]) -> object:
    """The id of a process, first of what the function that started it returns, as `forkpty`."""
    return _items(made)[0] if _items(made) else None


def _its_own(_: object, args: tuple[object, ...]) -> object:
    """The id of a process, as the object whose method started it holds it."""
    return getattr(args[0], "pid", None) if args else None


def _forked_into(args: tuple[object, ...], _: dict[str, object]) -> Program | None:
    """What `fork_exec` runs: the first that may run of the files that it tries."""
    if any(callable(arg) for arg in args):
        # A function given to run in the forked process before the program, unheard.
        return None
    given = dict(enumerate(args))
    # The fifth is the folder that the process begins in, and the sixth its environment.
    return _program(given.get(0), given.get(1), given.get(4), given.get(5))


def _spawned(args: tuple[object, ...], kwargs: dict[str, object]) -> Program | None:
    """What `posix_spawn` runs: the file that it is given."""
    if any(
        _items(action)[:1] == [system.POSIX_SPAWN_OPEN]
        for action in _items(kwargs.get("file_actions") or ())
    ):
        # A file that the process opens before the program runs, unheard.
        return None
    given = dict(enumerate(args))
    return _program(given.get(1), (given.get(0),), None, given.get(2))


def _spawned_by_name(args: tuple[object, ...], kwargs: dict[str, object]) -> Program | None:
    """What `posix_spawnp` runs, or nothing for a bare name: where it finds one, it does not say."""
    with suppress(TypeError):
        if args and "/" in _text(args[0]):
            return _spawned(args, kwargs)
    return None


def _program(words: object, files: object, folder: object, variables: object) -> Program | None:
    """Returns what runs first in a process, and the words that it is given, or nothing.

    Of `files`, each read from `folder`, it is the first that may run, as
    `execvp` takes it: no file after it runs, whatever it is. A script is run
    by the file that its first line names, found as the process finds it, with
    its environment's `variables`. All of it is read before the process
    begins, since what runs in it may change each.
    """
    try:
        here = "" if folder is None else _text(folder)
        if not system.path.isabs(here):
            # Asked for here alone, since the system may name none.
            here = system.path.join(system.getcwd(), here)
        tried = [system.path.join(here, _text(file)) for file in _items(files)]
        place = next((place for place, file in enumerate(tried) if _may_run(file)), None)
        rest = tuple(map(_text, _items(words)))[1:]
        if place is None:
            return None
        first = _first_line(tried[place])
        if not first.startswith("#!"):
            return Program(tried[place], rest)
        # A script is given to what runs it by the name that it was started by.
        return _script(first, here, variables, (_text(_items(files)[place]), *rest))
    except (OSError, TypeError):
        # A relative path, and no current folder that the system names; or a
        # word that is none.
        return None


def _script(first: str, here: str, variables: object, words: tuple[str, ...]) -> Program | None:
    """Returns what runs a script by its `first` line, in a process that begins in `here`.

    It is the file that the line names, or, where that is `env`, the first
    that may run of the name that comes next: on the path of the process's
    `variables`, or from `here` where the name is a path. An option of
    `env`'s, as `-S`, or a variable to set, stands where the name would, and
    names no file.
    """
    named, *options = first.removeprefix("#!").split() or [""]
    if named.rpartition("/")[2] != "env":
        return Program(system.path.join(here, named), words, tuple(options))
    name, *options = options or ["/"]
    search = None if "/" in name else _path(variables)
    # An empty entry of the path is the folder that the process begins in.
    folders = (search or "").split(system.pathsep)
    files = (system.path.join(here, folder, name) for folder in folders)
    runs = next(filter(_may_run, files), None)
    return None if runs is None else Program(runs, words, tuple(options), search)


def _path(variables: object) -> str:
    """Returns the path on which a process of those `variables` looks for a program.

    They are a mapping, or texts such as `PATH=/bin`; where they are none,
    the process has this one's, whatever a test put in the place of
    `os.environ`.

    Raises:
        TypeError: they hold no path, or a word that is none.

    """
    if variables is None:
        variables = system.environ
    if isinstance(variables, Mapping):
        pairs = list(cast("Mapping[object, object]", variables).items())
    else:
        pairs = [_text(one).partition("=")[::2] for one in _items(variables)]
    path = next((value for name, value in pairs if _text(name) == "PATH"), None)
    return _text(path)


def _may_run(file: str) -> bool:
    """Says whether `file` is there, and may be run."""
    try:
        mode = system.stat(file).st_mode
    except (OSError, ValueError):
        return False
    return S_ISREG(mode) and bool(mode & 0o111)


def _items(value: object) -> list[object]:
    """Returns the items of a list or a tuple, and none of anything else."""
    return list(cast("list[object]", value)) if isinstance(value, list | tuple) else []


def _text(word: object) -> str:
    """Returns a word given to a program, as Python's own `sys.orig_argv` holds it.

    Raises:
        TypeError: the word is no text, bytes or path.

    """
    if not isinstance(word, str | bytes | system.PathLike):
        raise TypeError(word)
    # A path's own type is not known here.
    return system.fsdecode(word)  # pyright: ignore[reportUnknownArgumentType]


def _ran(program: Program, head: dict[str, object]) -> bool:
    """Says whether Python, as a child's `head` tells of it, ran first in the process, as asked.

    The file that was to run first is that Python's own, and Python was given
    the words asked, under any name, since a launcher of Python's may run it
    under another. Where a shell ran Python in its place, or a Python that
    does not hear ran one that does, the file is the shell's, or the other
    Python's, and where a Python ran itself again, its options differ: what
    the first did is not heard. Nor is it known what ran first where `env`
    looked on another path than the one that was read, as where a test set it
    by `os.putenv`, which Python's own `os.environ` does not see.
    """
    given = tuple(str(word) for word in _items(head["argv"])[1:])
    after = len(given) - len(program.words)
    # One system gives a first line's options as one word, and another each on its own.
    options = tuple(" ".join(given[:after]).split())
    return (
        (options, given[after:]) == (program.options, program.words)
        and program.search in (None, head["search"])
        and _same(head["executable"], program.file)
    )


def _first_line(file: str) -> str:
    """Returns the first line of a file, or nothing where it may not be read."""
    try:
        # This module's own call, by which `Uses` knows the file as no use.
        with OPEN(file, "rb") as opened:
            # A first line that names a program is short; a longer one names none that runs.
            return opened.readline(4096).decode("utf-8", "replace").strip()
    except OSError:
        return ""


def _same(one: object, other: str) -> bool:
    """Says whether two paths name one file, and each in one folder.

    A virtual environment's Python is most often a link to the Python that it
    was made from, which does not hear: one file, in two folders.
    """
    if not isinstance(one, str):
        return False
    pairs = (one, other), (system.path.dirname(one), system.path.dirname(other))
    try:
        return all(system.path.samefile(*pair) for pair in pairs)
    except OSError:
        return False


def _read(text: str, program: Program | None) -> Heard | None:
    """Returns what a child wrote, where it is whole and the child ran Python first, as asked.

    Raises:
        KeyError: a line misses a field, or names no use.
        TypeError: a field holds no value of its kind.
        ValueError: a line is no JSON, or there is none.

    """
    head, *lines, end = (DECODE(line) for line in text.splitlines())
    if end != {"whole": True} or program is None:
        return None
    if not _ran(program, head):
        return None
    made: list[tuple[Use, str, set[Actor]]] = [
        (USES[line["use"]], _str(line["path"]), _actors(line["files"])) for line in lines
    ]
    started = head.get("started")
    before = {_str(path) for path in _list(head["before"])}
    return made, None if started is None else _actors(started), before


def _str(value: object) -> str:
    """Returns a text that a child wrote.

    Raises:
        TypeError: it is none.

    """
    if not isinstance(value, str):
        raise TypeError(value)
    return value


def _list(value: object) -> list[object]:
    """Returns a list that a child wrote.

    Raises:
        TypeError: it is none.

    """
    if not isinstance(value, list):
        raise TypeError(value)
    return cast("list[object]", value)


def _actors(paths: object) -> set[Actor]:
    """Returns the files of the repository that a child names, as actors.

    Raises:
        TypeError: it names something other than a list of paths.

    """
    return {("file", _str(path)) for path in _list(paths)}


def _files(actors: set[Actor]) -> list[str]:
    """Returns the files of the repository among `actors`, sorted."""
    return sorted(path for kind, path in actors if kind == "file")


def _line(fields: dict[str, object]) -> str:
    return ENCODE(fields) + "\n"


def _lives(pid: int) -> bool:
    """Says whether the process of `pid` may live: one that ended, unwaited for, answers too."""
    if system.name != "posix":
        # Windows ends the process that its `os.kill` names, whatever the signal.
        return True
    try:
        system.kill(pid, 0)
    except ProcessLookupError:
        return False
    except OSError:
        # It lives, and is another's: an id that was given again.
        return True
    return True
