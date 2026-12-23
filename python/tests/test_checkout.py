# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.checkout`."""

from collections.abc import Callable
from pathlib import Path

import pytest

from ordy import checkout

Commit = Callable[[Path, dict[str, str]], str]
"""The fixture that commits files in a new repository."""

Submodule = Callable[[Path, str, dict[str, str]], None]
"""The fixture that commits a submodule in a repository."""


def test_a_folder_gives_the_checkout_that_it_is_in(tmp_path: Path, commit: Commit) -> None:
    """A folder gives the top of its repository, its commit and the files that git tracks.

    Scenario: a repository of two files is committed, a third file that git
    does not track is written, and the checkout is read from a folder below
    the top.

    Expected behavior:
    - the top is the repository's, and the commit its full id;
    - the files are the two that git tracks.
    """
    made = commit(tmp_path, {"a.py": "", "in/b é.txt": ""})
    (tmp_path / "new.txt").touch()

    read = checkout.read(str(tmp_path / "in"))

    assert read.top == str(tmp_path.resolve())
    assert read.commit == made
    assert read.files == {"a.py", "in/b é.txt"}


def test_a_folder_that_no_commit_states_is_refused(
    tmp_path: Path, commit: Commit, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A folder is refused where no commit states its files.

    Scenario: the checkout is read of a folder in no repository; of one whose
    tracked file was edited; and with no git on the path.

    Expected behavior:
    - each is refused, and the refusal names git's failure, the file and git.
    """
    with pytest.raises(checkout.CheckoutError, match="rev-parse"):
        checkout.read(str(tmp_path))
    commit(tmp_path, {"a.py": ""})
    (tmp_path / "a.py").write_text("x = 1\n", encoding="utf-8")
    with pytest.raises(checkout.CheckoutError, match=r"`a\.py`.*Commit or stash"):
        checkout.read(str(tmp_path))
    monkeypatch.setenv("PATH", "")
    with pytest.raises(checkout.CheckoutError, match="not on the path"):
        checkout.read(str(tmp_path))


def test_the_ignored_paths_are_those_that_git_is_told_to_ignore(
    tmp_path: Path, commit: Commit
) -> None:
    """Of the paths given, the ignored are those that git is told to ignore.

    Scenario: a repository ignores the folder `out`, and is asked of a path
    in it, of one that it would track, and of none.

    Expected behavior:
    - the path in `out` is ignored, and nothing else.
    """
    commit(tmp_path, {".gitignore": "out/\n"})
    read = checkout.read(str(tmp_path))

    assert read.ignored(["out/a.txt", "new.txt"]) == {"out/a.txt"}
    assert read.ignored([]) == frozenset()


def test_a_name_that_git_reads_as_more_than_a_path_is_answered_as_any_other(
    tmp_path: Path, commit: Commit
) -> None:
    """A path that git reads as a pattern, where it is given bare, is a path as any other.

    Scenario: a repository ignores each file whose name ends in `.log`, and is
    asked of names that open as git's patterns do: `:!`, which excludes,
    `:(some)`, a word that git does not know, and `:` alone. Git refuses the
    first two, given as they are, and exits with 128.

    Expected behavior:
    - those that end in `.log` are ignored, and nothing else.
    """
    commit(tmp_path, {".gitignore": "*.log\n"})
    read = checkout.read(str(tmp_path))
    ignored = {":!a.log", ":(some)a.log", ":a.log"}

    assert read.ignored([":!a.txt", ":(some)a.txt", ":a.txt", *ignored]) == ignored


def test_a_path_through_a_link_is_held_by_the_link_and_by_its_file(
    tmp_path: Path, commit: Commit
) -> None:
    """A path through a link is held by the link's entry and by the file that it leads to.

    Scenario: a repository tracks a link to a folder of its own and a link to
    a folder outside it; each is asked of a file reached through it, and then
    a plain file and the top are, and a link that leads to itself.

    Expected behavior:
    - through the first link, the link and the file that it leads to;
    - through the second, the link alone;
    - the plain file is held by itself, as are the top and the last link.
    """
    top = tmp_path / "top"
    (tmp_path / "far").mkdir()
    (top / "near").mkdir(parents=True)
    (top / "inner").symlink_to("near", target_is_directory=True)
    (top / "outer").symlink_to(tmp_path / "far", target_is_directory=True)
    (top / "round").symlink_to("round")
    commit(top, {"near/a.txt": ""})
    read = checkout.read(str(top))

    assert read.held("inner/a.txt") == {"inner", "near/a.txt"}
    assert read.held("outer/a.txt") == {"outer"}
    assert read.held("near/a.txt") == {"near/a.txt"}
    assert read.held(".") == {"."}
    assert read.held("round") == {"round"}


def test_a_path_that_git_takes_for_part_of_an_entry_is_answered_by_that_entry(
    tmp_path: Path, commit: Commit, submodule: Submodule
) -> None:
    """A path that git takes for part of one entry is answered by that entry.

    Scenario: a repository holds the submodule `sub` and ignores `venv`.
    Beside its folder `near`, it holds three links that it does not track:
    `ul` to `near`, and `out` and `venv` to a folder outside it. It is asked
    of a file of the submodule, of a file through each link, and of one that
    it would track. Git refuses to be asked of a path inside a submodule or
    beyond a link, and exits with 128.

    Expected behavior:
    - the file through `venv` is ignored, and nothing else.
    """
    top = tmp_path / "top"
    (tmp_path / "far").mkdir()
    (top / "near").mkdir(parents=True)
    commit(top, {"near/a.py": "", ".gitignore": "venv\n"})
    submodule(top, "sub", {"x.py": ""})
    (top / "ul").symlink_to("near", target_is_directory=True)
    (top / "out").symlink_to(tmp_path / "far", target_is_directory=True)
    (top / "venv").symlink_to(tmp_path / "far", target_is_directory=True)
    read = checkout.read(str(top))

    ignored = read.ignored(["sub/x.py", "ul/a.py", "out/e.py", "venv/lib.py", "new.py"])

    assert ignored == {"venv/lib.py"}


def test_git_is_asked_nothing_where_there_is_nothing_to_ask(
    tmp_path: Path, commit: Commit, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Git is asked nothing where no path is given.

    Scenario: a repository is read, then git is taken off the path, so that
    a question to git would be refused; the repository is asked of no path.

    Expected behavior:
    - no path is ignored, and nothing is refused.
    """
    commit(tmp_path, {"a.py": ""})
    read = checkout.read(str(tmp_path))
    monkeypatch.setenv("PATH", "")

    assert read.ignored([]) == frozenset()


def test_a_head_gives_the_paths_at_which_the_tree_differs_from_a_revision(
    tmp_path: Path, commit: Commit
) -> None:
    """A head gives its top and commit, and each path at which the tree differs from a revision.

    Scenario: a repository that ignores `out` commits two files; one is
    edited, one file is written that git does not track, and one in `out`;
    the head is read from a folder below the top, and asked what differs from
    its commit.

    Expected behavior:
    - the top is the repository's, and the commit its full id;
    - the paths are the edited file and the untracked one, in their order,
      and not the ignored one nor the file left as committed.
    """
    made = commit(tmp_path, {".gitignore": "out/\n", "a.py": "", "in/b.py": ""})
    (tmp_path / "in" / "b.py").write_text("x = 1\n", encoding="utf-8")
    (tmp_path / "new.py").touch()
    (tmp_path / "out").mkdir()
    (tmp_path / "out" / "c.py").touch()

    found = checkout.head(str(tmp_path / "in"))

    assert (found.top, found.commit) == (str(tmp_path.resolve()), made)
    assert found.moved(made) == ["in/b.py", "new.py"]


def test_a_file_whose_line_ends_alone_are_other_than_the_commit_s_does_not_differ(
    tmp_path: Path, commit: Commit
) -> None:
    """A file at CRLF where the commit holds it at LF does not differ, though git is not told so.

    Scenario: a repository with no setting of line ends commits three files
    with LF, one of them with a zero byte; the three are written with CRLF, as
    git for Windows writes a text; then a line of one is edited beside.

    Expected behavior:
    - the file with the zero byte alone differs, since git holds it as binary;
    - then the edited file does too.
    """
    made = commit(tmp_path, {"a.py": "x = 1\n", "b.csv": "a,b\n", "c.bin": "\0\n"})
    for path, text in {"a.py": b"x = 1\r\n", "b.csv": b"a,b\r\n", "c.bin": b"\0\r\n"}.items():
        (tmp_path / path).write_bytes(text)
    found = checkout.head(str(tmp_path))

    written = found.moved(made)
    (tmp_path / "b.csv").write_bytes(b"a,c\r\n")

    assert written == ["c.bin"]
    assert found.moved(made) == ["b.csv", "c.bin"]


def test_a_revision_that_git_does_not_know_is_refused_and_never_read_as_an_option(
    tmp_path: Path, commit: Commit
) -> None:
    """A revision that git does not know is refused, even one that is spelt as an option.

    Scenario: a head is asked what differs from `nothing-here`, then from
    `--output=out.txt`, which git would read as an option.

    Expected behavior:
    - each is refused, and the refusal names git's `diff`;
    - no file `out.txt` is written.
    """
    commit(tmp_path, {"a.py": ""})
    found = checkout.head(str(tmp_path))

    with pytest.raises(checkout.CheckoutError, match="diff"):
        found.moved("nothing-here")
    with pytest.raises(checkout.CheckoutError, match="diff"):
        found.moved("--output=out.txt")
    assert not (tmp_path / "out.txt").exists()
