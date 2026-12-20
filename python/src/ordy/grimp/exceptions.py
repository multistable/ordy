# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's exceptions, under grimp's names, as `ordy.grimp` raises them.

Each is the class of `grimp.exceptions` of the same name, with its base, so
that a caller's `except` reads as it did with grimp. Where grimp raises
`ValueError` itself, `ordy.grimp` raises `ValueError` too, with grimp's words.
Each that `ordy.grimp` raises is also an `ordy.Refused`, with a reason for
each condition, and is made, and reads, as grimp's.
"""

from typing import Self

from ordy.grimp._refusals import (
    ABSENT,
    INVALID_IMPORT_EXPRESSION,
    INVALID_MODULE_EXPRESSION,
    NO_CONTAINER,
    NOT_A_PACKAGE,
    Refusal,
)


# grimp's name, which a caller's `except` names.
class GrimpException(Exception):  # noqa: N818
    """The base of every exception of grimp's own."""


class ModuleNotPresent(GrimpException, Refusal):
    """A module that the graph does not hold was named: `absent`."""

    REASON = ABSENT


class NoSuchContainer(GrimpException, Refusal):
    """A container of layers that the graph does not hold was named: `no_container`."""

    REASON = NO_CONTAINER


class NotATopLevelModule(GrimpException, Refusal):
    """A root package named is no top-level package.

    It is a module of one file, `not_a_package`, the reason where none is
    given, or it stands inside a regular package, `inside_package`.
    """

    REASON = NOT_A_PACKAGE


class SourceSyntaxError(GrimpException):
    """A file that was read is not Python that parses.

    `ordy.grimp` never raises it: the program reads a file that does not
    parse as far as it can, as `docs/spec/graph.md` states. It is here for a
    caller's `except`.
    """

    def __init__(self, filename: str, lineno: int | None, text: str | None) -> None:
        """Holds the error of the file `filename`, at the line `lineno`, of the text `text`."""
        super().__init__(filename, lineno, text)
        self.filename = filename
        self.lineno = lineno
        self.text = text

    def __str__(self) -> str:
        """Returns the error as grimp words it."""
        lineno = self.lineno or "?"
        text = self.text or "<unavailable>"
        return f"Syntax error in {self.filename}, line {lineno}: {text}"

    def __eq__(self, other: object) -> bool:
        """Returns whether `other` is an error of the same file, line and text."""
        if not isinstance(other, SourceSyntaxError):
            return NotImplemented
        return (self.filename, self.lineno, self.text) == (other.filename, other.lineno, other.text)

    def __hash__(self) -> int:
        """Returns a hash of the file, the line and the text."""
        return hash((self.filename, self.lineno, self.text))

    def __reduce__(self) -> tuple[type[Self], tuple[str, int | None, str | None]]:
        """Returns how to make the error again, so that it can be pickled."""
        return type(self), (self.filename, self.lineno, self.text)


class InvalidModuleExpression(GrimpException, Refusal):
    """A module expression that grimp does not read was given: `invalid_module_expression`."""

    REASON = INVALID_MODULE_EXPRESSION


class InvalidImportExpression(GrimpException, Refusal):
    """An import expression that grimp does not read was given: `invalid_import_expression`."""

    REASON = INVALID_IMPORT_EXPRESSION
