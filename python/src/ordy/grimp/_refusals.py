# SPDX-License-Identifier: MIT OR Apache-2.0
"""What `ordy.grimp` refuses, and why: each exception that it raises is grimp's and ordy's.

Each reason names one condition, and gives the refusal its code and its
fix. An exception of `ordy.grimp`'s is made as grimp makes its own, from
grimp's arguments, and reads as them, so that code written for grimp reads
as it did; its reason, code, message, details and fix are those of an
`ordy.Refused`.
"""

from collections.abc import Callable, Mapping
from functools import partial
from typing import ClassVar, Final, Self

from ordy.refused import Refused

ABSENT: Final = "absent"
"""The reason where a module that the graph does not hold is named."""

SQUASHED: Final = "squashed"
"""The reason where the modules below a squashed module are asked for."""

SHARED: Final = "shared"
"""The reason where the two ends of a query, or the packages named, share a module."""

NO_CONTAINER: Final = "no_container"
"""The reason where a container of layers that the graph does not hold is named."""

TWO_LAYERS: Final = "two_layers"
"""The reason where more than one layer names a module."""

INVALID_MODULE_EXPRESSION: Final = "invalid_module_expression"
"""The reason where a module expression is of another form than grimp's."""

INVALID_IMPORT_EXPRESSION: Final = "invalid_import_expression"
"""The reason where an import expression is of another form than grimp's."""

NOT_A_PACKAGE: Final = "not_a_package"
"""The reason where a root package named is a module of one file."""

INSIDE_PACKAGE: Final = "inside_package"
"""The reason where a root package named stands inside a regular package."""

UNKNOWN_PACKAGE: Final = "unknown_package"
"""The reason where the repository's roots hold no root package named."""

TRUNCATED_ROOTS: Final = "truncated_roots"
"""The reason where the profile lists only some of the roots that it used."""

UNBUILT_MODULE_GRAPH: Final = "unbuilt_module_graph"
"""The reason where the modules found make no graph, a fault of the program."""

NO_PARENT: Final = "no_parent"
"""The reason where the parent of a top-level module is asked for."""

REASONS: Final[Mapping[str, tuple[str, str]]] = {
    ABSENT: ("not_found", "Name a module that the graph holds, as `modules` lists them."),
    SQUASHED: ("refused", "Ask below a module that is not squashed: none is held below one."),
    SHARED: ("invalid_input", "Name modules of which neither stands below the other."),
    NO_CONTAINER: ("not_found", "Name a container that the graph holds."),
    TWO_LAYERS: ("invalid_input", "Name each module in one layer alone."),
    INVALID_MODULE_EXPRESSION: (
        "invalid_input",
        "Write names, `*` and `**`, joined by `.`, with no `**` beside another wildcard.",
    ),
    INVALID_IMPORT_EXPRESSION: (
        "invalid_input",
        "Write two module expressions, the importer's and the imported's, joined by ` -> `.",
    ),
    NOT_A_PACKAGE: ("invalid_input", "Name a package, not a module of one file."),
    INSIDE_PACKAGE: ("invalid_input", "Name the top-level package that holds it."),
    UNKNOWN_PACKAGE: ("not_found", "Name a package that a root of the repository holds."),
    TRUNCATED_ROOTS: ("refused", "Build the graph of a repository of 100 roots or fewer."),
    UNBUILT_MODULE_GRAPH: ("generic", "Report the files that give it: the fault is the program's."),
    NO_PARENT: ("not_found", "Ask the parent of a module below a package."),
}
"""Each reason, with its code and its fix."""


class Refusal(Refused):
    """A refusal of `ordy.grimp`'s, which reads as grimp's exception.

    It is made from grimp's arguments, `args`, and as text it is them, as
    grimp's exception is. Its `reason` is the one given, or the class's
    own; its `message` the one given, or grimp's words; its `code` and its
    `fix` are its reason's.
    """

    REASON: ClassVar[str]
    """The reason of a refusal of the class that is given none."""

    def __init__(
        self,
        *args: object,
        reason: str | None = None,
        message: str | None = None,
        details: Mapping[str, object] | None = None,
    ) -> None:
        """Holds the refusal of grimp's arguments `args`, for `reason`, with what it says."""
        said = self.REASON if reason is None else reason
        code, fix = REASONS[said]
        words = " ".join(str(arg) for arg in args) if message is None else message
        Refused.__init__(self, said, code, words, details or {}, fix)
        self.args = args

    def __reduce__(self) -> tuple[Callable[..., Self], tuple[object, ...]]:
        """Returns how to make the refusal again, with its reason, so that it can be pickled."""
        made = partial(type(self), reason=self.reason, message=self.message, details=self.details)
        return made, self.args


# Named as `ordy.Refused` is, for a question not answered, which is no fault.
# `Refusal` is the first base: until Python 3.14, `ValueError` has an
# `__init__` of its own, which takes no reason, and would be found before it.
class Unanswered(Refusal, ValueError):  # noqa: N818
    """A `ValueError` of `ordy.grimp`'s, where grimp raises `ValueError`, in grimp's words."""
