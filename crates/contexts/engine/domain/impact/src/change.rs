// SPDX-License-Identifier: MIT OR Apache-2.0
//! One change as the graph sees it, against one base: the two graphs aligned, the files that it touches, its starts, and the hop that joins a start that it leaves alone to a file that it touches.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use graph::{Alignment, Base, Certainty, FileId, Graph, Head, Loads, Role};

use crate::owed::Step;
use crate::recording::Recording;
use crate::seen::{Seen, Touches};

/// One change against one base: the base's graph aligned with the head's,
/// and what the change does to the files of the two.
#[derive(Clone, Debug)]
pub struct Change<'a, 'base, 'head> {
    /// The base's graph and the head's, their files paired by their paths.
    pub(crate) aligned: &'a Alignment<'base, 'head>,
    /// The path of each file of either graph that the change touches.
    pub(crate) touched: BTreeSet<&'a str>,
    /// The files of the base that may load any file.
    pub(crate) loads_any: BTreeSet<FileId<Base>>,
    /// The files that the change leaves alone and whose edges differ
    /// between the two graphs, each with the hop that joins it to a file
    /// that the change touches, where one does: an edge of it that differs,
    /// or else its edge to a touched file that the lookup of such an edge
    /// reads; where that file is the `__init__.py` of a folder, its edge
    /// that keeps the same line as the edge that differs (2.32 of
    /// `docs/spec/graph.md`).
    pub(crate) differing: BTreeMap<FileId<Base>, Option<Step>>,
    /// Every path that the change touches, of every kind of file.
    pub(crate) touches: Touches,
    /// What a recording shows of the change, where one is given.
    pub(crate) seen: Option<Seen>,
}

/// The graph that alone holds an edge that differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Holds {
    /// The head's: the change brought the edge.
    Head,
    /// The base's: the edge went away.
    Base,
}

/// A file that an edge that differs goes to, on the graph that holds the
/// edge, with the line that the edge keeps there, where it keeps one (2.32
/// of `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug)]
enum Target {
    /// A file of the head, which the head's edge goes to.
    Head(FileId<Head>, Option<NonZeroU32>),
    /// A file of the base, which the base's edge goes to.
    Base(FileId<Base>, Option<NonZeroU32>),
}

/// What an edge that differs is chosen by, the least first: a certain one,
/// then the head's, then by the path of the file that it goes to, its hop
/// word and its mechanism's label (2.6 of `docs/spec/impact.md`).
type Rank<'g> = (Certainty, Holds, &'g str, Loads, &'g str);

impl<'a, 'base, 'head> Change<'a, 'base, 'head> {
    /// Returns the change of the two graphs of `aligned`, whose files are
    /// paired by their paths alone: `touched` the paths of the files that it
    /// adds, removes or edits, and `loads_any` those of the files that may
    /// load any file. Of `loads_any`, a file that the change touches, or
    /// that the base does not hold, is passed over.
    #[must_use]
    pub fn new(
        aligned: &'a Alignment<'base, 'head>,
        touched: impl IntoIterator<Item = &'a str>,
        loads_any: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        let touched: BTreeSet<&str> = touched.into_iter().collect();
        let base = aligned.base();
        let loads_any = loads_any
            .into_iter()
            .filter(|path| !touched.contains(path))
            .filter_map(|path| base.file(path))
            .collect();
        let differing = differing(aligned, &touched);
        Self {
            aligned,
            touched,
            loads_any,
            differing,
            touches: Touches::default(),
            seen: None,
        }
    }

    /// Returns the change with every path that it touches, `touches`, of
    /// every kind of file, and what `recording` shows of it, where one is
    /// given: the uses that the change touches, joined to the walk as edges
    /// of the mechanism `recorded` (section 6 of `docs/spec/impact.md`).
    #[must_use]
    pub fn recorded(mut self, touches: Touches, recording: Option<&Recording>) -> Self {
        if let Some(recording) = recording {
            let (base, head) = (self.aligned.base(), self.aligned.head());
            self.seen = Some(Seen::of(recording, &touches, (&base, &head)));
        }
        self.touches = touches;
        self
    }

    /// Returns the base's graph, whose edges a chain's steps are, save one
    /// that the change brought.
    #[must_use]
    pub const fn base(&self) -> Graph<'base, Base> {
        self.aligned.base()
    }

    /// Returns the starts that the base holds: the files that the change
    /// touches, and those that it leaves alone and whose edges differ.
    pub(crate) fn starts(&self) -> BTreeSet<FileId<Base>> {
        let base = self.aligned.base();
        self.touched
            .iter()
            .filter_map(|path| base.file(path))
            .chain(self.differing.keys().copied())
            .collect()
    }
}

/// Returns the files that both graphs of `aligned` hold, that are not in
/// `touched`, and whose edges, into files or into external packages, differ
/// between the two, each with the hop that joins it to a file of `touched`,
/// where one does: the edge that differs and goes to one, the least as
/// [`Rank`] orders them; or else, where none does, its edge to the file of
/// `touched` that [`asked`] gives, the edge that keeps the same line as the
/// one that differs where [`read`] asks that.
fn differing(
    aligned: &Alignment<'_, '_>,
    touched: &BTreeSet<&str>,
) -> BTreeMap<FileId<Base>, Option<Step>> {
    let (base, head) = (aligned.base(), aligned.head());
    let difference = aligned.difference();
    let added = difference.added.iter().map(|edge| {
        let label = head.label(edge.mechanism).unwrap_or_default();
        let to = head.path(edge.to).filter(|path| touched.contains(path));
        let rank = to.map(|to| (edge.certainty, Holds::Head, to, edge.loads, label));
        let further = rank.map(|rank| (rank, Step::Head(*edge)));
        (
            aligned.base_file(edge.from),
            further,
            Some(Target::Head(edge.to, head.line(*edge))),
        )
    });
    let removed = difference.removed.iter().map(|edge| {
        let label = base.label(edge.mechanism).unwrap_or_default();
        let to = base.path(edge.to).filter(|path| touched.contains(path));
        let rank = to.map(|to| (edge.certainty, Holds::Base, to, edge.loads, label));
        let further = rank.map(|rank| (rank, Step::Base(*edge)));
        let target = Target::Base(edge.to, base.line(*edge));
        (Some(edge.from), further, Some(target))
    });
    let added_outside = difference.added_externals.iter();
    let added_outside = added_outside.map(|edge| (aligned.base_file(edge.from), None, None));
    let removed_outside = difference.removed_externals.iter();
    let removed_outside = removed_outside.map(|edge| (Some(edge.from), None, None));
    let outside = added_outside.chain(removed_outside);

    let mut found: BTreeMap<FileId<Base>, Option<(Rank<'_>, Step)>> = BTreeMap::new();
    let mut targets: BTreeMap<FileId<Base>, Vec<Target>> = BTreeMap::new();
    for (file, further, target) in added.chain(removed).chain(outside) {
        let alone = |file: &FileId<Base>| {
            let touched = base.path(*file).is_none_or(|path| touched.contains(path));
            !touched && aligned.head_file(*file).is_some()
        };
        let Some(file) = file.filter(alone) else {
            continue;
        };
        targets.entry(file).or_default().extend(target);
        let least = found.entry(file).or_default();
        if let Some(further) = further
            && least.as_ref().is_none_or(|(rank, _)| further.0 < *rank)
        {
            *least = Some(further);
        }
    }
    found
        .into_iter()
        .map(|(file, further)| {
            let further = further.map(|(_, step)| step).or_else(|| {
                let targets = targets.get(&file).map_or(&[][..], Vec::as_slice);
                asked(aligned, touched, file, targets)
            });
            (file, further)
        })
        .collect()
}

/// Returns the hop from `file`, a file that the change leaves alone, to a
/// file of `touched` that the lookup of an edge of `file` that differs
/// reads, where one does: for each of `targets`, the files that the edges
/// that differ go to, what [`read`] gives on the graph that holds the edge,
/// over the edge of `file` that keeps the same line as the one that differs
/// where it gives a line (2.32 of `docs/spec/graph.md`), the line read only
/// of an edge to such a file. The hop is an edge of the base's graph: an
/// edge of `file` to a file of `touched` that the head alone held would
/// differ, and [`differing`] takes such an edge before it asks this. Of
/// several, a certain one first, then the first by the path of the file
/// that it goes to, its hop word and its mechanism's label.
fn asked(
    aligned: &Alignment<'_, '_>,
    touched: &BTreeSet<&str>,
    file: FileId<Base>,
    targets: &[Target],
) -> Option<Step> {
    let (base, head) = (aligned.base(), aligned.head());
    let mut any = BTreeSet::new();
    let mut kept: BTreeMap<&str, BTreeSet<NonZeroU32>> = BTreeMap::new();
    let found = targets.iter().flat_map(|target| match *target {
        Target::Head(to, line) => read(&head, to, line, touched),
        Target::Base(to, line) => read(&base, to, line, touched),
    });
    for (path, line) in found {
        match line {
            None => any.insert(path),
            Some(line) => kept.entry(path).or_default().insert(line),
        };
    }
    base.edges_from(file)
        .filter_map(|edge| {
            let to = base.path(edge.to)?;
            let same = |lines: &BTreeSet<NonZeroU32>| {
                base.line(edge).is_some_and(|line| lines.contains(&line))
            };
            if !any.contains(to) && !kept.get(to).is_some_and(same) {
                return None;
            }
            let label = base.label(edge.mechanism).unwrap_or_default();
            Some(((edge.certainty, to, edge.loads, label), edge))
        })
        .min_by(|one, other| one.0.cmp(&other.0))
        .map(|(_, edge)| Step::Base(edge))
}

/// Returns the path of each file of `touched` that the lookup of `file` on
/// `graph` reads, by the edge that keeps `line` (2.32 of
/// `docs/spec/graph.md`), each with the line that the start's edge to it
/// must keep, or none where any edge of the start may go to it: the package
/// file of 2.52 there, each file that the name of the package of `file`
/// gives, the name of its module without its last part, as an `__init__.py`
/// that now makes the name or no longer does (2.24 there), over any edge;
/// or, where that name gives none, the `__init__.py` of `file`'s folder,
/// where the graph holds it, over the edge that keeps `line` alone, and so
/// over none that keeps another line or none, as a test module's edge to its
/// folder's `__init__.py` keeps none.
fn read<'g, R: Role>(
    graph: &Graph<'g, R>,
    file: FileId<R>,
    line: Option<NonZeroU32>,
    touched: &BTreeSet<&str>,
) -> Vec<(&'g str, Option<NonZeroU32>)> {
    let package = graph
        .module(file)
        .and_then(|module| module.rsplit_once('.'))
        .map_or_else(Vec::new, |(name, _)| graph.files_of(graph.gives(name)));
    let named: Vec<(&str, Option<NonZeroU32>)> = package
        .into_iter()
        .filter_map(|file| graph.path(file))
        .filter(|path| touched.contains(path))
        .map(|path| (path, None))
        .collect();
    if !named.is_empty() {
        return named;
    }
    let folder = graph.path(file).map(|path| match path.rsplit_once('/') {
        Some((folder, _)) => format!("{folder}/__init__.py"),
        None => "__init__.py".to_owned(),
    });
    let folder = folder
        .and_then(|init| graph.file(&init))
        .and_then(|init| graph.path(init))
        .filter(|path| touched.contains(path));
    folder
        .zip(line)
        .map(|(path, line)| (path, Some(line)))
        .into_iter()
        .collect()
}

/// Returns the suite of `head`: the path of each of its test modules, in
/// the order of the paths (2.63 of `docs/spec/graph.md`).
#[must_use]
pub fn suite(head: &Graph<'_, Head>) -> Vec<String> {
    tests(head).map(|(_, path)| path.to_owned()).collect()
}

/// Returns the test modules of `head`, each with its path, in the order of
/// their paths (2.63 of `docs/spec/graph.md`).
pub(crate) fn tests<'g>(
    head: &'g Graph<'_, Head>,
) -> impl Iterator<Item = (FileId<Head>, &'g str)> {
    head.files()
        .filter_map(|file| Some((file, head.path(file)?)))
        .filter(|(_, path)| graph::test_module(path))
}
