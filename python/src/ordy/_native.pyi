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

# The graph that the file at `path` holds. Raises `OSError` where the file
# cannot be read, and `ValueError(why, message)` where it is no snapshot that
# this build reads, `why` being `foreign`, `other_layout` or `damaged`.
def graph(path: str | PathLike[str]) -> Graph: ...
