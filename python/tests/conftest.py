# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the tests of every file share.

The workspace's version, read from its one home; a repository of their own;
and a fresh interpreter, on the path of the one that runs them.
"""

import os
import subprocess
import sys
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import Final

import pytest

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
