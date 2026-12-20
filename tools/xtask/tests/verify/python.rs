// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stages of the Python member, each with a case that must fail. A case
//! under `cases/python/` is one change to the member that real runs judged
//! in a scratch clone: the changed set as git printed it, what `verify`
//! printed, each tool's command as the stage starts it with what the tool
//! printed and how it ended, the report that pytest wrote, and the member's
//! files. A replay answers each command from the case, and must print what
//! the real run printed and start each command as it was recorded.

mod both;
mod case;
mod disk;
mod floor;
mod hidden;
mod licences;
mod lock;
mod pin;
mod pinned;
mod wheel;

use std::path::Path;

use xtask::finding::Exit;

pub(crate) use self::case::{asked, planted, replayed};
use crate::fake::{Fake, PYTEST_REPORT, exits, heads, run, tool_lines};

/// The wheel that maturin leaves on the machine of `member`: where the
/// stage looks for it.
pub(crate) const WHEEL: &str =
    "/r/target/xtask/wheels/python/ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl";

/// The hubs of the fake tree once it holds the member, each in a hub's form:
/// the root's, whose map names the member, and the member's own. The stage
/// `guides` judges them; a case's own copy of the member's hub is cut to
/// nothing, since no stage of the member reads it.
pub(crate) const HUBS: &str = "=== AGENTS.md\nThe fake tree.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the workspace.\n- [`python/`](python/AGENTS.md): the Python member.\n- [`tools/`](tools/AGENTS.md): the tools.\n- [`upstream/`](upstream/AGENTS.md): the upstream tests.\n<!-- end generated map -->\n=== python/AGENTS.md\nThe Python member.\n\n## Language\n\nOwns: no word.\n";

/// The words that start the suite on the environment's Python, and those that
/// start it on the oldest, before what pytest itself is given.
pub(crate) const SUITE: &str = "uv run --locked python -P -m pytest";
pub(crate) const OLDEST_SUITE: &str = "uv run --locked --python 3.11 python -P -m pytest";

/// What pytest prints of a run on the Python `version`: the line that names
/// it, and the last line, `counted`.
pub(crate) fn said(version: &str, counted: &str) -> String {
    format!("platform linux -- Python {version}, pytest-9.2.0, pluggy-1.6.0\n\n{counted}\n")
}

/// The clean machine with a whole Python member: its project, which supports
/// no Python older than the environment's, one test file, the wheel that
/// maturin builds of it, and pytest's answer and report for that file's one
/// test.
pub(crate) fn member() -> Fake {
    Fake::clean()
        .holding(HUBS)
        .with_file(
            "/r/python/pyproject.toml",
            "[project]\nrequires-python = \">=3.15\"\n",
        )
        .with_file("/r/python/tests/test_one.py", "")
        .with_file(WHEEL, "")
        .with_file(PYTEST_REPORT.0, PYTEST_REPORT.1)
        .answering(
            "uv run --locked python --version",
            exits(0, "Python 3.15.2\n"),
        )
        .answering(SUITE, exits(0, &said("3.15.2", "1 passed in 0.01s")))
}

/// The note of the stage `name`, from the notes of a run.
pub(crate) fn note<'n>(notes: &'n [String], name: &str) -> &'n str {
    let opening = format!("note: `{name}` ");
    notes
        .iter()
        .find(|note| note.starts_with(&opening))
        .map_or("", String::as_str)
}

/// The clean member gives no finding, and each of its five stages runs.
///
/// Scenario: the hub of the member changes, which no test file mirrors; the
/// case holds what each tool printed over the member as it is committed.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - no finding;
/// - each of the five stages ran, with no finding and no failed tool;
/// - pytest ran every test, and its note says why.
#[test]
fn the_clean_member_gives_no_finding_and_each_of_its_stages_runs() {
    let case = planted(include_str!("cases/python/clean.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(heads(&run.out), Vec::<String>::new());
    for stage in ["ruff-format", "ruff", "pyright", "import-linter"] {
        assert_eq!(
            note(&run.err, stage),
            format!("note: `{stage}` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).")
        );
    }
    assert_eq!(
        note(&run.err, "pytest"),
        "note: `pytest` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It built `ordy_api-0.1.0a8-cp311-abi3-macosx_11_0_arm64.whl` in 0.00 s, and ran the tests on it as installed. It ran them on Python 3.14.10, and again on 3.11, the oldest that the package supports. It ran every test of `python/`: the change touches `python/AGENTS.md`, which is no test file under `tests/` and which no test file mirrors."
    );
}

/// A file that ruff would lay out again is a finding of `ruff-format`.
///
/// Scenario: a constant whose tuple has no space after its comma is added
/// at line 9 of `version.py`, which ruff's lints and pyright pass.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding, of `ruff-format`, at the line of the first
///   change;
/// - pytest ran the mirror of the file alone.
#[test]
fn a_file_that_ruff_would_lay_out_again_is_a_finding_of_ruff_format() {
    let case = planted(include_str!("cases/python/unformatted.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[ruff-format] python/src/ordy/version.py:9"]
    );
    assert!(
        note(&run.err, "pytest").ends_with(
            "It ran `tests/test_version.py`: each is a test file that the change touches, or the mirror of a source file that it touches."
        ),
        "{:?}", run.err
    );
}

/// A diagnostic of ruff is a finding under ruff's own code.
///
/// Scenario: a function with no docstring is added at line 56 of
/// `version.py`, laid out as ruff lays it out and typed in full.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding, under ruff's code `D103`, at line 56.
#[test]
fn a_diagnostic_of_ruff_is_a_finding_under_ruff_s_own_code() {
    let case = planted(include_str!("cases/python/lint.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(heads(&run.out), ["[D103] python/src/ordy/version.py:56"]);
}

/// An error of pyright in strict mode is a finding under pyright's rule.
///
/// Scenario: a constant declared `int` and given a text is added at line 9
/// of `version.py`, which ruff passes.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding, under pyright's rule
///   `reportAssignmentType`, at line 9.
#[test]
fn an_error_of_pyright_in_strict_mode_is_a_finding_under_pyright_s_rule() {
    let case = planted(include_str!("cases/python/types.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[reportAssignmentType] python/src/ordy/version.py:9"]
    );
}

/// An import that the contract forbids is a finding at the import's line.
///
/// Scenario: a module `planted` is added to the package and given the layer
/// above `version`, and `version.py` imports it on line 7.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding of `import-linter`, at line 7 of
///   `version.py`, which names both modules and the contract;
/// - pytest ran every test, since no test file mirrors the added module.
#[test]
fn an_import_that_the_contract_forbids_is_a_finding_at_the_import_s_line() {
    let case = planted(include_str!("cases/python/import.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[import-linter] python/src/ordy/version.py:7"]
    );
    assert_eq!(
        case.printed.first().map(String::as_str),
        Some(
            "[import-linter] python/src/ordy/version.py:7: `ordy.version` imports `ordy.planted`, and the contract `A module of the package imports only the modules below it` says that ordy.version is not allowed to import ordy.planted. — fix: Remove the import, or move what both modules need into a module below both; the contracts are in `python/pyproject.toml`."
        )
    );
    assert!(
        note(&run.err, "pytest").ends_with(
            "It ran every test of `python/`: the change touches `python/pyproject.toml`, which is no test file under `tests/` and which no test file mirrors."
        ),
        "{:?}", run.err
    );
}

/// A module with no layer in the contract is a finding at the module.
///
/// Scenario: a module `planted` is added to the package, and the contract's
/// layers are left as they were.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding of `import-linter`, at the first line of
///   the added module's file.
#[test]
fn a_module_with_no_layer_in_the_contract_is_a_finding_at_the_module() {
    let case = planted(include_str!("cases/python/unlisted.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[import-linter] python/src/ordy/planted.py:1"]
    );
}

/// A failing test is a finding at the line where it failed.
///
/// Scenario: a test that compares the numbers of `1.2.3` with 1, 2 and 4 is
/// added to `tests/test_version.py`, its assertion on line 166.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding of `pytest`, at line 166 of the test file,
///   and exits 1;
/// - pytest was asked for that test file alone.
#[test]
fn a_failing_test_is_a_finding_at_the_line_where_it_failed() {
    let case = planted(include_str!("cases/python/failing.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[pytest] python/tests/test_version.py:166"]
    );
    assert_eq!(
        case.printed,
        [
            "[pytest] python/tests/test_version.py:166: The test `test_planted_fails` failed: assert (1, 2, 3) == (1, 2, 4). — fix: Run `PYTHONPATH='/r/target/xtask/site/python' uv run pytest 'tests/test_version.py::test_planted_fails'` in `python` to read its output, and correct the test or the code."
        ]
    );
}

/// A test past its time fails, and is a finding at the line it was stopped.
///
/// Scenario: a test that sleeps for six seconds is added to
/// `tests/test_version.py`, its sleep on line 167.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding of `pytest`, at line 167, which says that
///   pytest-timeout stopped the test past 4 seconds.
#[test]
fn a_test_past_its_time_fails_and_is_a_finding_at_the_line_it_was_stopped() {
    let case = planted(include_str!("cases/python/late.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        ["[pytest] python/tests/test_version.py:167"]
    );
    assert_eq!(
        case.printed,
        [
            "[pytest] python/tests/test_version.py:167: The test `test_planted_sleeps` failed: Failed: Timeout (>4.0s) from pytest-timeout. — fix: Run `PYTHONPATH='/r/target/xtask/site/python' uv run pytest 'tests/test_version.py::test_planted_sleeps'` in `python` to read its output, and correct the test or the code."
        ]
    );
}

/// Outside a git repository, each stage of the member runs, on the whole of it.
///
/// Scenario: the machine is outside a git repository, and holds the member
/// with one test file, whose case the report holds.
///
/// Expected behavior:
/// - each of the five stages starts its tool once, through
///   `uv run --locked`, and the tests' stage asks the environment for its
///   Python first, so that the wheel is installed for it;
/// - each tool is started with the member's `pyproject.toml` as the tool's
///   configuration and what the tool writes kept under the target directory;
/// - each tool starts in the member's folder, in an environment that uv
///   keeps under the target directory, and writes no bytecode beside the
///   source;
/// - import-linter finds the package under `src`, and folds no line of its
///   report;
/// - the report of an earlier run is removed before pytest starts, so that
///   it never stands for this run's;
/// - pytest is given no test file, and its note says that it ran every test.
#[test]
fn outside_a_git_repository_each_stage_of_the_member_runs_on_the_whole_of_it() {
    let fake = member();

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, Vec::<String>::new());
    let mut started = fake.lines("uv run --locked");
    started.sort();
    assert_eq!(
        started,
        [
            "uv run --locked lint-imports pyproject.toml --no-cache --no-logo",
            "uv run --locked pyright --project pyproject.toml --outputjson",
            "uv run --locked python --version",
            "uv run --locked python -P -m pytest -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python.xml -c pyproject.toml --rootdir .",
            "uv run --locked ruff check --config pyproject.toml --cache-dir /r/target/xtask/ruff --output-format json",
            "uv run --locked ruff format --diff --config pyproject.toml --cache-dir /r/target/xtask/ruff",
        ]
    );
    assert_eq!(fake.folders("uv run --locked"), [Path::new("/r/python"); 6]);
    assert_eq!(
        fake.found("uv run --locked", "UV_PROJECT_ENVIRONMENT"),
        vec![Some("/r/target/xtask/venv/python".to_owned()); 6]
    );
    assert_eq!(
        fake.found("uv run --locked", "PYTHONDONTWRITEBYTECODE"),
        vec![Some("1".to_owned()); 6]
    );
    assert_eq!(
        fake.found("lint-imports", "PYTHONPATH"),
        [Some("src".to_owned())]
    );
    assert_eq!(
        fake.found("lint-imports", "COLUMNS"),
        [Some("10000".to_owned())]
    );
    assert!(fake.removed(PYTEST_REPORT.0));
    assert_eq!(
        note(&run.err, "pytest"),
        "note: `pytest` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It built `ordy_api-0.1.0-cp311-abi3-manylinux_2_34_x86_64.whl` in 0.00 s, and ran the tests on it as installed. It ran them on Python 3.15.2, the oldest that the package supports. It ran every test of `python/`: the changed set is unknown."
    );
}

/// A module that is a package is found at its `__init__.py`.
///
/// Scenario: import-linter reports two modules with no layer: `ordy.sub`,
/// a package whose folder holds an `__init__.py` and no file `sub.py`, and
/// `ordy.planted`, a file.
///
/// Expected behavior:
/// - the package is one finding at the first line of its `__init__.py`;
/// - the file is one finding at its own first line.
#[test]
fn a_module_that_is_a_package_is_found_at_its_init() {
    let report = "Broken contracts\n----------------\n\nLayers\n------\n\nThe following modules are not listed as layers:\n\n- ordy.sub\n- ordy.planted\n";
    let fake = member()
        .with_file("/r/python/src/ordy/sub/__init__.py", "")
        .with_file("/r/python/src/ordy/planted.py", "")
        .answering("uv run --locked lint-imports", exits(1, report))
        .in_git("A\0python/src/ordy/sub/__init__.py\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [
            "[import-linter] python/src/ordy/planted.py:1",
            "[import-linter] python/src/ordy/sub/__init__.py:1",
        ]
    );
    assert_eq!(
        run.out.last().map(String::as_str),
        Some(
            "[import-linter] python/src/ordy/sub/__init__.py:1: The module `ordy.sub` has no layer in the contract `Layers`. — fix: Give it its place in `layers` of that contract in `python/pyproject.toml`, above every module it imports."
        )
    );
}

/// A file that does not parse is a finding of each stage, and no failed tool.
///
/// Scenario: a function whose parameters do not parse is added at line 65
/// of `native.py`. ruff's formatter and import-linter stop at it, and
/// pytest cannot collect the test file that imports it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the formatter's finding, ruff's and pyright's are at lines 65 to 67
///   of the file;
/// - import-linter's is one finding at line 65, and not its failure;
/// - pytest's is one finding in the test file that it could not collect,
///   at line 18, where that file imports the module;
/// - no tool failed.
#[test]
fn a_file_that_does_not_parse_is_a_finding_of_each_stage_and_no_failed_tool() {
    let case = planted(include_str!("cases/python/unparsed.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        [
            "[import-linter] python/src/ordy/native.py:65",
            "[invalid-syntax] python/src/ordy/native.py:65",
            "[invalid-syntax] python/src/ordy/native.py:65",
            "[pyright] python/src/ordy/native.py:65",
            "[pyright] python/src/ordy/native.py:65",
            "[pyright] python/src/ordy/native.py:65",
            "[ruff-format] python/src/ordy/native.py:65",
            "[pyright] python/src/ordy/native.py:66",
            "[pyright] python/src/ordy/native.py:67",
            "[pyright] python/src/ordy/native.py:67",
            "[pyright] python/src/ordy/native.py:67",
            "[pytest] python/tests/test_native.py:18",
        ]
    );
    assert!(
        run.err.iter().all(|note| !note.starts_with("tool `")),
        "{:?}",
        run.err
    );
}
