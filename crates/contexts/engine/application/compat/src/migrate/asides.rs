// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's ignored imports drafted as exceptions and accepts: each beside every rule of its contract, an exception where its label says design and an accept where it says debt or nothing, its two ends the own files of the modules that compat matches, so that the judgment of the rules on the head keeps those of them that set something aside.

use graph::{Certainty, Role};

use crate::contract::Ignored;
use crate::fields::{Alerting, Expression};
use crate::modules::Scope;

use super::Cause;
use super::drafts::{Aside, Drafted, Drafting, Target};
use super::read::{Aside as Kind, Notes};
use super::sets::{Written, globbed, written};

/// Which ends an ignored import's side may name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    /// The codebase's modules alone: the importing side.
    Importing,
    /// Its modules, and the external packages where the session reads
    /// them: the imported side.
    Imported,
}

/// Returns the ends that `expression` names on `side`, as compat matches
/// an ignored import's end: the own file of each module that it names,
/// and, on the imported side where the session reads external packages,
/// each external package that it names; a pattern as its glob where one
/// names alike, and whether a pattern was written module by module.
fn ends<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    expression: &Expression,
    side: Side,
) -> (Written, bool) {
    if let Some(glob) = globbed(drafting, expression, Scope::Module) {
        return (glob, false);
    }
    let outside = side == Side::Imported && drafting.session.external;
    let mut ends = Written::default();
    for name in drafting.modules.expand(expression) {
        if drafting.modules.holds(&name) {
            if let Some(own) = written(drafting, &name, Scope::Module) {
                ends.extend(&own);
            }
        } else if outside && drafting.modules.external(&name).is_some() {
            ends.texts.push(format!("ext:{name}"));
        }
    }
    (ends, expression.is_wild())
}

/// Returns whether the ignored import `import` of `ignored` matches an
/// import of the graph, as compat reads it.
fn matches<R: Role>(drafting: &Drafting<'_, '_, '_, R>, ignored: &Ignored, at: usize) -> bool {
    let Some(import) = ignored.imports.get(at) else {
        return false;
    };
    let alone = Ignored {
        imports: vec![import.clone()],
        alerting: Alerting::Warn,
    };
    let followed = &drafting.session.followed;
    let view = drafting.modules.graph().view(Certainty::Possible, followed);
    crate::ignores::read(drafting.modules, (&view, followed), &alone)
        .is_ok_and(|read| read.warnings.is_empty())
}

/// Drafts the ignored imports of `ignored`, which `notes` labels, as
/// exceptions and accepts beside each rule of `drafted`.
pub(super) fn drafted<R: Role>(
    drafting: &Drafting<'_, '_, '_, R>,
    (ignored, notes): (&Ignored, &Notes),
    drafted: &mut Drafted,
) {
    let declared = (0..drafted.rules.len()).map(Target::Declared);
    let layered = drafted.layered.iter().flat_map(|(folder, layers)| {
        layers
            .iter()
            .map(|layer| Target::Layer(folder.clone(), layer.clone()))
    });
    let targets: Vec<Target> = declared.chain(layered).collect();
    for (at, import) in ignored.imports.iter().enumerate() {
        let (line, labelled) = notes.of(import);
        let written = format!("{} -> {}", import.importer.0, import.imported.0);
        drafted
            .ignores
            .push((written.clone(), line, matches(drafting, ignored, at)));
        let (from, wild) = ends(drafting, &import.importer, Side::Importing);
        let (to, wilder) = ends(drafting, &import.imported, Side::Imported);
        if from.is_empty() || to.is_empty() {
            continue;
        }
        if (wild || wilder) && labelled.aside() == Kind::Exception {
            drafted.leave(Cause::Expanded, &written, line);
        }
        let why = labelled
            .reason
            .clone()
            .filter(|reason| !reason.is_empty())
            .unwrap_or_else(|| match line {
                Some(line) => {
                    format!("Ignored in the contract file at line {line}, with no reason.")
                }
                None => "Ignored in the contract file, with no reason.".to_owned(),
            });
        for target in &targets {
            drafted.asides.push(Aside {
                target: target.clone(),
                kind: labelled.aside(),
                from: from.texts.clone(),
                to: to.texts.clone(),
                paths: (from.paths.clone(), to.paths.clone()),
                why: why.clone(),
                owner: labelled.owner(),
                ignore: at,
            });
        }
    }
}
