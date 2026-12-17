// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a folder puts a crate, what its name is due, and what `members` of
//! the root manifest names.

use super::{Place, folder, locate, matches, members};
use crate::map::read::read;
use crate::map::workspace::Member;

/// A member named `name` in `folder`, with no dependency.
fn member(name: &str, folder: &str) -> Member {
    Member {
        name: name.to_owned(),
        word: crate::map::workspace::word(name).to_owned(),
        folder: folder.to_owned(),
        manifest: format!("{folder}/Cargo.toml"),
        dependencies: Vec::new(),
        examples_and_benches: Vec::new(),
    }
}

/// A folder of the map's form gives a crate its place, and any other folder gives it none.
///
/// Scenario: by the tree's own map, a crate named for its folder is placed in turn in a row's folder, in the row that is one crate, in a layer of each context, in a listed tool's folder; and then in the row's own folder where the row holds crates, under the row that is one crate, in a context with no layer, in a layer of no context, in a context's folder of no layer, one folder too deep in a row, in the contexts' row itself, in an unlisted tool's folder, under a tool, and outside both `crates/` and `tools/`.
///
/// Expected behavior:
/// - the first five each get the place their folder states, and no finding;
/// - each of the others gets no place, and one `MAP-002` finding on the first line of its manifest.
#[test]
fn a_folder_of_the_map_s_form_gives_a_place_and_any_other_gives_none() {
    let table = read(include_str!("../../../../../crates/map.toml")).expect("the tree's map reads");
    let layer = |context: &str, layer: &str| Place::Layer {
        context: context.to_owned(),
        layer: layer.to_owned(),
    };
    let placed = [
        (
            "ordy-cli",
            "crates/faces/cli",
            Place::Row("faces".to_owned()),
        ),
        (
            "ordy-formats",
            "crates/formats",
            Place::Row("formats".to_owned()),
        ),
        (
            "ordy-graph",
            "crates/contexts/engine/domain/graph",
            layer("engine", "domain"),
        ),
        (
            "ordy-transcripts",
            "crates/contexts/session/infrastructure/transcripts",
            layer("session", "infrastructure"),
        ),
        ("replay", "tools/replay", Place::Tool("replay".to_owned())),
    ];
    for (name, folder, place) in placed {
        assert_eq!(
            locate(&table, &member(name, folder)),
            (Some(place), None),
            "{folder}"
        );
    }

    let nowhere = [
        ("ordy-utils", "crates/utils"),
        ("ordy-output", "crates/formats/output"),
        ("ordy-store", "crates/contexts/engine/store"),
        ("ordy-ledger", "crates/contexts/billing/domain/ledger"),
        ("ordy-http", "crates/contexts/engine/api/http"),
        ("ordy-deep", "crates/hosts/programs/deep"),
        ("ordy-deeper", "crates/hosts/a/b/deeper"),
        ("ordy-contexts", "crates/contexts"),
        ("ordy-engine", "crates/contexts/engine"),
        ("helper", "tools/helper"),
        ("inner", "tools/replay/inner"),
        ("ordy-stray", "stray"),
    ];
    for (name, folder) in nowhere {
        let (place, finding) = locate(&table, &member(name, folder));
        assert_eq!(place, None, "{folder}");
        assert_eq!(
            finding.map(|finding| (finding.lint, finding.path, finding.line)),
            Some(("MAP-002".to_owned(), format!("{folder}/Cargo.toml"), 1)),
            "{folder}"
        );
    }
}

/// A crate keeps its place when its name is not its folder's, and the finding says the name it is due.
///
/// Scenario: by the tree's own map, `ordy-path` sits in `crates/utils/paths`, the program's crate in `crates/hosts/ordy` is named `ordy-ordy`, and a tool in `tools/replay` is named `ordy-replays`; then each is given the name its folder states.
///
/// Expected behavior:
/// - each misnamed crate keeps its place and earns one `MAP-002` finding, whose fix names `ordy-paths`, `ordy` alone for the program, and `replay` for the tool;
/// - under the due name, none earns a finding.
#[test]
fn a_crate_is_named_for_its_folder_the_program_and_a_tool_by_the_folder_s_name_alone() {
    let table = read(include_str!("../../../../../crates/map.toml")).expect("the tree's map reads");
    let cases = [
        ("ordy-path", "crates/utils/paths", "ordy-paths"),
        ("ordy-ordy", "crates/hosts/ordy", "ordy"),
        ("ordy-replays", "tools/replay", "replay"),
    ];
    for (wrong, folder, due) in cases {
        let (place, finding) = locate(&table, &member(wrong, folder));
        assert!(place.is_some(), "{folder}");
        let finding = finding.expect("a misnamed crate is a finding");
        assert_eq!(finding.lint, "MAP-002");
        assert!(
            finding
                .fix
                .starts_with(&format!("Set `name` to `{due}` in this manifest,")),
            "{}",
            finding.fix
        );

        assert_eq!(locate(&table, &member(due, folder)).1, None, "{folder}");
    }
}

/// A tool named `ordy-` and its folder's name keeps its place, with no finding.
///
/// Scenario: by the tree's own map, the tool in `tools/model` is named `ordy-model`, and the tool in `tools/replay` `ordy-replay`.
///
/// Expected behavior:
/// - each gets the place of its tool, `model` and `replay`, and no finding.
#[test]
fn a_tool_named_ordy_and_its_folder_s_name_keeps_its_place_with_no_finding() {
    let table = read(include_str!("../../../../../crates/map.toml")).expect("the tree's map reads");

    assert_eq!(
        locate(&table, &member("ordy-model", "tools/model")),
        (Some(Place::Tool("model".to_owned())), None)
    );
    assert_eq!(
        locate(&table, &member("ordy-replay", "tools/replay")),
        (Some(Place::Tool("replay".to_owned())), None)
    );
}

/// A place is shown as a reader names it.
///
/// Scenario: a layer of a context, a row and a tool are each shown.
///
/// Expected behavior:
/// - the layer names itself and then its context, the row and the tool their own name, each in backticks.
#[test]
fn a_place_is_shown_as_a_reader_names_it() {
    let layer = Place::Layer {
        context: "engine".to_owned(),
        layer: "domain".to_owned(),
    };

    assert_eq!(layer.shown(), "layer `domain` of context `engine`");
    assert_eq!(Place::Row("faces".to_owned()).shown(), "row `faces`");
    assert_eq!(Place::Tool("xtask".to_owned()).shown(), "tool `xtask`");
}

/// A pattern of `members` holds the folders that it matches part by part, and no deeper ones.
///
/// Scenario: `members` holds the pattern `crates/*/cli` on line 3 and `crates/utils/*` on line 4, while the disk holds a crate in `crates/faces/cli`, one in `crates/utils/paths`, one two folders deep in `crates/utils/deep/inner`, and one in `crates/faces/python`.
///
/// Expected behavior:
/// - each pattern is its own finding, on its line;
/// - `crates/faces/cli` and `crates/utils/paths`, which a pattern holds, are not said to be unnamed;
/// - `crates/utils/deep/inner`, deeper than its pattern, and `crates/faces/python`, which no entry matches, are each a finding on their own manifest.
#[test]
fn a_pattern_holds_what_it_matches_part_by_part_and_nothing_deeper() {
    let entries = [
        ("crates/*/cli".to_owned(), 3),
        ("crates/utils/*".to_owned(), 4),
    ];
    let disk = [
        "crates/faces/cli".to_owned(),
        "crates/faces/python".to_owned(),
        "crates/utils/deep/inner".to_owned(),
        "crates/utils/paths".to_owned(),
    ];

    let found: Vec<(String, u32)> = members(&entries, &disk)
        .into_iter()
        .map(|finding| (finding.path, finding.line))
        .collect();

    assert_eq!(
        found,
        [
            ("Cargo.toml".to_owned(), 3),
            ("Cargo.toml".to_owned(), 4),
            ("crates/faces/python/Cargo.toml".to_owned(), 1),
            ("crates/utils/deep/inner/Cargo.toml".to_owned(), 1),
        ]
    );
}

/// One part of a pattern matches one part of a path.
///
/// Scenario: the parts `*`, `ut*`, `*ls`, `u?ils`, `utils` and `[a-z]*` are each held against `utils`, and `ut*`, `u?ils` and `*` against other parts.
///
/// Expected behavior:
/// - each of the six matches `utils`;
/// - `ut*` does not match `faces`, `u?ils` does not match `uils`, and `*` matches the empty part.
#[test]
fn one_part_of_a_pattern_matches_one_part_of_a_path() {
    for pattern in ["*", "ut*", "*ls", "u?ils", "utils", "[a-z]*"] {
        assert!(matches(pattern.as_bytes(), b"utils"), "{pattern}");
    }
    assert!(!matches(b"ut*", b"faces"));
    assert!(!matches(b"u?ils", b"uils"));
    assert!(!matches(b"utils", b"util"));
    assert!(matches(b"*", b""));
}

/// An entry of `members` is read as a folder from the root.
///
/// Scenario: an entry is written with a leading `./` and a trailing `/`.
///
/// Expected behavior:
/// - the folder is the entry without either.
#[test]
fn an_entry_of_members_is_a_folder_from_the_root() {
    assert_eq!(folder("./crates/formats/"), "crates/formats");
}

/// A pattern, a repeat and a crate left out are each one finding.
///
/// Scenario: `members` names `crates/formats` on line 3, the pattern `crates/utils/*` on line 4 and `./crates/formats` again on line 5, while the disk holds a crate in `crates/faces/cli`, one in `crates/formats` and one in `crates/utils/paths`.
///
/// Expected behavior:
/// - the pattern is a finding on line 4 of the root manifest, and the repeat on line 5;
/// - `crates/faces/cli`, which no entry names, is a finding on its own manifest;
/// - `crates/utils/paths`, which the pattern holds, adds none.
#[test]
fn a_pattern_a_repeat_and_a_crate_left_out_are_each_one_finding() {
    let entries = [
        ("crates/formats".to_owned(), 3),
        ("crates/utils/*".to_owned(), 4),
        ("./crates/formats".to_owned(), 5),
    ];
    let disk = [
        "crates/faces/cli".to_owned(),
        "crates/formats".to_owned(),
        "crates/utils/paths".to_owned(),
    ];

    let found: Vec<(String, u32)> = members(&entries, &disk)
        .into_iter()
        .map(|finding| (finding.path, finding.line))
        .collect();

    assert_eq!(
        found,
        [
            ("Cargo.toml".to_owned(), 4),
            ("Cargo.toml".to_owned(), 5),
            ("crates/faces/cli/Cargo.toml".to_owned(), 1),
        ]
    );
}
