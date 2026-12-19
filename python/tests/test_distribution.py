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


def test_the_wheel_carries_the_start_up_files_at_its_root_under_one_name() -> None:
    """The wheel installs the two start-up files beside the package, under one name.

    Scenario: the files of the distribution `ordy-api` that lie at the root
    of where it was installed are read, but for its own `.dist-info`.

    Expected behavior:
    - they are `ordy-recorder.pth` and `ordy-recorder.start`, of one name, so
      that the second sets the first's import line aside on 3.15 to 3.17;
    - the first's one line that is no comment calls the child module's
      `start` where the recorder's variable is set, and the second's names it.
    """
    files = metadata.files("ordy-api") or []
    carried = {
        file.name: [
            line
            for line in file.read_text(encoding="utf-8").splitlines()
            if not line.startswith("#")
        ]
        for file in files
        if len(file.parts) == 1
    }

    assert carried == {
        "ordy-recorder.pth": [
            (
                'import os; os.environ.get("ORDY_RECORDER_CHILDREN") and '
                '__import__("ordy._child")._child.start()'
            )
        ],
        "ordy-recorder.start": ["ordy._child:start"],
    }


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
