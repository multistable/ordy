# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's read-only queries, under grimp's names, over the graph that the program builds.

`build_graph` opens the graph of the repository whose top is the current
folder, as `ordy.Graph.open` does, and builds grimp's graph of the modules
of the root packages named, found on the repository's roots, with the
imports between them, as `ordy check --compat` reads them
(`docs/spec/compat.md`). The graph is read-only: grimp's methods that change
a graph are absent, and a copy of a graph is the graph itself. Where ordy
reads otherwise than grimp, `docs/spec/python.md` says so; among those, an
import followed only where it is possible, as under a `try`, is read as
certain, since grimp has no word for doubt.
"""

import tempfile
from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Final, NoReturn, Self, TypedDict, cast

from ordy.graph import profiled
from ordy.grimp._refusals import (
    ABSENT,
    INSIDE_PACKAGE,
    NO_CONTAINER,
    NO_PARENT,
    NOT_A_PACKAGE,
    SHARED,
    SQUASHED,
    TRUNCATED_ROOTS,
    TWO_LAYERS,
    UNBUILT_MODULE_GRAPH,
    UNKNOWN_PACKAGE,
    Unanswered,
)
from ordy.grimp.exceptions import (
    InvalidImportExpression,
    InvalidModuleExpression,
    ModuleNotPresent,
    NoSuchContainer,
    NotATopLevelModule,
)
from ordy.refused import fields

if TYPE_CHECKING:
    from ordy import native

__all__ = [
    "DetailedImport",
    "DirectImport",
    "Import",
    "ImportGraph",
    "Layer",
    "Module",
    "PackageDependency",
    "Route",
    "build_graph",
]

SHOWN: Final = 5
"""How many modules the text of a graph names before it says that there are more."""

INVALID_EXPRESSION: Final = "invalid_expression"
"""The extension module's word where an expression is of another form than grimp's."""

SHARED_WORDS: Final = "Modules have shared descendants."
"""grimp's words where the two ends of a query, or the packages named, share a module."""


class NotSupplied:
    """`build_graph`'s default `cache_dir`: the program keeps its graphs where it keeps them."""


class Import(TypedDict):
    """An import of one module by another, by their names."""

    importer: str
    imported: str


class DetailedImport(Import):
    """An import with what the graph keeps of it.

    `line_number` is the least line of the statements that make the import,
    and `line_contents` is `None`: the graph keeps one line for each import
    and no text. `is_lazy` is `None`: the graph does not keep a `lazy`
    import apart from another import made later than the module's loading.
    """

    line_number: int
    line_contents: str | None
    is_lazy: bool | None


@dataclass(frozen=True, order=True)
class Module:
    """A Python module, by its dotted name."""

    name: str

    def __str__(self) -> str:
        """Returns the module's name."""
        return self.name

    @property
    def package_name(self) -> str:
        """The name of the module's top-level package."""
        return self.name.split(".")[0]

    @property
    def root(self) -> "Module":
        """The module's top-level package."""
        return Module(self.package_name)

    @property
    def parent(self) -> "Module":
        """The package that holds the module.

        Raises:
            ValueError: the module is a top-level one.

        """
        components = self.name.split(".")
        if len(components) == 1:
            message = "Module has no parent."
            raise Unanswered(message, reason=NO_PARENT, details={"module": self.name})
        return Module(".".join(components[:-1]))

    def is_child_of(self, module: "Module") -> bool:
        """Returns whether the module is one part below `module`."""
        try:
            return module == self.parent
        except ValueError:
            return False

    def is_descendant_of(self, module: "Module") -> bool:
        """Returns whether the module is below `module`."""
        return self.name.startswith(f"{module.name}.")


@dataclass(frozen=True, order=True)
class DirectImport:
    """An import of one module by another, at a line."""

    importer: Module
    imported: Module
    line_number: int
    line_contents: str | None
    is_lazy: bool = False

    def __str__(self) -> str:
        """Returns the import as grimp words it."""
        lazy_label = ", lazy" if self.is_lazy else ""
        return f"{self.importer} -> {self.imported} (l. {self.line_number}{lazy_label})"


@dataclass(frozen=True, order=True, init=False)
class Layer:
    """A layer of a layered architecture: the modules that stand side by side in it.

    Where `independent` is true, the default, no module of the layer may
    import another of it; where `closed` is true, every chain from a layer
    above it to a layer below it must pass through it.
    """

    module_tails: frozenset[str]
    independent: bool
    closed: bool

    def __init__(self, *module_tails: str, independent: bool = True, closed: bool = False) -> None:
        """Holds a layer of the modules `module_tails`."""
        object.__setattr__(self, "module_tails", frozenset(module_tails))
        object.__setattr__(self, "independent", independent)
        object.__setattr__(self, "closed", closed)

    def __str__(self) -> str:
        """Returns the layer as grimp words it."""
        tails = sorted(self.module_tails)
        return f"{tails}, independent={self.independent}, closed={self.closed}"


@dataclass(frozen=True, order=True)
class Route:
    """Chains that share their middle: the modules that start them, those between, and the ends."""

    heads: frozenset[str]
    middle: tuple[str, ...]
    tails: frozenset[str]

    @classmethod
    def new(
        cls, heads: Iterable[str], tails: Iterable[str], middle: Sequence[str] | None = None
    ) -> Self:
        """Returns the route of `heads`, `middle` and `tails`, given as any collections."""
        return cls(
            heads=frozenset(heads), middle=tuple(middle) if middle else (), tails=frozenset(tails)
        )

    @classmethod
    def single_chained(cls, *modules: str) -> Self:
        """Returns the route of one chain, `modules` in its order."""
        return cls.new(heads={modules[0]}, middle=tuple(modules[1:-1]), tails={modules[-1]})


@dataclass(frozen=True, order=True)
class PackageDependency:
    """The routes by which one layer's module depends on another's where the layers forbid it."""

    importer: str
    imported: str
    routes: frozenset[Route]

    @classmethod
    def new(cls, importer: str, imported: str, routes: Iterable[Route]) -> Self:
        """Returns the dependency of `importer` on `imported` by the routes `routes`."""
        return cls(importer=importer, imported=imported, routes=frozenset(routes))


def why(error: ValueError) -> tuple[str, object]:
    """Returns why the extension module's graph gave no answer: its word, and what it is about.

    Raises:
        ValueError: `error` itself, where it says none, as the
            `UnicodeEncodeError` of a name that holds a lone surrogate, which
            grimp raises too.

    """
    # A name that does not encode raises a class of its own, and the graph `ValueError` itself.
    if type(error) is not ValueError:
        raise error
    word, about = error.args
    return str(word), about


def absent(error: ValueError, words: str) -> NoReturn:
    """Raises grimp's error for the refusal `error`, `words` its words for a module absent.

    `words` holds `{}` where the module's name goes. A module absent raises
    `ModuleNotPresent`; ends that share a module, `ValueError`; each is
    also an `ordy.Refused`.
    """
    word, about = why(error)
    if word == ABSENT:
        raise ModuleNotPresent(words.format(about), details={"module": about}) from None
    if word == SHARED:
        raise Unanswered(SHARED_WORDS, reason=SHARED) from None
    raise error


def layered(layers: Sequence["Layer | str | set[str]"]) -> tuple[Layer, ...]:
    """Returns `layers` as grimp reads them: a name, or a set of names, as an independent layer.

    Raises:
        ValueError: a module stands in more than one layer, in grimp's words.

    """
    read = tuple(
        layer
        if isinstance(layer, Layer)
        else Layer(layer)
        if isinstance(layer, str)
        else Layer(*tuple(layer))
        for layer in layers
    )
    seen: set[str] = set()
    twice: set[str] = set()
    for layer in read:
        for module in layer.module_tails:
            (twice if module in seen else seen).add(module)
    if twice:
        formatted = ", ".join(repr(module) for module in sorted(twice))
        message = (
            "Modules can only belong to one layer, but the following appear in more than one: "
            f"{formatted}."
        )
        raise Unanswered(message, reason=TWO_LAYERS, details={"modules": sorted(twice)})
    return read


@dataclass(frozen=True, eq=False, repr=False, slots=True)
class ImportGraph:
    """grimp's graph of a codebase's modules and the imports between them, read-only.

    It answers grimp 3.20's read-only queries under grimp's names, with
    grimp's defaults, types and exceptions. No attribute may be set, grimp's
    methods that change a graph are absent, and a copy of it is itself.
    """

    held: "native.ModuleGraph"
    """The graph, as the extension module holds it."""

    @property
    def modules(self) -> set[str]:
        """The names of every module of the graph, squashed ones among them, as a new set."""
        return set(self.held.modules())

    def find_matching_modules(self, expression: str) -> set[str]:
        """Returns the modules that the module expression `expression` matches.

        A part `*` stands for one part of a name, `**` for one part or more,
        and any other part for itself.

        Raises:
            InvalidModuleExpression: `expression` is no module expression.

        """
        try:
            return set(self.held.matching(expression))
        except ValueError as error:
            word, _ = why(error)
            if word != INVALID_EXPRESSION:
                raise
            message = f"{expression} is not a valid module expression."
            raise InvalidModuleExpression(message, details={"expression": expression}) from None

    def is_module_squashed(self, module: str) -> bool:
        """Returns whether the module `module` is squashed: an external package, by its top name.

        Raises:
            ModuleNotPresent: the graph holds no such module.

        """
        squashed = self.held.squashed(module)
        if squashed is None:
            message = f'"{module}" not present in the graph.'
            raise ModuleNotPresent(message)
        return squashed

    def count_imports(self) -> int:
        """Returns how many pairs of modules an import joins."""
        return self.held.count_imports()

    def find_children(self, module: str) -> set[str]:
        """Returns the modules one part below the module `module`.

        Raises:
            ModuleNotPresent: the graph holds no such module.
            ValueError: the module is squashed.

        """
        try:
            return set(self.held.children(module))
        except ValueError as error:
            self._below(error, "children")

    def find_descendants(self, module: str) -> set[str]:
        """Returns every module below the module `module`.

        Raises:
            ModuleNotPresent: the graph holds no such module.
            ValueError: the module is squashed.

        """
        try:
            return set(self.held.descendants(module))
        except ValueError as error:
            self._below(error, "descendants")

    @staticmethod
    def _below(error: ValueError, what: str) -> NoReturn:
        """Raises grimp's error where no `what`, children or descendants, of a module are found."""
        word, about = why(error)
        if word == SQUASHED:
            message = f"Cannot find {what} of a squashed module."
            raise Unanswered(message, reason=SQUASHED, details={"module": about}) from None
        absent(error, '"{}" not present in the graph.')

    def direct_import_exists(
        self, *, importer: str, imported: str, as_packages: bool = False
    ) -> bool:
        """Returns whether `importer` imports `imported`, as packages where asked.

        Raises:
            ModuleNotPresent: the graph holds no such module.
            ValueError: as packages, the two share a module.

        """
        try:
            return self.held.direct_import_exists(importer, imported, as_packages)
        except ValueError as error:
            absent(error, "Module {} is not present in the graph.")

    # grimp takes it by position too, so a caller's code reads as it did.
    def find_modules_directly_imported_by(self, module: str, as_package: bool = False) -> set[str]:  # noqa: FBT001, FBT002
        """Returns the modules that `module` imports, or that its modules import, outside it.

        Raises:
            ModuleNotPresent: the graph holds no such module.

        """
        try:
            return set(self.held.imported_by(module, as_package))
        except ValueError as error:
            absent(error, '"{}" not present in the graph.')

    # grimp takes it by position too, so a caller's code reads as it did.
    def find_modules_that_directly_import(self, module: str, as_package: bool = False) -> set[str]:  # noqa: FBT001, FBT002
        """Returns the modules that import `module`, or any of its modules, from outside it.

        Raises:
            ModuleNotPresent: the graph holds no such module.

        """
        try:
            return set(self.held.importing(module, as_package))
        except ValueError as error:
            absent(error, '"{}" not present in the graph.')

    def get_import_details(self, *, importer: str, imported: str) -> list[DetailedImport]:
        """Returns what the graph keeps of the import of `imported` by `importer`.

        One item where there is such an import, with its least line, no text
        and no word of laziness, `None` for each; none where there is no such
        import, or either module is absent.
        """
        line = self.held.line(importer, imported)
        if line is None:
            return []
        return [
            {
                "importer": importer,
                "imported": imported,
                "line_number": line,
                "line_contents": None,
                "is_lazy": None,
            }
        ]

    def find_matching_direct_imports(self, import_expression: str) -> list[Import]:
        """Returns the imports that the expression `importer -> imported` matches, in order.

        Raises:
            InvalidImportExpression: `import_expression` is no import expression.

        """
        message = f"{import_expression} is not a valid import expression."
        refused = InvalidImportExpression(message, details={"expression": import_expression})
        sides = import_expression.split(" -> ")
        # An import expression is two module expressions, the importer's and the imported's.
        if len(sides) != 2:  # noqa: PLR2004
            raise refused
        try:
            importers = self.held.matching(sides[0])
            imported = set(self.held.matching(sides[1]))
        except ValueError as error:
            word, _ = why(error)
            if word != INVALID_EXPRESSION:
                raise
            raise refused from None
        return [
            {"importer": importer, "imported": one}
            for importer in importers
            for one in self.held.imported_by(importer, as_package=False)
            if one in imported
        ]

    # grimp takes it by position too, so a caller's code reads as it did.
    def find_downstream_modules(self, module: str, as_package: bool = False) -> set[str]:  # noqa: FBT001, FBT002
        """Returns every module that imports `module`, directly or through others.

        Raises:
            ModuleNotPresent: the graph holds no such module.

        """
        try:
            return set(self.held.downstream(module, as_package))
        except ValueError as error:
            absent(error, "Module {} is not present in the graph.")

    # grimp takes it by position too, so a caller's code reads as it did.
    def find_upstream_modules(self, module: str, as_package: bool = False) -> set[str]:  # noqa: FBT001, FBT002
        """Returns every module that `module` imports, directly or through others.

        Raises:
            ModuleNotPresent: the graph holds no such module.

        """
        try:
            return set(self.held.upstream(module, as_package))
        except ValueError as error:
            absent(error, "Module {} is not present in the graph.")

    def find_shortest_chain(
        self,
        importer: str,
        imported: str,
        # grimp takes it by position too, so a caller's code reads as it did.
        as_packages: bool = False,  # noqa: FBT001, FBT002
    ) -> tuple[str, ...] | None:
        """Returns a shortest chain of imports from `importer` to `imported`; `None` where none is.

        Of chains equally short, it is the first by the modules' names, one
        step at a time, where grimp leaves which one unfixed.

        Raises:
            ValueError: the graph holds no such module, or the two share a module.

        """
        try:
            chain = self.held.shortest_chain(importer, imported, as_packages)
        except ValueError as error:
            word, about = why(error)
            if word == ABSENT:
                message = f"Module {about} is not present in the graph."
                raise Unanswered(message, reason=ABSENT, details={"module": about}) from None
            absent(error, "")
        return tuple(chain) if chain else None

    def find_shortest_chains(
        self,
        importer: str,
        imported: str,
        # grimp takes it by position too, so a caller's code reads as it did.
        as_packages: bool = True,  # noqa: FBT001, FBT002
    ) -> set[tuple[str, ...]]:
        """Returns a shortest chain for each pair of a module under each end that a chain joins.

        Raises:
            ModuleNotPresent: the graph holds no such module.
            ValueError: the two share a module.

        """
        try:
            chains = self.held.shortest_chains(importer, imported, as_packages)
        except ValueError as error:
            absent(error, "Module {} is not present in the graph.")
        return {tuple(chain) for chain in chains}

    # grimp takes it by position too, so a caller's code reads as it did.
    def chain_exists(self, importer: str, imported: str, as_packages: bool = False) -> bool:  # noqa: FBT001, FBT002
        """Returns whether a chain of imports leads from `importer` to `imported`.

        Raises:
            ModuleNotPresent: the graph holds no such module.
            ValueError: the two share a module.

        """
        try:
            return self.held.chain_exists(importer, imported, as_packages)
        except ValueError as error:
            absent(error, "Module {} is not present in the graph.")

    def find_illegal_dependencies_for_layers(
        self,
        layers: Sequence[Layer | str | set[str]],
        containers: set[str] | None = None,
    ) -> set[PackageDependency]:
        """Returns the dependencies that break `layers`, highest first, in each container.

        A layer that the graph does not hold is passed over.

        Raises:
            ValueError: a module stands in more than one layer, or below
                another layer's module.
            NoSuchContainer: the graph holds no such container.

        """
        read = layered(layers)
        given = [(sorted(layer.module_tails), layer.independent, layer.closed) for layer in read]
        try:
            found = self.held.illegal_for_layers(given, sorted(containers or ()))
        except ValueError as error:
            word, about = why(error)
            if word == NO_CONTAINER:
                message = f"Container {about} does not exist."
                raise NoSuchContainer(message, details={"container": about}) from None
            absent(error, "")
        return {
            PackageDependency.new(
                importer,
                imported,
                (Route.new(heads, tails, middle) for heads, middle, tails in routes),
            )
            for importer, imported, routes in found
        }

    def nominate_cycle_breakers(
        self, package: str, *additional_packages: str
    ) -> set[tuple[str, str]]:
        """Returns imports that, removed, leave no cycle among the package's children.

        Where `additional_packages` are named, the cycles among `package` and
        those, each with the modules below it, are broken instead.

        Raises:
            ModuleNotPresent: the graph holds no such package.
            ValueError: one package named is below another.

        """
        try:
            return set(self.held.cycle_breakers(package, list(additional_packages)))
        except ValueError as error:
            absent(error, '"{}" not present in the graph.')

    def __repr__(self) -> str:
        """Returns the graph as grimp words it: its first five modules, by name, or `empty`."""
        modules = self.held.modules()
        if not modules:
            return f"<{type(self).__name__}: empty>"
        shown = ", ".join(repr(module) for module in modules[:SHOWN])
        more = ", ..." if len(modules) > SHOWN else ""
        return f"<{type(self).__name__}: {shown}{more}>"

    def __copy__(self) -> Self:
        """Returns the graph itself, which never changes."""
        return self

    def __deepcopy__(self, memo: dict[int, object]) -> Self:
        """Returns the graph itself, which never changes, whatever `memo` holds."""
        return self


def roots(result: Mapping[str, object]) -> list[str]:
    """Returns the folders of the roots that `result`, a profile, was read under, in their order.

    Raises:
        ValueError: the profile lists only some of them.

    """
    listed = fields((fields(result.get("roots")) or {}).get("used")) or {}
    if listed.get("truncated") is True:
        message = (
            "The repository has more roots than the profile lists, so no graph of its modules "
            "is built."
        )
        raise Unanswered(message, reason=TRUNCATED_ROOTS)
    found = listed.get("roots")
    entries = cast("list[object]", found) if isinstance(found, list) else []
    return [str((fields(entry) or {}).get("folder", "")) for entry in entries]


def unknown(package: object) -> Unanswered:
    """Returns grimp's error where the repository's roots hold no root package `package`."""
    message = f"Could not find package '{package}' in your Python path."
    return Unanswered(message, reason=UNKNOWN_PACKAGE, details={"package": package})


def unbuilt(error: ValueError) -> NoReturn:
    """Raises grimp's error where the extension module builds no graph, for the refusal `error`.

    A root package that is a module, or that stands inside a regular
    package, raises `NotATopLevelModule`, with no words, as grimp's does;
    one that the roots do not hold, and modules that make no graph,
    `ValueError`; each is also an `ordy.Refused`.
    """
    word, about = why(error)
    details = {"package": about}
    if word == NOT_A_PACKAGE:
        message = f"'{about}' is a module, not a package."
        raise NotATopLevelModule(reason=word, message=message, details=details) from None
    if word == INSIDE_PACKAGE:
        message = f"'{about}' is not a top-level package: the package above it is a regular one."
        raise NotATopLevelModule(reason=word, message=message, details=details) from None
    if word == UNKNOWN_PACKAGE:
        raise unknown(about) from None
    if word == UNBUILT_MODULE_GRAPH:
        raise Unanswered(str(about), reason=word) from None
    raise error


def build_graph(
    package_name: str,
    *additional_package_names: str,
    include_external_packages: bool = False,
    exclude_type_checking_imports: bool = False,
    cache_dir: str | type[NotSupplied] | None = NotSupplied,
) -> ImportGraph:
    """Returns grimp's graph of the root packages named, in the current folder's tree.

    The current folder is the top of a repository's working tree, whose
    files are read as they stand. Each package is found on the tree's
    roots, in their order, as Python's path finder would find it. With
    `include_external_packages`, each package outside the tree that an
    import reaches is a squashed module of its top name; with
    `exclude_type_checking_imports`, an import made only for type checking
    is left out. `cache_dir` names the folder that the program keeps its
    graphs in, as `ORDY_CACHE_DIR` does, a relative one from the current
    folder; `None` keeps none past the call, and `""`, as any other value
    that Python reads as false, is the program's own.

    Raises:
        NotATopLevelModule: a package is a module, or stands in a regular
            package, as grimp raises it.
        ValueError: a package is not found on the roots, in grimp's words.
        TypeError: `cache_dir` is another value that is no `str`, as a `Path` is.
        Refused: the program's refusal, as `ordy.Graph.open` raises it.

    """
    packages = [package_name, *additional_package_names]
    options = (include_external_packages, exclude_type_checking_imports)
    if cache_dir is None:
        with tempfile.TemporaryDirectory(prefix="ordy-cache-") as room:
            frozen, result = profiled(".", cache=room)
    elif cache_dir is NotSupplied or not cache_dir:
        frozen, result = profiled(".")
    elif isinstance(cache_dir, str):
        frozen, result = profiled(".", cache=str(Path(cache_dir).absolute()))
    else:
        message = f"cache_dir must be a str, not {type(cache_dir).__name__}."
        raise TypeError(message)
    folders = roots(result)
    try:
        held = frozen.modules(folders, packages, options)
    except UnicodeEncodeError as error:
        # No file's path holds a lone surrogate, so no root holds a package so named.
        raise unknown(error.object) from None
    except ValueError as error:
        unbuilt(error)
    return ImportGraph(held)
