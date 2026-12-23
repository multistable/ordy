// SPDX-License-Identifier: MIT OR Apache-2.0
//! A range's head written from its base owes what the head linked whole owes, asked of repositories that `git` made, where a project's reading moves with a file that is no `pyproject.toml`: whatever the cache holds, the answer is one.

use std::path::Path;

use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// A project of setuptools whose `pyproject.toml` lists its package, which implies the project's folder and names none: `src/shop` and a test that loads it.
const SETUPTOOLS: [(&str, &str); 4] = [
    (
        "pyproject.toml",
        "[build-system]\nrequires = [\"setuptools\"]\nbuild-backend = \"setuptools.build_meta\"\n\n[project]\nname = \"shop\"\nversion = \"1\"\n\n[tool.setuptools]\npackages = [\"shop\"]\n",
    ),
    ("src/shop/__init__.py", ""),
    ("src/shop/rates.py", "RATE = 1\n"),
    (
        "tests/test_rates.py",
        "import shop.rates\n\n\ndef test_rate():\n    assert shop.rates.RATE\n",
    ),
];

/// A project of flit whose module is `shop`, at the project's top, beside `src/tools`, and a test that loads it.
const FLIT: [(&str, &str); 5] = [
    (
        "pyproject.toml",
        "[build-system]\nrequires = [\"flit_core\"]\nbuild-backend = \"flit_core.buildapi\"\n\n[project]\nname = \"shop\"\nversion = \"1\"\n\n[tool.flit.module]\nname = \"shop\"\n",
    ),
    ("shop/__init__.py", ""),
    ("shop/rates.py", "RATE = 1\n"),
    ("src/tools/helper.py", "H = 1\n"),
    (
        "tests/test_rates.py",
        "import shop.rates\n\n\ndef test_rate():\n    assert shop.rates.RATE\n",
    ),
];

/// A project at the top and, beneath it in `svc/`, a project of setuptools that lists its package, which stands under `src`, with a test of each.
const NESTED: [(&str, &str); 7] = [
    (
        "pyproject.toml",
        "[project]\nname = \"top\"\nversion = \"1\"\n",
    ),
    ("top/__init__.py", ""),
    ("top/core.py", "C = 1\n"),
    ("tests/test_core.py", "import top.core\n"),
    (
        "svc/pyproject.toml",
        "[build-system]\nrequires = [\"setuptools\"]\nbuild-backend = \"setuptools.build_meta\"\n\n[project]\nname = \"svc\"\nversion = \"1\"\n\n[tool.setuptools]\npackages = [\"svc\"]\n",
    ),
    ("svc/src/svc/__init__.py", "A = 1\n"),
    (
        "svc/tests/test_api.py",
        "import svc\n\n\ndef test_api():\n    assert svc.A\n",
    ),
];

/// Returns the commit that `HEAD` names in the repository at `folder`, as the user whose home is `home`.
///
/// # Errors
///
/// Where `git` cannot be started.
fn head(folder: &Path, home: &Path) -> std::io::Result<String> {
    let printed = ran("git", &["rev-parse", "HEAD"], folder, &[("HOME", home)])?;
    Ok(String::from_utf8_lossy(&printed.stdout).trim().to_owned())
}

/// Makes, in a folder of its own named `name`, a repository whose first commit holds `files` and whose second writes `added`; returns the repository, the user's home and the two commits.
///
/// # Errors
///
/// Where a folder or a file cannot be made, or `git` cannot be started.
fn two_commits(
    name: &str,
    files: &[(&str, &str)],
    added: (&str, &str),
) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf, [String; 2])> {
    let (room, home) = fresh(name)?;
    let repository = room.join("repository");
    assert!(committed(&repository, &home, files)?);
    let first = head(&repository, &home)?;
    placed(&repository, added.0, added.1)?;
    assert!(git(&repository, &home, &["add", "--all"])?);
    assert!(git(
        &repository,
        &home,
        &["commit", "--quiet", "--no-verify", "-m", "two"]
    )?);
    let second = head(&repository, &home)?;
    Ok((repository, home, [first, second]))
}

/// Returns what the program prints when it is asked `impact` of the change from `base` to `at` in `folder`, as the user whose home is `home`, its cache in `cache`.
///
/// # Errors
///
/// Where the program cannot be started.
fn impact(
    (folder, home, cache): (&Path, &Path, &Path),
    (base, at): (&str, &str),
) -> std::io::Result<Vec<u8>> {
    let variables = [("HOME", home), ("ORDY_CACHE_DIR", cache)];
    let words = ["impact", "--at", at, "--base", base];
    Ok(ran(env!("CARGO_BIN_EXE_ordy"), &words, folder, &variables)?.stdout)
}

/// Asks the program `profile` at `at` in `folder`, as the user whose home is `home`, its cache in `cache`, so that the cache keeps the graph of `at`, linked whole.
///
/// # Errors
///
/// Where the program cannot be started.
fn profiled_at((folder, home, cache): (&Path, &Path, &Path), at: &str) -> std::io::Result<()> {
    let variables = [("HOME", home), ("ORDY_CACHE_DIR", cache)];
    ran(
        env!("CARGO_BIN_EXE_ordy"),
        &["profile", "--at", at],
        folder,
        &variables,
    )?;
    Ok(())
}

/// A repository's name, the files of its first commit, and the file that its second writes.
type Change<'a> = (&'a str, &'a [(&'a str, &'a str)], (&'a str, &'a str));

/// A change that adds a file which moves a project's reading, and no `pyproject.toml`, owes from the head written from its base what it owes from the head linked whole: the same answer whether or not the cache keeps the head.
///
/// Scenario: a repository of `git` holds, apart, a project of setuptools that lists its package, which stands under `src`, whose second commit adds a `setup.cfg` beside its `pyproject.toml`; a project of flit whose module `shop` stands at its top, whose second commit adds `src/shop/__init__.py`, so that the module stands in a second place; and a project at the top with, in `svc/`, a second project, of setuptools, whose second commit adds `svc/setup.py` beside that project's file, the second project's reading alone moving. The program is asked `impact` of each second commit against the first, once with an empty cache, and once with a cache that keeps the head, linked whole by `profile`.
///
/// Expected behavior:
/// - each change prints the same line with either cache.
#[test]
fn a_change_that_moves_a_project_s_reading_owes_the_same_whatever_the_cache_keeps() {
    let changes: [Change<'_>; 3] = [
        (
            "written-setuptools",
            &SETUPTOOLS,
            ("setup.cfg", "[metadata]\nname = shop\n"),
        ),
        ("written-flit", &FLIT, ("src/shop/__init__.py", "")),
        (
            "written-nested",
            &NESTED,
            ("svc/setup.py", "from setuptools import setup\nsetup()\n"),
        ),
    ];
    for (name, files, added) in changes {
        let (repository, home, [base, at]) = two_commits(name, files, added).unwrap();
        let (empty, keeping) = (home.join("empty"), home.join("keeping"));

        profiled_at((&repository, &home, &keeping), &at).unwrap();
        let written = impact((&repository, &home, &empty), (&base, &at)).unwrap();
        let linked = impact((&repository, &home, &keeping), (&base, &at)).unwrap();

        assert_eq!(
            String::from_utf8_lossy(&written),
            String::from_utf8_lossy(&linked),
            "{name}"
        );
    }
}
