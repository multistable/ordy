// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` once a release is published: a schema of the base is
//! held to the change only where the newest release publishes its format,
//! as that release's tag holds it; a format that it does not publish, a
//! next version beside the one it publishes or one that no release
//! published, is held to nothing, and the note names it; so is one that an
//! older release published and the newest does not. A format that the
//! newest release publishes is still refused on each kind of break. Where
//! the newest entry's tag does not stand in the clone at a commit that holds
//! it, as before its release is published, every schema of the base is
//! held, as where the tree holds no release entry; and before the first
//! release no release is asked for.

use xtask::changed::Base;
use xtask::finding::{Exit, Outcome};

use super::noted;
use super::released::holding;
use crate::fake::{Fake, exits};
use crate::r#gen::released::entry;

/// The base's folder of schemas at the commit that the change is measured
/// from: an output's, a configuration's, a next version beside the one
/// that the release publishes, and one that no release published, each
/// with the format that its `$id` states.
const BASE: [(&str, &str); 4] = [
    ("configuration.v1.json", "configuration.v1"),
    ("impact.v1.json", "impact.v1"),
    ("local-file.v1.json", "local-file.v1"),
    ("output.v1.json", "output.v1"),
];

/// Returns git's listing of the files `names` under the folder of schemas,
/// as `ls-tree -z` gives it; the paths, as they are asked for; and the
/// listing of them with `--name-only`.
fn listed(names: &[&str]) -> (String, String, String) {
    let paths: Vec<String> = names
        .iter()
        .map(|name| format!("crates/formats/schemas/{name}"))
        .collect();
    let mut long = String::new();
    let mut short = String::new();
    for path in &paths {
        long.push_str("100644 blob 1111111111111111111111111111111111111111\t");
        long.push_str(path);
        long.push('\0');
        short.push_str(path);
        short.push('\0');
    }
    (long, paths.join(" "), short)
}

/// The same machine, on which `at` holds each of `files` under the folder of
/// schemas, `(name, the format that its $id states)`, with the text that
/// states it.
pub(crate) fn folder_at(mut fake: Fake, at: &str, files: &[(&str, &str)]) -> Fake {
    let names: Vec<&str> = files.iter().map(|(name, _)| *name).collect();
    let (long, asked, short) = listed(&names);
    fake = fake
        .answering(
            &format!("git ls-tree -z {at} -- crates/formats/schemas/"),
            exits(0, &long),
        )
        .answering(
            &format!("git ls-tree -z --name-only {at} -- {asked}"),
            exits(0, &short),
        );
    for (name, format) in files {
        fake = fake.answering(
            &format!("git show {at}:./crates/formats/schemas/{name}"),
            exits(0, &format!("{{\"$id\":\"{format}\"}}\n")),
        );
    }
    fake
}

/// A machine in git whose change is `changed`, whose base, `main`, holds a
/// release entry, whose commit measured from holds [`BASE`], whose tree
/// holds the release entries of `versions`, and whose clone holds the tags
/// `tags`; the tag `v0.1.0-alpha.8` holds `published` under the folder of
/// schemas, `v0.1.0-alpha.7` an output's, a configuration's and a
/// recording's at version 0; each tag names a commit that holds its entry;
/// the generator answers `answer`.
fn released(
    changed: &str,
    versions: &[&str],
    tags: &str,
    published: &[(&str, &str)],
    answer: (i32, &str),
) -> Fake {
    let mut fake = holding(
        Fake::clean().in_git(changed, ""),
        "main",
        &["0.1.0-alpha.8.toml"],
    )
    .answering("git tag --list v*", exits(0, tags))
    .answering("--against", exits(answer.0, answer.1));
    fake = folder_at(fake, "0123456789ab", &BASE);
    fake = folder_at(fake, "v0.1.0-alpha.8", published);
    fake = folder_at(
        fake,
        "v0.1.0-alpha.7",
        &[
            ("configuration.v1.json", "configuration.v1"),
            ("output.v1.json", "output.v1"),
            ("recording.v0.json", "recording.v0"),
        ],
    );
    for version in versions {
        fake = fake
            .with_file(&format!("/r/releases/{version}.toml"), &entry(version))
            .answering(
                &format!("git ls-tree -z v{version} -- releases/{version}.toml"),
                exits(0, &format!("100644 blob 3333333333333333333333333333333333333333\treleases/{version}.toml\0")),
            );
    }
    fake
}

/// What the newest release, `v0.1.0-alpha.8`, publishes: an output's and a
/// configuration's format, and `impact` at version 0, the one before the
/// version that the base holds.
const ALPHA_8: [(&str, &str); 3] = [
    ("configuration.v1.json", "configuration.v1"),
    ("impact.v0.json", "impact.v0"),
    ("output.v1.json", "output.v1"),
];

/// The tags of the first two alphas, which a release published.
const TAGS: &str = "v0.1.0-alpha.7\nv0.1.0-alpha.8\n";

/// The copy of the base's folder that the stage writes and gives the generator.
const COPY: &str = "/r/target/xtask/schemas/base/crates/formats/schemas";

/// Returns what the stage wrote of each schema of [`BASE`] to its copy of the base's folder, by its name.
fn copied(fake: &Fake) -> Vec<(&'static str, Option<String>)> {
    BASE.iter()
        .map(|(name, _)| (*name, fake.written(&format!("{COPY}/{name}"))))
        .collect()
}

/// Returns the text of the schema that states `format`, as git gave it.
fn stating(format: &str) -> String {
    format!("{{\"$id\":\"{format}\"}}\n")
}

/// A format that the newest release does not publish, a next version or one never published, is held to nothing, and a change to it passes, a rename among them; the note names each.
///
/// Scenario: the change renames a property in the committed schema of `impact.v1` and alters `local-file.v1`; the tree holds the entries of `0.1.0-alpha.7` and `alpha.8`, and the clone their tags, so that `alpha.8` is the newest release; its tag publishes `impact.v0` and neither of the two; the generator answers with no break, as it does for a format that only the change publishes.
///
/// Expected behavior:
/// - the stage finds nothing;
/// - it reads the folder at the tag `v0.1.0-alpha.8`, and at no other tag;
/// - its copy of the base's folder holds the schemas of `configuration.v1` and `output.v1`, each with the base's text, and none of `impact.v1` or `local-file.v1`;
/// - it runs the generator once, against that copy;
/// - its note adds exactly the sentence below, which names the two formats held to nothing and the release that does not publish them.
#[test]
fn a_format_that_the_newest_release_does_not_publish_is_held_to_nothing_and_named() {
    let fake = released(
        "M\0crates/formats/schemas/impact.v1.json\0M\0crates/formats/schemas/local-file.v1.json\0",
        &["0.1.0-alpha.7", "0.1.0-alpha.8"],
        TAGS,
        &ALPHA_8,
        (0, "{\"reason\":\"build-finished\",\"success\":true}\n"),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(found, Outcome::default());
    assert!(fake.ran("git ls-tree -z v0.1.0-alpha.8 --"));
    assert!(!fake.ran("v0.1.0-alpha.7"));
    assert_eq!(
        copied(&fake),
        [
            ("configuration.v1.json", Some(stating("configuration.v1"))),
            ("impact.v1.json", None),
            ("local-file.v1.json", None),
            ("output.v1.json", Some(stating("output.v1"))),
        ]
    );
    assert_eq!(fake.lines(&format!("--against {COPY} ")).len(), 1);
    assert_eq!(
        note.as_deref(),
        Some(
            "It held `impact.v1`, `local-file.v1` to nothing, which `v0.1.0-alpha.8` does not publish: a format is held from the release that publishes it."
        )
    );
}

/// A format is the one that a schema states, wherever it stands, at the base and at the release's tag alike, and a schema that states none is held, since what is not known is held.
///
/// Scenario: the newest release's tag holds `old.json`, which states `output.v1`; the base's folder holds `line.v1.json`, which states `output.v1` too, `notes.json`, which is not JSON, and `impact.v1.json`; the change alters the schema of `impact.v1`.
///
/// Expected behavior:
/// - the copy of the base's folder holds `line.v1.json` and `notes.json`, each with the base's text, and not `impact.v1.json`;
/// - the note names `impact.v1` alone, held to nothing.
#[test]
fn a_format_is_the_one_that_a_schema_states_and_a_schema_that_states_none_is_held() {
    let fake = folder_at(
        released(
            "M\0crates/formats/schemas/impact.v1.json\0",
            &["0.1.0-alpha.8"],
            TAGS,
            &[("old.json", "output.v1")],
            (0, ""),
        ),
        "0123456789ab",
        &[
            ("impact.v1.json", "impact.v1"),
            ("line.v1.json", "output.v1"),
            ("notes.json", "notes"),
        ],
    )
    .answering(
        "git show 0123456789ab:./crates/formats/schemas/notes.json",
        exits(0, "not JSON\n"),
    );

    let (_, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    let written = |name: &str| fake.written(&format!("{COPY}/{name}"));
    assert_eq!(
        (
            written("line.v1.json"),
            written("notes.json"),
            written("impact.v1.json")
        ),
        (
            Some(stating("output.v1")),
            Some("not JSON\n".to_owned()),
            None
        )
    );
    assert_eq!(
        note.as_deref(),
        Some(
            "It held `impact.v1` to nothing, which `v0.1.0-alpha.8` does not publish: a format is held from the release that publishes it."
        )
    );
}

/// What the generator prints for a property removed from the schema of an output.
const REMOVED: &str = "break crates/formats/schemas/output.v1.json: the property `args` of `#/$defs/Refusal` is removed";

/// What the generator prints where a configuration no longer takes a key.
const NARROWED: &str = "refuse crates/formats/schemas/configuration.v1.json: `#/properties/units/items` no longer takes the key `open`";

/// What the generator prints where a property is removed from the tests of `impact.v1`.
const IMPACT_BROKEN: &str = "{\"reason\":\"build-finished\",\"success\":true}\nbreak crates/formats/schemas/impact.v1.json: the property `start` of `#/$defs/Test` is removed";

/// What the generator prints where a format that the committed schemas publish is no longer published.
const UNPUBLISHED: &str = "break crates/formats/schemas/output.v1.json: the format `output.v1`, which the committed schemas publish, is no longer published, and a reader of it loses it";

/// A format that the newest release publishes is still refused on each kind of break: a reader's, a file that a person writes, and a format no longer published.
///
/// Scenario: the newest release, `v0.1.0-alpha.8`, publishes `output.v1` and `configuration.v1`; in turn, the change alters the schema of the output and the generator answers that a property is removed; it alters the configuration's and the generator answers that a key is no longer taken; it removes the output's and the generator answers that the format is no longer published.
///
/// Expected behavior:
/// - for each, the copy of the base's folder holds the schemas of `output.v1` and `configuration.v1`, which the generator judges the change against;
/// - for each, the one finding is `OUT-003` at the file that the generator named, with its words, and the stage ends with findings.
#[test]
fn a_format_that_the_newest_release_publishes_is_still_refused_on_each_kind_of_break() {
    for (changed, said, line) in [
        (
            "M\0crates/formats/schemas/output.v1.json\0",
            REMOVED,
            "[OUT-003] crates/formats/schemas/output.v1.json:1: The sources now give a file that breaks a reader written against the committed one: the property `args` of `#/$defs/Refusal` is removed.",
        ),
        (
            "M\0crates/formats/schemas/configuration.v1.json\0",
            NARROWED,
            "[OUT-003] crates/formats/schemas/configuration.v1.json:1: An `ordy.toml` that meets the committed schema may now be refused: `#/properties/units/items` no longer takes the key `open`.",
        ),
        (
            "D\0crates/formats/schemas/output.v1.json\0",
            UNPUBLISHED,
            "[OUT-003] crates/formats/schemas/output.v1.json:1: The sources now give a file that breaks a reader written against the committed one: the format `output.v1`, which the committed schemas publish, is no longer published, and a reader of it loses it.",
        ),
    ] {
        let answer = format!("{{\"reason\":\"build-finished\",\"success\":true}}\n{said}\n");
        let fake = released(changed, &["0.1.0-alpha.8"], TAGS, &ALPHA_8, (1, &answer));

        let (found, _) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

        let heads: Vec<String> = found
            .findings
            .iter()
            .map(|finding| {
                let whole = finding.to_string();
                whole.split(" — fix: ").next().unwrap_or(&whole).to_owned()
            })
            .collect();
        assert_eq!(
            copied(&fake),
            [
                ("configuration.v1.json", Some(stating("configuration.v1"))),
                ("impact.v1.json", None),
                ("local-file.v1.json", None),
                ("output.v1.json", Some(stating("output.v1"))),
            ],
            "{changed}"
        );
        assert_eq!(heads, [line], "{changed}");
        assert_eq!(found.exit(), Exit::Findings, "{changed}");
    }
}

/// A format that an older release published and the newest does not publish is held to nothing: the newest release is the one held to.
///
/// Scenario: the tree holds the entries of `0.1.0-alpha.7` and `alpha.8`, each tagged; `alpha.7` published `recording.v0` beside an output's and a configuration's format, and `alpha.8` publishes only `output.v1`; the base's folder holds the four schemas of [`BASE`]; the change alters the configuration's schema.
///
/// Expected behavior:
/// - the copy of the base's folder holds the schema of `output.v1` alone;
/// - it reads no file at the tag of `alpha.7`;
/// - the note names the three formats of the base held to nothing, `configuration.v1` among them, which `alpha.7` published.
#[test]
fn a_format_that_the_newest_release_no_longer_publishes_is_held_to_nothing() {
    let fake = released(
        "M\0crates/formats/schemas/configuration.v1.json\0",
        &["0.1.0-alpha.7", "0.1.0-alpha.8"],
        TAGS,
        &[("output.v1.json", "output.v1")],
        (0, ""),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(found, Outcome::default());
    assert_eq!(
        copied(&fake),
        [
            ("configuration.v1.json", None),
            ("impact.v1.json", None),
            ("local-file.v1.json", None),
            ("output.v1.json", Some(stating("output.v1"))),
        ]
    );
    assert!(!fake.ran("v0.1.0-alpha.7:"));
    assert_eq!(
        note.as_deref(),
        Some(
            "It held `configuration.v1`, `impact.v1`, `local-file.v1` to nothing, which `v0.1.0-alpha.8` does not publish: a format is held from the release that publishes it."
        )
    );
}

/// Where no schema of the base states a format that the newest release publishes, no generator runs, and the note names each format held to nothing.
///
/// Scenario: the newest release, `v0.1.0-alpha.8`, publishes only `recording.v0`, which the base no longer holds; the change alters the schema of `impact.v1`.
///
/// Expected behavior:
/// - the stage finds nothing and starts no generator;
/// - its note names the four formats of the base, held to nothing.
#[test]
fn where_the_newest_release_publishes_no_format_of_the_base_no_generator_runs() {
    let fake = released(
        "M\0crates/formats/schemas/impact.v1.json\0",
        &["0.1.0-alpha.8"],
        TAGS,
        &[("recording.v0.json", "recording.v0")],
        (1, &format!("{REMOVED}\n")),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(found, Outcome::default());
    assert!(!fake.ran("--against"));
    assert_eq!(
        note.as_deref(),
        Some(
            "It held `configuration.v1`, `impact.v1`, `local-file.v1`, `output.v1` to nothing, which `v0.1.0-alpha.8` does not publish: a format is held from the release that publishes it."
        )
    );
}

/// Where the tree holds no release entry, which formats a release published is not known, and every schema of the base is held.
///
/// Scenario: the base, `main`, holds a release entry, and the tree holds none, as on a branch that parted before the first release; the change alters the schema of `impact.v1`, and the generator answers with a break of it.
///
/// Expected behavior:
/// - it asks git for no tag;
/// - the copy of the base's folder holds each of its four schemas;
/// - the one finding is the generator's break, and the note adds nothing.
#[test]
fn where_the_tree_holds_no_release_entry_every_schema_of_the_base_is_held() {
    let fake = released(
        "M\0crates/formats/schemas/impact.v1.json\0",
        &[],
        TAGS,
        &ALPHA_8,
        (
            1,
            "break crates/formats/schemas/impact.v1.json: the property `start` of `#/$defs/Test` is removed\n",
        ),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert!(!fake.ran("git tag"));
    assert!(copied(&fake).iter().all(|(_, text)| text.is_some()));
    assert_eq!((found.findings.len(), note), (1, None));
}

/// Where the newest entry's tag does not stand in the clone, as before its release is published, every schema of the base is held, and the note says why.
///
/// Scenario: in turn, the tree holds the entries of `0.1.0-alpha.7`, `alpha.8` and `alpha.9`, and the clone the tags of the first two, as between the landing of the third's entry and its tag; and the tree holds the entry of `alpha.8`, and the clone no tag. The change alters the schema of `impact.v1`, which `alpha.8` does not publish, and the generator answers with a break of it.
///
/// Expected behavior:
/// - for each, the copy of the base's folder holds each of its four schemas, and the generator runs once against it;
/// - the one finding is the generator's break, `OUT-003` at `impact.v1.json`;
/// - it reads nothing at the tag of `alpha.8`, and the note adds exactly the sentence below, which names the newest entry's tag and its path.
#[test]
fn where_the_newest_entry_s_tag_does_not_stand_every_schema_of_the_base_is_held() {
    for (versions, tags, newest) in [
        (
            &["0.1.0-alpha.7", "0.1.0-alpha.8", "0.1.0-alpha.9"][..],
            TAGS,
            "0.1.0-alpha.9",
        ),
        (&["0.1.0-alpha.8"][..], "", "0.1.0-alpha.8"),
    ] {
        let fake = released(
            "M\0crates/formats/schemas/impact.v1.json\0",
            versions,
            tags,
            &ALPHA_8,
            (1, &format!("{IMPACT_BROKEN}\n")),
        );

        let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

        let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
        assert!(
            copied(&fake).iter().all(|(_, text)| text.is_some()),
            "{newest}"
        );
        assert_eq!(
            fake.lines(&format!("--against {COPY} ")).len(),
            1,
            "{newest}"
        );
        assert_eq!(
            crate::fake::heads(&lines),
            ["[OUT-003] crates/formats/schemas/impact.v1.json:1"],
            "{newest}"
        );
        assert!(!fake.ran("v0.1.0-alpha.8:"), "{newest}");
        assert_eq!(
            note,
            Some(format!(
                "It held every schema of the base: no tag `v{newest}` in this clone names a commit that holds the newest release entry, `releases/{newest}.toml`, so what that release publishes is not known."
            )),
            "{newest}"
        );
    }
}

/// A tag that names a commit which does not hold its entry, as one moved by hand, leaves what its release publishes unknown, and every schema of the base is held.
///
/// Scenario: the tree holds the entry of `0.1.0-alpha.8`, the clone its tag, and git lists no `releases/0.1.0-alpha.8.toml` at the tag; the change alters the schema of `impact.v1`, and the generator answers with a break of it.
///
/// Expected behavior:
/// - the copy of the base's folder holds each of its four schemas, and the one finding is `OUT-003` at `impact.v1.json`;
/// - the note says that no tag `v0.1.0-alpha.8` names a commit that holds the entry.
#[test]
fn a_tag_whose_commit_does_not_hold_its_entry_holds_every_schema() {
    let fake = released(
        "M\0crates/formats/schemas/impact.v1.json\0",
        &["0.1.0-alpha.8"],
        TAGS,
        &ALPHA_8,
        (1, &format!("{IMPACT_BROKEN}\n")),
    )
    .answering(
        "git ls-tree -z v0.1.0-alpha.8 -- releases/0.1.0-alpha.8.toml",
        exits(0, ""),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert!(copied(&fake).iter().all(|(_, text)| text.is_some()));
    assert_eq!(
        crate::fake::heads(&lines),
        ["[OUT-003] crates/formats/schemas/impact.v1.json:1"]
    );
    assert_eq!(
        note.as_deref(),
        Some(
            "It held every schema of the base: no tag `v0.1.0-alpha.8` in this clone names a commit that holds the newest release entry, `releases/0.1.0-alpha.8.toml`, so what that release publishes is not known."
        )
    );
}

/// Before the first release no release is asked for: the base that holds nothing at `releases` compares no schema, whatever the tree holds.
///
/// Scenario: the base, `main`, holds nothing at `releases`; the tree holds the entry of `0.1.0-alpha.8` and the clone its tag; the change alters the schema of an output, and the generator would answer with a break.
///
/// Expected behavior:
/// - the stage finds nothing, and its note adds the sentence that it compared no schema, since the base holds nothing at `releases`;
/// - it asks git for no tag, and starts no generator.
#[test]
fn before_the_first_release_no_release_is_asked_for() {
    let fake = holding(
        released(
            "M\0crates/formats/schemas/output.v1.json\0",
            &["0.1.0-alpha.8"],
            TAGS,
            &ALPHA_8,
            (1, &format!("{REMOVED}\n")),
        ),
        "main",
        &[],
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(found, Outcome::default());
    assert_eq!(
        note.as_deref(),
        Some(
            "It compared no schema with the one before the change: the base `main` holds nothing at `releases`, and before the first release no reader of a format exists."
        )
    );
    assert!(!fake.ran("git tag") && !fake.ran("--against"));
}
