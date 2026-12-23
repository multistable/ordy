// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contract files of four projects of the corpus, each checked on the graph that import-linter 2.15 built of the project on grimp 3.20, as written and in two planted readings, held to what import-linter answered.

use std::collections::BTreeSet;

use graph::{Graph, Head, InTurn, Spread};
use ordy_compat::{Given, Verdict, check_modules, options};

use super::cases::{Listed, built};

/// What import-linter answered of one contract: its verdict, its pairs,
/// the imports nominated to break its cycles, how many imports its
/// ignored imports left out, and the children of its containers that no
/// layer declares.
#[derive(Debug, Default, PartialEq, Eq)]
struct Answer {
    /// `kept`, `broken` or `invalid`.
    verdict: String,
    /// The pairs, importer and imported.
    pairs: BTreeSet<(String, String)>,
    /// The nominated imports: package, importer, imported and how many, as a list.
    cycles: Vec<(String, String, String, usize)>,
    /// How many imports its ignored imports left out.
    ignored: Option<usize>,
    /// The undeclared children, where it is exhaustive.
    undeclared: BTreeSet<String>,
}

/// One reading of a project's contracts: its label, its contract file and
/// each contract's answer, in order.
pub(super) struct Run {
    /// Its label.
    pub(super) label: String,
    /// Its contract file, in the INI form.
    pub(super) file: String,
    /// Each contract's answer.
    answers: Vec<Answer>,
}

/// Returns the graph and the runs of `text`.
#[expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a case file that does not read as the recorder writes it fails the test, as an assertion does: only the tests read it"
)]
pub(super) fn read(text: &str) -> (Listed, Vec<Run>) {
    let mut modules = Listed::default();
    let mut runs: Vec<Run> = Vec::new();
    let mut in_graph = false;
    for line in text.lines() {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let two = || {
            let (a, b) = rest.split_once(' ').unwrap();
            (a.to_owned(), b.to_owned())
        };
        match (in_graph, word) {
            (_, "graph") => in_graph = true,
            (true, "module") => modules.modules.push(rest.to_owned()),
            (true, "external") => modules.externals.push(rest.to_owned()),
            (true, "import") => modules.imports.push(two()),
            (true, "end") => in_graph = false,
            (false, "run") => runs.push(Run {
                label: rest.to_owned(),
                file: String::new(),
                answers: Vec::new(),
            }),
            (false, "|") => {
                let run = runs.last_mut().unwrap();
                run.file.push_str(rest);
                run.file.push('\n');
            }
            (false, "contract") => runs.last_mut().unwrap().answers.push(Answer {
                verdict: rest.to_owned(),
                ..Answer::default()
            }),
            (false, "pair") => {
                let answer = runs.last_mut().unwrap().answers.last_mut().unwrap();
                answer.pairs.insert(two());
            }
            (false, "cycle") => {
                let parts: Vec<&str> = rest.split(' ').collect();
                let answer = runs.last_mut().unwrap().answers.last_mut().unwrap();
                answer.cycles.push((
                    parts[0].to_owned(),
                    parts[1].to_owned(),
                    parts[2].to_owned(),
                    parts[3].parse().unwrap(),
                ));
            }
            (false, "ignored") => {
                let answer = runs.last_mut().unwrap().answers.last_mut().unwrap();
                answer.ignored = Some(rest.parse().unwrap());
            }
            (false, "undeclared") => {
                let answer = runs.last_mut().unwrap().answers.last_mut().unwrap();
                answer.undeclared.insert(rest.to_owned());
            }
            (false, "end") => {}
            _ => panic!("unknown line: {line}"),
        }
    }
    (modules, runs)
}

/// Returns how each run of the project's cases in `text` differs from
/// what import-linter 2.15 answered, an empty list where none does, and
/// how many pairs and nominated imports are held.
#[expect(
    clippy::unwrap_used,
    reason = "a case file that does not read as the recorder writes it fails the test, as an assertion does: only the tests read it"
)]
fn differing(text: &str) -> (Vec<String>, usize) {
    let (modules, runs) = read(text);
    let snapshot = built(&modules);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut differing = Vec::new();
    let mut found = 0;
    for run in runs {
        let read = options(&Given::Ini(run.file.clone())).unwrap().unwrap();
        let report = check_modules(&graph, &read, &InTurn).unwrap();
        assert_eq!(report.contracts.len(), run.answers.len(), "{}", run.label);
        for (checked, answer) in report.contracts.iter().zip(&run.answers) {
            let verdict = match &checked.verdict {
                Verdict::Kept => "kept",
                Verdict::Broken => "broken",
                Verdict::NotJudged(_) => "invalid",
            };
            let got = Answer {
                verdict: verdict.to_owned(),
                pairs: checked
                    .pairs
                    .iter()
                    .map(|pair| (pair.importer.clone(), pair.imported.clone()))
                    .collect(),
                cycles: checked
                    .cycles
                    .iter()
                    .map(|cycle| {
                        (
                            cycle.package.clone(),
                            cycle.importer.clone(),
                            cycle.imported.clone(),
                            cycle.imports.len(),
                        )
                    })
                    .collect(),
                ignored: (verdict != "invalid").then_some(checked.ignored),
                undeclared: checked.undeclared.iter().cloned().collect(),
            };
            let expected = Answer {
                verdict: answer.verdict.clone(),
                pairs: answer.pairs.clone(),
                cycles: {
                    let mut reported = answer.cycles.clone();
                    reported.sort();
                    reported
                },
                ignored: answer.ignored,
                undeclared: answer.undeclared.clone(),
            };
            found += expected.pairs.len() + expected.cycles.len();
            if got != expected {
                differing.push(format!(
                    "{} {}: import-linter {answer:?}, compat {got:?} {:?}",
                    run.label, checked.name, checked.verdict
                ));
            }
        }
    }
    (differing, found)
}

/// kopf's contracts are judged as import-linter 2.15 judged them, as written, without their ignored imports, and turned around.
///
/// Scenario: the graph that import-linter built of kopf, its `.importlinter` written back from what import-linter read of it, and the same contracts with no ignored imports, then with each `layers` contract's layers in the reverse order and each `forbidden` contract's sources and targets swapped; each read and checked.
///
/// Expected behavior:
/// - each contract of each reading is kept, broken or not judged where import-linter kept it, broke it or refused it, its custom type among them;
/// - each broken one is broken by the same pairs, and each leaves out as many ignored imports;
/// - the readings break contracts by some pairs, so that the pairs are held.
#[test]
fn kopf_s_contracts_are_judged_as_import_linter_judged_them() {
    let (differing, found) = differing(include_str!("../corpus/kopf.cases"));

    assert_eq!(differing, Vec::<String>::new());
    assert!(found > 0);
}

/// kopf's contracts with their ignored imports under the name of 2.18 are judged as under the name of 2.15, as import-linter 2.18 judges them.
///
/// Scenario: kopf's cases, each `ignore_imports` of each reading written `ignored_imports`; each read and checked.
///
/// Expected behavior:
/// - each contract of each reading is judged as import-linter 2.15 judged it under the old name, each leaving out as many ignored imports, as 2.18 does on kopf's tree.
#[test]
fn kopf_s_contracts_under_the_new_name_are_judged_as_under_the_old() {
    let cases = include_str!("../corpus/kopf.cases").replace("ignore_imports", "ignored_imports");

    let (differing, found) = differing(&cases);

    assert_eq!(differing, Vec::<String>::new());
    assert!(found > 0);
    assert!(cases.contains("| ignored_imports ="));
}

/// usethis's contracts are judged as import-linter 2.15 judged them, as written, without their ignored imports, and turned around, its exhaustive ones among them.
///
/// Scenario: the graph that import-linter built of usethis, its `.importlinter` as import-linter read it, and the same contracts with no ignored imports, then turned around, and then turned around and not exhaustive; each read and checked.
///
/// Expected behavior:
/// - each contract of each reading is kept, broken or not judged where import-linter kept it, broke it or refused it, each exhaustive `layers` contract among them, which leaves no child undeclared, as in 2.15;
/// - each broken one is broken by the same pairs, or nominates the same imports between the same children, each once and in the order of import-linter's report, and each leaves out as many ignored imports;
/// - the readings break contracts by some pairs, so that the pairs are held.
#[test]
fn usethis_s_contracts_are_judged_as_import_linter_judged_them() {
    let (differing, found) = differing(include_str!("../corpus/usethis.cases"));

    assert_eq!(differing, Vec::<String>::new());
    assert!(found > 0);
}

/// wemake-python-styleguide's contracts are judged as import-linter 2.15 judged them, as written, without their ignored imports, and turned around.
///
/// Scenario: the graph that import-linter built of wemake-python-styleguide, its `.importlinter` as import-linter read it, and the same contracts with no ignored imports, and then turned around; each read and checked.
///
/// Expected behavior:
/// - each contract of each reading is kept, broken or not judged where import-linter kept it, broke it or refused it;
/// - each broken one is broken by the same pairs, and each leaves out as many ignored imports, those into an external package among them;
/// - the readings break contracts by some pairs, so that the pairs are held.
#[test]
fn wemake_s_contracts_are_judged_as_import_linter_judged_them() {
    let (differing, found) = differing(include_str!("../corpus/wemake.cases"));

    assert_eq!(differing, Vec::<String>::new());
    assert!(found > 0);
}

/// kedro's contracts, from its `pyproject.toml`, are judged as import-linter 2.15 judged them, as written, without their ignored imports, and turned around.
///
/// Scenario: the graph that import-linter built of kedro, the contracts of its `pyproject.toml` written as an INI file, each under the slug of its name since none has an id, and the same contracts with no ignored imports, and then turned around; each read and checked.
///
/// Expected behavior:
/// - each contract of each reading is kept, broken or not judged where import-linter kept it, broke it or refused it;
/// - each broken one is broken by the same pairs, and each leaves out as many ignored imports;
/// - the readings break contracts by some pairs, so that the pairs are held.
#[test]
fn kedro_s_contracts_are_judged_as_import_linter_judged_them() {
    let (differing, found) = differing(include_str!("../corpus/kedro.cases"));

    assert_eq!(differing, Vec::<String>::new());
    assert!(found > 0);
}

/// Runs each piece from the last to the first, and gives what each gave at
/// its place.
struct Backwards;

impl Spread for Backwards {
    fn width(&self) -> usize {
        2
    }

    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U> {
        let mut given: Vec<U> = items.iter().rev().map(one).collect();
        given.reverse();
        given
    }
}

/// A report is the same whichever order the pieces of its check run in.
///
/// Scenario: kopf's and usethis's cases; each run's contracts checked with each piece in turn, and again with each piece run from the last to the first.
///
/// Expected behavior:
/// - each run gives the same report both ways, contract by contract, pair by pair and chain by chain;
/// - the runs break contracts by some pairs, so that pairs and chains are compared.
#[test]
fn a_report_is_the_same_whichever_order_its_pieces_run_in() {
    let projects = [
        include_str!("../corpus/kopf.cases"),
        include_str!("../corpus/usethis.cases"),
    ];
    let mut pairs = 0;
    for text in projects {
        let (modules, runs) = read(text);
        let snapshot = built(&modules);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for run in runs {
            let read = options(&Given::Ini(run.file.clone())).unwrap().unwrap();
            let in_turn = check_modules(&graph, &read, &InTurn).unwrap();
            let backwards = check_modules(&graph, &read, &Backwards).unwrap();
            assert_eq!(in_turn, backwards, "{}", run.label);
            pairs += in_turn
                .contracts
                .iter()
                .map(|checked| checked.pairs.len())
                .sum::<usize>();
        }
    }
    assert!(pairs > 0);
}
