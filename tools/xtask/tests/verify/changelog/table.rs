// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed table of surfaces and `docs/versioning.md`, held to each
//! other, to the commands of the tree and to the form of a change's file:
//! the page's table of surfaces against `surfaces.toml`, the rows of the
//! commands against the tree's committed description, the page's table of
//! keys against the four keys and the six kinds, and its example against
//! the form and against the file that it names: this test reads that file,
//! and the release entries, from the tree when it runs, since a release
//! gathers the file and removes it.

use std::fs;
use std::path::Path;

use xtask::changelog::form::{self, Left, Said};
use xtask::changelog::release::entry;
use xtask::changelog::surfaces::{self, Table, Tier};
use xtask::finding::Finding;

/// The page that states the versioning policy.
const PAGE: &str = include_str!("../../../../../docs/versioning.md");

/// The committed table of surfaces.
const SURFACES: &str = include_str!("../../../surfaces.toml");

/// The committed golden of `ordy describe`: the one line that describes
/// the tree, with every command that the program takes.
const TREE: &str = include_str!("../../../../../crates/faces/cli/tests/it/goldens/json/tree.json");

/// Reads the committed table of surfaces; its faults, when it has any.
fn table() -> Result<Table, Vec<Finding>> {
    surfaces::read("tools/xtask/surfaces.toml", SURFACES)
}

/// Returns the rows of the page's table whose header opens with `| <first>
/// |`: the cells of each row, without the header and the rule under it.
fn rows(first: &str) -> Vec<Vec<&'static str>> {
    PAGE.lines()
        .skip_while(|line| !line.starts_with(&format!("| {first} |")))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split(" | ").map(str::trim).collect())
        .collect()
}

/// Returns each text in backticks of `cell`, in order.
fn quoted(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
}

/// The page's table of surfaces and the committed table hold the same
/// surfaces, each with the same files and at the same tier.
///
/// Scenario: the name in backticks of the first column of each row of the
/// page's table of surfaces, the paths in backticks of its third column and
/// the tier of its fourth are set beside the rows of the committed table,
/// `tools/xtask/surfaces.toml`.
///
/// Expected behavior:
/// - the page lists a surface for each row of the table, and the table a
///   row for each surface of the page, in the same order, each with the
///   same files and the same tier. The test below holds the table's own
///   rows, so that two empty tables do not pass here.
#[test]
fn the_page_s_table_and_the_committed_table_hold_the_same_surfaces_files_and_tiers() {
    let page: Vec<(&str, Vec<&str>, &str)> = rows("Surface")
        .iter()
        .map(|cells| (quoted(cells[0])[0], quoted(cells[2]), cells[3]))
        .collect();

    let table = table().expect("the committed table reads");

    let committed: Vec<(&str, Vec<&str>, &str)> = table
        .rows
        .iter()
        .map(|row| {
            let tier = match row.tier {
                Tier::Stable => "stable",
                Tier::Preview => "preview",
            };
            let files = row.files.iter().map(|file| file.path.as_str()).collect();
            (row.name.as_str(), files, tier)
        })
        .collect();
    assert_eq!(page, committed);
}

/// The committed table holds the thirty-one surfaces of the tree, twelve
/// stable and nineteen in preview, each with its files.
///
/// Scenario: the committed table of surfaces is read.
///
/// Expected behavior:
/// - it holds thirty-one rows, in this order: the command `ordy describe`,
///   stated by the goldens of the JSON output; the line, and what
///   `describe` returns, each stated by its schema; the registry, stated by
///   its data and the data's schema; the record, stated by its schema; the
///   Python package, stated by the files that give its names, its graph,
///   its answers and its refusal; the plugin
///   of pytest that records a run, stated by its module and its two
///   start-up files, and the one that runs the tests that a decision owes,
///   stated by its module; grimp's graph of modules, stated by its module,
///   that of its exceptions and that of their reasons; what
///   `profile` returns, stated by its schema; the command `ordy profile`,
///   stated by the goldens of its JSON output; what `why` returns, and
///   what `reach` and `dependents` return, each stated by its schema; and
///   the commands `ordy why`, `ordy reach`, `ordy dependents` and
///   `ordy query`, each stated by the goldens of its JSON output; what `impact` returns,
///   stated by its schema, and the command `ordy impact`, stated by the
///   goldens of its JSON output; a decision's record, a recording of a
///   run at version 1, and one at version 0, each stated by its schema;
///   what `check` returns, stated by its schema; the
///   command `ordy check`, stated by the goldens of its JSON output; and
///   what `rules migrate` returns, stated by its schema, and the command
///   `ordy rules migrate`, stated by the goldens of its JSON output; and
///   what `rules freeze` returns, stated by its schema, and the command
///   `ordy rules freeze`, stated by the goldens of its JSON output; and
///   what `init` returns, stated by its schema, and the command
///   `ordy init`, stated by the goldens of its JSON output; and the file
///   `ordy.toml`, stated by its two schemas;
/// - the first five, what `profile` returns, what `why` returns, what
///   `reach` and `dependents` return, what `impact` returns, a decision's
///   record, a recording at version 1 and `ordy.toml` are stable, and the
///   other nineteen are in preview.
#[test]
fn the_committed_table_holds_the_thirty_one_surfaces_of_the_tree_each_with_its_tier_and_its_files()
{
    let rows: Vec<(String, Tier, Vec<String>)> = table()
        .expect("the committed table reads")
        .rows
        .into_iter()
        .map(|row| {
            let files = row.files.into_iter().map(|file| file.path).collect();
            (row.name, row.tier, files)
        })
        .collect();

    let row = |name: &str, tier: Tier, file: &str| (name.to_owned(), tier, vec![file.to_owned()]);
    let registry = (
        "registry.v1".to_owned(),
        Tier::Stable,
        vec![
            "crates/formats/registry.v1.json".to_owned(),
            "crates/formats/schemas/registry.v1.json".to_owned(),
        ],
    );
    assert_eq!(
        rows,
        [
            row(
                "ordy describe",
                Tier::Stable,
                "crates/faces/cli/tests/it/goldens/json/*.json"
            ),
            row(
                "output.v1",
                Tier::Stable,
                "crates/formats/schemas/output.v1.json"
            ),
            row(
                "description.v1",
                Tier::Stable,
                "crates/formats/schemas/description.v1.json"
            ),
            registry,
            row(
                "record.v1",
                Tier::Stable,
                "crates/formats/schemas/record.v1.json"
            ),
            (
                "import ordy".to_owned(),
                Tier::Preview,
                vec![
                    "python/src/ordy/__init__.py".to_owned(),
                    "python/src/ordy/graph.py".to_owned(),
                    "python/src/ordy/questions.py".to_owned(),
                    "python/src/ordy/refused.py".to_owned(),
                ],
            ),
            (
                "ordy.recorder".to_owned(),
                Tier::Preview,
                vec![
                    "python/src/ordy/recorder.py".to_owned(),
                    "python/src/ordy-recorder.pth".to_owned(),
                    "python/src/ordy-recorder.start".to_owned(),
                ],
            ),
            row(
                "ordy.selection",
                Tier::Preview,
                "python/src/ordy/selection.py"
            ),
            (
                "ordy.grimp".to_owned(),
                Tier::Preview,
                vec![
                    "python/src/ordy/grimp/__init__.py".to_owned(),
                    "python/src/ordy/grimp/_refusals.py".to_owned(),
                    "python/src/ordy/grimp/exceptions.py".to_owned(),
                ],
            ),
            row(
                "profile.v1",
                Tier::Stable,
                "crates/formats/schemas/profile.v1.json"
            ),
            row(
                "ordy profile",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/profile/json/*.json"
            ),
            row(
                "chain.v1",
                Tier::Stable,
                "crates/formats/schemas/chain.v1.json"
            ),
            row("set.v2", Tier::Stable, "crates/formats/schemas/set.v2.json"),
            row(
                "ordy why",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/questions/json/why-*.json"
            ),
            row(
                "ordy reach",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/questions/json/reach*.json"
            ),
            row(
                "ordy dependents",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/questions/json/dependents*.json"
            ),
            row(
                "ordy query",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/questions/json/query*.json"
            ),
            row(
                "impact.v1",
                Tier::Stable,
                "crates/formats/schemas/impact.v1.json"
            ),
            row(
                "ordy impact",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/impact/json/*.json"
            ),
            row(
                "decision.v1",
                Tier::Stable,
                "crates/formats/schemas/decision.v1.json"
            ),
            row(
                "recording.v1",
                Tier::Stable,
                "crates/formats/schemas/recording.v1.json"
            ),
            row(
                "recording.v0",
                Tier::Preview,
                "crates/formats/schemas/recording.v0.json"
            ),
            row(
                "compatible.v0",
                Tier::Preview,
                "crates/formats/schemas/compatible.v0.json"
            ),
            row(
                "ordy check",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/check/json/*.json"
            ),
            row(
                "migration.v0",
                Tier::Preview,
                "crates/formats/schemas/migration.v0.json"
            ),
            row(
                "ordy rules migrate",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/migrate/json/*.json"
            ),
            row(
                "frozen.v0",
                Tier::Preview,
                "crates/formats/schemas/frozen.v0.json"
            ),
            row(
                "ordy rules freeze",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/freeze/json/*.json"
            ),
            row(
                "draft.v0",
                Tier::Preview,
                "crates/formats/schemas/draft.v0.json"
            ),
            row(
                "ordy init",
                Tier::Preview,
                "crates/faces/cli/tests/it/goldens/init/json/*.json"
            ),
            (
                "ordy.toml".to_owned(),
                Tier::Stable,
                vec![
                    "crates/formats/schemas/configuration.v1.json".to_owned(),
                    "crates/formats/schemas/local-file.v1.json".to_owned(),
                ],
            ),
        ]
    );
}

/// Every command that the tree's committed description lists has a row of
/// the table, and every row of a command names a command of the tree.
///
/// Scenario: the paths of the leaves are read from the committed golden of
/// `ordy describe`, under `result.tree.leaves`, and each is spelled as a
/// command, `ordy` and the path. The rows of the committed table whose
/// names open with `ordy ` are set beside them.
///
/// Expected behavior:
/// - the golden lists one leaf at least, so that two empty lists do not
///   pass;
/// - the commands of the tree and the rows of commands are the same names,
///   each sorted.
#[test]
fn every_command_of_the_tree_s_committed_description_has_a_row_and_every_row_a_command() {
    let line: serde_json::Value = serde_json::from_str(TREE).expect("the golden is JSON");
    let mut commands: Vec<String> = line["result"]["tree"]["leaves"]
        .as_array()
        .expect("the golden lists the leaves of the tree")
        .iter()
        .map(|leaf| format!("ordy {}", leaf["path"].as_str().unwrap_or_default()))
        .collect();
    commands.sort_unstable();

    let table = table().expect("the committed table reads");

    let mut rows: Vec<&str> = table
        .names()
        .into_iter()
        .filter(|name| name.starts_with("ordy "))
        .collect();
    rows.sort_unstable();
    assert_ne!(commands, Vec::<String>::new());
    assert_eq!(rows, commands);
}

/// The page's table of keys names the four keys of a change's file, and its
/// row for `kind` the six kinds.
///
/// Scenario: the first column of the page's table of keys, and the texts in
/// backticks of the second column of its first row, are read.
///
/// Expected behavior:
/// - the page's keys are `kind`, `breaks`, `surfaces` and `text`, in that
///   order;
/// - the kinds that its row for `kind` lists are `added`, `changed`,
///   `deprecated`, `removed`, `fixed` and `security`, in that order.
#[test]
fn the_page_s_table_of_keys_names_the_four_keys_and_the_six_kinds() {
    let keys = rows("Key");

    let named: Vec<&str> = keys.iter().map(|cells| quoted(cells[0])[0]).collect();
    assert_eq!(named, ["kind", "breaks", "surfaces", "text"]);
    assert_eq!(
        quoted(keys[0][1]),
        [
            "added",
            "changed",
            "deprecated",
            "removed",
            "fixed",
            "security"
        ]
    );
}

/// The page's example of a change's file has the form that the page gives.
///
/// Scenario: the one block of TOML in the page is read as the change's file
/// that the page names beside it, `changes/describe-command.toml`, and its
/// surfaces are held to the committed table.
///
/// Expected behavior:
/// - the page names that file just above the block;
/// - the example has no fault of its form;
/// - it names `ordy describe`, which the committed table holds.
#[test]
fn the_page_s_example_of_a_change_s_file_has_the_form_that_the_page_gives() {
    let (before, rest) = PAGE
        .split_once("```toml\n")
        .expect("the page holds an example");
    let (example, _) = rest.split_once("```").expect("the example is closed");
    let table = table().expect("the committed table reads");

    let read = form::read("changes/describe-command.toml", example);

    assert!(before.ends_with("For example, `changes/describe-command.toml`:\n\n"));
    assert_eq!(read.faults, Vec::new());
    assert_eq!(read.said.surfaces, ["ordy describe"]);
    assert_eq!(
        form::held(
            "changes/describe-command.toml",
            &read,
            &table,
            Left::Unknown
        ),
        Vec::new()
    );
}

/// Returns what a release entry under `releases` gathered of the file
/// `name`, as the file said it; nothing when no entry gathered it.
fn gathered(releases: &Path, name: &str) -> Option<Said> {
    let mut versions: Vec<_> = fs::read_dir(releases)
        .map_or_default(|listed| listed.flatten().map(|file| file.path()).collect());
    versions.sort();
    versions.iter().find_map(|path| {
        let text = fs::read_to_string(path).ok()?;
        let file = path.file_name()?.to_string_lossy().into_owned();
        let read = entry::read(&file, &text).ok()?;
        read.changes
            .into_iter()
            .find(|change| change.name == name)
            .map(|change| Said {
                kind: Some(change.kind),
                breaks: Some(change.breaks),
                surfaces: change.surfaces,
                text: Some(change.text),
            })
    })
}

/// The page's example of a change's file says what the file that it names says: the waiting file while it waits, and what a release entry gathered of it once a release has.
///
/// Scenario: the one block of TOML in the page is read as a change's file, and `changes/describe-command.toml`, the file that the page names beside it, is read from the tree; were the file gone, the release entries under `releases/` would be read for the change of its name.
///
/// Expected behavior:
/// - the block is read with no fault;
/// - its four keys say what the named file says, or what a release entry gathered of it.
#[test]
fn the_page_s_example_of_a_change_s_file_says_what_the_file_that_it_names_says() {
    let (_, rest) = PAGE
        .split_once("```toml\n")
        .expect("the page holds an example");
    let (example, _) = rest.split_once("```").expect("the example is closed");
    let waiting = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../changes/describe-command.toml");
    let releases = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../releases");

    let shown = form::read("changes/describe-command.toml", example);
    let named = fs::read_to_string(&waiting).map_or_else(
        |_| gathered(&releases, "describe-command"),
        |text| Some(form::read("changes/describe-command.toml", &text).said),
    );

    assert_eq!(shown.faults, Vec::new());
    assert_eq!(Some(shown.said), named);
}
