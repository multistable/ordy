// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` before and after the first release: a base that
//! holds nothing at `releases`, or only names that open with a dot, is
//! compared with nothing, and the stage's note says which; anything else
//! there is taken for a release; the base as named is asked, and not the
//! commit that the change is measured from; the folder's own files are
//! judged either way; and a base that git cannot list.

use xtask::changed::Base;
use xtask::finding::Outcome;

use super::noted;
use crate::fake::{Answer, Fake, exits};

/// What the generator prints for the refusal's `args` removed, as a real run printed it.
const BREAK: &str = "{\"reason\":\"build-finished\",\"success\":true}\nbreak crates/formats/schemas/output.v1.json: the property `args` of `#/$defs/Refusal` is removed\n";

/// The one finding that the generator's break is.
const REFUSED: &str = "[OUT-003] crates/formats/schemas/output.v1.json:1: The sources now give a file that breaks a reader written against the committed one: the property `args` of `#/$defs/Refusal` is removed. — fix: Undo the change under `crates/formats/src/` that an older reader cannot read, one of the kinds that 3.3 of `docs/spec/output.md` lists, then run `cargo xtask gen`.";

/// The same machine, on which the commit that git knows as `at` holds each of `names` as a file directly under `releases/`, and nothing at `releases` when there is none: git's three listings of it there, as it gives them for such a folder: the name and every name under it, the same without the folder's own name, and the one name alone.
pub(crate) fn holding(fake: Fake, at: &str, names: &[&str]) -> Fake {
    let under: Vec<String> = names
        .iter()
        .map(|name| format!("releases/{name}\0"))
        .collect();
    let folder = if names.is_empty() { "" } else { "releases\0" };
    fake.answering(
        &format!("git ls-tree -z -r -t --name-only {at} -- releases"),
        exits(0, &format!("{folder}{}", under.concat())),
    )
    .answering(
        &format!("git ls-tree -z -r --name-only {at} -- releases"),
        exits(0, &under.concat()),
    )
    .answering(
        &format!("git ls-tree -z --name-only {at} -- releases"),
        exits(0, folder),
    )
}

/// A machine in git whose change alters the committed schema of an output and its source, whose base, `main`, holds a release entry, whose commit measured from holds the folder's two files, and whose generator answers with the break of the refusal's `args` removed.
fn broken() -> Fake {
    super::with_the_base_s_folder(Fake::clean().in_git(
        "M\0crates/formats/schemas/output.v1.json\0M\0crates/formats/src/output/schema.rs\0",
        "",
    ))
    .answering("--against", exits(1, BREAK))
}

/// Returns the lines of what the stage found.
fn lines(found: &Outcome) -> Vec<String> {
    found.findings.iter().map(ToString::to_string).collect()
}

/// The case of the refusal's `args` removed from the source and from the committed schema alike, against a base that holds nothing at `releases`.
const BEFORE: &str = include_str!("../../cases/gen/unreleased.txt");

/// Before the first release, a break written into the source and into the committed schema alike is no finding, and the stage's note says why.
///
/// Scenario: a real `verify` judged, against the base `HEAD`, which holds nothing at `releases`, a change that drops the refusal's `args` from the source of the schemas and, by hand, from the committed schema of an output, which `gen --check` passed; the stage runs on a machine that answers git as it answered it.
///
/// Expected behavior:
/// - the stage finds nothing, and the real `verify` printed no `OUT-003`;
/// - its note adds exactly the sentence below: that it compared no schema, that the base `HEAD` holds nothing at `releases`, and that before the first release no reader of a format exists;
/// - the real run's one note of the stage ends with that sentence;
/// - the one tree that the stage listed is `releases` at the base, it showed no file, and it started no generator.
#[test]
fn before_the_first_release_a_break_in_the_source_and_the_committed_schema_is_no_finding() {
    let case = super::recorded(BEFORE);

    let (found, note) =
        noted(&case.fake, &Base::Given("HEAD".to_owned())).expect("the fake answers cargo and git");

    let said = "It compared no schema with the one before the change: the base `HEAD` holds nothing at `releases`, and before the first release no reader of a format exists.";
    assert_eq!(
        (found, super::refused(&case.printed)),
        (Outcome::default(), Vec::new())
    );
    assert_eq!(note.as_deref(), Some(said));
    assert!(
        matches!(case.noted.as_slice(), [line] if line.ends_with(&format!(" {said}"))),
        "{:?}",
        case.noted
    );
    assert_eq!(
        case.fake.lines("git ls-tree"),
        ["git ls-tree -z -r -t --name-only HEAD -- releases"]
    );
    assert!(!case.fake.ran("git show") && !case.fake.ran("--against"));
}

/// What the stage's note adds where the base, `main`, holds nothing at `releases`.
const UNRELEASED: &str = "It compared no schema with the one before the change: the base `main` holds nothing at `releases`, and before the first release no reader of a format exists.";

/// Before the first release, two files of the folder that state one format are still the stage's own finding, and no schema is compared.
///
/// Scenario: the base holds nothing at `releases`; the change alters the folder, which holds `output.v1.json` and `zz.v1.json`, each stating `output.v1` as its `$id`, and the generator would answer with a break.
///
/// Expected behavior:
/// - the one finding is exactly the line below, `[schemas]` at `zz.v1.json`, and no `OUT-003`;
/// - the stage's note adds exactly the sentence that it compared no schema, since the base `main` holds nothing at `releases`;
/// - it reads no file of the commit measured from, and starts no generator.
#[test]
fn before_the_first_release_two_files_that_state_one_format_are_the_stage_s_own_finding() {
    let fake = holding(broken(), "main", &[])
        .with_file(
            "/r/crates/formats/schemas/output.v1.json",
            "{\"$id\":\"output.v1\"}",
        )
        .with_file(
            "/r/crates/formats/schemas/zz.v1.json",
            "{\"$id\":\"output.v1\"}",
        );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(
        lines(&found),
        [
            "[schemas] crates/formats/schemas/zz.v1.json:1: The file states the format `output.v1`, which `crates/formats/schemas/output.v1.json` states too, and a format has one schema. — fix: Give the file the `$id` of the format that it states, or remove one of the two."
        ]
    );
    assert_eq!(note.as_deref(), Some(UNRELEASED));
    assert!(!fake.ran("git show") && !fake.ran("--against"));
}

/// The case of nine bases that hold something at `releases` and no release entry that reads, as the real git listed each.
const BASES: &str = include_str!("../../cases/gen/bases.txt");

/// The case of two bases that hold at `releases` only names that open with a dot, as the real git listed each.
const DOT_ALONE: &str = include_str!("../../cases/gen/dot-alone.txt");

/// The case of three bases that hold at `releases` a dot file beside another name, as the real git listed each.
const DOT_BESIDE: &str = include_str!("../../cases/gen/dot-beside.txt");

/// Returns each base of `case`, by its name: the machine of [`broken`], answering git's three listings of `releases` at `main` as the real git answered them for that base.
fn bases(case: &'static str) -> Vec<(&'static str, Fake)> {
    case.split("\n=== ")
        .skip(1)
        .map(|section| {
            let (name, listings) = section.split_once('\n').unwrap_or((section, ""));
            let fake = listings
                .split("--- ")
                .skip(1)
                .fold(broken(), |fake, listing| {
                    let (title, printed) = listing.split_once('\n').unwrap_or((listing, ""));
                    let (command, code) = title.rsplit_once(": exit ").unwrap_or((title, ""));
                    let printed = printed.trim_end_matches('\n').replace("\\0", "\0");
                    fake.answering(command, exits(code.parse().unwrap_or(i32::MIN), &printed))
                });
            (name, fake)
        })
        .collect()
}

/// Whatever stands at the base's `releases`, but names that open with a dot alone, is taken for a release, and nothing there is read.
///
/// Scenario: the change alters the committed schema of an output, and the generator answers with the break of the refusal's `args` removed; the members are the nine bases of the case, each answering as the real git listed it: a note alone, an empty entry, a malformed entry, an entry under another version's name, an entry under another ending, an entry one folder down, a link, a file named `releases`, and an entry named for a pre-release.
///
/// Expected behavior:
/// - the case holds those nine bases, by their names in that order;
/// - for each, the one finding is exactly the line of `OUT-003` at the committed schema, with the generator's sentence and its mend;
/// - for each, the stage's note adds nothing;
/// - for each, it runs the generator once, and shows no file of `releases`.
#[test]
fn whatever_stands_at_the_base_s_releases_but_names_that_open_with_a_dot_is_taken_for_a_release() {
    let bases = bases(BASES);
    let names: Vec<&str> = bases.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        [
            "a note alone",
            "an empty entry",
            "a malformed entry",
            "an entry under another version's name",
            "an entry under another ending",
            "an entry one folder down",
            "a link",
            "a file named releases",
            "an entry named for a pre-release",
        ]
    );

    for (name, fake) in &bases {
        let (found, note) = noted(fake, &Base::Default).expect("the fake answers cargo and git");

        assert_eq!(lines(&found), [REFUSED], "{name}");
        assert_eq!(note, None, "{name}");
        assert_eq!(fake.lines("--against").len(), 1, "{name}");
        assert!(!fake.ran(":./releases"), "{name}");
    }
}

/// What the stage's note adds where the base, `main`, holds at `releases` only names that open with a dot.
const NO_ENTRY: &str = "It compared no schema with the one before the change: the base `main` holds at `releases` only names that open with `.`, none of them a release entry, and before the first release no reader of a format exists.";

/// A base that holds at `releases` only names that open with a dot is before its first release, and the stage's note says so.
///
/// Scenario: the change alters the committed schema of an output, and the generator would answer with a break; the members are the two bases of the case, each answering as the real git listed it: a dot file alone, `.gitkeep`, and a dot folder alone, `.drafts`, which holds an entry.
///
/// Expected behavior:
/// - the case holds those two bases, by their names in that order;
/// - for each, the stage finds nothing;
/// - for each, its note adds exactly the sentence below: that it compared no schema, since the base `main` holds at `releases` only names that open with `.`, none of them a release entry;
/// - for each, it starts no generator, and shows no file.
#[test]
fn a_base_that_holds_at_releases_only_names_that_open_with_a_dot_is_before_its_first_release() {
    let bases = bases(DOT_ALONE);
    let names: Vec<&str> = bases.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["a dot file alone", "a dot folder alone"]);

    for (name, fake) in &bases {
        let (found, note) = noted(fake, &Base::Default).expect("the fake answers cargo and git");

        assert_eq!(found, Outcome::default(), "{name}");
        assert_eq!(note.as_deref(), Some(NO_ENTRY), "{name}");
        assert!(!fake.ran("--against") && !fake.ran("git show"), "{name}");
    }
}

/// A name that opens with a dot beside another at the base's `releases` is a release.
///
/// Scenario: the change alters the committed schema of an output, and the generator answers with the break of the refusal's `args` removed; the members are the three bases of the case, each answering as the real git listed it: a dot file, `.gitkeep`, beside a note, beside a folder, and beside an entry.
///
/// Expected behavior:
/// - the case holds those three bases, by their names in that order;
/// - for each, the one finding is exactly the line of `OUT-003` at the committed schema;
/// - for each, the stage's note adds nothing;
/// - for each, it runs the generator once.
#[test]
fn a_name_that_opens_with_a_dot_beside_another_at_the_base_s_releases_is_a_release() {
    let bases = bases(DOT_BESIDE);
    let names: Vec<&str> = bases.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        [
            "a dot file beside a note",
            "a dot file beside a folder",
            "a dot file beside an entry",
        ]
    );

    for (name, fake) in &bases {
        let (found, note) = noted(fake, &Base::Default).expect("the fake answers cargo and git");

        assert_eq!(lines(&found), [REFUSED], "{name}");
        assert_eq!(note, None, "{name}");
        assert_eq!(fake.lines("--against").len(), 1, "{name}");
    }
}

/// A branch that parted before the first release is judged once its base holds a release.
///
/// Scenario: the base, `main`, holds a release entry at its tip, and the commit that the change is measured from, `0123456789ab`, holds nothing at `releases`: git answers each of the two as it holds; the change alters the committed schema of an output, and the generator answers with the break of the refusal's `args` removed.
///
/// Expected behavior:
/// - the one finding is exactly the line of `OUT-003` at the committed schema;
/// - the stage's note adds nothing;
/// - it listed `releases` at `main`, and not at the commit measured from.
#[test]
fn a_branch_that_parted_before_the_first_release_is_judged_once_its_base_holds_a_release() {
    let fake = holding(broken(), "0123456789ab", &[]);

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(lines(&found), [REFUSED]);
    assert_eq!(note, None);
    assert_eq!(
        fake.lines("-- releases"),
        ["git ls-tree -z -r -t --name-only main -- releases"]
    );
}

/// Where the base holds nothing at `releases`, no schema is compared, whatever the commit that the change is measured from holds there.
///
/// Scenario: the base, `main`, holds nothing at `releases` at its tip, and the commit that the change is measured from, `0123456789ab`, holds a release entry there: git answers each of the two as it holds; the change alters the committed schema of an output, and the generator would answer with a break.
///
/// Expected behavior:
/// - the stage finds nothing;
/// - its note adds exactly the sentence that it compared no schema, since the base `main` holds nothing at `releases`;
/// - it listed `releases` at `main`, and not at the commit measured from, and started no generator.
#[test]
fn the_base_is_asked_and_not_the_commit_measured_from_where_the_base_holds_nothing() {
    let fake = holding(
        holding(broken(), "main", &[]),
        "0123456789ab",
        &["0.1.0.toml"],
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    assert_eq!(found, Outcome::default());
    assert_eq!(note.as_deref(), Some(UNRELEASED));
    assert_eq!(
        fake.lines("-- releases"),
        ["git ls-tree -z -r -t --name-only main -- releases"]
    );
    assert!(!fake.ran("--against"));
}

/// A base that git cannot list is a failed tool, and never a base without a release.
///
/// Scenario: the change alters the committed schema of an output, and the generator would answer with a break; git exits 128 for the listing of `releases` at the base, as where the base names a commit that the history does not hold.
///
/// Expected behavior:
/// - the one failed tool is exactly the line below: git's, with what was being read, git's own words and the fix;
/// - the stage finds nothing, and its note adds nothing, so it does not say that the base holds nothing at `releases`;
/// - it starts no generator.
#[test]
fn a_base_that_git_cannot_list_is_a_failed_tool_and_no_base_without_a_release() {
    let fake = broken().answering(
        "git ls-tree -z -r -t --name-only main -- releases",
        Answer::Exits(
            128,
            String::new(),
            "fatal: Not a valid object name main\n".to_owned(),
        ),
    );

    let (found, note) = noted(&fake, &Base::Default).expect("the fake answers cargo and git");

    let failures: Vec<String> = found.failures.iter().map(ToString::to_string).collect();
    assert_eq!(
        failures,
        [
            "tool `git` failed: `git ls-tree` failed while what the base holds at `releases` was read. It printed: fatal: Not a valid object name main. — fix: Run `git ls-tree` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`."
        ]
    );
    assert_eq!((found.findings.len(), note), (0, None));
    assert!(!fake.ran("--against"));
}
