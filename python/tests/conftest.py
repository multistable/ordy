# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the tests of every file share: the workspace's version, read from its one home."""

import os
import subprocess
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


def git(folder: Path, *words: str) -> str:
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
