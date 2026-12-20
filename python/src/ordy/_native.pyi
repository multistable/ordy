# SPDX-License-Identifier: MIT OR Apache-2.0
# The extension module, built from `crates/hosts/pymodule`: what Python may
# call of it, typed for the tools that read no binary.

from os import PathLike

from ordy.questions import ChainRead, SetRead

# The version of the workspace that the module was built from.
def version() -> str: ...

# A frozen graph, opened from the bytes of a snapshot: read, never changed.
class Graph:
    # The paths of the graph's files, in the order of their paths.
    def files(self) -> list[str]: ...
    # The paths of the files that bear the module name, in their order.
    def files_of(self, module: str) -> list[str]: ...
    # The paths of the files that have no module name, in their order.
    def unnamed(self) -> list[str]: ...
    # The set that the selector names. A question refused, here and below,
    # raises `ValueError(reason, code, message, details, fix, nearest)`, the
    # program's refusal, `details` each name with its text and `nearest` the
    # sets offered in place of one of whose names names nothing.
    def select(self, selector: str) -> SetRead: ...
    # What `ordy why` answers from the set `start` to the set `end`.
    def why(
        self,
        start: str,
        end: str,
        *,
        when: str | None,
        avoiding: str | None,
        only: str | None,
        exclude: str | None,
    ) -> ChainRead: ...
    # What `ordy reach` answers of the set `start`.
    def reach(
        self,
        start: str,
        *,
        when: str | None,
        avoiding: str | None,
        only: str | None,
        exclude: str | None,
    ) -> SetRead: ...
    # What `ordy dependents` answers of the set `end`.
    def dependents(
        self,
        end: str,
        *,
        when: str | None,
        avoiding: str | None,
        only: str | None,
        exclude: str | None,
    ) -> SetRead: ...
    # grimp's graph of the modules of the root packages `packages`, found on
    # the path of the folders `folders`, in their order; `options` holds
    # whether it includes external packages and whether it excludes the
    # imports made for type checking alone. Raises `ValueError(word, about)`
    # where grimp builds no graph, `word` being `not_a_package`,
    # `unknown_package`, `inside_package` or `unbuilt_module_graph`, and
    # `about` the root package's name, or the program's words.
    def modules(
        self, folders: list[str], packages: list[str], options: tuple[bool, bool]
    ) -> ModuleGraph: ...

# grimp's graph of a graph's modules: read, never changed. A query with no
# answer raises `ValueError(word, about)`, `word` being `absent`,
# `squashed`, `shared`, `no_container`, `two_layers` or
# `invalid_expression`, and `about` the module's name, `None`, the modules
# that more than one layer names, or the expression.
class ModuleGraph:
    # Every module, squashed ones among them, in the order of their names.
    def modules(self) -> list[str]: ...
    # The modules that a module expression matches, in the order of their names.
    def matching(self, expression: str) -> list[str]: ...
    # Whether the module is squashed; `None` where the graph does not hold it.
    def squashed(self, name: str) -> bool | None: ...
    # The modules one part below the module.
    def children(self, name: str) -> list[str]: ...
    # Every module below the module.
    def descendants(self, name: str) -> list[str]: ...
    # How many pairs of modules an import joins.
    def count_imports(self) -> int: ...
    # Whether `from` imports `to`, each with the modules below it as packages.
    def direct_import_exists(self, from_: str, to: str, as_packages: bool, /) -> bool: ...
    # The modules that the module imports.
    def imported_by(self, name: str, as_package: bool) -> list[str]: ...
    # The modules that import the module.
    def importing(self, name: str, as_package: bool) -> list[str]: ...
    # Every module that the module reaches by imports.
    def upstream(self, name: str, as_package: bool) -> list[str]: ...
    # Every module that reaches the module by imports.
    def downstream(self, name: str, as_package: bool) -> list[str]: ...
    # The line that the import keeps; `None` where there is none.
    def line(self, from_: str, to: str, /) -> int | None: ...
    # The shortest chain from `from` to `to`; `None` where there is none.
    def shortest_chain(self, from_: str, to: str, as_packages: bool, /) -> list[str] | None: ...
    # Whether any chain leads from `from` to `to`.
    def chain_exists(self, from_: str, to: str, as_packages: bool, /) -> bool: ...
    # A shortest chain for each pair of modules under the two ends.
    def shortest_chains(self, from_: str, to: str, as_packages: bool, /) -> list[list[str]]: ...
    # The dependencies that break the layers, each its modules, whether
    # independent and whether closed, as importer, imported and routes,
    # each route its heads, its middle and its tails.
    def illegal_for_layers(
        self, layers: list[tuple[list[str], bool, bool]], containers: list[str]
    ) -> list[tuple[str, str, list[tuple[list[str], list[str], list[str]]]]]: ...
    # The imports nominated to break the cycles among the package's children,
    # or among it and the packages `additional`.
    def cycle_breakers(self, package: str, additional: list[str]) -> list[tuple[str, str]]: ...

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
