// SPDX-License-Identifier: MIT OR Apache-2.0
//! The members of a set's reach or dependents asked of a frozen graph, each as sure as the lenient reading of the answer's selector says, and counted (sections 3 and 4 of `docs/spec/questions.md`).

use std::collections::BTreeSet;

use graph::{
    Certainty, Direction, ExternalId, FileId, Graph, Head, Node, Reached, Selector, Set,
    UnresolvedCall,
};

use super::answer::{Counted, Found, Members};
use super::ask::{On, Place, given, named, narrowed, one_file, sure};
use super::asked::{Part, Unasked};
use super::read::{Read, spelled};
use crate::calls::UnresolvedCalls;

/// The lenient reading of a selector, which says how surely a member of
/// its strict reading is in the set: certain where it names the member
/// too, and possible otherwise, as a breach is (5.1 and 5.3 of
/// `docs/spec/rules.md`).
pub(super) struct Lenient {
    /// The set that the lenient reading names.
    set: Set<Head>,
    /// Its external packages.
    packages: BTreeSet<ExternalId<Head>>,
}

impl Lenient {
    /// Returns the lenient reading of `selector`, as `on` names its sets.
    pub(super) fn of(on: &On<'_, '_>, selector: &Selector) -> Self {
        let set = on.set(selector, Place::Turned);
        let packages = set.externals().collect();
        Self { set, packages }
    }

    /// Returns how surely `file` of `graph` is in the set.
    pub(super) fn file(&self, graph: &Graph<'_, Head>, file: FileId<Head>) -> Certainty {
        if self.set.holds_file(graph, file) {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    }

    /// Returns how surely `package` is in the set.
    pub(super) fn package(&self, package: ExternalId<Head>) -> Certainty {
        if self.packages.contains(&package) {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    }
}

/// Returns how many of `calls`, the unresolved calls of `graph`, could add
/// a member to the answer whose files, the set asked among them, are
/// `all` before they are narrowed, as `direction` says: on `reach`, those
/// in its files but the set to avoid's, `avoided`, from which no route goes
/// on unless it is asked, `asked`; on `dependents`, those in the others
/// (2.2 and 3.1 of `docs/spec/questions.md`).
pub(super) fn unchecked(
    graph: &Graph<'_, Head>,
    (all, asked, avoided): (&Reached<Head>, &Set<Head>, &Set<Head>),
    direction: Direction,
    calls: &[UnresolvedCall],
) -> UnresolvedCalls {
    let answered: BTreeSet<FileId<Head>> = all.files.iter().map(|(file, _)| *file).collect();
    let onward = |file| asked.holds_file(graph, file) || !avoided.holds_file(graph, file);
    UnresolvedCalls::of(calls, |path| {
        let file = graph.file(path).filter(|file| answered.contains(file));
        match direction {
            Direction::Reach => file.is_some_and(onward),
            Direction::Dependents => file.is_none(),
        }
    })
}

/// Returns what `reach`, or `dependents`, answers on `graph` of `read`, as
/// `direction` says: every file and package of the possible graph's
/// answer, narrowed, each certain where the lenient reading of the
/// answer's own selector names it too, as a query of that selector says
/// (3.2 of `docs/spec/questions.md`); with, where `calls`, the graph's
/// unresolved calls, are known, how many of them could add a member.
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where a name of the set asked of, or of a set
/// to avoid, to keep or to drop names nothing of the graph.
pub(crate) fn reached(
    graph: &Graph<'_, Head>,
    read: &Read,
    (direction, most): (Direction, usize),
    calls: Option<&[UnresolvedCall]>,
) -> Result<Members, Unasked> {
    let on = On::of(graph, read);
    let asked = on.named(&read.asked, Part::Asked, Place::Kept)?;
    let avoided = on.given(read.avoiding.as_ref(), Part::Avoiding, Place::Turned)?;
    let kept = read
        .only
        .as_ref()
        .map(|only| on.named(only, Part::Only, Place::Kept))
        .transpose()?;
    let dropped = on.given(read.exclude.as_ref(), Part::Exclude, Place::Turned)?;
    let all = graph.reached(&asked, &on.followed, &avoided, direction);
    let sets = (&all, &asked, &avoided);
    let unresolved = calls.map(|calls| unchecked(graph, sets, direction, calls));
    let kept_packages: Option<BTreeSet<_>> = kept.as_ref().map(|kept| kept.externals().collect());
    let dropped_packages: BTreeSet<_> = dropped.externals().collect();
    let call = match direction {
        Direction::Reach => "reach",
        Direction::Dependents => "dependents",
    };
    let mut parts = vec![read.asked.to_string()];
    parts.extend(read.when.map(|when| format!("when={}", spelled(when))));
    parts.extend(
        read.avoiding
            .as_ref()
            .map(|avoiding| format!("avoiding=({avoiding})")),
    );
    let selector = narrowed(
        &format!("{call}({})", parts.join(", ")),
        read.only.as_ref(),
        read.exclude.as_ref(),
    )?;
    let lenient = Lenient::of(&on, &selector);
    let files: Vec<_> = all
        .files
        .iter()
        .map(|(file, _)| (*file, lenient.file(graph, *file)))
        .collect();
    let packages: Vec<_> = all
        .externals
        .iter()
        .map(|(package, _)| (*package, lenient.package(*package)))
        .collect();
    let files = counted(
        &files,
        most,
        |file| {
            kept.as_ref()
                .is_none_or(|kept| kept.holds_file(graph, file))
                && !dropped.holds_file(graph, file)
        },
        |file| named(graph, Node::File(file)),
    );
    let packages = counted(
        &packages,
        most,
        |package| {
            kept_packages
                .as_ref()
                .is_none_or(|kept| kept.contains(&package))
                && !dropped_packages.contains(&package)
        },
        |package| graph.external_name(package).unwrap_or_default().to_owned(),
    );
    Ok(Members {
        selector: selector.to_string(),
        when: spelled(read.point).to_owned(),
        files,
        packages,
        unresolved,
        found: Found {
            asked: one_file(graph, &asked),
            to: None,
            given: given(read),
        },
    })
}

/// Returns the members of `all` that `kept` keeps, in their order,
/// counted, each of the first `most` listed and named by `name`, so that
/// no name is written for a member past them.
pub(super) fn counted<T: Copy>(
    all: &[(T, Certainty)],
    most: usize,
    kept: impl Fn(T) -> bool,
    name: impl Fn(T) -> String,
) -> Counted {
    let mut counted = Counted::default();
    for (member, certainty) in all.iter().copied().filter(|(member, _)| kept(*member)) {
        counted.total += 1;
        if certainty == Certainty::Certain {
            counted.certain += 1;
        }
        if counted.listed.len() < most {
            counted.listed.push((name(member), sure(certainty)));
        }
    }
    counted
}
