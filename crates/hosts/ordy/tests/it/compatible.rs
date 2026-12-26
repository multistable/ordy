// SPDX-License-Identifier: MIT OR Apache-2.0
//! The compatible reading over trees that `git` made: each tree under `trees/`, recorded with import-linter 2.15's answers on grimp 3.20 run on it, is checked by the program with `--compat`, through the build of its graph, and answered as 2.15 answered it, save where the case states that it differs and why.
//!
//! A case is a block of lines: `case` and its name; `path`, each folder on
//! Python's path when 2.15 ran, which the tree's projects give the program
//! as its roots; `config`, the file that `--config` names; `unseen`, how many
//! files import-linter does not see for want of an `__init__.py` and each folder
//! that lacks one, where there are any; `file` and its
//! path, then its lines, each after `|`, and `noeol` where its last line
//! ends with no line feed; then `refused` and 2.15's words, or each
//! contract: `contract`, its id and its verdict, `why` where it was not
//! judged, each `pair` with its importer, its imported and the length of
//! its shortest chain, each `cycle`, each `undeclared` module, `ignored`,
//! each `warning` that the program gives, which 2.15 gives for an ignored
//! import alone, and `differs` with the program's verdict and `because`; and `end`.

mod dead;
mod guards;
mod owed;
mod unread;

use std::path::Path;

use formats::Outcome;

use crate::lines::{committed, git};
use crate::profile::{fresh, ran};

/// The recorded cases, each file with its name.
const TREES: [(&str, &str); 14] = [
    ("names", include_str!("trees/names.cases")),
    ("portions", include_str!("trees/portions.cases")),
    ("folders", include_str!("trees/folders.cases")),
    ("outside", include_str!("trees/outside.cases")),
    ("external", include_str!("trees/external.cases")),
    ("refused", include_str!("trees/refused.cases")),
    ("cuts", include_str!("trees/cuts.cases")),
    ("missing", include_str!("trees/missing.cases")),
    ("chains", include_str!("trees/chains.cases")),
    ("exhaustive", include_str!("trees/exhaustive.cases")),
    ("pytest", include_str!("trees/pytest.cases")),
    ("basedirs", include_str!("trees/basedirs.cases")),
    ("strings", include_str!("trees/strings.cases")),
    ("dead", include_str!("trees/dead.cases")),
];

/// One contract's answer, as a case records it.
#[derive(Debug, Default)]
struct Answer {
    /// Its id, empty where 2.15 gave none.
    id: String,
    /// 2.15's verdict.
    verdict: String,
    /// 2.15's words, where it did not judge it.
    why: Option<String>,
    /// Each pair: its importer, its imported and, where 2.15 gave chains, the length of its shortest, one space apart.
    pairs: Vec<String>,
    /// Each nominated import: its package, its importer, its imported and how many module imports it holds.
    cycles: Vec<String>,
    /// Each module that it leaves undeclared, in the order of their names.
    undeclared: Vec<String>,
    /// How many imports its ignored imports left out.
    ignored: u64,
    /// Each warning that the program gives of it.
    warnings: Vec<String>,
    /// The program's own verdict, where it differs from 2.15's.
    differs: Option<String>,
}

/// One recorded tree.
#[derive(Debug, Default)]
struct Case {
    /// Its name.
    name: String,
    /// The file that `--config` names.
    config: Option<String>,
    /// How many files import-linter does not see, and the folders that lack an `__init__.py`.
    unseen: Vec<String>,
    /// Its files, each with its text.
    files: Vec<(String, String)>,
    /// 2.15's words, where it refused the whole run.
    refused: Option<String>,
    /// Each contract's answer, in the order of the file.
    contracts: Vec<Answer>,
}

/// Returns the cases of `text`.
fn cases(text: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut case = Case::default();
    for line in text.lines() {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let contract = case.contracts.last_mut();
        match (word, contract) {
            ("case", _) => rest.clone_into(&mut case.name),
            ("config", _) => case.config = Some(rest.to_owned()),
            ("unseen", _) => case.unseen = rest.split(' ').map(str::to_owned).collect(),
            ("file", _) => case.files.push((rest.to_owned(), String::new())),
            ("|", _) => {
                if let Some((_, text)) = case.files.last_mut() {
                    text.push_str(line.strip_prefix("| ").unwrap_or_default());
                    text.push('\n');
                }
            }
            ("noeol", _) => {
                if let Some((_, text)) = case.files.last_mut() {
                    text.pop();
                }
            }
            ("refused", _) => case.refused = Some(rest.to_owned()),
            ("contract", _) => {
                let (id, verdict) = rest.rsplit_once(' ').unwrap_or(("", rest));
                case.contracts.push(Answer {
                    id: id.to_owned(),
                    verdict: verdict.to_owned(),
                    ..Answer::default()
                });
            }
            ("why", Some(contract)) => contract.why = Some(rest.to_owned()),
            ("pair", Some(contract)) => contract.pairs.push(rest.to_owned()),
            ("cycle", Some(contract)) => contract.cycles.push(rest.to_owned()),
            ("undeclared", Some(contract)) => contract.undeclared.push(rest.to_owned()),
            ("ignored", Some(contract)) => contract.ignored = rest.parse().unwrap_or(u64::MAX),
            ("warning", Some(contract)) => contract.warnings.push(rest.to_owned()),
            ("differs", Some(contract)) => contract.differs = Some(rest.to_owned()),
            ("end", _) => cases.push(std::mem::take(&mut case)),
            _ => {}
        }
    }
    cases
}

/// Makes `case`'s tree at `folder`, a repository whose working tree holds its files, as the user whose home is `home`, and returns whether `git` made it.
///
/// # Errors
///
/// Where a file cannot be written, or `git` cannot be started.
fn made(case: &Case, folder: &Path, home: &Path) -> std::io::Result<bool> {
    for (path, text) in &case.files {
        let file = folder.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, text)?;
    }
    git(folder, home, &["init", "-q"])
}

/// Returns how `program` answers `case`, of the file `file` of `trees/`, otherwise than the case records, each difference a line under the case's name.
///
/// # Errors
///
/// Where the case's folder or files cannot be made, or `git` or the program cannot be started.
fn answered(file: &str, case: &Case, program: &str) -> std::io::Result<Vec<String>> {
    let (folder, home) = fresh(&format!("compatible-{}", case.name))?;
    let under = |difference: String| format!("{file}/{}: {difference}", case.name);
    if !made(case, &folder, &home)? {
        return Ok(vec![under("`git init` made no repository".to_owned())]);
    }
    let mut words = vec!["check".to_owned(), "--compat".to_owned()];
    if let Some(config) = &case.config {
        words.extend(["--config".to_owned(), config.clone()]);
    }
    let printed = ran(program, &words, &folder, &[("HOME", home.as_path())])?;
    let line = String::from_utf8_lossy(&printed.stdout);
    Ok(differences(case, &line).into_iter().map(under).collect())
}

/// What the program answered of a contract, in the terms of a case's record.
struct Judged {
    /// Its verdict.
    verdict: String,
    /// Why it was not judged, and empty where it was judged.
    why: String,
    /// Each pair, its importer, its imported and the length of its shortest chain, one space apart, sorted.
    pairs: Vec<String>,
    /// Each nominated import, its package, its importer, its imported and how many imports it stands for, one space apart, in the program's order.
    cycles: Vec<String>,
    /// Each module that it leaves undeclared, in the program's order.
    undeclared: Vec<String>,
    /// How many of its imports it ignored.
    ignored: Option<u64>,
    /// Each warning, in the program's order.
    warnings: Vec<String>,
}

/// Returns how the program's refusal or result, `outcome`, differs from 2.15's where either refused, 2.15 with the words `refused`: none where both refused and the program's `why` opens 2.15's words, which it may cut.
fn refused_differences(outcome: &Outcome, refused: Option<&str>) -> Vec<String> {
    match (outcome, refused) {
        (Outcome::Refusal { refusal, .. }, Some(words)) => {
            let why = refusal.details().get("why").and_then(|why| why.as_str());
            let said = why.map(|why| why.trim_end_matches('…'));
            match said {
                Some(said) if !said.is_empty() && words.starts_with(said) => Vec::new(),
                _ => vec![format!("refused {why:?}, and 2.15 refused `{words}`")],
            }
        }
        (Outcome::Refusal { refusal, .. }, None) => {
            vec![format!("refused `{}`, and 2.15 judged", refusal.reason())]
        }
        (Outcome::Result { .. }, Some(words)) => {
            vec![format!("judged, and 2.15 refused `{words}`")]
        }
        (Outcome::Result { .. }, None) => Vec::new(),
    }
}

/// Returns how the program's answer, `printed`, differs from `case`'s record, each difference a line; none where it answers as recorded.
fn differences(case: &Case, printed: &str) -> Vec<String> {
    let Ok(output) = formats::Output::read(printed) else {
        return vec![format!("no line: {printed}")];
    };
    let result = match (output.outcome(), &case.refused) {
        (Outcome::Result { result, .. }, None) => result,
        (outcome, refused) => return refused_differences(outcome, refused.as_deref()),
    };
    let contracts = result["contracts"].as_array();
    let judged: Vec<Judged> = contracts
        .into_iter()
        .flatten()
        .map(|contract| {
            let text = |key: &str| contract[key].as_str().unwrap_or_default().to_owned();
            let items = |key: &str| contract[key].as_array().cloned().unwrap_or_default();
            let mut pairs: Vec<String> = items("pairs")
                .iter()
                .map(|pair| {
                    let chains = pair["chains"].as_array().into_iter().flatten();
                    let lengths = chains.filter_map(|chain| chain.as_array()?.len().checked_sub(1));
                    let named = format!(
                        "{} {}",
                        pair["importer"].as_str().unwrap_or_default(),
                        pair["imported"].as_str().unwrap_or_default()
                    );
                    match lengths.min() {
                        Some(length) => format!("{named} {length}"),
                        None => named,
                    }
                })
                .collect();
            pairs.sort();
            let cycles = items("cycles")
                .iter()
                .map(|cycle| {
                    let name = |key: &str| cycle[key].as_str().unwrap_or_default().to_owned();
                    let imports = cycle["imports"].as_array().map_or(0, Vec::len);
                    format!(
                        "{} {} {} {imports}",
                        name("package"),
                        name("importer"),
                        name("imported")
                    )
                })
                .collect();
            let texts = |key: &str| -> Vec<String> {
                let items = items(key).into_iter();
                let texts = items.map(|item| item.as_str().unwrap_or_default().to_owned());
                texts.collect()
            };
            Judged {
                verdict: text("verdict"),
                why: text("why"),
                pairs,
                cycles,
                undeclared: texts("undeclared"),
                ignored: contract["ignored"].as_u64(),
                warnings: texts("warnings"),
            }
        })
        .collect();
    if judged.len() != case.contracts.len() {
        return vec![format!(
            "{} contracts, and 2.15 judged {}",
            judged.len(),
            case.contracts.len()
        )];
    }
    let compared = case.contracts.iter().zip(&judged);
    let compared = compared.filter_map(|(answer, judged)| compared_with(answer, judged));
    compared.chain(unseen(case, &result["unseen"])).collect()
}

/// Returns how what the program says that import-linter does not see, `said`, differs from what `case` records, as a line; none where it says the same.
fn unseen(case: &Case, said: &serde_json::Value) -> Option<String> {
    let files = said["files"].as_u64().filter(|files| *files > 0);
    let folders = said["folders"].as_array().into_iter().flatten();
    let folders = folders.map(|folder| folder.as_str().unwrap_or_default().to_owned());
    let said: Vec<String> = files
        .map(|files| files.to_string())
        .into_iter()
        .chain(folders)
        .collect();
    (said != case.unseen).then(|| {
        format!(
            "unseen {}, and the case states {:?}",
            said.join(" "),
            case.unseen
        )
    })
}

/// Returns how the program's answer of a contract, `judged`, differs from 2.15's, `answer`, as a line; none where it answers as 2.15 did, or with the verdict that the case states where it states that the two differ.
fn compared_with(answer: &Answer, judged: &Judged) -> Option<String> {
    let (id, verdict) = (&answer.id, &judged.verdict);
    if let Some(own) = &answer.differs {
        return (verdict != own)
            .then(|| format!("{id}: {verdict}, and the case states that it is {own}"));
    }
    if *verdict != answer.verdict {
        return Some(format!("{id}: {verdict}, and 2.15 said {}", answer.verdict));
    }
    if let Some(why) = &answer.why {
        let said = judged.why.contains(why.as_str());
        return (!said).then(|| format!("{id}: `{}`, and 2.15 said `{why}`", judged.why));
    }
    if judged.warnings != answer.warnings {
        return Some(format!(
            "{id}: warned of {:?}, and the case states {:?}",
            judged.warnings, answer.warnings
        ));
    }
    let mut recorded = answer.pairs.clone();
    recorded.sort();
    let same = judged.pairs == recorded
        && judged.cycles == answer.cycles
        && judged.undeclared == answer.undeclared
        && judged.ignored == Some(answer.ignored);
    (!same).then(|| {
        format!(
            "{id}: {:?} {:?} {:?} {:?}, and 2.15 said {recorded:?} {:?} {:?} {}",
            judged.pairs,
            judged.cycles,
            judged.undeclared,
            judged.ignored,
            answer.cycles,
            answer.undeclared,
            answer.ignored
        )
    })
}

/// Returns the result that `printed`, the program's output, carries, or what it printed where it carries none.
///
/// # Errors
///
/// What it printed.
fn result(printed: &std::process::Output) -> Result<serde_json::Value, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    match formats::Output::read(&line)
        .as_ref()
        .map(formats::Output::outcome)
    {
        Ok(Outcome::Result { result, .. }) => Ok(serde_json::json!(result)),
        _ => Err(line),
    }
}

/// Returns what `program` answers natively of each contract of `case`, by the rules that its migration writes and a check then judges: the contract's id, and the verdict of its rules, `not_migrated` where it has none; and then each fault that the check finds in what was written, by its word.
///
/// # Errors
///
/// Where the case's folder or files cannot be made, or `git` or the program cannot be started.
fn migrated(case: &Case, program: &str) -> std::io::Result<Vec<String>> {
    let (folder, home) = fresh(&format!("migrated-{}", case.name))?;
    let files = case.files.iter();
    let files: Vec<(&str, &str)> = files
        .map(|(at, text)| (at.as_str(), text.as_str()))
        .collect();
    if !committed(&folder, &home, &files)? {
        return Ok(vec!["`git` made no repository".to_owned()]);
    }
    let asked = |words: &[&str]| ran(program, words, &folder, &[("HOME", home.as_path())]);
    let written = asked(&["rules", "migrate"])?;
    let checked = asked(&["check", "--base", "HEAD"])?;
    let (written, checked) = match (result(&written), result(&checked)) {
        (Ok(written), Ok(checked)) => (written, checked),
        (Err(line), _) | (_, Err(line)) => return Ok(vec![line]),
    };
    let items = |value: &serde_json::Value, at: &str| {
        let list = value.pointer(at).and_then(serde_json::Value::as_array);
        list.cloned().unwrap_or_default()
    };
    let judged = items(&checked, "/rules/rules");
    let broken = |rule: &serde_json::Value| {
        let mut held = judged.iter().filter(|held| held["id"] == *rule);
        held.any(|held| held["verdict"] == "broken")
    };
    let contracts = items(&written, "/contracts/contracts");
    let contracts = contracts.iter().map(|contract| {
        let rules = items(contract, "/rules");
        let verdict = match (rules.is_empty(), rules.iter().any(broken)) {
            (true, _) => "not_migrated",
            (false, true) => "broken",
            (false, false) => "kept",
        };
        format!("{} {verdict}", contract["id"].as_str().unwrap_or_default())
    });
    let faults = items(&checked, "/declarations/findings");
    let faults = faults
        .iter()
        .map(|fault| format!("fault {}", fault["says"]));
    let mut answers: Vec<String> = contracts.chain(faults).collect();
    answers.sort();
    Ok(answers)
}

/// The rules that a migration writes of a contract on an external package that the tree itself holds have the verdict that the contract has.
///
/// Scenario: each tree of `outside.cases`, a repository whose one revision holds its files, is migrated by the program, and what it wrote is judged by `ordy check`.
///
/// Expected behavior:
/// - each contract is broken by its rules where the program reads it broken, as import-linter 2.15 does, and kept by them where it reads it kept, on the same tree;
/// - none is migrated of those that are not judged, and of the one that forbids a package inside the root package's folder;
/// - the check finds no fault in what was written.
#[test]
fn the_rules_written_on_a_package_of_the_tree_have_the_verdicts_of_its_contracts() {
    let program = env!("CARGO_BIN_EXE_ordy");
    let recorded = cases(include_str!("trees/outside.cases"));

    let found: Vec<Vec<String>> = std::thread::scope(|scope| {
        let runs: Vec<_> = recorded
            .iter()
            .map(|case| scope.spawn(move || migrated(case, program)))
            .collect();
        runs.into_iter()
            .map(|run| run.join().unwrap().unwrap())
            .collect()
    });

    let unsaid = ["one not_judged", "t not_judged", "vendored broken"];
    let wanted = recorded.iter().map(|case| {
        let mut answers: Vec<String> = case
            .contracts
            .iter()
            .map(|answer| {
                let verdict = answer.differs.as_ref().unwrap_or(&answer.verdict);
                let own = format!("{} {verdict}", answer.id);
                if unsaid.contains(&own.as_str()) {
                    format!("{} not_migrated", answer.id)
                } else {
                    own
                }
            })
            .collect();
        answers.sort();
        answers
    });
    let wanted: Vec<Vec<String>> = wanted.collect();
    assert_eq!(found.len(), 13);
    assert_eq!(found, wanted);
}

/// Every recorded tree is answered as import-linter 2.15 answered it on grimp 3.20, save where its case states the difference and why.
///
/// Scenario: for each case of the fourteen files under `trees/`, on a thread of its own, the tree's files are written in a folder of its own, which `git init` makes a repository, and the program is run in it as `ordy check --compat`, with `--config` where the case names a file, reading the working tree.
///
/// Expected behavior:
/// - each repository is made;
/// - each run prints one line;
/// - a run that 2.15 refused is refused, its `why` 2.15's words, cut where the line cuts a value;
/// - each other run is a result with as many contracts as 2.15 judged, in the same order;
/// - each contract has 2.15's verdict, its words where it was not judged, and otherwise its pairs, each with the length of its shortest chain, its nominated imports, as a list in the order recorded, its undeclared modules, in the order of their names, and its count of ignored imports, with the warnings that the case states and no other;
/// - a contract whose case states that it differs has the verdict that the case states.
#[test]
fn every_recorded_tree_is_answered_as_import_linter_answered_it() {
    let program = env!("CARGO_BIN_EXE_ordy");
    let recorded: Vec<(&str, Case)> = TREES
        .iter()
        .flat_map(|(file, text)| cases(text).into_iter().map(move |case| (*file, case)))
        .collect();

    let found: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = recorded
            .iter()
            .map(|(file, case)| scope.spawn(move || answered(file, case, program)))
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().unwrap().unwrap())
            .collect()
    });

    assert_eq!(recorded.len(), 112);
    assert!(found.is_empty(), "{found:#?}");
}
