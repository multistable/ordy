# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.refused`: a refusal read from the program's line, and the package's own."""

import pickle

from ordy import Refused
from ordy.version import VERSION


def test_a_refusal_is_read_from_the_program_s_line_as_it_states_it() -> None:
    """A refusal is read from the program's line as the line states it.

    Scenario: a line of the program refuses `output_exists`, with its code,
    message, details and fix.

    Expected behavior:
    - the refusal holds the line's reason, code, message, details and fix,
      and says its reason and message as text.
    """
    line = {
        "ok": False,
        "error": {
            "code": "refused",
            "reason": "output_exists",
            "message": "A file stands where the command would make one.",
            "details": {"file": "graph"},
        },
        "fix": "Name a path where nothing stands.",
    }

    refused = Refused.of(line, status=4, said="")

    assert (refused.reason, refused.code) == ("output_exists", "refused")
    assert refused.message == "A file stands where the command would make one."
    assert (refused.details, refused.fix) == (
        {"file": "graph"},
        "Name a path where nothing stands.",
    )
    assert str(refused) == "output_exists: A file stands where the command would make one."


def test_a_line_that_is_no_refusal_of_the_program_s_form_is_no_answer() -> None:
    """A line that is no refusal of the program's form is read as no answer, with how it exited.

    Scenario: a line that says `ok` is false and holds no `error`, from a
    program that exited `1` and said `stopped` last.

    Expected behavior:
    - the refusal's reason is `no_answer`, its code `generic`, and its
      details the status `1` and `stopped`.
    """
    refused = Refused.of({"ok": False}, status=1, said="stopped")

    assert (refused.reason, refused.code) == ("no_answer", "generic")
    assert refused.details == {"status": 1, "said": "stopped"}


def test_the_package_s_own_refusals_name_what_to_install() -> None:
    """The refusals of a missing program and of another version name the version to install.

    Scenario: the refusal `no_program`, and `other_version` of `ordy 9.9.9`, are made.

    Expected behavior:
    - their reasons are `no_program` and `other_version`, and their codes
      `not_found` and `refused`;
    - each fix names the distribution `ordy` at the package's version.
    """
    missing = Refused.no_program()
    other = Refused.other_version("ordy 9.9.9")

    assert (missing.reason, missing.code) == ("no_program", "not_found")
    assert (other.reason, other.code) == ("other_version", "refused")
    wanted = f"Install the distribution `ordy` at version {VERSION} beside this package."
    assert (missing.fix, other.fix) == (wanted, wanted)


def test_a_refusal_is_pickled_and_read_back_whole() -> None:
    """A refusal passes between processes whole, the sets offered in place of one among it.

    Scenario: a refusal with details and two nearest sets is pickled and
    read back.

    Expected behavior:
    - what is read back holds the same reason, code, message, details, fix
      and nearest sets, and reads as the same text.
    """
    refused = Refused(
        "names_nothing",
        "invalid_input",
        "A name names nothing.",
        {"option": "--to", "name": "//b.py"},
        "Name a file.",
        nearest=["//a.py", "//c.py"],
    )

    # The bytes are the test's own, pickled on the same line.
    back = pickle.loads(pickle.dumps(refused))  # noqa: S301

    assert (back.reason, back.code, back.message) == (
        "names_nothing",
        "invalid_input",
        "A name names nothing.",
    )
    assert (back.details, back.fix) == ({"option": "--to", "name": "//b.py"}, "Name a file.")
    assert back.nearest == ("//a.py", "//c.py")
    assert str(back) == "names_nothing: A name names nothing."
