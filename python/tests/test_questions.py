# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.questions`: an answer read from what the extension module gives.

What each question answers of a repository is asked in `test_graph.py`.
"""

import dataclasses

import pytest

from ordy import Chain, File, Hop, Members, Package, Set, Witness
from ordy.questions import refused


def test_a_chain_is_read_field_by_field_with_its_witness() -> None:
    """What `why` gives is read as a chain, each field under the name that the result gives it.

    Scenario: a chain avoiding `//c.py`, whose witness has one hop, with no
    line; and one with no set to avoid and no witness.

    Expected behavior:
    - the first holds its sets, its point, the set avoided and the witness,
      whose hop holds its six fields, its line `None`;
    - the second's `avoiding` and `witness` are `None`.
    """
    hop = ("a.py", None, "b.py", "possible", "later", "conftest")
    witnessed = Chain.read(
        ("//a.py", "//b.py", "loaded", "//c.py", ("possible", "later", "a.py", "b.py", [hop]))
    )
    none = Chain.read(("//a.py", "//b.py", "mentioned", None, None))

    assert witnessed == Chain(
        from_="//a.py",
        to="//b.py",
        when="loaded",
        avoiding="//c.py",
        witness=Witness(
            certainty="possible",
            weakest="later",
            start="a.py",
            end="b.py",
            hops=(
                Hop(
                    file="a.py",
                    line=None,
                    imports="b.py",
                    edge="possible",
                    when="later",
                    mechanism="conftest",
                ),
            ),
        ),
    )
    assert (none.avoiding, none.witness) == (None, None)


def test_a_set_is_read_with_its_files_and_packages_counted() -> None:
    """What a set gives is read with each sort of member counted, listed and named as its own.

    Scenario: a set of three files, two certain, of which two are listed,
    and of one package.

    Expected behavior:
    - the files count two, of three, two certain, and say that they are cut;
      each is a `File` of its path;
    - the packages count one, and it is a `Package` of its name.
    """
    read = Set.read(
        (
            "//a",
            "mentioned",
            (3, 2, True, [("a/b.py", "certain"), ("a/c.py", "possible")]),
            (1, 1, False, [("httpx", "certain")]),
        )
    )

    assert read == Set(
        selector="//a",
        when="mentioned",
        files=Members(
            count=2,
            total=3,
            certain=2,
            truncated=True,
            members=(File("a/b.py", "certain"), File("a/c.py", "possible")),
        ),
        packages=Members(
            count=1, total=1, certain=1, truncated=False, members=(Package("httpx", "certain"),)
        ),
    )


def test_no_attribute_of_an_answer_may_be_set() -> None:
    """An answer never changes: no attribute of it, nor of a part of it, may be set.

    Scenario: a chain's witness, a hop's line, a set's selector and a
    file's certainty are each set.

    Expected behavior:
    - each raises `FrozenInstanceError`.
    """
    hop = Hop("a.py", 1, "b.py", "certain", "at import", "import statement")
    chain = Chain("//a.py", "//b.py", "mentioned", None, None)
    file = File("a.py", "certain")
    none = Members[Package](0, 0, 0, truncated=False, members=())
    named = Set("//a.py", "mentioned", Members(1, 1, 1, truncated=False, members=(file,)), none)

    for part, field in ((chain, "witness"), (hop, "line"), (named, "selector"), (file, "path")):
        with pytest.raises(dataclasses.FrozenInstanceError):
            setattr(part, field, None)


def test_an_error_that_states_no_refusal_is_raised_again() -> None:
    """An error of Python's own is raised again as it is, and never read as a refusal.

    Scenario: the extension module's `ValueError` of a question refused,
    then the `UnicodeEncodeError`, a `ValueError` too, that Python raises of a
    text with a lone surrogate.

    Expected behavior:
    - the first is read as the refusal, its details by name and its nearest
      sets in their order;
    - the second is raised, itself.
    """
    details = [("option", "--when"), ("value", "soon")]
    stated = ValueError(
        "invalid_point", "invalid_input", "No point.", details, "Give one.", ["//a"]
    )
    error = UnicodeEncodeError("utf-8", "\ud800", 0, 1, "surrogates not allowed")

    read = refused(stated)

    assert (read.reason, read.code, read.message) == ("invalid_point", "invalid_input", "No point.")
    assert (read.details, read.fix) == ({"option": "--when", "value": "soon"}, "Give one.")
    assert read.nearest == ("//a",)
    with pytest.raises(UnicodeEncodeError) as raised:
        refused(error)
    assert raised.value is error
