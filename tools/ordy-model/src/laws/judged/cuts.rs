// SPDX-License-Identifier: MIT OR Apache-2.0
//! An implementation judges a rule with a cut as the model does: its routes and what its members name follow no edge of the cut, a rule whose sets walk no edge is judged as on the graph without those edges, and a rule kept without the cut is kept with it (1.35 and 1.36 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::{Certainty, File, Graph};
use crate::rules::{Breach, Cut, Form, Rule, Universe};
use crate::selector::Selector;

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::{Implementation, Model};
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Holds, on one case, against the model's judgment and never the
/// implementation's own: a rule of [`strategy::rule`] that the
/// implementation judges, a graph of [`strategy::graph`] with certain and
/// possible edges, and a cut of [`cut`]. The implementation's judgment of
/// the rule with the cut is the model's, breach by breach, with each
/// certainty and proof (1.35); where none of the rule's sets walks an edge,
/// the model's is its judgment of the rule on the graph without the cut's
/// edges (1.35); and each breach that the model finds with the cut it finds
/// without it, each certain one certain (1.36). A case meets the law's premise where the model lists a
/// breach without the cut and the cut holds an edge, and could fail there.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_cut_leaves_out_its_edges_alone(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &graph)
    });
    let cut = cut(random, &graph);
    let judged = implementation
        .judge_without(&graph, &rule, &cut)
        .map_err(|_| refused(&rule))?;
    let model = Model
        .judge_without(&graph, &rule, &cut)
        .map_err(|_| refused(&rule))?;
    law(
        judged == model,
        "rules 1.35",
        &(&rule, &graph, &cut, &judged, &model),
    )?;
    if !walks(&rule) {
        let without = graph.without(&cut.files, &cut.packages, &cut.missing);
        let on_without = Model.judge(&without, &rule).map_err(|_| refused(&rule))?;
        law(
            model == on_without,
            "rules 1.35, a rule whose sets walk no edge",
            &(&rule, &graph, &cut, &model, &on_without),
        )?;
    }
    let uncut = Model.judge(&graph, &rule).map_err(|_| refused(&rule))?;
    let found_without = |breach: &Breach| {
        uncut.breaches.iter().any(|other| {
            other.identity == breach.identity
                && (breach.certainty == Certainty::Possible
                    || other.certainty == Certainty::Certain)
        })
    };
    law(
        model.breaches.iter().all(found_without),
        "rules 1.36",
        &(&rule, &graph, &cut, &model, &uncut),
    )?;
    let cuts = !cut.files.is_empty() || !cut.packages.is_empty() || !cut.missing.is_empty();
    Ok(if cuts && !uncut.breaches.is_empty() {
        met(true)
    } else {
        Case::VACUOUS
    })
}

/// Returns a cut of `graph`: each pair of a file and a file that it has an
/// edge to, each pair of a file and an external package that it has an
/// edge into, and each pair of a file and a missing name that it writes,
/// once in three.
#[must_use]
pub fn cut(random: &mut Random, graph: &Graph) -> Cut {
    let files: BTreeSet<(File, File)> = graph
        .edges()
        .iter()
        .map(|edge| (edge.from.clone(), edge.to.clone()))
        .collect();
    let packages: BTreeSet<(File, String)> = graph
        .externals()
        .iter()
        .map(|edge| (edge.file.clone(), edge.package.clone()))
        .collect();
    let missing: BTreeSet<(File, String)> = graph
        .writing_names()
        .map(|import| (import.file.clone(), import.name.clone()))
        .collect();
    Cut {
        files: files.into_iter().filter(|_| random.one_in(3)).collect(),
        packages: packages.into_iter().filter(|_| random.one_in(3)).collect(),
        missing: missing.into_iter().filter(|_| random.one_in(3)).collect(),
    }
}

/// Returns whether a set of `rule`, or the set that names its universe,
/// walks an edge: holds a reach, a dependents, an imports or an importers.
fn walks(rule: &Rule) -> bool {
    let mut sets: Vec<&Selector> = Vec::new();
    match &rule.form {
        Form::Forbid {
            subject,
            to,
            avoiding,
            ..
        } => {
            sets.extend([&subject.set, to]);
            sets.extend(avoiding);
        }
        Form::Acyclic { subject, .. } => sets.push(&subject.set),
        Form::Bound { subject, count, .. } => {
            sets.extend(subject.iter().map(|subject| &subject.set));
            sets.push(count);
        }
    }
    let named = match &rule.universe {
        Universe::Named(plain) => format!("{plain:?}"),
        Universe::Sources | Universe::WithTests => String::new(),
    };
    let texts = sets.iter().map(|set| format!("{set:?}")).chain([named]);
    texts.into_iter().any(|text| {
        ["Reach(", "Dependents(", "Imports(", "Importers("]
            .iter()
            .any(|walk| text.contains(walk))
    })
}
