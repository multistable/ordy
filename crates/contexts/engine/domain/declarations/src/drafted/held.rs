// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a check of a graph keeps every rule of a draft, held before the draft is written (3.5 of `docs/spec/init.md`).

use graph::{Atoms, Forest, Graph, Role};
use rules::{Rule, Verdict};

use crate::document::Table;
use crate::findings::Says;
use crate::read::read;
use crate::resolve::{Resolved, resolve};

/// The name that a draft's document is read under.
const FILE: &str = "ordy.toml";

/// Returns what of `made` refuses a check before any rule is judged: a
/// finding that refuses, or a rule that is judged on no graph.
fn refusing(made: &Resolved) -> Option<String> {
    let refusal = made.found.iter().find_map(|found| match &found.says {
        Says::Unused { .. } | Says::Overridden { .. } => None,
        Says::MatchesNothing(_, text) => Some(format!("`{text}` matches nothing")),
        Says::SameName(unit) => Some(format!("two units are named `{unit}`")),
        Says::NotExhaustive(_) | Says::NotAUnit(_) | Says::Outside(..) | Says::OverLimit(_) => {
            Some(format!("a finding of `{}` refuses the check", found.code))
        }
    });
    refusal.or_else(|| {
        let refused = made.refused.first()?;
        let id = &refused.declaration.rule.id;
        Some(format!("the rule `{id}` is judged on no graph"))
    })
}

/// Holds that a check of `graph` keeps every rule that `document` declares,
/// on both readings, with no finding that refuses it (3.5).
///
/// # Errors
///
/// What does not hold, for a person: the document does not read, its units
/// make no forest, something that it names is not there, or a rule is
/// broken or possibly broken.
pub fn held<R: Role>(graph: &Graph<'_, R>, document: &Table) -> Result<(), String> {
    let declared = read(document, FILE)
        .map_err(|fault| format!("the draft does not read: {:?}", fault.reason))?;
    let mut paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    paths.sort_unstable();
    let made = resolve(&declared, &paths);
    if let Some(why) = refusing(&made) {
        return Err(why);
    }
    let units = made.units.iter().map(|unit| {
        let files = unit
            .files
            .iter()
            .filter_map(|at| graph.file(paths.get(*at)?));
        (unit.name.clone(), files.collect())
    });
    let forest = Forest::of(graph, units)
        .map_err(|tangled| format!("the units make no forest: {tangled:?}"))?;
    let graph = graph.with_units(&forest);
    let atoms = Atoms::of(&graph);
    let rules: Vec<Rule> = declared
        .rules
        .iter()
        .chain(&made.rules)
        .map(|declared| declared.rule.clone())
        .collect();
    for (rule, judged) in rules.iter().zip(rules::judge_all(&graph, &rules)) {
        let kept = judged.is_ok_and(|judgment| judgment.verdict == Verdict::Kept);
        let named = rules::declared(rule, &atoms).is_ok_and(|unmatched| unmatched.is_empty());
        if !kept || !named {
            return Err(format!("the drafted rule `{}` is not kept", rule.id));
        }
    }
    Ok(())
}
