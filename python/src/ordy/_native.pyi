# SPDX-License-Identifier: MIT OR Apache-2.0
# The extension module, built from `crates/hosts/pymodule`: what Python may
# call of it, typed for the tools that read no binary.

from os import PathLike

# The version of the workspace that the module was built from.
def version() -> str: ...

# A frozen graph, opened from the bytes of a snapshot: read, never changed.
class Graph:
    # The paths of the graph's files, in the order of their paths.
    def files(self) -> list[str]: ...

# A decision's record, read by the one reader of its format: which change it
# decided, and the test files that it owes.
class Decision:
    # The revision that the change is measured from: the first commit of the
    # record's `base.commits`, its first merge base.
    @property
    def base(self) -> str: ...
    # The revision that the change ends at.
    @property
    def commit(self) -> str: ...
    # Whether the head is the working tree's files over the commit.
    @property
    def working(self) -> bool: ...
    # Each path that differs between the base and the head, in their order.
    @property
    def changed(self) -> list[str]: ...
    # Each changed path at which the head was read, with the SHA-256 of its
    # bytes; `None` where the record gives none.
    @property
    def digests(self) -> dict[str, bytes] | None: ...
    # The test files that the decision chose among; `None` where it does not say.
    @property
    def suite(self) -> list[str] | None: ...
    # The paths of the test files owed; `None` where the decision is everything.
    @property
    def tests(self) -> list[str] | None: ...
    # Each ground of a decision of everything, its word and its paths.
    @property
    def grounds(self) -> list[tuple[str, list[str]]]: ...

# The decision that `line` holds. Raises `ValueError(message)` where it holds
# no decision that this build reads, the message saying why and what to give.
def decision(line: str) -> Decision: ...

# The graph that the file at `path` holds. Raises `OSError` where the file
# cannot be read, and `ValueError(why, message)` where it is no snapshot that
# this build reads, `why` being `foreign`, `other_layout` or `damaged`.
def graph(path: str | PathLike[str]) -> Graph: ...
