# SPDX-License-Identifier: MIT OR Apache-2.0
"""What a run of tests uses: each path, with who opened, loaded, listed or checked it.

Python tells an audit hook of each file that it opens, each folder that it
lists, each module whose code it runs and each program that it starts. It
tells of no check that a path exists, and of no import of a module that is
loaded already, so the functions that make those are wrapped.
"""

import builtins
import functools
import importlib
import os
import stat
import sys
from collections import defaultdict
from collections.abc import Callable, Generator
from contextlib import contextmanager, suppress
from pathlib import PurePath
from types import CodeType, FrameType, ModuleType
from typing import Final, Literal
from urllib.parse import unquote, urlsplit

Use = Literal["checked", "listed", "loaded", "opened"]
"""What an actor did with a path, in the words of a recording."""

Actor = tuple[Literal["file", "run", "test"], str]
"""Who used a path: a test, a file of the repository, or the run as a whole, whose text is empty."""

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


class Uses:
    """Each use of a path beneath a folder that this process makes, with its actors.

    A use is credited to the test in hand, and to every file of the repository
    whose code is on the stack. A value that such a file keeps, as a cached
    function or a fixture of a conftest does, is read once for whichever test
    asks first, and each test that reaches the file may depend on it.
    """

    def __init__(self, top: str) -> None:
        """Starts with no use of a path beneath `top`, a folder with no link on the way to it."""
        self.test: str | None = None
        self.shared = False
        self.fault: str | None = None
        self.made: defaultdict[Use, defaultdict[str, set[Actor]]] = defaultdict(
            lambda: defaultdict(set)
        )
        self.starters: set[Actor] = set()
        self.before: set[str] = set()
        """The files beneath the folder whose code was loaded before the uses were heard."""
        self._top = top
        self._hearing = False
        self._ran: set[str] = set()
        self._restore: list[Callable[[], None]] = []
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
        """Returns `named` as a path from the top, or nothing where no commit can hold it there."""
        if not isinstance(named, str | bytes | os.PathLike):
            return None
        # What Python tells of a use has no type.
        text = os.fsdecode(named)  # pyright: ignore[reportUnknownArgumentType]
        if text.startswith("<"):
            return None
        # A link within the repository is kept, which `Path.resolve` would follow.
        return _beneath(self._top, os.path.abspath(text))  # noqa: PTH100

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
        with suppress(ImportError):
            # `multiprocessing` starts a program by this function, and no event tells of it.
            posix = importlib.import_module("_posixsubprocess")
            self._wrap(posix, "fork_exec", self._started)
        # A process of `multiprocessing` begins here, by each start method: the
        # forkserver forks one for a message over a socket, which nothing tells of.
        process = importlib.import_module("multiprocessing.process")
        self._wrap(process.BaseProcess, "start", self._started)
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
        named, mode, flags = args
        path = None if _written(mode, flags) else self.path(named)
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
        path = self.path(named)
        if path is not None:
            self.credit("opened", path, frame)

    def _run(self, args: tuple[object, ...], frame: FrameType | None) -> None:
        code = args[0]
        if not isinstance(code, CodeType) or code.co_name != "<module>":
            return
        path = self.path(code.co_filename)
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
        path = self.path("." if args[0] is None else args[0])
        if path is not None and not _asker(frame)[0].startswith(FINDERS):
            self.credit("listed", path, frame)

    def _start(self, _: tuple[object, ...], frame: FrameType | None) -> None:
        self.starters |= self._actors(frame)

    def _look(self, named: object, frame: FrameType | None, *, held: bool) -> None:
        """Credits a path that was asked for: `held`, where the answer tells of its contents."""
        asker, through = _asker(frame)
        if through & RESOLVERS or asker.startswith(FINDERS):
            return
        path = self.path(named)
        if path is not None:
            asked = held and not through & EXISTENCE and _is_file(f"{self._top}/{path}")
            self.credit("opened" if asked else "checked", path, frame)

    def _looked_up(self, original: Function) -> Function:
        def looked_up(path: object, *args: object, **kwargs: object) -> object:
            try:
                return original(path, *args, **kwargs)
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
            return original(path, *args, **kwargs)

        return accessed

    def _imported(self, original: Function) -> Function:
        def imported(name: str, *args: object, **kwargs: object) -> object:
            module = original(name, *args, **kwargs)
            # The four after the name: `globals`, `locals`, `fromlist` and `level`.
            level = args[3] if len(args) > 3 else kwargs.get("level", 0)  # noqa: PLR2004
            if self._hearing and level == 0:
                with self._kept():
                    self._name(name, _caller())
            return module

        # Python's warnings pass over the frames of the import system, by the
        # name of their file, to say which line imported a module.
        imported.__code__ = imported.__code__.replace(co_filename="<frozen importlib._bootstrap>")
        return imported

    def _imported_by_name(self, original: Function) -> Function:
        def imported_by_name(name: str, package: str | None = None) -> object:
            module = original(name, package)
            if self._hearing:
                with self._kept():
                    self._name(getattr(module, "__name__", name), _caller())
            return module

        return imported_by_name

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

    def _started(self, original: Function) -> Function:
        def started(*args: object, **kwargs: object) -> object:
            if self._hearing:
                with self._kept():
                    self._start((), _caller())
            return original(*args, **kwargs)

        return started


STAT: Final = os.stat
"""`os.stat` as Python made it, by which this module asks without being heard."""


def _caller() -> FrameType:
    """Returns the frame that called the function that asks.

    No variable here holds this function's own frame: that would be a cycle,
    which keeps what each caller holds until Python next collects its garbage.
    """
    # Python names it as its own, and no public function gives a frame further up.
    return sys._getframe(2)  # noqa: SLF001  # pyright: ignore[reportPrivateUsage]


@functools.cache
def _beneath(top: str, path: str) -> str | None:
    """Returns the absolute `path` from `top`, or nothing where no commit can hold it there.

    A path that lies elsewhere may lead there by a link, as `/tmp` does on a
    Mac: so each is followed, once.
    """
    if path != top and not path.startswith(top + os.sep):
        path = os.path.realpath(path)
        if path != top and not path.startswith(top + os.sep):
            return None
    parts = PurePath(path).relative_to(top)
    return None if {".git", "__pycache__"} & set(parts.parts) else parts.as_posix()


def _is_file(path: str) -> bool:
    try:
        return not stat.S_ISDIR(STAT(path).st_mode)
    except (OSError, ValueError):
        return False


def _written(mode: object, flags: object) -> bool:
    """Says whether a file is opened to be written alone, anew or added to, and not read."""
    if isinstance(mode, str):
        return bool(set("wx") & set(mode)) or ("a" in mode and "+" not in mode)
    if not isinstance(flags, int):
        return False
    return flags & os.O_ACCMODE == os.O_WRONLY or bool(flags & os.O_TRUNC)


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
        if module.partition(".")[0] not in PLUMBING:
            return module, frozenset(through)
        through.add(frame.f_code.co_name)
        frame = frame.f_back
    return "", frozenset(through)
