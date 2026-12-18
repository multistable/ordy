// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule never judges a file outside its universe: a rule that says nothing of tests never judges a test file (1.12 and 6.5 of `docs/spec/rules.md`), and a rule that names its universe never judges a file that the set leaves out (1.21 and 6.5).

use crate::graph::{File, Files, Graph};
use crate::rules::{Breach, Identity, Member, Proof, Rule, Universe};
use crate::selector::Node;

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::Implementation;
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Holds, on one case, 1.12 and 6.5 of the rules page: a rule of
/// [`strategy::rule`] made to say nothing of tests, on a graph of
/// [`strategy::graph`] with test files and edges of each certainty, hop
/// word and mechanism, and on the same graph with the edges of its test files
/// changed by [`strategy::rewired`], has on neither a breach that names a
/// test file as a member, a file reached, a file of its proof or a file
/// counted, and is judged alike on the two (1.12); and what the unit graph
/// shows of it is the same on the two graphs (6.5). Every case meets the law's premise, and could fail
/// where the two graphs differ.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_rule_that_says_nothing_never_judges_a_test(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::judged(random, implementation, |random| Rule {
        universe: Universe::Sources,
        ..strategy::rule(random, &graph)
    });
    let outside = graph.tests().iter().cloned().collect();
    judges_nothing_outside(
        implementation,
        random,
        (&graph, &rule, &outside),
        [
            "rules 1.12, no test file",
            "rules 1.12, the edges of a test file",
            "rules 6.5",
        ],
    )
}

/// Holds, on one case, 1.21 and 6.5 of the rules page: a rule of
/// [`strategy::rule`] made to name its universe by a set of
/// [`strategy::named`], on a graph of [`strategy::graph`] with test files
/// and edges of each certainty, hop word and mechanism, and on the same
/// graph with the edges of the files that the set leaves out changed by
/// [`strategy::rewired`], has on neither a breach that names a file outside
/// its universe as a member, a file reached, a file of its proof or a file
/// counted, and is judged alike on the two (1.21); and what the unit graph
/// shows of it is the same on the two graphs (6.5). Every case meets the
/// law's premise, and could fail where the two graphs differ.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_rule_judges_no_file_outside_the_universe_that_it_names(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let (set, rule) = strategy::until(
        random,
        |(_, rule)| implementation.judges(rule),
        |random| {
            let set = strategy::named(random, &graph, 2);
            let rule = Rule {
                universe: Universe::Named(set.clone()),
                ..strategy::rule(random, &graph)
            };
            (set, rule)
        },
    );
    let inside = set.files(&graph);
    let outside = graph
        .files()
        .iter()
        .filter(|file| !inside.contains(*file))
        .cloned()
        .collect();
    judges_nothing_outside(
        implementation,
        random,
        (&graph, &rule, &outside),
        [
            "rules 1.21, no file outside the universe",
            "rules 1.21, the edges of a file outside the universe",
            "rules 6.5, of a universe that the rule names",
        ],
    )
}

/// Holds, of `rule` on `graph`, whose universe leaves out the files
/// `outside`, the three checks that `statements` name: on the graph, and on
/// the same graph with the edges of those files changed by
/// [`strategy::rewired`], no breach names one of them; the two judgments
/// are equal; and the unit graph shows the same of the rule on both.
fn judges_nothing_outside(
    implementation: &dyn Implementation,
    random: &mut Random,
    (graph, rule, outside): (&Graph, &Rule, &Files),
    [no_file, the_edges, the_units]: [&str; 3],
) -> Result<Case, String> {
    let rewired = strategy::rewired(random, graph, outside);
    let case = (graph, rule, &rewired);
    let judged = |graph: &Graph| implementation.judge(graph, rule).map_err(|_| refused(rule));
    let (judgment, otherwise) = (judged(graph)?, judged(&rewired)?);
    law(
        [&judgment, &otherwise]
            .iter()
            .flat_map(|judged| &judged.breaches)
            .all(|breach| !named(breach).into_iter().any(|file| outside.contains(file))),
        no_file,
        &(&case, &judgment, &otherwise),
    )?;
    law(
        judgment == otherwise,
        the_edges,
        &(&case, &judgment, &otherwise),
    )?;
    let shown = |graph: &Graph| {
        implementation
            .on_units(graph, rule)
            .map_err(|_| refused(rule))
    };
    law(shown(graph)? == shown(&rewired)?, the_units, &case)?;
    Ok(met(graph.edges() != rewired.edges()))
}

/// Returns each file that `breach` names: its member where the member is a
/// file, the file it reached, and each file of its proof, and no external
/// package, which ends the chain of a forbid that reaches one.
fn named(breach: &Breach) -> Vec<&File> {
    let mut files = Vec::new();
    let mut package = false;
    match &breach.identity {
        Identity::Forbid {
            member, reached, ..
        } => {
            files.extend(file_of(member));
            match reached {
                Node::File(file) => files.push(file),
                Node::External(_) | Node::Missing(_) => package = true,
            }
        }
        Identity::Acyclic { first, second, .. } => {
            files.extend(file_of(first));
            files.extend(file_of(second));
        }
        Identity::Bound { member, .. } => files.extend(member.as_ref().and_then(file_of)),
    }
    match &breach.proof {
        Proof::Chain(chain) => {
            let ends = chain.len().saturating_sub(usize::from(package));
            files.extend(chain.iter().take(ends));
        }
        Proof::Cycle { there, back } => files.extend(there.files().chain(back.files())),
        Proof::Over { counted, .. } => files.extend(counted),
        Proof::Under { .. } => {}
    }
    files
}

/// Returns the file of `member`, where it is a member at the grain of files.
const fn file_of(member: &Member) -> Option<&File> {
    match member {
        Member::File(file) => Some(file),
        Member::Unit(_) => None,
    }
}
