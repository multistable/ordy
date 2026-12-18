// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that judge a change, and the one decision on them: a session
//! that can show no prompt does not write one ([`decide`]).
//!
//! The list is the one that `GOVERNANCE.md` gives for what waits for one
//! whole read and a read of its head: the workflows, this tool, the hooks'
//! shim and table, the map, the dependencies' policy, the lint, build and
//! dependency settings, and the rules that a model is asked of a change,
//! with their labelled cases. The workspace's lints are a table of the root
//! `Cargo.toml`, so the whole file is held. A path is judged as it leads
//! from the root, once followed; a file that a shell command writes is not
//! held here.

use crate::hook::event::Session;

/// The folders whose every file judges a change, each from the root.
pub const FOLDERS: [&str; 4] = [
    ".github/workflows/",
    "tools/xtask/",
    ".claude/hooks/",
    ".perch/rules/",
];

/// The files that judge a change, each from the root.
pub const FILES: [&str; 8] = [
    ".claude/settings.json",
    "crates/map.toml",
    "deny.toml",
    "clippy.toml",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "Cargo.toml",
    "perch.yaml",
];

/// Returns the entry of the list that holds `path`, a path from the root,
/// or `None` when the file judges no change.
#[must_use]
pub fn judging(path: &str) -> Option<&'static str> {
    FOLDERS
        .iter()
        .find(|folder| path.starts_with(*folder))
        .or_else(|| FILES.iter().find(|file| path == **file))
        .copied()
}

/// Returns why a write to `path`, a path from the root, is refused, or
/// `None` when it goes ahead: a file that judges a change is not written
/// where no prompt can be shown.
#[must_use]
pub fn decide(path: &str, session: Session) -> Option<String> {
    let entry = judging(path)?;
    match session {
        Session::Attended => None,
        Session::Unattended => Some(format!(
            "`{path}` is one of the files that judge a change (`{entry}`, which `GOVERNANCE.md` lists), and this session runs in a mode that can show nobody a prompt. Make this change in a session that a person attends, and leave the file as it is here."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{FILES, FOLDERS, decide, judging};
    use crate::hook::event::Session;

    /// The list is the one that the governance page gives, whole.
    ///
    /// Scenario: the page's own text, as the repository holds it: the first
    /// sentence of its paragraph on the files that judge a change.
    ///
    /// Expected behavior:
    /// - what the sentence names in backticks is the first three folders of
    ///   the list, then its first seven files, with the table
    ///   `[workspace.lints]` before the file that holds it, then its eighth
    ///   file and its fourth folder, in the page's order.
    #[test]
    fn the_list_is_the_one_that_the_governance_page_gives() {
        let page = include_str!("../../../../GOVERNANCE.md");
        let held = page
            .lines()
            .find_map(|line| {
                line.strip_prefix("- **Every change to the files that judge a change:**")
            })
            .and_then(|rest| rest.split_once(")."))
            .map(|(sentence, _)| sentence)
            .expect("the page lists the files that judge a change");
        let named: Vec<&str> = held.split('`').skip(1).step_by(2).collect();

        let mut listed: Vec<&str> = FOLDERS[..3].to_vec();
        listed.extend(&FILES[..6]);
        listed.push("[workspace.lints]");
        listed.extend(&FILES[6..]);
        listed.extend(&FOLDERS[3..]);
        assert_eq!(named, listed);
    }

    /// A file is held by the folder it lies in, or by its own name at the
    /// root.
    ///
    /// Scenario: a file under each of the four folders of the list, the
    /// labelled cases among them, each of its eight files, a manifest that
    /// is not the root's, a file whose name only starts like a folder of the
    /// list, a file beside the hooks' folder, a file under a folder of the
    /// list's name that is not at the root, a document, a file beside the
    /// folder of rules, and a file of the rules' settings' name that is not
    /// at the root.
    ///
    /// Expected behavior:
    /// - the first thirteen are held, each by its entry;
    /// - `crates/formats/Cargo.toml`, `tools/xtask.md`,
    ///   `.claude/rules/skills.md`, `docs/tools/xtask/notes.md`, `README.md`,
    ///   `.perch/notes.md` and `docs/perch.yaml` are not held.
    #[test]
    fn a_file_is_held_by_its_folder_or_by_its_name_at_the_root() {
        assert_eq!(
            judging(".github/workflows/ci.yml"),
            Some(".github/workflows/")
        );
        assert_eq!(judging("tools/xtask/src/lib.rs"), Some("tools/xtask/"));
        assert_eq!(judging(".claude/hooks/hook.sh"), Some(".claude/hooks/"));
        assert_eq!(judging(".perch/rules/names.yaml"), Some(".perch/rules/"));
        assert_eq!(judging(".perch/rules/cases.toml"), Some(".perch/rules/"));
        assert_eq!(
            judging(".claude/settings.json"),
            Some(".claude/settings.json")
        );
        assert_eq!(judging("crates/map.toml"), Some("crates/map.toml"));
        assert_eq!(judging("deny.toml"), Some("deny.toml"));
        assert_eq!(judging("clippy.toml"), Some("clippy.toml"));
        assert_eq!(judging("rust-toolchain.toml"), Some("rust-toolchain.toml"));
        assert_eq!(judging(".cargo/config.toml"), Some(".cargo/config.toml"));
        assert_eq!(judging("Cargo.toml"), Some("Cargo.toml"));
        assert_eq!(judging("perch.yaml"), Some("perch.yaml"));
        assert_eq!(judging("crates/formats/Cargo.toml"), None);
        assert_eq!(judging("tools/xtask.md"), None);
        assert_eq!(judging(".claude/rules/skills.md"), None);
        assert_eq!(judging("docs/tools/xtask/notes.md"), None);
        assert_eq!(judging("README.md"), None);
        assert_eq!(judging(".perch/notes.md"), None);
        assert_eq!(judging("docs/perch.yaml"), None);
    }

    /// A session that can show no prompt is refused a file that judges a
    /// change, and nothing else.
    ///
    /// Scenario: a write to the tool's own source and a write to a document,
    /// each in a session that counts as attended and in one that does not.
    ///
    /// Expected behavior:
    /// - the unattended write to the tool is refused, in a sentence that
    ///   names the file, its entry and the session a person attends;
    /// - the attended write to the tool goes ahead;
    /// - the document goes ahead in both.
    #[test]
    fn a_session_that_can_show_no_prompt_is_refused_a_file_that_judges_a_change() {
        assert_eq!(
            decide("tools/xtask/src/lib.rs", Session::Unattended),
            Some(
                "`tools/xtask/src/lib.rs` is one of the files that judge a change (`tools/xtask/`, which `GOVERNANCE.md` lists), and this session runs in a mode that can show nobody a prompt. Make this change in a session that a person attends, and leave the file as it is here."
                    .to_owned()
            )
        );
        assert_eq!(decide("tools/xtask/src/lib.rs", Session::Attended), None);
        assert_eq!(decide("README.md", Session::Unattended), None);
        assert_eq!(decide("README.md", Session::Attended), None);
    }
}
