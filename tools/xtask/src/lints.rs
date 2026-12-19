// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints that the repository's own tool holds, by id: the one table in
//! which a lint id resolves, and what `cargo xtask explain` prints
//! ([`explain`]).
//!
//! A row is a [`Lint`]: its id, one sentence of what it holds, the hub that
//! states its rule, how its findings are mended, and what its findings are
//! reported as. Each id is the constant of the part that reports it, so that
//! the table and the lint never differ. `OUT-001` has none: Clippy holds it,
//! through the lists of `clippy.toml`, and reports it under Clippy's own
//! codes, which its row names. A lint enters the table in the change that
//! brings it, at its place in the order of the ids.
//!
//! A word of a lint id's form is a lint id when its family, the capitals
//! before its `-`, is one of [`FAMILIES`], a fixed list: `CHANGE-001` is a
//! lint id before the change that brings its lint, and names no lint until
//! then, while `PEP-484` is none. A lint of a family that the list lacks
//! brings its family in the same change.
//!
//! The tool's tests hold that every row has a case that must fail, and that
//! the hub a row names states the row's id (`tests/verify/table/census.rs`).
//! What a stage, a command or the tests of the tool report under their own
//! word, and no lint holds, is in [`own`].

pub mod explain;
pub mod own;

use crate::changelog;
use crate::doctor;
use crate::r#gen;
use crate::known::{growth, weakened};
use crate::map::{gives, hosts, judge, place};
use crate::rules::{inherit, lone, name, size, time, tracked};
use crate::stages::dependencies::deny;
use crate::stages::guides::skills::form;
use crate::stages::guides::standing::{moved, prose, tiers};
use crate::stages::guides::words::{names, owner};
use crate::stages::guides::{allowance, beside, claims, shape};
use crate::stages::source::{oracle, root, scenario, suppression, unsafe_code};
use crate::upstream::ledger;

/// Where the table is, from the tool's folder, as a finding names it.
pub const PATH: &str = "src/lints.rs";

/// The hub of the changelog's lints, from the repository's top.
const CHANGELOG: &str = "tools/xtask/src/changelog/AGENTS.md";

/// The hub of the lints on a release's data.
const RELEASE: &str = "tools/xtask/src/changelog/release/AGENTS.md";

/// The hub of the lints on the guides.
const GUIDES: &str = "tools/xtask/src/stages/guides/AGENTS.md";

/// The hub of the lints on the skills, the patterns and the rule cards.
const SKILLS: &str = "tools/xtask/src/stages/guides/skills/AGENTS.md";

/// The hub of the lints that keep what a guide says true.
const STANDING: &str = "tools/xtask/src/stages/guides/standing/AGENTS.md";

/// The hub of the lints on a hub's words.
const WORDS: &str = "tools/xtask/src/stages/guides/words/AGENTS.md";

/// The hub of the known findings and the trailers.
const KNOWN: &str = "tools/xtask/src/known/AGENTS.md";

/// The hub of the map lint and the dependencies' policy.
const MAP: &str = "tools/xtask/src/map/AGENTS.md";

/// The hub of the sizes, the names, the inheritance and the tracked files.
const RULES: &str = "tools/xtask/src/rules/AGENTS.md";

/// The hub of the lints that read the syntax of the tree's own source.
const SOURCE: &str = "tools/xtask/src/stages/source/AGENTS.md";

/// The tool's own hub.
const TOOL: &str = "tools/xtask/AGENTS.md";

/// What mends a dependency that the map does not give.
const DEPEND: &str =
    "Remove the dependency, or move the code that needs it to a crate whose place gives it.";

/// Names what a lint's findings are reported as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reported {
    /// Under the lint's own id.
    Own,
    /// Under these codes of an outside tool, which holds the lint.
    As(&'static [&'static str]),
}

/// Holds one row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lint {
    /// The lint's id.
    pub id: &'static str,
    /// What the lint holds, as one sentence.
    pub holds: &'static str,
    /// The hub that states its rule, from the repository's top.
    pub hub: &'static str,
    /// How its findings are mended, as one sentence.
    pub mend: &'static str,
    /// What its findings are reported as.
    pub reported: Reported,
}

/// A row whose findings carry its own id.
const fn own(id: &'static str, hub: &'static str, holds: &'static str, mend: &'static str) -> Lint {
    Lint {
        id,
        holds,
        hub,
        mend,
        reported: Reported::Own,
    }
}

/// Every lint that the tool holds, in the order of the ids.
pub const TABLE: &[Lint] = &[
    own(
        changelog::form::LINT,
        CHANGELOG,
        "A file of `changes/` has its form: its name, its licence line, its four keys and what each may hold; each change of the release entry that a change adds is held as the file that it gathers.",
        "Write the file in the form that `docs/versioning.md` gives, and leave the writing of a release entry to `cargo xtask release`.",
    ),
    own(
        changelog::owed::LINT,
        CHANGELOG,
        "A change that alters or removes a surface's file, or alters, adds or removes a row of the table of surfaces, brings a file of `changes/` that names the surface.",
        "Add a file under `changes/` that names the surface, or undo the change to it.",
    ),
    own(
        changelog::release::held::LINT,
        RELEASE,
        "Each release entry has its form, a patch's holds no change that breaks, `CHANGELOG.md` is what the release entries give, and the program's version is the newest one's.",
        "Run `cargo xtask gen` for `CHANGELOG.md`, restore a release entry as its release wrote it, and state the newest one's version as the program's.",
    ),
    own(
        changelog::release::history::LINT,
        RELEASE,
        "A change alters no release entry that its base holds and removes none, and adds one at most, above every other.",
        "Restore each release entry as the base holds it, and add none but the one that `cargo xtask release` writes.",
    ),
    own(
        claims::LINT,
        GUIDES,
        "Every link, path, code name and lint id that a guide or a file of the project at the top names resolves, and so does each name that it gives after `held by` as holding a rule, in the code or among the workspace's lints; none leads outside the repository, and every hub is reached from the root hub by links.",
        "Name the present path, item or lint, or remove the line when the thing is gone.",
    ),
    own(
        allowance::LINT,
        GUIDES,
        "Each hub is inside the lines and the tokens of its class, with room after a change grew it, each chain of hubs inside its tokens and its bytes, and the rule cards and the skills' descriptions inside what an agent always reads.",
        "Move a rule to the guide that owns it, or make it a line that points at the rule's one home.",
    ),
    own(
        shape::LINT,
        GUIDES,
        "Every part that owes a hub has one, in the fixed form, with the first line and the map that `cargo xtask gen` writes.",
        "Write the hub in its form, and run `cargo xtask gen` for its generated lines.",
    ),
    own(
        form::LINT,
        SKILLS,
        "A skill's index opens with front matter that holds `name`, its folder's name, and `description`, at most 500 characters with a \"Use when\" cue, and no other key; an index, a reference, a pattern and a rule card are inside their sizes and hold no raw HTML; every reference is linked from its index; and no skill and no command file takes a name that a harness keeps for itself.",
        "Write the front matter in its form, shorten the file, write the line as Markdown, link the reference from its index, or rename the skill or the command file.",
    ),
    own(
        prose::LINT,
        STANDING,
        "A guide's prose holds no calendar date, no `TODO`, `FIXME` or `XXX`, and no \"coming soon\", \"not yet implemented\" or \"will be added\".",
        "Say what holds now: when a thing happened belongs to its commit's message, and what is owed to an issue.",
    ),
    own(
        tiers::LINT,
        STANDING,
        "No guide prescribes a command that the guard of the hooks refuses to an agent: a run of a whole tier, as `cargo xtask verify --all` or the tests of the whole workspace, a skipped or moved hook, a push to `main`, a forced push, a pull request merged or approved by hand, a review dismissed by hand, a call of `gh` that the guard cannot read.",
        "Prescribe what the guard says to run instead, as the finding gives it: `cargo xtask verify`, or one crate's tests with `-p`, for a whole tier.",
    ),
    own(
        beside::LINT,
        GUIDES,
        "No `CLAUDE.md` sits in a folder that holds a hub.",
        "Move each of its lines to the hub, and remove the file.",
    ),
    own(
        moved::LINT,
        STANDING,
        "A change that removes or moves a file brings the hub nearest above it, or a commit of the branch carries a `Guides-Ack` trailer that names that hub and says why not.",
        "Bring the hub up to the change, or add the trailer with its reason.",
    ),
    own(
        growth::LINT,
        KNOWN,
        "The list of known findings, `known.toml`, gains an entry only with a `Known-Finding` trailer of the branch that names it.",
        "Mend the finding in place of listing it, or add the trailer with its reason.",
    ),
    own(
        inherit::LINT,
        RULES,
        "Each crate's manifest inherits the workspace's lints.",
        "Write `[lints]` with `workspace = true` in the crate's manifest.",
    ),
    own(
        suppression::LINT,
        SOURCE,
        "A suppression names its lint and its reason, in place, in one form: `#[expect(<lint>, reason = \"…\")]` in Rust, and in Python a directive that names its code under a comment that says why.",
        "Write the one form where the lint fires, with its reason, or mend what the suppression silenced.",
    ),
    own(
        gives::LINT,
        MAP,
        "A crate depends only on what its row, its layer and its own section of the map give it.",
        DEPEND,
    ),
    own(
        place::LINT,
        MAP,
        "Each crate sits in a row, a context, a layer or among the tools, and a tool depends only on what the map lists for it.",
        "Move the crate to a folder of the map's form, or remove the dependency.",
    ),
    own(
        judge::PAST_LINT,
        MAP,
        "A crate depends on no layer of a context that its row does not reach.",
        DEPEND,
    ),
    own(
        judge::ALONE_LINT,
        MAP,
        "A crate that the map gives nothing of the workspace depends on no crate of it.",
        DEPEND,
    ),
    own(
        judge::ROW_ALONE_LINT,
        MAP,
        "A crate of a row that depends on nothing of the workspace depends on no crate of it.",
        DEPEND,
    ),
    own(
        deny::LINT,
        MAP,
        "A supplier's crate enters the workspace through the crates that its line of `deny.toml` names as its wrappers.",
        "Depend on a wrapper, and never on the supplier's crate.",
    ),
    own(
        hosts::LINT,
        MAP,
        "Only a host depends on a layer that hosts alone depend on.",
        DEPEND,
    ),
    own(
        judge::TESTS_ALONE_LINT,
        MAP,
        "A crate depends on a suite in its tests alone.",
        "Move the dependency on the suite to the crate's tests.",
    ),
    own(
        name::LINT,
        RULES,
        "No file and no folder of a crate has a catch-all name, such as `utils` or `helpers`.",
        "Name the file or the folder for the one concept that it holds.",
    ),
    Lint {
        id: "OUT-001",
        holds: "Nothing prints but the one output, and only a `main` ends the process.",
        hub: "AGENTS.md",
        mend: "Return the text, and let the `main` that owns the output write it.",
        reported: Reported::As(&[
            "clippy::print_stdout",
            "clippy::print_stderr",
            "clippy::dbg_macro",
            "clippy::exit",
            "clippy::disallowed_methods",
        ]),
    },
    own(
        r#gen::LINT,
        TOOL,
        "An output only grows: a generator refuses a change that an older reader could not read, and each golden output meets the schemas of the newest release.",
        "Undo the change that an older reader cannot read, and run `cargo xtask gen`; or give the format its next version, beside the one before.",
    ),
    own(
        doctor::LINT,
        TOOL,
        "Each pinned tool in use is at the version of its pin, and each needed program at its least version or later.",
        "Install the tool at its pin, or move the pin in its one home; install a needed program at its least version or later.",
    ),
    own(
        size::FILE_LINT,
        RULES,
        "A Rust file holds at most 500 lines.",
        "Split the file by concept, each part a file of its own.",
    ),
    own(
        root::LINT,
        SOURCE,
        "A crate's root, a `lib.rs`, a `mod.rs` or a library's own source of another name, holds its doc text, its `mod` lines and the re-exports of what it gives, and nothing else.",
        "Move each item into a file of the folder named for what it holds, and re-export what the crate takes by the root's path.",
    ),
    own(
        size::FOLDER_LINT,
        RULES,
        "A folder holds at most 15 Rust files directly.",
        "Move the files of one concept to a folder of their own.",
    ),
    own(
        lone::LINT,
        RULES,
        "No folder holds its `mod.rs` alone.",
        "Make the folder one file of its name.",
    ),
    own(
        scenario::LINT,
        SOURCE,
        "Every test's doc holds three parts, in this order: a first line, a paragraph that opens with `Scenario:`, and `Expected behavior:` with a list of what must come of it.",
        "Write the doc's three parts, each from what the test's body shows.",
    ),
    own(
        weakened::LINT,
        KNOWN,
        "A test that a change removes, skips or loosens is named by a `Test-Change` trailer of the branch, with its reason.",
        "Keep the test as it was, or add the trailer that names it and says why.",
    ),
    own(
        oracle::LINT,
        SOURCE,
        "Every test holds an oracle: an assertion, an expected failure, or a call to a helper whose name opens with `assert`.",
        "Assert what the test's name says, or name the helper that holds its assertions `assert_…`.",
    ),
    own(
        time::LINT,
        RULES,
        "A test runs within its allowance of 4 seconds.",
        "Make the test faster, or cut what it reads to what it needs.",
    ),
    own(
        tracked::IGNORED_LINT,
        RULES,
        "No tracked file is one that a rule of a `.gitignore` names.",
        "Remove the file from git, or change the rule that names it.",
    ),
    own(
        tracked::OPTION_LINT,
        RULES,
        "No tracked path has a part that opens with `-`.",
        "Rename the file or the folder.",
    ),
    own(
        unsafe_code::LINT,
        SOURCE,
        "No Rust file of a crate or a tool spells `unsafe`, a doc test among them, and no attribute lowers the lint that refuses it.",
        "Write it without `unsafe`, and remove the attribute that lowers the lint.",
    ),
    own(
        ledger::LINT,
        "tools/xtask/src/upstream/AGENTS.md",
        "The ledger of `upstream/` accounts for every test function of the copies, each copy is as its pin states, and the rows not yet covered never rise without a copy that moves.",
        "Bring the ledger, the copy and its pin back into agreement, as the finding says.",
    ),
    own(
        names::LINT,
        WORDS,
        "A name in a code span under a hub's `## Language` that has a code name's form is an identifier of the sources that its statement names, outside the tests: the part's own under `Owns`, the repository's under `Reads from` and `Translates at`.",
        "Name the item as the code spells it, or write the word plainly when it names no code.",
    ),
    own(
        owner::LINT,
        WORDS,
        "A `## Language` states what its part owns in the one form that is read. Each context keeps its own sense of a word it shares: inside one context a word has one meaning, which a review holds, and the context's language rule judges where the semantic tier has one. Nothing refuses by machine that two hubs own one word.",
        "Write `Owns:` and after it a list whose items each open with the owned word in bold and a colon, or `Owns: no word.`; a word that another hub owns too stays, in this context's own sense.",
    ),
];

/// Returns the row of `id`, when the table holds it.
#[must_use]
pub fn row(id: &str) -> Option<&'static Lint> {
    TABLE.iter().find(|lint| lint.id == id)
}

/// Returns the row whose findings are reported as `code`: the row of that
/// id, or the one that an outside tool holds and reports under that code.
#[must_use]
pub fn reported_as(code: &str) -> Option<&'static Lint> {
    row(code).or_else(|| {
        TABLE.iter().find(|lint| match lint.reported {
            Reported::Own => false,
            Reported::As(codes) => codes.contains(&code),
        })
    })
}

/// Returns whether the table holds `id`.
#[must_use]
pub fn holds(id: &str) -> bool {
    row(id).is_some()
}

/// The families of the repository's lints: what stands before the `-` of a
/// lint id. The list is fixed, and holds the family of a lint that is yet to
/// come.
pub const FAMILIES: [&str; 15] = [
    "MAP", "KNOWN", "TEST", "STRUCT", "NAME", "LINTS", "UNSAFE", "GUIDE", "WORD", "LAW",
    "UPSTREAM", "PIN", "OUT", "CHANGE", "TREE",
];

/// Returns whether `word`, which has a lint id's form, is of a family of
/// [`FAMILIES`]: whether it is a lint id at all.
#[must_use]
pub fn of_a_family(word: &str) -> bool {
    word.split_once('-')
        .is_some_and(|(family, _)| FAMILIES.contains(&family))
}

#[cfg(test)]
mod tests;
