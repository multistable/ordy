# SPDX-License-Identifier: MIT OR Apache-2.0
"""A refusal: what the package raises where it gives no answer, with the reason a program reads."""

from collections.abc import Callable, Mapping, Sequence
from functools import partial
from typing import Final, Self, cast

from ordy.version import VERSION

NO_PROGRAM: Final = "no_program"
"""The reason of a refusal where no program `ordy` was found to run."""

OTHER_VERSION: Final = "other_version"
"""The reason of a refusal where the program that ran is of another version than the package."""

NO_ANSWER: Final = "no_answer"
"""The reason of a refusal where the program printed no line that reads as its answer."""

INVALID_SNAPSHOT: Final = "invalid_snapshot"
"""The reason of a refusal where the program wrote a file that is no snapshot this build reads."""


def fields(value: object) -> Mapping[str, object] | None:
    """Returns `value`, a value of JSON, as the object that it is; none where it is no object."""
    if not isinstance(value, Mapping):
        return None
    return cast("Mapping[str, object]", value)


# The program's own word for what is not answered is `refused`, and it is no
# fault of the caller's, so the name says that and not `Error`.
class Refused(Exception):  # noqa: N818
    """A question that the package does not answer, and why.

    Its `reason` is a word that a program reads: one of the program's own
    reasons, carried as the program's line gave it, or one of the package's,
    `no_program`, `other_version`, `no_answer` and `invalid_snapshot`. Its
    `code` is the class of the reason, its `message` says what happened, its
    `details` hold what the message is about, and its `fix` says what to do.
    Where a name of a selector names nothing, its `nearest` holds the selectors
    to give in that one's place, the nearest first; it is empty otherwise.
    """

    # Each is a part of a refusal, as the program's line has it.
    def __init__(  # noqa: PLR0913
        self,
        reason: str,
        code: str,
        message: str,
        details: Mapping[str, object],
        fix: str,
        *,
        nearest: Sequence[str] = (),
    ) -> None:
        """Holds a refusal of `reason`, of the class `code`, with what it says."""
        super().__init__(f"{reason}: {message}")
        self.reason: Final = reason
        self.code: Final = code
        self.message: Final = message
        self.details: Final = dict(details)
        self.fix: Final = fix
        self.nearest: Final = tuple(nearest)

    def __reduce__(self) -> tuple[Callable[..., Self], tuple[object, ...]]:
        """Returns how to make the refusal again, part by part, so that it can be pickled."""
        made = partial(type(self), nearest=self.nearest)
        return made, (self.reason, self.code, self.message, self.details, self.fix)

    @classmethod
    def no_program(cls) -> "Refused":
        """Returns the refusal where no program `ordy` was found to run."""
        return cls(
            NO_PROGRAM,
            "not_found",
            "No distribution `ordy` installed in this environment names its program `ordy`.",
            {},
            f"Install the distribution `ordy` at version {VERSION} beside this package.",
        )

    @classmethod
    def other_version(cls, producer: str) -> "Refused":
        """Returns the refusal of an answer that `producer`, a program of another version, gave."""
        return cls(
            OTHER_VERSION,
            "refused",
            f"The program that answered is `{producer}`, and the package is version {VERSION}.",
            {"producer": producer},
            f"Install the distribution `ordy` at version {VERSION} beside this package.",
        )

    @classmethod
    def no_answer(cls, status: int, said: str) -> "Refused":
        """Returns the refusal where the program, which exited with `status`, gave no answer.

        It printed no line that reads as its answer, or a refusal of another
        form than its own, or it answered and wrote no file that can be read.

        `said` is the last line that it wrote to its error stream, which may
        be empty.
        """
        return cls(
            NO_ANSWER,
            "generic",
            "The program printed no line that reads as its answer.",
            {"status": status, "said": said},
            "Run the program by hand with the same words, and read what it says.",
        )

    @classmethod
    def invalid_snapshot(cls, why: str, message: str) -> "Refused":
        """Returns the refusal of a file that is no snapshot that this build reads, for `why`."""
        return cls(
            INVALID_SNAPSHOT,
            "generic",
            message,
            {"why": why},
            "Open the graph again with a program and a package of one version.",
        )

    @classmethod
    def of(cls, line: Mapping[str, object], *, status: int, said: str) -> "Refused":
        """Returns the refusal that a line of the program states, as it states it.

        A line that is no refusal of the program's form is the refusal
        `no_answer`, since the package cannot read it, with `status`, how the
        program exited, and `said`, the last line of its error stream.
        """
        error = fields(line.get("error"))
        fix = line.get("fix")
        if error is None or not isinstance(fix, str):
            return cls.no_answer(status, said)
        return cls(
            str(error.get("reason", "")),
            str(error.get("code", "")),
            str(error.get("message", "")),
            fields(error.get("details")) or {},
            fix,
        )
