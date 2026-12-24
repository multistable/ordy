// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page `docs/writing-rules.md`, run by the program: each of its examples, on the project that the page gives, and each command of its table.

use std::collections::BTreeMap;
use std::path::Path;

use super::asked;
use crate::lines::{as_written, committed};
use crate::profile::{fresh, placed};

/// The page, as the tree holds it.
const PAGE: &str = include_str!("../../../../../../docs/writing-rules.md");

/// The line that stands for what the page leaves out of an output.
const LEFT_OUT: &str = "…";

/// Files of a project, each text by its path from the top.
type Files = BTreeMap<String, String>;

/// One example of the page: the section that it stands in, the rule files, what the change adds to each file that it touches, and the lines of the output that the page shows.
#[derive(Default)]
struct Example {
    /// The heading of its section.
    section: String,
    /// The rule files, each as the page writes it.
    rules: Files,
    /// The files that the change touches, each with the lines that it adds there.
    change: Files,
    /// What the page shows of the output.
    shown: String,
}

impl Example {
    /// Returns whether an exception or an accept stands in the rules, which refuses the check until the change gives it an import to set aside.
    fn sets_aside(&self) -> bool {
        let mut texts = self.rules.values();
        texts.any(|text| text.contains("[[exceptions]]") || text.contains("[[accept]]"))
    }

    /// Returns whether `printed` holds what the page shows: the lines between two that stand for what is left out together, each run of them after the last.
    fn is_in(&self, printed: &str) -> bool {
        let mut rest: Vec<&str> = printed.lines().collect();
        let shown: Vec<&str> = self.shown.lines().collect();
        let mut runs = shown
            .split(|line| *line == LEFT_OUT)
            .filter(|run| !run.is_empty());
        runs.all(|run| {
            let found = rest.windows(run.len()).position(|at| at == run);
            if let Some(place) = found {
                rest.drain(..place + run.len());
            }
            found.is_some()
        })
    }
}

/// Returns each fenced block of the page, by the heading above it, its word and its text.
fn blocks() -> Vec<(&'static str, &'static str, String)> {
    let (mut blocks, mut section, mut open) = (Vec::new(), "", None);
    for line in PAGE.lines() {
        match (&mut open, line.strip_prefix("```")) {
            (None, Some(word)) => open = Some((section, word, String::new())),
            (Some(_), Some(_)) => blocks.extend(open.take()),
            (Some((_, _, text)), None) => {
                text.push_str(line);
                text.push('\n');
            }
            (None, None) => section = line.strip_prefix("## ").unwrap_or(section),
        }
    }
    blocks
}

/// Returns the path that the first line of `text`, a comment, names, and the lines after it.
fn named(text: &str) -> Option<(String, String)> {
    let (first, rest) = text.split_once('\n')?;
    Some((first.strip_prefix("# ")?.to_owned(), rest.to_owned()))
}

/// Returns the project that the page's first block gives, each folder with its empty `__init__.py`.
fn project() -> Files {
    let blocks = blocks();
    let given = blocks.first().map_or("", |(_, _, text)| text.as_str());
    let mut files = Files::new();
    for (path, text) in given.lines().filter_map(|line| line.split_once(' ')) {
        files.insert(path.to_owned(), format!("{}\n", text.trim_start()));
        for folder in Path::new(path).ancestors().skip(1) {
            if !folder.as_os_str().is_empty() {
                let file = folder.join("__init__.py");
                files.insert(file.to_string_lossy().into_owned(), String::new());
            }
        }
    }
    files
}

/// Returns each example of the page. A rule file stands until its section ends or the section writes it again, and so does a change, whose files are written one after the other with no output between.
fn examples() -> Vec<Example> {
    let (mut examples, mut at, mut shown) = (Vec::new(), Example::default(), false);
    for (section, word, text) in blocks().into_iter().skip(1) {
        if at.section != section {
            at = Example {
                section: section.to_owned(),
                ..Example::default()
            };
        }
        match (word, named(&text)) {
            ("toml", Some((file, _))) => {
                at.rules.insert(file, text);
            }
            ("python", change) => {
                if std::mem::take(&mut shown) {
                    at.change.clear();
                }
                at.change.extend(change);
            }
            (_, _) => {
                shown = true;
                examples.push(Example {
                    section: at.section.clone(),
                    rules: at.rules.clone(),
                    change: at.change.clone(),
                    shown: text,
                });
            }
        }
    }
    examples
}

/// Returns each rule file of the page's examples, once: the page's name, the file's path and its text.
pub(super) fn rule_files() -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for (file, text) in examples().into_iter().flat_map(|example| example.rules) {
        let shown = ("writing-rules.md".to_owned(), file, text);
        if !found.contains(&shown) {
            found.push(shown);
        }
    }
    found
}

/// Runs the check in `folder`, which holds `project`, with the rules of `example` and with `change`; returns the exit and what is printed.
///
/// # Errors
///
/// Where a file cannot be written or taken away, or the program cannot be started.
fn checked(
    (folder, home): (&Path, &Path),
    project: &Files,
    example: &Example,
    change: &Files,
) -> std::io::Result<(Option<i32>, String)> {
    for (file, text) in &example.rules {
        placed(folder, file, text)?;
    }
    let before = |file: &str| project.get(file).map_or("", String::as_str);
    for (file, added) in change {
        placed(folder, file, &format!("{}{added}", before(file)))?;
    }
    let printed = asked(folder, home, &["check", "--base", "HEAD", "--human"])?;
    for file in change.keys() {
        placed(folder, file, before(file))?;
    }
    for file in example.rules.keys() {
        std::fs::remove_file(folder.join(file))?;
    }
    let text = [printed.stdout, printed.stderr].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    Ok((printed.status.code(), text))
}

/// Makes, in a folder of its own named `name`, a repository whose one revision holds the page's project; returns its folder and the user's home.
///
/// # Errors
///
/// Where a file cannot be written, `git` cannot be started, or `git` records no revision.
fn room(name: &str) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf)> {
    let (folder, home) = fresh(name)?;
    let project = project();
    let files: Vec<(&str, &str)> = project
        .iter()
        .map(|(file, text)| (file.as_str(), text.as_str()))
        .collect();
    if !committed(&folder, &home, &files)? {
        return Err(std::io::Error::other("`git` recorded no revision"));
    }
    Ok((folder, home))
}

/// Each example of the page prints what the page shows, and the check refuses the change where the page shows a breach and passes it where it shows none.
///
/// Scenario: the page's project is one revision of a repository; for each example, its rule files and what its change adds stand in the working tree, and the program is asked `check --base HEAD --human`.
///
/// Expected behavior:
/// - the page holds twenty-five examples, in thirteen sections;
/// - the change of two of them touches two files, a package's `__init__.py` and the module that imports from it;
/// - each output holds the lines that the page shows, those with no `…` between them together, and in the page's order;
/// - the check exits `4` where these say `BROKEN`, and `0` elsewhere.
#[test]
fn each_example_of_the_page_on_writing_rules_prints_what_the_page_shows() {
    let (folder, home) = room("writing-rules-shown").unwrap();
    let (project, examples) = (project(), examples());

    let mut wrong = Vec::new();
    for example in &examples {
        let (exit, printed) =
            checked((&folder, &home), &project, example, &example.change).unwrap();
        let expected = if example.shown.contains("BROKEN") {
            4
        } else {
            0
        };
        if exit != Some(expected) || !example.is_in(&printed) {
            let (section, shown) = (&example.section, &example.shown);
            wrong.push(format!(
                "{section}: exit {exit:?}\n{shown}\nis not in\n{printed}"
            ));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let mut sections: Vec<&str> = examples
        .iter()
        .map(|example| example.section.as_str())
        .collect();
    sections.dedup();
    assert_eq!((examples.len(), sections.len()), (25, 13));
    let of_two = examples.iter().filter(|example| example.change.len() == 2);
    assert_eq!(of_two.count(), 2);
}

/// The page's project passes the check under the rules of every example before the change, so that what the page shows is of the change alone; and rules that set an import aside are refused until the change brings it.
///
/// Scenario: for each example of the page whose rules no example before it had, the rules stand in the working tree with no change, and the program is asked `check --base HEAD --human`.
///
/// Expected behavior:
/// - each check exits `0`, but those of the exception and of the accept, which exit `4`, since either matches nothing yet;
/// - there are two of these.
#[test]
fn the_project_of_the_page_on_writing_rules_passes_under_each_rule_before_the_change() {
    let (folder, home) = room("writing-rules-kept").unwrap();
    let project = project();
    let mut examples = examples();
    examples.dedup_by(|after, before| after.rules == before.rules);

    let (mut wrong, mut aside) = (Vec::new(), 0);
    for example in &examples {
        let (exit, printed) = checked((&folder, &home), &project, example, &Files::new()).unwrap();
        aside += usize::from(example.sets_aside());
        let nothing = printed.contains("_matches_nothing at ordy.toml:");
        let expected = if example.sets_aside() { 4 } else { 0 };
        if exit != Some(expected) || nothing != example.sets_aside() {
            wrong.push(format!("{}: exit {exit:?}\n{printed}", example.section));
        }
    }

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(aside, 2);
}

/// Each command that the page gives to see what a rule sees runs as written on the page's project.
///
/// Scenario: each command of the page that a row of a table holds in backticks and that opens with `ordy ` is run by a shell in the page's project.
///
/// Expected behavior:
/// - there are three, `ordy query`, `ordy why` and `ordy check`, and each exits `0`;
/// - the first names the one file that its glob names, the second the import of `sqlite3`, and the third passes.
#[test]
fn each_command_of_the_page_on_writing_rules_runs_as_written() {
    let (folder, home) = room("writing-rules-asked").unwrap();
    let rows = PAGE.lines().filter(|line| line.starts_with('|'));
    let lines: Vec<&str> = rows
        .filter_map(|row| row.split('`').find(|cell| cell.starts_with("ordy ")))
        .collect();

    let printed: Vec<(Option<i32>, String)> = lines
        .iter()
        .map(|line| as_written(line, &folder, &home))
        .map(|output| {
            let text = String::from_utf8_lossy(&output.stdout).into_owned();
            (output.status.code(), text)
        })
        .collect();

    let exits: Vec<Option<i32>> = printed.iter().map(|(exit, _)| *exit).collect();
    assert_eq!(exits, [Some(0); 3], "{lines:?}: {printed:?}");
    let said = [
        "\n  shop/store/api.py\n",
        "shop/store/tables.py:1 -> ext:sqlite3",
        "\npassed\n",
    ];
    for ((_, printed), said) in printed.iter().zip(said) {
        assert!(printed.contains(said), "{printed}");
    }
}
