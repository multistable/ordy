# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of the installed distribution: what the wheel carries beside the package."""

from importlib import metadata
from pathlib import Path
from typing import Final

TOP: Final = Path(__file__).resolve().parents[2]
"""The repository's top, two folders above this file's."""


def test_the_wheel_carries_both_licence_texts_and_the_notice_of_the_repository() -> None:
    """The wheel carries both licence texts and the notice, each as the repository holds it.

    Scenario: the files of the distribution `ordy-api` are read, as the
    wheel that holds the package installed them, and the three files of the
    same names at the repository's top.

    Expected behavior:
    - under its `licenses` folder, at any depth, the distribution holds
      `LICENSE-APACHE`, `LICENSE-MIT` and `NOTICE`, each directly in that
      folder, and no other file;
    - each equals the repository's file of that name, byte for byte.
    """
    files = metadata.files("ordy-api") or []
    carried = {
        "/".join(file.parts[2:]): file.read_binary()
        for file in files
        if file.parts[0].endswith(".dist-info") and file.parts[1:2] == ("licenses",)
    }

    assert sorted(carried) == ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE"]
    for name, text in carried.items():
        assert text == (TOP / name).read_bytes(), name


def test_the_distribution_names_the_selection_as_its_plugin_of_pytest() -> None:
    """The distribution names the selection as its one plugin of pytest, by the name `ordy`.

    Scenario: the entry points of the distribution `ordy-api` are read, as
    the wheel that holds the package installed them.

    Expected behavior:
    - the group `pytest11` holds one entry point, `ordy`, whose module is
      `ordy.selection`.
    """
    plugins = metadata.distribution("ordy-api").entry_points.select(group="pytest11")

    assert [(plugin.name, plugin.value) for plugin in plugins] == [("ordy", "ordy.selection")]
