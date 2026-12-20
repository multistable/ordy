# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the tests of every file share.

The workspace's version, read from its one home; a repository of their own;
the program that `cargo xtask verify` built from the tree and names in
`ORDY_TEST_PROGRAM`, installed as a distribution `ordy`; a fresh interpreter,
on the path of the one that runs them; and a Python of a given version, in an
environment where the wheel is installed.
"""

import json
import os
import subprocess
import sys
import tomllib
from collections.abc import Callable
from importlib import metadata
from pathlib import Path
from typing import Final
from urllib.parse import urlsplit
from urllib.request import url2pathname

import pytest

from ordy.graph import SCRIPT

MANIFEST: Final = Path(__file__).resolve().parents[2] / "Cargo.toml"
"""The workspace's manifest, two folders above this file's: the one home of the version."""


@pytest.fixture
def workspace_version() -> str:
    """Returns the version that the workspace's manifest states for the product."""
    with MANIFEST.open("rb") as manifest:
        return str(tomllib.load(manifest)["workspace"]["package"]["version"])


def git(folder: Path, *words: str | Path) -> str:
    """Returns what git prints for `words`, run in `folder` with no setting of the machine's."""
    # Each word is a test's own.
    run = subprocess.run(  # noqa: S603
        # The git on the path is the one that the recorder asks.
        ["git", "-C", folder, *words],  # noqa: S607
        check=True,
        capture_output=True,
        encoding="utf-8",
        env={
            "PATH": os.environ["PATH"],
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "A",
            "GIT_AUTHOR_EMAIL": "a@example.com",
            "GIT_COMMITTER_NAME": "A",
            "GIT_COMMITTER_EMAIL": "a@example.com",
        },
    )
    return run.stdout


def commit(folder: Path, files: dict[str, str]) -> str:
    """Writes `files` under `folder`, commits them in a new repository, and returns the commit."""
    for path, text in files.items():
        (folder / path).parent.mkdir(parents=True, exist_ok=True)
        (folder / path).write_text(text, encoding="utf-8")
    git(folder, "init", "--quiet")
    git(folder, "add", "--all")
    git(folder, "commit", "--quiet", "--message", "one")
    return git(folder, "rev-parse", "HEAD").strip()


@pytest.fixture(name="commit")
def commit_fixture() -> Callable[[Path, dict[str, str]], str]:
    """Returns the function that commits files in a new repository."""
    return commit


TEST_PROGRAM: Final = "ORDY_TEST_PROGRAM"
"""The variable that names the program that the tree built, as the tests' stage gives it."""


def installed(site: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Installs in `site`, first on Python's path, a distribution whose program is the tree's.

    Raises:
        pytest.fail.Exception: no program was named, as where the test runs
            outside `cargo xtask verify` with no `ORDY_TEST_PROGRAM` given.

    """
    named = os.environ.get(TEST_PROGRAM)
    if not named or not Path(named).is_file():
        pytest.fail(
            f"`{TEST_PROGRAM}` names no program: run the tests through `cargo xtask verify`, "
            f"or name a program `ordy` built from this tree in it."
        )
    info = site / "ordy-0.0.0.dist-info"
    info.mkdir(parents=True)
    (info / "METADATA").write_text("Metadata-Version: 2.1\nName: ordy\nVersion: 0.0.0\n")
    program = Path(os.path.relpath(Path(named).resolve(), site)).as_posix()
    if Path(program).name != SCRIPT:
        pytest.fail(f"`{TEST_PROGRAM}` names `{named}`, which is no program named `{SCRIPT}`.")
    (info / "RECORD").write_text(f"ordy-0.0.0.dist-info/METADATA,,\n{program},,\n")
    monkeypatch.setattr(sys, "path", [str(site), *sys.path])


@pytest.fixture(name="opened")
def opened_fixture(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> Callable[[dict[str, str]], Path]:
    """Returns the function that commits files in a repository at the current folder.

    The program installed, for `ordy.Graph.open` and `ordy.grimp`, is the tree's.
    """
    installed(tmp_path / "site", monkeypatch)
    repository = tmp_path / "repository"
    repository.mkdir()
    monkeypatch.chdir(repository)

    def opened(texts: dict[str, str]) -> Path:
        commit(repository, texts)
        return repository

    return opened


def submodule(folder: Path, name: str, files: dict[str, str]) -> None:
    """Commits `files` in a repository of their own, and commits it as the submodule `name`.

    The repository of `files` stands beside `folder`, and the submodule in
    it, registered in the repository at `folder` and committed there.
    """
    source = folder.parent / f"{name}-source"
    source.mkdir()
    commit(source, files)
    # Git clones a repository of the machine's own only where it is let to.
    git(folder, "-c", "protocol.file.allow=always", "submodule", "add", "--quiet", source, name)
    git(folder, "commit", "--quiet", "--message", "two")


@pytest.fixture(name="submodule")
def submodule_fixture() -> Callable[[Path, str, dict[str, str]], None]:
    """Returns the function that commits a submodule in a repository."""
    return submodule


def fresh(code: str, folder: Path) -> str:
    """Returns what `code` prints, run in `folder` by a fresh interpreter on this one's path."""
    path = os.pathsep.join(entry for entry in sys.path if entry)
    # The interpreter is this one, and the code a test's own.
    ran = subprocess.run(  # noqa: S603
        [sys.executable, "-P", "-c", code],
        check=True,
        capture_output=True,
        cwd=folder,
        encoding="utf-8",
        env={**os.environ, "PYTHONPATH": path},
    )
    return ran.stdout


@pytest.fixture(name="fresh")
def fresh_fixture() -> Callable[[str, Path], str]:
    """Returns the function that runs code in a fresh interpreter."""
    return fresh


def environment(version: str, folder: Path, environ: dict[str, str]) -> Path:
    """Makes an environment of Python `version` in `folder`, where the wheel is installed.

    Returns its Python. uv, run with `environ`, the variables that the session
    began with, finds the version among the machine's Pythons, and
    installs the wheel that this suite runs on, by the path that its
    installation states; a `.pth` file names the folder of this run's pytest,
    so that a test may run the suite's own tools there. Where uv finds no such
    Python, the test fails with the command that installs one: a test that
    runs on a version that is missing proves nothing.
    """
    uv = environ.get("UV", "uv")
    # uv finds and installs, on this suite's own lock; the wheel is this run's.
    found = subprocess.run(  # noqa: S603
        [uv, "python", "find", "--no-project", version],
        capture_output=True,
        check=False,
        cwd=folder,
        encoding="utf-8",
        env=environ,
    )
    if found.returncode != 0:
        pytest.fail(
            f"No Python {version} is here, and a test runs one: `uv python install {version}`."
        )
    made = folder / "environment"
    # The same.
    subprocess.run(  # noqa: S603
        [uv, "venv", "--quiet", "--no-project", "--python", found.stdout.strip(), made],
        check=True,
        cwd=folder,
        env=environ,
    )
    python = made / "bin" / "python"
    installed = metadata.distribution("ordy-api")
    # The address of the wheel that the installation came from (PEP 610).
    address: str = json.loads(installed.read_text("direct_url.json") or "")["url"]
    wheel = url2pathname(urlsplit(address).path)
    # The same.
    subprocess.run(  # noqa: S603
        [uv, "pip", "install", "--quiet", "--python", python, "--no-deps", "--no-index", wheel],
        check=True,
        cwd=folder,
        env=environ,
    )
    # The same.
    asked = subprocess.run(  # noqa: S603
        [python, "-c", "import sysconfig; print(sysconfig.get_path('purelib'))"],
        capture_output=True,
        check=True,
        encoding="utf-8",
    )
    tools = Path(pytest.__file__).parents[1]
    (Path(asked.stdout.strip()) / "suite-tools.pth").write_text(f"{tools}\n", encoding="utf-8")
    return python


@pytest.fixture(scope="session")
def python(tmp_path_factory: pytest.TempPathFactory) -> Callable[[str], Path]:
    """Returns the function that gives the Python of a version, where the wheel is installed.

    Each version's environment is made once a session, as its first test asks,
    with the variables that the session began with: `pytester` moves `HOME`,
    where uv keeps the Pythons that it installed.
    """
    made: dict[str, Path] = {}
    environ = dict(os.environ)

    def of(version: str) -> Path:
        if version not in made:
            folder = tmp_path_factory.mktemp(f"python-{version}")
            made[version] = environment(version, folder, environ)
        return made[version]

    return of
