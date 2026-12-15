// SPDX-License-Identifier: MIT OR Apache-2.0
//! A template as both readings say it, and what of what a configuration makes is of its templates.

use model::declarations as drawn;
use ordy_declarations::{Declarations, Judges, Resolved, Sets, Template};

/// A template as both readings say it: its name, its line, its limits, and
/// each rule that it gives: its id, its texts, its mode, its limit and its
/// line.
pub(super) type Templated = (
    String,
    u32,
    [u64; 4],
    Vec<(String, Vec<String>, String, u64, u32)>,
);

/// Returns what the engine reads of a template.
pub(super) fn template(template: &Template) -> Templated {
    let given = template.given.iter().map(|given| {
        let mut texts: Vec<String> = match &given.sets {
            Sets::Forbid {
                from, to, avoiding, ..
            } => [from.clone(), to.clone(), avoiding.clone()].concat(),
            Sets::Acyclic { members, avoiding } => [members.clone(), avoiding.clone()].concat(),
        };
        if let Judges::Named(named) = &given.judges {
            texts.extend(named.iter().cloned());
        }
        let mode = format!("{:?}", given.mode);
        (given.id.clone(), texts, mode, given.limit, given.place.line)
    });
    let limits = &template.limits;
    (
        template.name.clone(),
        template.place.line,
        [limits.reads, limits.publishes, limits.layers, limits.levels],
        given.collect(),
    )
}

/// Returns what the model reads of a template.
pub(super) fn drawn_template(template: &drawn::Template) -> Templated {
    let given = template.given.iter().map(|given| {
        let sets = &given.sets;
        let mut texts = [sets.subject.clone(), sets.to.clone(), sets.avoiding.clone()].concat();
        texts.extend(given.judges.0.iter().flatten().cloned());
        let mode = format!("{:?}", given.mode);
        (given.id.clone(), texts, mode, given.limit, given.line)
    });
    (
        template.name.clone(),
        template.line,
        template.limits,
        given.collect(),
    )
}

/// Returns how many of the rules that `declarations` make, `made`, a
/// template gives, and how many of their findings are of a template, by
/// the line of a template or of a rule that it gives.
pub(super) fn templated(declarations: &Declarations, made: &Resolved) -> (usize, usize) {
    let lines: Vec<u32> = declarations
        .templates
        .iter()
        .flat_map(|template| {
            let given = template.given.iter().map(|given| given.place.line);
            std::iter::once(template.place.line).chain(given)
        })
        .collect();
    let at_a_template = |line: Option<u32>| line.is_some_and(|line| lines.contains(&line));
    let given = made
        .rules
        .iter()
        .filter(|rule| at_a_template(rule.place.as_ref().map(|place| place.line)))
        .count();
    let parts = made
        .found
        .iter()
        .filter(|found| at_a_template(Some(found.place.line)))
        .count();
    (given, parts)
}
