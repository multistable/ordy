// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line that the comparer takes.

/// The command line, in one sentence for a person: its two comparisons.
pub const USAGE: &str = "usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>] [--root <folder>]... | replay verdicts --oracle compatible <compat's answers> <records> --translation <migrations> [--explained <explanations>] [--root <folder>]... | replay decisions <the oracle's decisions> <records> [--explained <explanations>]";

/// The files of a comparison: the file of each side, the migrations that the records are folded by where the oracle is compat's, the explanations when given, and the codebase's roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The path of the oracle's file: import-linter's verdicts, or compat's answers where `translation` is given.
    pub oracle: String,
    /// The path of the file of records.
    pub records: String,
    /// The path of the file of explanations, when one is given.
    pub explained: Option<String>,
    /// The path of the migrations that the records are folded by, where the oracle is compat's own answers (`--oracle compatible`), which `--translation` gives; none where the oracle is import-linter's verdicts.
    pub translation: Option<String>,
    /// Each root of the codebase that `--root` gives, in the order given: the path of a folder from the codebase's top, or `.` for the top. None given stands for the top alone.
    pub roots: Vec<String>,
}

/// The files of a comparison of decisions: the oracle's decisions, the records, and the explanations when given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionFiles {
    /// The path of the file of the oracle's decisions.
    pub oracle: String,
    /// The path of the file of decisions' records.
    pub records: String,
    /// The path of the file of explanations, when one is given.
    pub explained: Option<String>,
}

/// What the command line asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// The usage: a word of the command line is `--help` or `-h`.
    Usage,
    /// A comparison of import-linter's verdicts with records.
    Verdicts(Files),
    /// A comparison of an oracle's decisions with decisions' records.
    Decisions(DecisionFiles),
}

/// Returns what `words`, the words after the program's name, ask, or `None` for a command line that the comparer does not take.
///
/// `--help` or `-h`, anywhere on the command line, asks for the usage and
/// nothing else. After `verdicts` and its two files, `--explained` with
/// its file may stand once, and `--root` with its folder any number of
/// times, in any order. `verdicts --oracle compatible` and its two files
/// take the same, and `--translation` with its file, once, which they
/// need. After `decisions` and its two files,
/// `--explained` with its file may stand once, and nothing else.
#[must_use]
pub fn parse(words: &[String]) -> Option<Asked> {
    if words.iter().any(|word| word == "--help" || word == "-h") {
        return Some(Asked::Usage);
    }
    let [command, rest @ ..] = words else {
        return None;
    };
    if command == "decisions" {
        let [oracle, records, options @ ..] = rest else {
            return None;
        };
        let explained = match options {
            [] => None,
            [flag, file] if flag == "--explained" => Some(file.clone()),
            _ => return None,
        };
        return Some(Asked::Decisions(DecisionFiles {
            oracle: oracle.clone(),
            records: records.clone(),
            explained,
        }));
    }
    if command != "verdicts" {
        return None;
    }
    let (compatible, rest) = match rest {
        [flag, kind, rest @ ..] if flag == "--oracle" && kind == "compatible" => (true, rest),
        _ => (false, rest),
    };
    let [oracle, records, options @ ..] = rest else {
        return None;
    };
    let mut files = Files {
        oracle: oracle.clone(),
        records: records.clone(),
        explained: None,
        translation: None,
        roots: Vec::new(),
    };
    for option in options.chunks(2) {
        match option {
            [flag, file] if flag == "--explained" && files.explained.is_none() => {
                files.explained = Some(file.clone());
            }
            [flag, file]
                if flag == "--translation" && compatible && files.translation.is_none() =>
            {
                files.translation = Some(file.clone());
            }
            [flag, folder] if flag == "--root" => files.roots.push(folder.clone()),
            _ => return None,
        }
    }
    (compatible == files.translation.is_some()).then_some(Asked::Verdicts(files))
}
