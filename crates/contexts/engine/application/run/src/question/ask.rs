// SPDX-License-Identifier: MIT OR Apache-2.0
//! A question asked of a frozen graph: its sets named, a set one of whose names names nothing refused, and the witness or the members found (sections 2 to 4 of `docs/spec/questions.md`).

use std::collections::BTreeSet;

use graph::{
    Certainty, Direction, Followed, Graph, Head, Hop as Hopped, Loads, Node, Position, Role,
    Selector, Set, Witness as Witnessed,
};
use spelling::distance;

use super::answer::{Chain, Counted, Found, Given, Hop, HopWord, Members, Posed, Sure, Witness};
use super::asked::{Part, Unasked};
use super::read::{Read, spelled, strict};
use crate::Because;

/// How many names nearest to one that names nothing are offered, at most.
const NEAREST: usize = 3;

/// Returns how surely `certainty` holds, in the question's words.
pub(crate) const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns `loads` as a hop word.
pub(crate) const fn word(loads: Loads) -> HopWord {
    match loads {
        Loads::AtImport => HopWord::AtImport,
        Loads::Later => HopWord::Later,
        Loads::ForTypes => HopWord::ForTypes,
    }
}

/// Returns the name of `node` on `graph`: a file's path from the top, or
/// `ext:` and a package's dotted name.
pub(super) fn named<R: Role>(graph: &Graph<'_, R>, node: Node<R>) -> String {
    match node {
        Node::File(file) => graph.path(file).unwrap_or_default().to_owned(),
        Node::External(package) => {
            format!("ext:{}", graph.external_name(package).unwrap_or_default())
        }
    }
}

/// Returns `hop` in the question's words: the edge that it shows, with its
/// line where it keeps one.
pub(crate) fn hop<R: Role>(graph: &Graph<'_, R>, hop: &Hopped<R>) -> Hop {
    let (line, mechanism) = match hop {
        Hopped::File(edge) => (
            graph.line(*edge),
            graph.label(edge.mechanism).unwrap_or_default(),
        ),
        Hopped::External(edge) => (graph.external_line(*edge), graph::IMPORT_STATEMENT),
        Hopped::Missing(missing) => (graph.written_line(*missing), graph::IMPORT_STATEMENT),
    };
    let imports = match hop {
        Hopped::Missing(missing) => {
            format!("missing:{}", graph.written(*missing).unwrap_or_default())
        }
        Hopped::File(_) | Hopped::External(_) => {
            hop.to().map_or_else(String::new, |to| named(graph, to))
        }
    };
    Hop {
        file: named(graph, Node::File(hop.from())),
        line: line.map(std::num::NonZeroU32::get),
        imports,
        sure: sure(hop.certainty()),
        when: word(hop.loads()),
        mechanism: mechanism.to_owned(),
    }
}

/// Returns `witness` in the question's words.
fn witness(graph: &Graph<'_, Head>, witness: &Witnessed<Head>) -> Witness {
    Witness {
        sure: sure(witness.certainty()),
        weakest: witness.weakest().map(word),
        start: named(graph, witness.start),
        end: named(graph, witness.end()),
        hops: witness.hops.iter().map(|each| hop(graph, each)).collect(),
    }
}

/// Returns the names of `names` nearest to `text`, at most [`NEAREST`],
/// the nearest first, and those equally near in their order.
pub(crate) fn nearest<'n>(names: impl Iterator<Item = &'n str>, text: &str) -> Vec<String> {
    let mut measured: Vec<(usize, &str)> = names.map(|each| (distance(text, each), each)).collect();
    measured.sort_unstable();
    measured
        .into_iter()
        .take(NEAREST)
        .map(|(_, each)| each.to_owned())
        .collect()
}

/// Writes a name of the graph as the atom of a selector: a path, or a
/// package.
type Atom = for<'n> fn(&'n str) -> Position<'n>;

/// Returns the atom that writes the path `path`.
const fn path_atom(path: &str) -> Position<'_> {
    Position::Path(path)
}

/// Returns the atom that writes the package `name`.
const fn package_atom(name: &str) -> Position<'_> {
    Position::External(name)
}

/// Returns the graph's names nearest to `name`, which names nothing of
/// `graph`, with the atom that writes them: its files, by their paths from
/// the top, where it is one path that is no glob; its packages, by their
/// names, where it is one external package; none otherwise. A file whose
/// path holds a double quote, which no selector writes, is passed over.
fn near(graph: &Graph<'_, Head>, name: &Selector) -> (Vec<String>, Atom) {
    if let Some(path) = name.path() {
        let files = graph.files().filter_map(|file| graph.path(file));
        let near = nearest(files, path).into_iter();
        return (near.filter(|near| !near.contains('"')).collect(), path_atom);
    }
    let near = name.package().map_or_else(Vec::new, |package| {
        let names = graph
            .externals()
            .filter_map(|package| graph.external_name(package));
        nearest(names, package)
    });
    (near, package_atom)
}

/// Returns the one node that `set` names on `graph`, written `//` and its
/// path or `ext:` and its name, where it names one and nothing else.
fn one(graph: &Graph<'_, Head>, set: &Set<Head>) -> Option<String> {
    let files: Vec<_> = set.files(graph).take(2).collect();
    let externals: Vec<_> = set.externals().take(2).collect();
    match (files.as_slice(), externals.as_slice()) {
        ([file], []) => Some(format!("//{}", graph.path(*file)?)),
        ([], [package]) => Some(format!("ext:{}", graph.external_name(*package)?)),
        _ => None,
    }
}

/// Returns the one file that `set` names on `graph`, written `//` and its
/// path, where it names one file and nothing else.
pub(super) fn one_file(graph: &Graph<'_, Head>, set: &Set<Head>) -> Option<String> {
    one(graph, set).filter(|node| node.starts_with("//"))
}

/// Names where a set stands in a question: where it is kept, as a set
/// asked of, a second set and `--only` are, read on the possible graph;
/// or where it is turned from, as a set to avoid and `--exclude` are, read
/// on the certain graph (3.9 of `docs/spec/selector.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Kept.
    Kept,
    /// Turned from.
    Turned,
}

/// The graph that a question is asked of, with what its walk follows.
pub(super) struct On<'g, 'bytes> {
    /// The graph.
    graph: &'g Graph<'bytes, Head>,
    /// What the question's own walk follows: every edge up to its point.
    followed: Followed,
    /// What a call within a set follows where it gives no point of its
    /// own: every edge up to `mentioned`, whatever the question's point
    /// (3.7 and 3.11 of `docs/spec/selector.md`).
    within: Followed,
    /// The question, as the program wrote it.
    posed: Posed,
    /// Each set of the question, with its part, in the order of the parts.
    sets: Vec<(Part, Selector)>,
}

impl<'g, 'bytes> On<'g, 'bytes> {
    /// Returns the graph `graph`, asked what `read` asks.
    pub(super) fn of(graph: &'g Graph<'bytes, Head>, read: &Read) -> Self {
        Self {
            graph,
            followed: Followed::up_to(read.point),
            within: Followed::up_to(graph::Point::Mentioned),
            posed: Posed {
                asked: read.asked.to_string(),
                to: read.to.as_ref().map(Selector::to_string),
                given: given(read),
            },
            sets: [
                (Part::Asked, Some(&read.asked)),
                (Part::To, read.to.as_ref()),
                (Part::Avoiding, read.avoiding.as_ref()),
                (Part::Only, read.only.as_ref()),
                (Part::Exclude, read.exclude.as_ref()),
            ]
            .into_iter()
            .filter_map(|(part, set)| set.map(|set| (part, set.clone())))
            .collect(),
        }
    }

    /// Returns the set that `selector` names at `place`; an empty set
    /// where it is bound to a member in hand, which [`Read`] refuses first.
    pub(super) fn set(&self, selector: &Selector, place: Place) -> Set<Head> {
        let signs = match place {
            Place::Kept => strict(&self.within),
            Place::Turned => strict(&self.within).flipped(),
        };
        selector
            .set(self.graph, signs, None)
            .unwrap_or_else(|_| Set::of_files([], []))
    }

    /// Returns the first name of `selector`, a path, a glob, a unit or an
    /// external package, that names no file and no package of the graph,
    /// in the order written: each read alone, from the graph's files, units
    /// and packages and no edge (4.5 of `docs/spec/questions.md`).
    fn unnamed(&self, selector: &Selector) -> Option<Selector> {
        let mut positions = selector.positions().into_iter();
        positions.find_map(|(position, _)| {
            match position {
                Position::Path(_) | Position::Unit(_) | Position::External(_) => {}
                Position::Missing(_)
                | Position::Kind(_)
                | Position::Member
                | Position::Siblings
                | Position::Walk => return None,
            }
            let name = position.selector()?;
            let set = self.set(&name, Place::Kept);
            let nothing =
                set.files(self.graph).next().is_none() && set.externals().next().is_none();
            nothing.then_some(name)
        })
    }

    /// Returns the sets that a question offers in place of `selector`, one
    /// of whose names, `name`, names nothing: `selector` with every place
    /// that writes `name` given each of the graph's names [`near`] it, in
    /// canonical form, each operand that then repeats another of its
    /// operation written once, and each set once; each set that still holds
    /// a name that names nothing passed over, so that no offer is refused
    /// again (5.5 of `docs/spec/questions.md`).
    fn instead(&self, selector: &Selector, name: &Selector) -> Vec<String> {
        let positions = selector.positions();
        let places: Vec<usize> = positions
            .iter()
            .enumerate()
            .filter(|(_, (position, _))| position.selector().as_ref() == Some(name))
            .map(|(at, _)| at)
            .collect();
        let (near, atom) = near(self.graph, name);
        let sets = near
            .iter()
            .filter_map(|each| {
                let mut places = places.iter();
                places.try_fold(selector.clone(), |set, at| set.replaced(*at, atom(each)))
            })
            .map(|set| set.collapsed())
            .filter(|set| self.unnamed(set).is_none())
            .map(|set| set.to_string());
        sets.fold(Vec::new(), |mut offered, set| {
            if !offered.contains(&set) {
                offered.push(set);
            }
            offered
        })
    }

    /// Returns the set that `selector`, the part `part`, names at `place`,
    /// the empty set where it names nothing by its operators alone (1.8 of
    /// `docs/spec/questions.md`); refused where one of its names names
    /// nothing of the graph, for the first such name (4.5), offering none
    /// in its place where a set of another part holds such a name too, so
    /// that no offer is refused again (5.5).
    pub(super) fn named(
        &self,
        selector: &Selector,
        part: Part,
        place: Place,
    ) -> Result<Set<Head>, Unasked> {
        let Some(name) = self.unnamed(selector) else {
            return Ok(self.set(selector, place));
        };
        let others = self.sets.iter().filter(|(other, _)| *other != part);
        let nearest = if others
            .into_iter()
            .all(|(_, set)| self.unnamed(set).is_none())
        {
            self.instead(selector, &name)
        } else {
            Vec::new()
        };
        Err(Unasked::NamesNothing {
            part,
            selector: selector.to_string(),
            name: name.to_string(),
            nearest,
            posed: Box::new(self.posed.clone()),
        })
    }

    /// Returns the set that `selector`, the part `part`, names at `place`,
    /// where it is given, refused where one of its names names nothing; the
    /// empty set where it is not given.
    fn given(
        &self,
        selector: Option<&Selector>,
        part: Part,
        place: Place,
    ) -> Result<Set<Head>, Unasked> {
        selector.map_or_else(
            || Ok(Set::of_files([], [])),
            |selector| self.named(selector, part, place),
        )
    }
}

/// Returns the parts beside its sets that `read` was asked with.
pub(super) fn given(read: &Read) -> Given {
    Given {
        when: read.when.map(|when| spelled(when).to_owned()),
        avoiding: read.avoiding.as_ref().map(Selector::to_string),
        only: read.only.as_ref().map(Selector::to_string),
        exclude: read.exclude.as_ref().map(Selector::to_string),
        at: read.at.clone(),
    }
}

/// Returns the selector that the text `set`, a canonical form, writes,
/// narrowed: intersected with `only` and with `exclude` taken away, each
/// where it is given.
///
/// # Errors
///
/// [`Unasked::NoSelector`], where the text so made does not read, which a
/// canonical form always does (8.26 of `docs/spec/selector.md`).
fn narrowed(
    set: &str,
    only: Option<&Selector>,
    exclude: Option<&Selector>,
) -> Result<Selector, Unasked> {
    let mut text = format!("({set})");
    if let Some(only) = only {
        text = format!("({text} intersect ({only}))");
    }
    if let Some(exclude) = exclude {
        text = format!("({text} except ({exclude}))");
    }
    Selector::read(&text, "").map_err(|refusal| Unasked::NoSelector {
        part: if exclude.is_some() {
            Part::Exclude
        } else {
            Part::Only
        },
        at: refusal.at,
        why: Because::of(declarations::Why::selector(refusal.reason)),
    })
}

/// Returns what `why` answers on `graph` of `read`: the witness from the
/// first set to the second, narrowed, avoiding the set to avoid.
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where a name of the first set, of the second
/// before it is narrowed, or of a set to avoid, to keep or to drop names
/// nothing of the graph.
pub(crate) fn why(graph: &Graph<'_, Head>, read: &Read) -> Result<Chain, Unasked> {
    let on = On::of(graph, read);
    let Some(to) = &read.to else {
        return Err(Unasked::NoSelector {
            part: Part::To,
            at: 0,
            why: Because::words("`why` asks for a second set."),
        });
    };
    let from_set = on.named(&read.asked, Part::Asked, Place::Kept)?;
    let to_set = on.named(to, Part::To, Place::Kept)?;
    let avoided = on.given(read.avoiding.as_ref(), Part::Avoiding, Place::Turned)?;
    on.given(read.only.as_ref(), Part::Only, Place::Kept)?;
    on.given(read.exclude.as_ref(), Part::Exclude, Place::Turned)?;
    let to = narrowed(&to.to_string(), read.only.as_ref(), read.exclude.as_ref())?;
    let ends = on.set(&to, Place::Kept);
    let found = graph
        .witness(&from_set, &ends, &on.followed, &avoided)
        .map(|chain| witness(graph, &chain));
    Ok(Chain {
        from: read.asked.to_string(),
        to: to.to_string(),
        when: spelled(read.point).to_owned(),
        avoiding: read.avoiding.as_ref().map(Selector::to_string),
        witness: found,
        found: Found {
            asked: one_file(graph, &from_set),
            to: one(graph, &to_set),
            given: given(read),
        },
    })
}

/// Returns what `reach`, or `dependents`, answers on `graph` of `read`, as
/// `direction` says: every file and package of the possible graph's
/// answer, each with how surely, narrowed.
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where a name of the set asked of, or of a set
/// to avoid, to keep or to drop names nothing of the graph.
pub(crate) fn reached(
    graph: &Graph<'_, Head>,
    read: &Read,
    direction: Direction,
    most: usize,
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
    let kept_packages: Option<BTreeSet<_>> = kept.as_ref().map(|kept| kept.externals().collect());
    let dropped_packages: BTreeSet<_> = dropped.externals().collect();
    let files = counted(
        &all.files,
        most,
        |file| {
            kept.as_ref()
                .is_none_or(|kept| kept.holds_file(graph, file))
                && !dropped.holds_file(graph, file)
        },
        |file| named(graph, Node::File(file)),
    );
    let packages = counted(
        &all.externals,
        most,
        |package| {
            kept_packages
                .as_ref()
                .is_none_or(|kept| kept.contains(&package))
                && !dropped_packages.contains(&package)
        },
        |package| graph.external_name(package).unwrap_or_default().to_owned(),
    );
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
    let set = format!("{call}({})", parts.join(", "));
    Ok(Members {
        selector: narrowed(&set, read.only.as_ref(), read.exclude.as_ref())?.to_string(),
        when: spelled(read.point).to_owned(),
        files,
        packages,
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
