// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `GUIDE-004` holds of a skill's and a command file's name: none that
//! a harness keeps for itself.

use super::{KEPT, SYNCED, below, command, findings, reserved, reserved_folder, watched};
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// What every fix says of the names that the harness keeps.
const NAMES: &str = "The harness keeps `anthropic-skills`, `ship`, `ship-local` and `steward`, every name that opens with `anthropic-skills:`, and `synced` for a skill's folder, in any case of letters.";

/// The lines that the lint prints for a tree that holds each file of
/// `files` with its text and each path of `others`, on a machine where the
/// paths of `links` are symbolic links.
fn printed(
    files: &[(&'static str, &'static str)],
    links: &[&'static str],
    others: &[&str],
) -> Vec<String> {
    let tree = Tree {
        entries: files
            .iter()
            .map(|(path, _)| (*path).to_owned())
            .chain(others.iter().map(|path| (*path).to_owned()))
            .collect(),
        ..Tree::default()
    };
    let stub = Stub {
        files: files.to_vec(),
        links: links.to_vec(),
        ..Stub::default()
    };
    findings(&tree, &context(), &stub)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The finding of the skill at `index` whose folder is named `name`.
fn folder(index: &str, name: &str) -> String {
    format!(
        "[GUIDE-004] {index}:1: The skill's folder is named `{name}`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one. — fix: Rename the folder, and the `name` of its front matter with it. {NAMES}"
    )
}

/// The finding of the command file at `path`, which gives the command `name`.
fn file(path: &str, name: &str) -> String {
    format!(
        "[GUIDE-004] {path}:1: The command file gives the command `{name}`, a name that the harness keeps for itself, so the harness loads no command of that name. — fix: Rename the file, or the folder that it lies in. {NAMES}"
    )
}

/// Each name that the harness keeps is reserved in any case of letters, and `synced` for a skill's folder alone.
///
/// Scenario: the four names that are kept for a skill and for a command, written out, each in small letters, in capitals and with one capital; the namespace's opening alone, a name in it, and that name in capitals; and `synced` in the same three spellings.
///
/// Expected behavior:
/// - the list holds the four names written here, in their order, and the folder's name is `synced`;
/// - each of the four is reserved as a name and as a folder's, in each of its three spellings;
/// - the opening `anthropic-skills:` is reserved alone, with a name after it, and in capitals;
/// - `synced` is reserved as a folder's name in each spelling, and as a skill's or a command's name in none.
#[test]
fn each_kept_name_is_reserved_in_any_case_and_synced_for_a_folder_alone() {
    assert_eq!(KEPT, ["anthropic-skills", "ship", "ship-local", "steward"]);
    assert_eq!(SYNCED, "synced");
    for name in [
        "anthropic-skills",
        "ANTHROPIC-SKILLS",
        "Anthropic-skills",
        "ship",
        "SHIP",
        "Ship",
        "ship-local",
        "SHIP-LOCAL",
        "Ship-local",
        "steward",
        "STEWARD",
        "Steward",
    ] {
        assert!(reserved(name), "{name}");
        assert!(reserved_folder(name), "{name}");
    }
    for name in [
        "anthropic-skills:",
        "anthropic-skills:pdf",
        "ANTHROPIC-SKILLS:PDF",
    ] {
        assert!(reserved(name), "{name}");
    }
    for name in ["synced", "SYNCED", "Synced"] {
        assert!(reserved_folder(name), "{name}");
        assert!(!reserved(name), "{name}");
    }
}

/// A name that only opens or ends with a kept one, or holds it after a folder's name, is not reserved.
///
/// Scenario: names that open with a kept name and go on, one a letter short of a kept name, a kept name after a `:` and before one, the namespace's opening without its `:` and with another mark in its place, the name of a server that the harness brings, and no name at all.
///
/// Expected behavior:
/// - none is reserved, as a name or as a folder's.
#[test]
fn a_name_that_only_opens_or_ends_with_a_kept_one_is_not_reserved() {
    for name in [
        "shipping",
        "ship-it",
        "ship-locally",
        "stewards",
        "synced-notes",
        "shi",
        "team:ship",
        "ship:review",
        "anthropic-skills-notes",
        "anthropic-skills.pdf",
        "anthropic-skill",
        "team:anthropic-skills:pdf",
        "computer-use",
        "",
    ] {
        assert!(!reserved(name), "{name}");
        assert!(!reserved_folder(name), "{name}");
    }
}

/// A folder is found in a path at the top or in any folder below it, at the boundary of a name.
///
/// Scenario: the harness's folder of skills is looked for in a path under it at the top, in one under it two folders down, in the folder's own path, in a path whose folder only ends with its name, and in one whose folder only opens with it.
///
/// Expected behavior:
/// - at the top it is found at `.claude/skills`, with what follows it;
/// - two folders down it is found at its place there, with what follows it;
/// - the three others give nothing.
#[test]
fn a_folder_is_found_at_the_top_or_in_any_folder_below_at_a_name_s_boundary() {
    assert_eq!(
        below(".claude/skills/x/SKILL.md", ".claude/skills"),
        Some((".claude/skills", "x/SKILL.md"))
    );
    assert_eq!(
        below(
            "tools/ordy-model/.claude/skills/x/SKILL.md",
            ".claude/skills"
        ),
        Some(("tools/ordy-model/.claude/skills", "x/SKILL.md"))
    );
    for path in [
        ".claude/skills",
        "tools/x.claude/skills/y/SKILL.md",
        ".claude/skills-old/y/SKILL.md",
    ] {
        assert_eq!(below(path, ".claude/skills"), None, "{path}");
    }
}

/// A command file is named by its path below the folder of command files that holds it, with a `:` for each folder.
///
/// Scenario: a Markdown file directly in `.claude/commands/`, one a folder below, one two folders below, and one in the `.claude/commands/` of a folder below the top; then a file there that is no Markdown, the folder itself, a file whose name is `.md` alone, a Markdown file of a folder whose name only opens like it, and a rule card.
///
/// Expected behavior:
/// - the four files give `deploy`, `frontend:component`, `a:b:c` and `deploy`;
/// - each of the five others gives no command.
#[test]
fn a_command_file_is_named_by_its_path_with_a_colon_for_each_folder() {
    assert_eq!(
        command(".claude/commands/deploy.md").as_deref(),
        Some("deploy")
    );
    assert_eq!(
        command(".claude/commands/frontend/component.md").as_deref(),
        Some("frontend:component")
    );
    assert_eq!(
        command(".claude/commands/a/b/c.md").as_deref(),
        Some("a:b:c")
    );
    assert_eq!(
        command("tools/.claude/commands/deploy.md").as_deref(),
        Some("deploy")
    );
    for path in [
        ".claude/commands/deploy.txt",
        ".claude/commands",
        ".claude/commands/.md",
        ".claude/commands-old/deploy.md",
        ".claude/rules/ship.md",
    ] {
        assert_eq!(command(path), None, "{path}");
    }
}

/// A skill of `.agents/skills/` whose folder takes a kept name is a finding at its index, and a skill beside it is none.
///
/// Scenario: the skills `ship`, `synced`, `shipping` and `anthropic-skills:pdf`, each a folder of `.agents/skills/` with its index, and a rule card named `ship.md`.
///
/// Expected behavior:
/// - three findings, in the order of their places: `anthropic-skills:pdf`, `ship` and `synced`, each at the first line of its index, with the names that the harness keeps in its fix;
/// - `shipping` and the rule card give none.
#[test]
fn a_skill_whose_folder_takes_a_kept_name_is_a_finding_at_its_index() {
    assert_eq!(
        printed(
            &[
                (".agents/skills/anthropic-skills:pdf/SKILL.md", ""),
                (".agents/skills/ship/SKILL.md", ""),
                (".agents/skills/shipping/SKILL.md", ""),
                (".agents/skills/synced/SKILL.md", ""),
                (".claude/rules/ship.md", ""),
            ],
            &[],
            &[]
        ),
        [
            folder(
                ".agents/skills/anthropic-skills:pdf/SKILL.md",
                "anthropic-skills:pdf"
            ),
            folder(".agents/skills/ship/SKILL.md", "ship"),
            folder(".agents/skills/synced/SKILL.md", "synced"),
        ]
    );
}

/// A harness's folder of skills that is a folder of its own is read, at the top and below it: each skill's folder, and the name that its index states.
///
/// Scenario: `.claude/skills/` at the top is a folder of its own that holds `Synced`; `sending`, whose index states the name `ship-local`; `syncing`, whose index states `synced`; and `notes`, whose index states `notes`. The `.claude/skills/` of the folder `tools` holds `ship`.
///
/// Expected behavior:
/// - three findings, in the order that they are found: `Synced`, as its folder spells it; `sending`, whose front matter names it `ship-local`, with the fix to give it another name; and `ship` under `tools`;
/// - `syncing` gives none, since `synced` is kept for a folder alone, and `notes` none.
#[test]
fn a_harness_s_own_folder_of_skills_is_read_for_each_folder_and_each_stated_name() {
    assert_eq!(
        printed(
            &[
                (
                    ".claude/skills/Synced/SKILL.md",
                    "---\nname: Synced\ndescription: \"A. Use when b.\"\n---\n"
                ),
                (
                    ".claude/skills/notes/SKILL.md",
                    "---\nname: notes\ndescription: \"A. Use when b.\"\n---\n"
                ),
                (
                    ".claude/skills/sending/SKILL.md",
                    "---\nname: ship-local\ndescription: \"A. Use when b.\"\n---\n"
                ),
                (
                    ".claude/skills/syncing/SKILL.md",
                    "---\nname: synced\ndescription: \"A. Use when b.\"\n---\n"
                ),
                (
                    "tools/.claude/skills/ship/SKILL.md",
                    "---\nname: ship\ndescription: \"A. Use when b.\"\n---\n"
                ),
            ],
            &[],
            &[]
        ),
        [
            folder(".claude/skills/Synced/SKILL.md", "Synced"),
            format!(
                "[GUIDE-004] .claude/skills/sending/SKILL.md:1: The skill's front matter names it `ship-local`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one. — fix: Give the skill another `name`. {NAMES}"
            ),
            folder("tools/.claude/skills/ship/SKILL.md", "ship"),
        ]
    );
}

/// A harness's folder of skills that is a link is not read through: what it shows is found once, where it stands.
///
/// Scenario: `.claude/skills` is a symbolic link, and shows the two skills of `.agents/skills/`, `steward` and `guides`, under its own path too.
///
/// Expected behavior:
/// - one finding: `steward`, at its index under `.agents/skills/`;
/// - nothing is found under `.claude/skills/`.
#[test]
fn a_harness_s_folder_of_skills_that_is_a_link_is_not_read_through() {
    assert_eq!(
        printed(
            &[
                (".agents/skills/guides/SKILL.md", ""),
                (".agents/skills/steward/SKILL.md", ""),
                (".claude/skills/guides/SKILL.md", ""),
                (".claude/skills/steward/SKILL.md", ""),
            ],
            &[".claude/skills"],
            &[".claude/skills"]
        ),
        [folder(".agents/skills/steward/SKILL.md", "steward")]
    );
}

/// A command file whose command takes a kept name is a finding at the file, at the top and below it, and one that a folder names apart is none.
///
/// Scenario: under `.claude/commands/` at the top: `ship.md`; `anthropic-skills.md`; a file `pdf.md` in a folder `anthropic-skills`; a file `ship.md` in a folder `team`; a file `review.md` in a folder `ship`; a file `pdf.md` in a folder `anthropic-skills` below `team`; `synced.md`; `notes.md`; and a folder named `steward.md` that holds a file. Under the `.claude/commands/` of the folder `tools`: `steward.md`.
///
/// Expected behavior:
/// - four findings, in the order of their places: `anthropic-skills.md`, the file in the folder `anthropic-skills`, whose command is `anthropic-skills:pdf`, `ship.md`, and `steward.md` under `tools`;
/// - the two files below `team`, the file below `ship`, `synced.md`, `notes.md` and the folder named like a command file give none.
#[test]
fn a_command_file_whose_command_takes_a_kept_name_is_a_finding_at_the_file() {
    assert_eq!(
        printed(
            &[],
            &[],
            &[
                ".claude/commands",
                ".claude/commands/anthropic-skills",
                ".claude/commands/anthropic-skills.md",
                ".claude/commands/anthropic-skills/pdf.md",
                ".claude/commands/notes.md",
                ".claude/commands/ship",
                ".claude/commands/ship.md",
                ".claude/commands/ship/review.md",
                ".claude/commands/steward.md",
                ".claude/commands/steward.md/notes.txt",
                ".claude/commands/synced.md",
                ".claude/commands/team",
                ".claude/commands/team/anthropic-skills/pdf.md",
                ".claude/commands/team/ship.md",
                "tools/.claude/commands/steward.md",
            ]
        ),
        [
            file(".claude/commands/anthropic-skills.md", "anthropic-skills"),
            file(
                ".claude/commands/anthropic-skills/pdf.md",
                "anthropic-skills:pdf"
            ),
            file(".claude/commands/ship.md", "ship"),
            file("tools/.claude/commands/steward.md", "steward"),
        ]
    );
}

/// A change to a harness's folder of skills or to a command file wakes what reads them, wherever the folder stands, and a neighbour does not.
///
/// Scenario: the link `.claude/skills` itself, a file under it, a command file and one a folder below are each a changed path, and so are a `.claude/skills` of the folder `tools`, a file under it and a command file there; then the harness's table of hooks, the folder of command files as a path of its own, and a file of a folder whose name only opens like the harness's folder of skills.
///
/// Expected behavior:
/// - each of the first seven is watched;
/// - none of the three others is.
#[test]
fn a_change_to_a_harness_s_skills_or_commands_is_watched_wherever_they_stand() {
    for path in [
        ".claude/skills",
        ".claude/skills/guides/SKILL.md",
        ".claude/commands/deploy.md",
        ".claude/commands/team/deploy.md",
        "tools/.claude/skills",
        "tools/.claude/skills/guides/SKILL.md",
        "tools/.claude/commands/deploy.md",
    ] {
        assert!(watched(path), "{path}");
    }
    for path in [
        ".claude/settings.json",
        ".claude/commands",
        ".claude/skills-old/guides/SKILL.md",
    ] {
        assert!(!watched(path), "{path}");
    }
}
