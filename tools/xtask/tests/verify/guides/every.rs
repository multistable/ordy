// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of the lints on every guide, each replayed on the
//! fake machine: a stand-in workspace that holds a skill, a pattern and a
//! rule card beside its hubs, with its plants, and one control. And, on the
//! fake tree, which guides a change wakes the stage for.

use xtask::finding::Exit;

use super::recorded::{replayed, said};
use crate::fake::{Fake, heads, run};

/// A stand-in whose guides are each in their form, and name only what is there, gives nothing.
///
/// Scenario: a stand-in workspace of the program, its face and the published language, with a skill of one index and one reference, a pattern and a rule card. The index has its front matter and links its reference, the pattern and the card; it names a to-do mark, a run of every test and a date in code spans, a version, a count and a year alone in its prose, and a date and a promise in a fenced block. The reference names the map, a lint id of the table and two examples of a place; the pattern names a trait of the tool. The hubs of `formats` and of the tool each own one word, the tool's naming a type that its source defines, and the hub of `cli` forbids two runs of a whole tier in the code spans of a rule.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding.
#[test]
fn a_stand_in_whose_guides_are_in_their_form_and_true_gives_nothing() {
    let (run, printed) = replayed(include_str!("../cases/guides/every-control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());
}

/// GUIDE-004, and what GUIDE-001 and GUIDE-002 hold of a skill and a card: each fault of the guides that are no hub is a finding.
///
/// Scenario: the same stand-in, where the skill's index names another skill than its folder, gives no cue, holds a third key, names in its description a lint id that is not there, and links a reference that is not there; one reference names a path and a lint id that are not there, and another is linked by no index; a second skill's folder holds a script and no index, and a third's index closes its front matter with three dots; a pattern holds a comment of raw HTML and a tag inside a line; and of three rule cards one holds 31 lines, and the three hold 4,062 characters together.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - fourteen findings, in the order of their places: the pattern's raw HTML at its lines 5 and 7; the index that three dots close; the skill with no index; the index's three faults of front matter at its line 1, the unknown lint id of its description at line 3, where it stands, and its dead link at line 9; the reference's dead path and unknown lint id at its line 3; the reference that no index links; the cards' 1,016 tokens at the largest card; and the card's 31st line;
/// - each says what its rule says: the raw HTML, the front matter that no `---` line closes, the name and the folder, the missing cue, the third key, the 1,016 tokens over 1,000 with the largest card's 600, and the 31 lines over 30.
#[test]
fn guide_004_each_fault_of_a_skill_and_of_a_card_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/skills.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    let index = ".agents/skills/placing/SKILL.md";
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-004] .agents/patterns/one-value.md:5".to_owned(),
            "[GUIDE-004] .agents/patterns/one-value.md:7".to_owned(),
            "[GUIDE-004] .agents/skills/dotted/SKILL.md:1".to_owned(),
            "[GUIDE-004] .agents/skills/empty/SKILL.md:1".to_owned(),
            format!("[GUIDE-004] {index}:1"),
            format!("[GUIDE-004] {index}:1"),
            format!("[GUIDE-004] {index}:1"),
            format!("[GUIDE-001] {index}:3"),
            format!("[GUIDE-001] {index}:9"),
            "[GUIDE-001] .agents/skills/placing/references/rows.md:3".to_owned(),
            "[GUIDE-001] .agents/skills/placing/references/rows.md:3".to_owned(),
            "[GUIDE-004] .agents/skills/placing/references/unlinked.md:1".to_owned(),
            "[GUIDE-002] .claude/rules/a.md:1".to_owned(),
            "[GUIDE-004] .claude/rules/long.md:31".to_owned(),
        ]
    );
    let told: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        told,
        [
            "The guide holds raw HTML, and a guide is Markdown, so that an agent and the lints read every line of it as it is written.",
            "The guide holds raw HTML, and a guide is Markdown, so that an agent and the lints read every line of it as it is written.",
            "The index does not open with its front matter: its first line is no `---` that a later `---` line closes.",
            "The skill `empty` has no index: its folder holds no `SKILL.md`, which is the file that a harness lists a skill by.",
            "The description holds no `Use when`, the cue that says when to open the skill.",
            "The front matter holds the key `globs`, and a skill's front matter holds `name` and `description` alone.",
            "The front matter names the skill `place`, and its folder is `placing`.",
            "`MAP-098` names no lint: the table of the lints that the tool holds, `tools/xtask/src/lints.rs`, has no such id.",
            "The link `references/layers.md` leads to nothing: no file or folder is at `.agents/skills/placing/references/layers.md`.",
            "The path `tools/gone.rs` names nothing: no file or folder is at `.agents/skills/placing/references/tools/gone.rs` or `tools/gone.rs`.",
            "`MAP-099` names no lint: the table of the lints that the tool holds, `tools/xtask/src/lints.rs`, has no such id.",
            "No link of the skill's index, `.agents/skills/placing/SKILL.md`, leads to this reference, so a reader of the skill never learns of it.",
            "The rule cards hold 1,016 tokens together, four characters each, over the 1,000 that an agent always reads of them; this card is the largest, with 600.",
            "The file holds 31 lines, and a rule card holds 30 at most.",
        ]
    );
}

/// GUIDE-004: a skill and a command file under a name that a harness keeps for itself are findings, wherever the harness reads them.
///
/// Scenario: the same stand-in, which holds beside its own skill a skill whose folder is named `ship`; in a folder of its own that a harness reads its skills from, a skill named `Synced` and a skill `sending` whose index states the name `ship-local`; four command files of the harness at the top, `steward.md`, `synced.md`, `pdf.md` in a folder `anthropic-skills` and `ship.md` in a folder `team`; and `ship.md` among the command files of the folder `tools`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - six findings, in the order of their places: the skill `ship` at its index, the command file whose folder makes its command `anthropic-skills:pdf`, the command file `steward.md`, the skill `Synced` at its index under `.claude/skills/`, the skill `sending` there, and the command file `ship.md` under `tools`;
/// - the first says that the harness loads no skill of the folder's name, the second that the file's command is `anthropic-skills:pdf`, and the fifth that the front matter names the skill `ship-local`;
/// - the stand-in's own skill, `synced.md` and `ship.md` in the folder `team` give none.
#[test]
fn guide_004_a_skill_and_a_command_file_under_a_kept_name_are_findings() {
    let (run, printed) = replayed(include_str!("../cases/guides/reserved.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-004] .agents/skills/ship/SKILL.md:1",
            "[GUIDE-004] .claude/commands/anthropic-skills/pdf.md:1",
            "[GUIDE-004] .claude/commands/steward.md:1",
            "[GUIDE-004] .claude/skills/Synced/SKILL.md:1",
            "[GUIDE-004] .claude/skills/sending/SKILL.md:1",
            "[GUIDE-004] tools/.claude/commands/ship.md:1",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-004] .agents/skills/ship/SKILL.md:1"),
        "The skill's folder is named `ship`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one."
    );
    assert_eq!(
        said(
            &run.out,
            "[GUIDE-004] .claude/commands/anthropic-skills/pdf.md:1"
        ),
        "The command file gives the command `anthropic-skills:pdf`, a name that the harness keeps for itself, so the harness loads no command of that name."
    );
    assert_eq!(
        said(&run.out, "[GUIDE-004] .claude/skills/sending/SKILL.md:1"),
        "The skill's front matter names it `ship-local`, a name that the harness keeps for itself, so the harness loads no skill of that name and no session is given this one."
    );
}

/// GUIDE-005 and GUIDE-007: a date, a to-do mark and a promise in a guide's prose, and a command that the guard refuses among those it prescribes, are findings in a hub, a skill and a pattern alike.
///
/// Scenario: the same stand-in. The hub of `cli` holds a date in digits with a time after it and, on the rule's second line, a date with a month's name, beside a mark in a code span, a version, a count and a port whose first number is no year. The skill's index holds a to-do mark in its prose, and its reference two promises, beside a fenced block that holds all three forms. The hub of `formats` forbids two runs of a whole tier in the code spans of a rule, and under `## Commands` prescribes, in a fenced block of a shell, a run of every stage and a forced push, beside a run of one crate's tests, and a run of the whole workspace's tests in a code span. The pattern prescribes a run of every test in a fenced block of a shell, and shows another in a block of text.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - nine findings, in the order of their places: the pattern's run; the index's mark; the reference's two promises on one line; the hub's two dates, each on its own line, the first written without its time; and the run of every stage, the forced push and the run of every test under `## Commands`;
/// - each command's finding gives the guard's own reason, the forced push's among them;
/// - the code spans of the two rules, the version, the count, the port, the fenced block of the reference, the block of text and the run of one crate's tests give none.
#[test]
fn guide_005_and_guide_007_hold_a_hub_a_skill_and_a_pattern_alike() {
    let (run, printed) = replayed(include_str!("../cases/guides/standing.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-007] .agents/patterns/one-value.md:6",
            "[GUIDE-005] .agents/skills/placing/SKILL.md:8",
            "[GUIDE-005] .agents/skills/placing/references/rows.md:5",
            "[GUIDE-005] .agents/skills/placing/references/rows.md:5",
            "[GUIDE-005] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-005] crates/faces/cli/AGENTS.md:6",
            "[GUIDE-007] crates/formats/AGENTS.md:15",
            "[GUIDE-007] crates/formats/AGENTS.md:16",
            "[GUIDE-007] crates/formats/AGENTS.md:19",
        ]
    );
    let told: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        told,
        [
            "The guide prescribes `cargo test`, which the guard refuses to an agent. `cargo test` here runs every test of the workspace, which is CI's run.",
            "The prose holds the to-do mark `TODO`, and a guide says what holds now, not what is left to do.",
            "The prose holds \"coming soon\", a promise, and a guide says what holds now, not what is to come.",
            "The prose holds \"will be added\", a promise, and a guide says what holds now, not what is to come.",
            "The prose holds the calendar date `2026-11-20`, and a guide says what holds now, not when.",
            "The prose holds the calendar date `20 November`, and a guide says what holds now, not when.",
            "The guide prescribes `cargo xtask verify --all # every stage`, which the guard refuses to an agent. `cargo xtask verify --all` runs every stage over the whole workspace, which is CI's run.",
            "The guide prescribes `git push --force origin HEAD:topic # over a commit that a review has read`, which the guard refuses to an agent. `--force` forces the push, which rewrites commits that a review has read.",
            "The guide prescribes `cargo nextest run --workspace`, which the guard refuses to an agent. `cargo nextest run` here runs every test of the workspace, which is CI's run.",
        ]
    );
}

/// WORD-003 and WORD-002: a statement and a list that cannot be read, and a code name that no source holds, are findings, and a word that two hubs own is none.
///
/// Scenario: the same stand-in. The hub of `formats` owns `output` and `layer`; reads two types from the tool, one that the tool's source defines and one that no source holds; names a third among what it never says; and holds, under a paragraph `Also owns:`, a list of an `Owns` list's form. The hub of the tool owns `Layer`, with a capital, and `stage`, whose line names two types in code spans, one that a source of the tool defines and one that none holds; and the hub of the row `faces` states what it owns in a sentence.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - `layer`, which two hubs own, is no finding at either;
/// - the sentence of `faces` is a finding at its line, since the lint cannot read which words it owns, and the list under `Also owns:` one at its first line;
/// - the type that no source holds is a finding at its line in the tool's hub, and the type that a source defines is none;
/// - of the two types that `formats` reads from the tool, the one that no source of the repository holds is a finding, and the one that the tool defines is none; the type that it never says is not judged.
#[test]
fn word_003_and_word_002_hold_what_a_hub_s_language_says() {
    let (run, printed) = replayed(include_str!("../cases/guides/words.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[WORD-003] crates/faces/AGENTS.md:11",
            "[WORD-002] crates/formats/AGENTS.md:10",
            "[WORD-003] crates/formats/AGENTS.md:16",
            "[WORD-002] tools/xtask/AGENTS.md:8",
        ]
    );
    assert_eq!(
        said(&run.out, "[WORD-002] crates/formats/AGENTS.md:10"),
        "`Unheld`, under `## Language`, has a code name's form, stands where the hub names another part's code, and no source of the repository, outside its tests, holds it as an identifier."
    );
    assert_eq!(
        said(&run.out, "[WORD-003] crates/formats/AGENTS.md:16"),
        "This list has the form of an `Owns` list, each item opening with bold text and a colon, and the paragraph before it is not `Owns:`, so whether the part owns its words is unknown."
    );
    assert_eq!(
        said(&run.out, "[WORD-003] crates/faces/AGENTS.md:11"),
        "This `Owns` statement is in no form that the lint reads, so the words it owns are unknown."
    );
    assert_eq!(
        said(&run.out, "[WORD-002] tools/xtask/AGENTS.md:8"),
        "`Nowhere`, under `## Language`, has a code name's form, and no source of this hub's part, `tools/xtask/` outside its tests, holds it as an identifier."
    );
}

/// A change to a skill alone wakes the stage, and every guide that is no hub is judged, the ones that the change left as they were too.
///
/// Scenario: the fake tree holds a skill in its form, whose one reference holds a to-do mark, and a rule card that holds a promise. In git, the one changed path is the reference.
///
/// Expected behavior:
/// - the reference's mark is a finding, though no hub and no Rust file changed;
/// - the card's promise is a finding too, though the change does not touch the card;
/// - the run exits with findings.
#[test]
fn a_change_to_a_skill_alone_wakes_the_stage_and_every_other_guide_is_judged() {
    let fake = Fake::clean()
        .with_file(
            "/r/.agents/skills/x/SKILL.md",
            "---\nname: x\ndescription: \"What it covers. Use when y.\"\n---\n\nOpen [the reference](references/r.md).\n",
        )
        .with_file("/r/.agents/skills/x/references/r.md", "TODO: say more.\n")
        .with_file("/r/.claude/rules/c.md", "The rest is coming soon.\n")
        .in_git("M\0.agents/skills/x/references/r.md\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-005] .agents/skills/x/references/r.md:1",
            "[GUIDE-005] .claude/rules/c.md:1",
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
}
