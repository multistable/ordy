// SPDX-License-Identifier: MIT OR Apache-2.0
//! The second layers of the cases `docs/spec/cases/u13-a-package-over-two-roots.md` and `docs/spec/cases/u14-a-name-that-two-projects-hold.md`: their two forbids declared in a root file, each line run by the program over the history that the case states, and each declared rule's breaches and verdict held to the first layer's; of `docs/spec/cases/u12-a-small-library.md`, whose layers one `[[units]]` declares; and of `docs/spec/cases/u02-layered-monorepo.md`, said once by a template, a match and a local file.

use std::collections::BTreeMap;

use formats::{Record, Verdict};
use toml::de::DeTable;

use super::layers::{Breach, judged};
use crate::checked::recorded;
use crate::profile::fresh;
use crate::stated::{answered, at, block, made, tables, text};

/// The case of one package over two roots.
const TWO_ROOTS: &str =
    include_str!("../../../../../../../docs/spec/cases/u13-a-package-over-two-roots.md");

/// The case of one name that two projects hold.
const ONE_NAME: &str =
    include_str!("../../../../../../../docs/spec/cases/u14-a-name-that-two-projects-hold.md");

/// The case of a layered monorepo.
const LAYERED: &str = include_str!("../../../../../../../docs/spec/cases/u02-layered-monorepo.md");

/// The case of a small library of one package.
const SMALL_LIBRARY: &str =
    include_str!("../../../../../../../docs/spec/cases/u12-a-small-library.md");

/// Returns the id that a root file gives the first layer's rule `id`: the same, with `-` for each `/`, since a declared rule's id is one part.
fn declared(id: &str) -> String {
    id.replace('/', "-")
}

/// Returns the verdict that a first layer writes as `verdict`.
fn verdict(verdict: &str) -> Option<Verdict> {
    match verdict {
        "kept" => Some(Verdict::Kept),
        "possibly broken" => Some(Verdict::PossiblyBroken),
        "broken" => Some(Verdict::Broken),
        _ => None,
    }
}

/// Returns each rule of the first layer `layer` by the id that a root file gives it, with the verdict that the layer records of it.
fn verdicts(layer: &DeTable<'_>) -> Result<BTreeMap<String, Option<Verdict>>, String> {
    tables(at(layer, "judged")?)?
        .into_iter()
        .map(|judgment| {
            let rule = text(at(judgment, "rule")?)?;
            let said = text(at(judgment, "verdict")?)?;
            Ok((declared(rule), verdict(said)))
        })
        .collect()
}

/// Returns each declared rule of `record` by its id, with its breaches, new and owed, each as the first layer writes one, in order.
fn found(record: &Record) -> BTreeMap<String, Vec<Breach>> {
    let owed = record.owed.as_ref().map_or(&[][..], |owed| owed.items());
    let mut found: BTreeMap<String, Vec<Breach>> = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.declared.is_some())
        .map(|rule| (rule.id.clone(), Vec::new()))
        .collect();
    for finding in record.findings.items().iter().chain(owed) {
        let Some(breaches) = found.get_mut(&finding.code) else {
            continue;
        };
        let certainty = match finding.verdict {
            Verdict::PossiblyBroken => "possible",
            Verdict::Kept | Verdict::Broken | Verdict::NotJudged => "certain",
        };
        let route = super::route(finding).into_iter().map(str::to_owned);
        let part = |at: usize| finding.fingerprint.get(at).cloned().unwrap_or_default();
        breaches.push((part(0), part(1), route.collect(), certainty.to_owned()));
    }
    for breaches in found.values_mut() {
        breaches.sort();
    }
    found
}

/// What the program answered of a case's second layer: each line whose exit is not the case's, the record of `ordy check`, and what `ordy describe check` printed.
type Answered = (Vec<String>, Record, String);

/// Runs the second layer of `case` in a fresh folder named `name`: makes its history and its working tree with `git`, and runs each of its lines.
fn ran(case: &str, name: &str) -> Result<Answered, String> {
    ran_waiting(case, name, 0)
}

/// Runs the second layer of `case`, as [`ran`] does, where it waits for `waiting` sections of a page, none of which its lines need.
fn ran_waiting(case: &str, name: &str, waiting: usize) -> Result<Answered, String> {
    let text = block(case, "toml layer-2");
    let second = DeTable::parse(&text).map_err(|error| error.to_string())?;
    let layer = second.get_ref();
    let waits = at(layer, "waits_for")?.as_array().map(|waits| waits.len());
    if waits != Some(waiting) {
        return Err(format!("the second layer waits for {waits:?} sections"));
    }
    let history = at(layer, "history")?.as_table().ok_or("no history")?;
    let (folder, home) = fresh(name).map_err(|error| error.to_string())?;
    let made = made((&folder, &home), history, at(layer, "tree")?)?;
    if !made.iter().all(|made| *made) {
        return Err(format!("`git` made {made:?}"));
    }
    let (wrong, answered) = answered((&folder, &home), layer)?;
    let printed = |asked: &[&str]| {
        answered
            .iter()
            .find(|(words, _)| *words == asked)
            .map(|(_, printed)| printed)
            .ok_or_else(|| format!("no line {asked:?}"))
    };
    let record = recorded(printed(&["check"])?)?;
    let described = String::from_utf8_lossy(&printed(&["describe", "check"])?.stdout).into_owned();
    Ok((wrong, record, described))
}

/// What the second layer of `case`, made at `name`, and its first say: the lines that did not exit as stated, and the description of `check`; then the declared rules' breaches and verdicts of the record, and those of the first layer.
type Said = (Vec<String>, String, [Breaches; 2], [Verdicts; 2]);

/// Each declared rule's breaches, by its id.
type Breaches = BTreeMap<String, Vec<Breach>>;

/// Each declared rule's verdict, by its id.
type Verdicts = BTreeMap<String, Option<Verdict>>;

/// Returns what the second layer of `case`, made at `name`, and its first say, as [`Said`] holds it.
fn said(case: &str, name: &str) -> Result<Said, String> {
    let layer = block(case, "toml layer-1");
    let first = DeTable::parse(&layer).map_err(|error| format!("{error:?}"))?;
    let (wrong, record, described) = ran(case, name)?;
    let expected: Breaches = judged(first.get_ref())?
        .into_iter()
        .map(|(rule, breaches)| (declared(&rule), breaches))
        .collect();
    let held: Verdicts = record
        .rules
        .items()
        .iter()
        .filter(|rule| rule.declared.is_some())
        .map(|rule| (rule.id.clone(), Some(rule.verdict)))
        .collect();
    let stated = verdicts(first.get_ref())?;
    Ok((wrong, described, [found(&record), expected], [held, stated]))
}

/// Each line of the second layer of the case of one package over two roots exits as the case states, and the rules that its root file declares find the first layer's breaches, with its verdicts.
///
/// Scenario: the case's second layer is read: its history, one commit of the projects' files that `HEAD` and `origin/main` name, made with `git`, and its tree, the code and an `ordy.toml` that declares the first layer's two forbids, written over it as the working tree; each of its command lines is run by the program, by the words that the case states. The first layer is read for each rule's breaches and verdict.
///
/// Expected behavior:
/// - the second layer waits for no section of a page, and each line exits as the case states: `ordy check` `4`, `ordy describe check` and `ordy why` `0`;
/// - in the record of `ordy check`, each declared rule, by the first layer's id with `-` for `/`, has the first layer's breaches, each by its member, what it reaches, its chain and its certainty, and the first layer's verdict;
/// - the description of `check` says that it holds the rules that the repository declares.
#[test]
fn the_root_file_of_a_package_over_two_roots_gives_the_first_layer_s_breaches() {
    let (wrong, described, [found, expected], [held, stated]) =
        said(TWO_ROOTS, "case-two-roots").unwrap();

    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(found, expected);
    assert_eq!(held, stated);
    assert!(
        described.contains("the rules that the repository declares"),
        "{described}"
    );
}

/// Each line of the second layer of the case of one name that two projects hold exits as the case states, and the rules that its root file declares find the first layer's breaches, with its verdicts.
///
/// Scenario: as for the case of one package over two roots, the second layer of this case is made with `git` and its lines are run by the program; its first layer is read for each rule's breaches and verdict.
///
/// Expected behavior:
/// - the second layer waits for no section of a page, and each line exits as the case states: `ordy check` `4`, `ordy describe check` and `ordy why` `0`;
/// - in the record of `ordy check`, each declared rule has the first layer's breaches and verdict;
/// - the description of `check` says that it holds the rules that the repository declares.
#[test]
fn the_root_file_of_a_name_that_two_projects_hold_gives_the_first_layer_s_breaches() {
    let (wrong, described, [found, expected], [held, stated]) =
        said(ONE_NAME, "case-one-name").unwrap();

    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(found, expected);
    assert_eq!(held, stated);
    assert!(
        described.contains("the rules that the repository declares"),
        "{described}"
    );
}

/// Each line of the second layer of the case of a small library exits as the case states, and the rules that its one `[[units]]` makes find what the case says: each layer's breach told once, at the step that goes up.
///
/// Scenario: the case's second layer is made with `git`, its history a `pyproject.toml` with no configuration and its tree the package with a `[[tool.ordy.units]]` whose layers are its three modules; each of its lines is run by the program.
///
/// Expected behavior:
/// - the second layer waits for no section of a page, and each line exits as the case states: `ordy check` `4`, `ordy describe check` and `ordy why` `0`;
/// - `tally/layers/core` is broken by `tally/cli.py` alone, by the chain through `tally/__init__.py`, and `tally/layers/service` by `tally/cli.py`, by the same step;
/// - `tally/reads` and `tally/publishes` are kept, and no rule but these four is declared.
#[test]
fn the_units_of_a_small_library_tell_each_layer_s_breach_at_the_step_that_goes_up() {
    let (wrong, record, _) = ran(SMALL_LIBRARY, "case-small-library").unwrap();

    assert_eq!(wrong, Vec::<String>::new());
    let breaches = found(&record);
    let step = |from: &str| {
        let chain = [from, "tally/__init__.py", "tally/cli.py"].map(str::to_owned);
        vec![(
            from.to_owned(),
            "tally/cli.py".to_owned(),
            chain.to_vec(),
            "certain".to_owned(),
        )]
    };
    let expected: Breaches = [
        ("tally/layers/core".to_owned(), step("tally/core.py")),
        ("tally/layers/service".to_owned(), step("tally/service.py")),
        ("tally/publishes".to_owned(), Vec::new()),
        ("tally/reads".to_owned(), Vec::new()),
    ]
    .into();
    assert_eq!(breaches, expected);
}

/// Each line of the second layer of the case of a layered monorepo exits as the case states, and the rules that its root file, its template and `billing`'s local file make find the first layer's breaches, with its verdicts: the structure said once, with no door.
///
/// Scenario: the case's second layer is made with `git`, its history a commit of no code and its tree the shop's files with a root `ordy.toml`, a template applied to `contexts/*` on two levels, open vendors, and `contexts/billing/ordy.toml`, which reads the client and the vendor `post`; each of its lines is run by the program.
///
/// Expected behavior:
/// - the second layer waits for one section of a page, the door's, and each line exits as the case states: `ordy check` `4`, `ordy describe check` and `ordy why` `0`;
/// - `billing/domain-loads-no-client`, `vendors-are-peers` and `billing/levels`, the first layer's `context-map/billing-loads-no-orders`, have the first layer's breaches and verdicts;
/// - every other rule that the declarations make is kept, no finding of the declarations is told, and the record's local files name `contexts/billing/ordy.toml`, of the unit `billing`, with two grants and no rule.
#[test]
fn the_layered_monorepo_said_once_gives_the_first_layer_s_breaches() {
    let (wrong, record, _) = ran_waiting(LAYERED, "case-layered", 1).unwrap();
    let layer = block(LAYERED, "toml layer-1");
    let first = DeTable::parse(&layer).unwrap();

    assert_eq!(wrong, Vec::<String>::new());
    let native = |id: &str| match id {
        "context-map/billing-loads-no-orders" => "billing/levels".to_owned(),
        other => other.to_owned(),
    };
    let expected: Breaches = judged(first.get_ref())
        .unwrap()
        .into_iter()
        .map(|(rule, breaches)| (native(&rule), breaches))
        .collect();
    let breaches = found(&record);
    for (id, stated) in &expected {
        assert_eq!(breaches.get(id), Some(stated), "{id}");
    }
    let held: Verdicts = record
        .rules
        .items()
        .iter()
        .map(|rule| (rule.id.clone(), Some(rule.verdict)))
        .collect();
    let stated: Verdicts = tables(at(first.get_ref(), "judged").unwrap())
        .unwrap()
        .into_iter()
        .map(|judgment| {
            let rule = text(at(judgment, "rule").unwrap()).unwrap();
            let said = text(at(judgment, "verdict").unwrap()).unwrap();
            (native(rule), verdict(said))
        })
        .collect();
    for (id, verdict) in &stated {
        assert_eq!(held.get(id), Some(verdict), "{id}");
    }
    let others = held
        .iter()
        .filter(|(id, _)| !stated.contains_key(*id) && !id.starts_with("ordy/"));
    assert!(
        others
            .clone()
            .all(|(_, verdict)| *verdict == Some(Verdict::Kept)),
        "{held:?}"
    );
    assert!(record.declarations.is_empty(), "{:?}", record.declarations);
    let local: Vec<_> = record
        .local_files
        .iter()
        .map(|local| {
            (
                local.file.as_str(),
                local.units.clone(),
                local.rules.len(),
                local.grants,
            )
        })
        .collect();
    let units = vec!["billing".to_owned()];
    assert_eq!(local, [("contexts/billing/ordy.toml", units, 0, 2)]);
}
