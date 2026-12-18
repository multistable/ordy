// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a rule's declaration matches nothing on a head: a pattern that names no file, and a rule that can have no member (1.23 to 1.29 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::{
    Atoms, Certainty, FileId, Followed, Point, Position, Role, Selector, Sign, Signs, Unbound,
};

use crate::judge::universe_set;
use crate::rule::{Form, Rule, Universe};

/// What matches nothing in a rule's declaration: a finding of the
/// declarations, of the rule (1.26). It is no breach: it has no identity, no
/// proof, no certainty and no state (1.27).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unmatched {
    /// A path of one of the rule's sets, at which the graph has no file and
    /// under which it has none (1.23).
    Path(String),
    /// A unit of one of the rule's sets, which names no file of the graph
    /// (1.23).
    Unit(String),
    /// The rule itself: its subject's set holds, at the places of its own
    /// sign, paths, units and kinds alone, none of which names a file of its
    /// universe (1.24).
    Rule,
}

/// The findings of one declaration: what of it matches nothing, each once.
pub type Declared = BTreeSet<Unmatched>;

/// Returns what of the declaration of `rule` matches nothing on `head`:
/// each path and each unit of its sets that names no file of the graph,
/// whatever the rule's universe (1.23), and the rule itself, where its
/// subject's set holds, at the places of its own sign, paths, units and
/// kinds alone, no external package and no missing names, and none of them
/// names a file of its universe (1.24). It reads the head's files, their kinds and its units,
/// and no edge (1.25); a base is never read (7.5). Each glob, kind and
/// universe is asked through `head`, the head's atoms, so that the rules
/// that share one find it once, and whether a pattern names a file is asked
/// without listing its files.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule's subject or a forbid's set to avoid
/// holds `self` or `siblings(self)`, a rule that is an error, of which no
/// finding is stated (1.29, 1.33).
pub fn declared<R: Role>(rule: &Rule, head: &Atoms<'_, R>) -> Result<Declared, Unbound> {
    let subject = &rule.form.subject().set;
    let avoiding = rule.form.avoiding();
    if subject.names_a_member() || avoiding.is_some_and(Selector::names_a_member) {
        return Err(Unbound);
    }
    let mut sets: Vec<&Selector> = vec![subject];
    if let Form::Forbid { to, .. } = &rule.form {
        sets.push(to);
    }
    sets.extend(avoiding);
    if let Universe::Named(named) = &rule.universe {
        sets.push(named.selector());
    }
    let mut found: Declared = sets
        .into_iter()
        .flat_map(Selector::positions)
        .filter_map(|(position, _)| match position {
            Position::Path(path) => Some((position, Unmatched::Path(path.to_owned()))),
            Position::Unit(name) => Some((position, Unmatched::Unit(name.to_owned()))),
            Position::External(_)
            | Position::Missing(_)
            | Position::Kind(_)
            | Position::Member
            | Position::Siblings
            | Position::Walk => None,
        })
        .filter(|(position, _)| !head.names_a_file(*position))
        .map(|(_, unmatched)| unmatched)
        .collect();
    let own: Vec<Position<'_>> = subject
        .positions()
        .into_iter()
        .filter(|(position, sign)| *sign == Sign::Same && *position != Position::Walk)
        .map(|(position, _)| position)
        .collect();
    let patterns = |position: &Position<'_>| {
        matches!(
            position,
            Position::Path(_) | Position::Unit(_) | Position::Kind(_)
        )
    };
    // The universe's files are read only where the rule may match nothing,
    // so that the rules that a template gives each of many units do not
    // each read every file.
    let nothing = !own.is_empty() && own.iter().all(patterns) && {
        let judged = universe_set(head, &rule.universe);
        own.into_iter().all(|position| {
            named(head, position).all(|file| !judged.holds_file(head.graph(), file))
        })
    };
    if nothing {
        found.insert(Unmatched::Rule);
    }
    Ok(found)
}

/// Returns the files of the graph of `atoms` that `position`, a path, a
/// unit or a kind, names, as a selector asked outside a rule names them,
/// asked through `atoms`; none for any other position.
fn named<R: Role>(atoms: &Atoms<'_, R>, position: Position<'_>) -> impl Iterator<Item = FileId<R>> {
    let every = Followed::up_to(Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &every,
    };
    let files: Vec<FileId<R>> = position
        .selector()
        .and_then(|selector| atoms.set(&selector, signs, None).ok())
        .map_or_else(Vec::new, |set| set.files(atoms.graph()).collect());
    files.into_iter()
}
