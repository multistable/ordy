# SPDX-License-Identifier: MIT OR Apache-2.0
"""The answers of a graph's questions: the chain of `why`, and the set of the other three.

Each answer holds the fields of the result that the question's command
prints, under their names, as `docs/spec/python.md` states: frozen, its
lists tuples, and a field that the result leaves out `None`.
"""

from dataclasses import dataclass
from typing import Generic, Literal, TypeAlias, TypeVar, cast

from ordy.refused import Refused

Certainty: TypeAlias = Literal["certain", "possible"]
"""How surely an edge, a chain or a member holds: by certain edges alone, or by a possible one."""

HopWord: TypeAlias = Literal["at import", "later", "for types only"]
"""When the target of an edge loads: as its file does, later, or for a type checker alone."""

HopRead: TypeAlias = tuple[str, int | None, str, Certainty, HopWord, str]
"""A hop, as the extension module gives it: the fields of `Hop`, in their order."""

WitnessRead: TypeAlias = tuple[Certainty, HopWord | None, str, str, list[HopRead]]
"""A witness, as the extension module gives it: the fields of `Witness`, in their order."""

ChainRead: TypeAlias = tuple[str, str, str, str | None, WitnessRead | None]
"""What `why` answers, as the extension module gives it: the fields of `Chain`, in their order."""

MembersRead: TypeAlias = tuple[int, int, bool, list[tuple[str, Certainty]]]
"""The members of one sort, as the extension module gives them.

They are how many there are, how many are certain, whether the list names
fewer, and the list, each member's path or name with its certainty.
"""

SetRead: TypeAlias = tuple[str, str, MembersRead, MembersRead]
"""A set, as the extension module gives it: the fields of `Set`, in their order."""


@dataclass(frozen=True, slots=True)
class Hop:
    """One hop of a chain, with the edge that it shows."""

    file: str
    """The path of the file that the hop leaves, from the repository's top."""

    line: int | None
    """The line of the edge, or `None` where the edge keeps none."""

    imports: str
    """The path of the file that the hop reaches, or `ext:` and a package's dotted name."""

    edge: Certainty
    """Whether the edge is certain or possible."""

    when: HopWord
    """When the edge's target loads."""

    mechanism: str
    """The label of the edge's mechanism, such as `import statement`."""


@dataclass(frozen=True, slots=True)
class Witness:
    """The chain that proves that one set reaches another, and what holds of it whole."""

    certainty: Certainty
    """`certain` where every hop shows a certain edge, and `possible` otherwise."""

    weakest: HopWord | None
    """The weakest hop word of its hops, or `None` where it has no hop."""

    start: str
    """The path of its first file, or `ext:` and a package's dotted name."""

    end: str
    """The path of its last file, or `ext:` and a package's dotted name."""

    hops: tuple[Hop, ...]
    """Its hops, in the route's order; none where its start is in the second set."""


@dataclass(frozen=True, slots=True)
class Chain:
    """What `Graph.why` answers: what was asked, as canonical selectors, and the witness."""

    from_: str
    """The first set, the result's `from`, a word that Python keeps for itself."""

    to: str
    """The second set, narrowed as it was asked."""

    when: str
    """The point that the edges were followed up to."""

    avoiding: str | None
    """The set avoided, or `None` where none was given."""

    witness: Witness | None
    """The witness from the first set to the second, or `None` where there is none."""

    @classmethod
    def read(cls, read: ChainRead) -> "Chain":
        """Returns the answer `read`, as the extension module gives it."""
        from_, to, when, avoiding, witnessed = read
        if witnessed is None:
            return cls(from_, to, when, avoiding, None)
        certainty, weakest, start, end, hops = witnessed
        chain = tuple(Hop(*hop) for hop in hops)
        return cls(from_, to, when, avoiding, Witness(certainty, weakest, start, end, chain))


@dataclass(frozen=True, slots=True)
class File:
    """A file of a set."""

    path: str
    """Its path, from the repository's top."""

    certainty: Certainty
    """Whether it is in the set certainly or possibly."""


@dataclass(frozen=True, slots=True)
class Package:
    """An external package of a set."""

    name: str
    """Its dotted name."""

    certainty: Certainty
    """Whether it is in the set certainly or possibly."""


Member = TypeVar("Member", File, Package)
"""A member of a set, a file or an external package."""


@dataclass(frozen=True, slots=True)
class Members(Generic[Member]):
    """The members of one sort of a set, counted, and the first of them listed."""

    count: int
    """How many members `members` lists."""

    total: int
    """How many members there are."""

    certain: int
    """How many of them, listed or not, are certain."""

    truncated: bool
    """Whether `members` lists fewer than there are."""

    members: tuple[Member, ...]
    """The first members, in the order of their paths or names."""

    @classmethod
    def read(cls, read: MembersRead, sort: type[Member]) -> "Members[Member]":
        """Returns the members `read`, as the extension module gives them, each a `sort`."""
        total, certain, truncated, listed = read
        members = tuple(sort(name, certainty) for name, certainty in listed)
        return cls(len(members), total, certain, truncated, members)


@dataclass(frozen=True, slots=True)
class Set:
    """What `Graph.select`, `Graph.reach` and `Graph.dependents` answer: a set and its members."""

    selector: str
    """The canonical selector that names the set."""

    when: str
    """The point that the edges were followed up to."""

    files: Members[File]
    """Its files."""

    packages: Members[Package]
    """Its external packages."""

    @classmethod
    def read(cls, read: SetRead) -> "Set":
        """Returns the set `read`, as the extension module gives it."""
        selector, when, files, packages = read
        return cls(
            selector,
            when,
            Members[File].read(files, File),
            Members[Package].read(packages, Package),
        )


def refused(error: ValueError) -> Refused:
    """Returns the refusal that `error`, the extension module's, states of a question.

    Raises:
        ValueError: `error` itself, where it states none, as the
            `UnicodeEncodeError` of a text that holds a lone surrogate.

    """
    # A text that does not encode raises a class of its own, and the refusal `ValueError` itself.
    if type(error) is not ValueError:
        raise error
    reason, code, message, details, fix, nearest = cast(
        "tuple[str, str, str, list[tuple[str, str]], str, list[str]]", error.args
    )
    return Refused(reason, code, message, dict(details), fix, nearest=nearest)
