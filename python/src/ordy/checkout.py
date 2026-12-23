# SPDX-License-Identifier: MIT OR Apache-2.0
"""A checkout of a repository, as git tells of it: its top, its commit and the files it tracks.

And a working tree as it stands, over the commit checked out: each path at
which it differs from a revision.
"""

import os
import shutil
import subprocess
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path, PurePosixPath


class CheckoutError(Exception):
    """A checkout that no recording can be made of: its text says why, and what to do."""


@dataclass(frozen=True, slots=True)
class Checkout:
    """A checkout whose files are those of one commit."""

    top: str
    """The repository's top folder, every link on the way to it followed."""

    commit: str
    """The full id of the commit that is checked out."""

    files: frozenset[str]
    """Each file that git tracks, by its path from the top."""

    def ignored(self, paths: Iterable[str]) -> frozenset[str]:
        """Returns those of `paths` that git is told to ignore, which no commit holds.

        Git refuses to be asked of a path beyond a link, or inside a repository
        within this one, since it takes each for one entry: such a path is
        answered by the entry that it stands under. A name that git reads as a
        pattern, as `:!a`, is a path where `./` stands before it. Git is asked
        nothing where there is nothing to ask.
        """
        under = {path: f"./{self._entry(path)}" for path in paths}
        if not under:
            return frozenset()
        asked = "\0".join(sorted(set(under.values())))
        # Git exits with 1 where it ignores none of them.
        said = _git(self.top, "check-ignore", "-z", "--stdin", given=asked, accepted=(0, 1))
        told = frozenset(said.split("\0"))
        return frozenset(path for path, entry in under.items() if entry in told)

    def _entry(self, path: str) -> str:
        """Returns the entry that git takes `path` for.

        It is the first folder on the way from the top to `path` that git
        tracks as one entry, a link or a repository inside this one, or that
        is a link; or else `path` itself. A folder that cannot be looked at,
        as one beneath a folder that may not be searched, is taken for no link.
        """
        for folder in reversed(PurePosixPath(path).parents[:-1]):
            # `Path.is_symlink` raises on Python 3.11 to 3.13 where it cannot look.
            if str(folder) in self.files or os.path.islink(Path(self.top, folder)):  # noqa: PTH114
                return str(folder)
        return path

    def held(self, path: str) -> frozenset[str]:
        """Returns the paths whose change may change what `path` gives.

        Git tracks a link by the path that it leads to, and a repository inside
        this one by its commit, each as one entry: so a file that is reached
        through one changes with that entry, and with the file that it leads to.
        """
        above = (str(folder) for folder in PurePosixPath(path).parents)
        entry = next((folder for folder in above if folder in self.files), path)
        # `Path.resolve` raises on Python 3.11 and 3.12 where a link leads back to itself.
        real = Path(os.path.realpath(Path(self.top, path)))
        if not real.is_relative_to(self.top):
            return frozenset({entry})
        return frozenset({entry, real.relative_to(self.top).as_posix()})


@dataclass(frozen=True, slots=True)
class Head:
    """A repository's working tree as it stands, over the commit that is checked out."""

    top: str
    """The repository's top folder, every link on the way to it followed."""

    commit: str
    """The full id of the commit that is checked out."""

    def moved(self, since: str) -> list[str]:
        """Returns each path at which the working tree differs from the revision `since`.

        A file that git tracks and that differs, in the working tree or in the
        index, and a file that git neither tracks nor ignores are each one;
        the paths are from the top, in their order. A file that holds its text
        with CRLF where `since` holds it with LF does not differ, though no
        setting of the repository tells git so.

        Raises:
            CheckoutError: git knows no revision `since`.

        """
        # A revision is never read as an option, whatever it is spelt as. With
        # `core.autocrlf` as `input`, git reads each CRLF of a text as LF before it compares.
        words = ("--name-only", "--no-renames", "-z", "--end-of-options", since, "--")
        differ = _git(self.top, "diff", *words, options=("-c", "core.autocrlf=input"))
        new = _git(self.top, "ls-files", "--others", "--exclude-standard", "-z")
        return sorted({*differ.split("\0"), *new.split("\0")} - {""})


def head(folder: str) -> Head:
    """Returns the working tree that `folder` is in, and the commit that is checked out.

    Raises:
        CheckoutError: the folder is in no repository, git is not installed,
            or the repository has no commit.

    """
    top = str(Path(_git(folder, "rev-parse", "--show-toplevel").rstrip("\n")).resolve())
    commit = _git(top, "rev-parse", "--verify", "HEAD^{commit}").rstrip("\n")
    return Head(top=top, commit=commit)


def read(folder: str) -> Checkout:
    """Returns the checkout that `folder` is in.

    Raises:
        CheckoutError: the folder is in no repository, git is not installed, the
            repository has no commit, or a file that git tracks differs from
            the commit: a recording is of one commit, and of nothing else.

    """
    found = head(folder)
    top, commit = found.top, found.commit
    changed = _git(top, "status", "--porcelain", "--untracked-files=no").splitlines()
    if changed:
        message = (
            f"{len(changed)} tracked files differ from the commit `{commit[:12]}`, the first "
            f"`{changed[0][3:]}`, and a recording is of one commit. Commit or stash them."
        )
        raise CheckoutError(message)
    files = frozenset(_git(top, "ls-files", "-z").split("\0")) - {""}
    return Checkout(top=top, commit=commit, files=files)


def _git(
    folder: str,
    *words: str,
    given: str = "",
    accepted: tuple[int, ...] = (0,),
    options: tuple[str, ...] = (),
) -> str:
    """Returns what git prints for `words`, run in `folder` with `given` as its input.

    `options` are git's own, which stand before the command that `words` open with.

    Raises:
        CheckoutError: git is not installed, or it exits with no status of `accepted`.

    """
    program = shutil.which("git")
    if program is None:
        message = "`git` is not on the path, and ordy asks git which commit is checked out."
        raise CheckoutError(message)
    # Each word is this module's own, and the folder is the one that the run started in.
    run = subprocess.run(  # noqa: S603
        [program, "-C", folder, *options, *words],
        input=given,
        capture_output=True,
        check=False,
        encoding="utf-8",
        errors="surrogateescape",
    )
    if run.returncode not in accepted:
        message = f"`git {words[0]}` failed in `{folder}`: {run.stderr.strip()}"
        raise CheckoutError(message)
    return run.stdout
