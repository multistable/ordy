# SPDX-License-Identifier: MIT OR Apache-2.0
"""The Python package of ordy."""

from typing import Final

from ordy.graph import Graph
from ordy.native import agree, built
from ordy.refused import Refused
from ordy.version import VERSION

# The package and its extension module are two halves of one build: a module
# built from another version is refused here, before anything reads it.
agree(built())

__version__: Final = VERSION
"""The package's version, under the name that tools look for."""

__all__ = ["Graph", "Refused", "__version__"]
