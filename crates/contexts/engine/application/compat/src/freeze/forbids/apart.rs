// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid's two sets written so that import-linter judges each pair of modules that the forbid judges, in 2.15 and in 2.18 alike. Each skips a pair of one module twice; read as packages, 2.15 skips a pair of which one module holds the other too, where 2.18 judges it less the inner module. So where the sets hold such a pair, where a pair that it skips loses one of the forbid's, or where what a set leaves out is skipped against one module and judged against another, both sets are written as the modules that they name at the head, each alone; and what a set leaves out that is skipped against none is listed.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use graph::Selector;
use rules::Forbids;

use crate::freeze::frozen::Listing;
use crate::freeze::names::{Names, names_alone};
use crate::freeze::sets::{Modules, named, read};
use crate::modules::Scope;
use crate::translate::{overlap, within};

/// Why a forbid of which import-linter would judge no pair is left out.
const UNJUDGED: &str = "Import-linter would judge none of its pairs, since it skips a module against itself, and its sets name no two modules apart that import-linter reads.";

/// A forbid's two sets, as a contract writes them.
pub(super) struct Apart {
    /// Its members.
    pub(super) sources: Modules,
    /// What they may not reach.
    pub(super) targets: Modules,
    /// How much each module stands for: [`Scope::Module`] where the
    /// contract says `as_packages = False`.
    pub(super) scope: Scope,
    /// What the contract says otherwise than the forbid does.
    pub(super) listed: Vec<(Listing, String)>,
}

/// The modules of a contract's two sides, each expression as those that it
/// names at the head, and how much each stands for.
struct Pairs {
    /// Its source modules.
    sources: BTreeSet<String>,
    /// The modules and the external packages that they may not import.
    targets: BTreeSet<String>,
    /// How much each stands for.
    scope: Scope,
}

/// Returns the modules that `written` names on the head of `names`: each
/// module, and each that an expression of it names.
fn modules(names: &Names, written: BTreeSet<String>) -> BTreeSet<String> {
    let (wild, mut modules): (BTreeSet<String>, _) =
        written.into_iter().partition(|name| name.contains('*'));
    if !wild.is_empty() {
        let matched = names
            .modules()
            .filter(|module| wild.iter().any(|name| names_alone(name, module)));
        modules.extend(matched.map(str::to_owned));
    }
    modules
}

impl Pairs {
    /// Returns whether import-linter 2.15 skips the pair of the modules
    /// `source` and `target`.
    fn skips(&self, source: &str, target: &str) -> bool {
        overlap(source, target, self.scope)
    }

    /// Returns whether a pair of the modules of `own` and `other` is one
    /// of which one holds the other, which 2.15 skips and 2.18 judges.
    fn nests(&self, own: &BTreeSet<String>, other: &BTreeSet<String>) -> bool {
        own.iter().any(|one| {
            other
                .iter()
                .any(|another| one != another && self.skips(one, another))
        })
    }

    /// Returns the modules of `side` that stand for the file of the module
    /// `file`.
    fn holding<'s>(&self, side: &'s BTreeSet<String>, file: &str) -> Vec<&'s str> {
        side.iter()
            .map(String::as_str)
            .filter(|held| *held == file || (self.scope == Scope::Package && within(file, held)))
            .collect()
    }

    /// Returns whether a file of `from` and another of `to`, what the
    /// forbid's sets name, are in no pair that import-linter judges.
    fn loses(&self, from: &BTreeSet<&str>, to: &BTreeSet<&str>) -> bool {
        let held = |side, files: &BTreeSet<&str>| {
            let mut held: BTreeMap<Vec<&str>, Vec<String>> = BTreeMap::new();
            for file in files {
                let by = held.entry(self.holding(side, file)).or_default();
                by.push((*file).to_owned());
            }
            held
        };
        let targets = held(&self.targets, to);
        held(&self.sources, from).iter().any(|(sources, from)| {
            targets.iter().any(|(targets, to)| {
                let judged = |source: &&str| targets.iter().any(|to| !self.skips(source, to));
                !sources.iter().any(judged)
                    && from.iter().any(|from| to.iter().any(|to| from != to))
            })
        })
    }

    /// Returns whether a module of `taken`, which the side `own` leaves
    /// out, overlaps a module of the side `other`, and a module of `own`
    /// that holds it, or that it holds, is judged against another.
    fn splits(
        &self,
        taken: &BTreeSet<String>,
        (own, other): (&BTreeSet<String>, &BTreeSet<String>),
    ) -> bool {
        taken.iter().any(|out| {
            let beside = |module: &&String| overlap(module, out, Scope::Package);
            let judged = |module: &String| other.iter().any(|other| !self.skips(module, other));
            other.iter().any(|module| beside(&module)) && own.iter().filter(beside).any(judged)
        })
    }
}

/// Returns what the contract of a forbid judges beyond it: each module or
/// expression of `taken`, what one side leaves out, that names on the head
/// of `names` a module that overlaps none of the side `other`, so that
/// import-linter skips no pair of it; none where there is no such module.
fn unskipped(
    names: &Names,
    taken: &BTreeSet<String>,
    other: &BTreeSet<String>,
) -> Option<(Listing, String)> {
    let skipped = |out: &String| {
        other
            .iter()
            .any(|module| overlap(module, out, Scope::Package))
    };
    let judged: Vec<&str> = taken
        .iter()
        .filter(|taken| {
            let out = modules(names, BTreeSet::from([(*taken).clone()]));
            !out.iter().all(skipped)
        })
        .map(String::as_str)
        .collect();
    (!judged.is_empty()).then(|| {
        let why = format!(
            "Its sets leave out `{}`, which a contract's modules hold and judge.",
            judged.join("`, `")
        );
        (Listing::Widened, why)
    })
}

/// Returns what the contract of a forbid whose sets share the files of the
/// modules `shared` does not say: each is a breach by itself, by a route of
/// no import, where the forbid `forbids` a route; none where it forbids
/// direct imports alone, or its sets share no file.
fn shared(forbids: Forbids, shared: &[&str]) -> Option<(Listing, String)> {
    let first = shared.first().filter(|_| forbids == Forbids::Reaching)?;
    let more = match shared.len() - 1 {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let why = format!(
        "Both of its sets name `{first}`{more}, and a file that both name breaches it by itself, whatever it imports, which import-linter does not judge."
    );
    Some((Listing::Narrowed, why))
}

/// Returns the sets `from` and `to` of a forbid that `forbids` so, read on
/// the head of `names`, as a contract writes them.
///
/// # Errors
///
/// Why they have no flat form: a set that a contract does not write,
/// members that hold an external package, or sets of which import-linter
/// would judge no pair.
pub(super) fn apart(
    names: &Names,
    (from, to): (&Selector, &Selector),
    forbids: Forbids,
) -> Result<Apart, String> {
    let mut sources = read(names, from)?;
    let mut targets = read(names, to)?;
    let mut scope = Scope::Package;
    if sources.own || targets.own {
        scope = Scope::Module;
        for side in [&mut sources, &mut targets] {
            if !side.own {
                side.names = names.expanded(&side.names);
            }
        }
    }
    if !sources.external.is_empty() {
        return Err(
            "Its members hold an external package, which a contract's source modules cannot."
                .to_owned(),
        );
    }
    let pairs = Pairs {
        sources: modules(names, sources.names.clone()),
        targets: modules(names, targets.all()),
        scope,
    };
    let (own, other) = (&pairs.sources, &pairs.targets);
    let overlapping = own
        .iter()
        .any(|source| other.iter().any(|target| pairs.skips(source, target)));
    let mut listed = Vec::new();
    if overlapping || !sources.taken.is_empty() || !targets.taken.is_empty() {
        let (members, reached) = (named(names, from), named(names, to));
        let outward = !targets.external.is_empty();
        let judged = |one: &&str| outward || reached.iter().any(|other| other != one);
        if !members.iter().any(judged) {
            return Err(UNJUDGED.to_owned());
        }
        let both: Vec<&str> = members.intersection(&reached).copied().collect();
        listed.extend(shared(forbids, &both));
        let out = |side: &Modules| modules(names, side.taken.clone());
        if pairs.nests(own, other)
            || pairs.loses(&members, &reached)
            || pairs.splits(&out(&sources), (own, other))
            || pairs.splits(&out(&targets), (other, own))
        {
            let alone = |files: BTreeSet<&str>| Modules {
                names: files.into_iter().map(str::to_owned).collect(),
                own: true,
                ..Modules::default()
            };
            scope = Scope::Module;
            sources = alone(members);
            targets = Modules {
                external: targets.external,
                ..alone(reached)
            };
        }
    }
    listed.extend(unskipped(names, &sources.taken, other));
    listed.extend(unskipped(names, &targets.taken, own));
    Ok(Apart {
        sources,
        targets,
        scope,
        listed,
    })
}
