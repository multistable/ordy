// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase's statements, strings, declarations and calls read in pieces, each a run of files in the codebase's order with lookups of its own, on what runs the pieces: a [`Spread`], which a caller gives, since nothing here starts a thread; and what each piece gives, given to the one builder in the order of the pieces.

use std::ops::Range;

use super::super::codebase::Codebase;
use super::super::lookup::Lookup;
use super::super::order::Orders;
use super::super::pytest::Basedirs;
use super::super::strings;
use super::super::walk::Lookups;
use super::{Files, Linking, missing};
use crate::build::Builder;

/// Runs pieces of work that need nothing of one another: what the caller
/// gives it to run on, a pool of threads or none.
pub trait Spread {
    /// Returns how many pieces it runs at once: one where it runs them in
    /// turn.
    fn width(&self) -> usize;

    /// Returns what `one` gives of each piece, from 0 to `pieces`, in the
    /// order of the pieces: each piece given to `one` once, in any order
    /// and on any thread, and what it gives kept at its place.
    fn spread<R: Send>(&self, pieces: usize, one: &(dyn Fn(usize) -> R + Sync)) -> Vec<R>;
}

/// Runs each piece in turn, on the thread that asks.
#[derive(Clone, Copy, Debug, Default)]
pub struct InTurn;

impl Spread for InTurn {
    fn width(&self) -> usize {
        1
    }

    fn spread<R: Send>(&self, pieces: usize, one: &(dyn Fn(usize) -> R + Sync)) -> Vec<R> {
        (0..pieces).map(one).collect()
    }
}

/// How many pieces a spread of each width reads the files in: four for
/// each that it runs at once, in four waves, each as many pieces as it runs
/// at once and given to the builder before the next starts, so that a
/// piece of slow files holds up its wave alone, and what waits to be given
/// is one wave's.
const PIECES_A_RUNNER: usize = 4;

/// Returns the runs of files, by their places among `files`, that a
/// spread of width `width` reads: one where it runs pieces in turn, else
/// [`PIECES_A_RUNNER`] for each that it runs at once, each of as many
/// files as the others or one more, in the files' order.
fn pieces(files: usize, width: usize) -> Vec<Range<usize>> {
    let count = if width < 2 {
        1
    } else {
        width.saturating_mul(PIECES_A_RUNNER).clamp(1, files.max(1))
    };
    let (each, more) = (files / count, files % count);
    let mut start = 0;
    (0..count)
        .map(|piece| {
            let end = start + each + usize::from(piece < more);
            let run = start..end;
            start = end;
            run
        })
        .collect()
}

/// What a piece of the codebase gives: the builder that it gave its
/// content to, the missing imports that wait for every file, the edges at
/// import, each its file and its target, and the names that its files'
/// lookups asked.
type Piece = (
    Builder,
    Vec<super::super::fold::Pending>,
    Vec<(usize, usize)>,
    Vec<(usize, String, crate::build::AskedBy)>,
);

/// What every piece of a codebase linked apart reads and none changes:
/// the codebase, the lookup of its names, what is known of the order of
/// its roots once its names are read, what linking reads of each file once,
/// and the basedirs.
struct Shared<'index, 'given> {
    /// The codebase.
    codebase: &'index Codebase<'given>,
    /// The lookup of its names.
    index: &'index Lookup<'given>,
    /// What is known of the order of its roots.
    orders: Orders,
    /// What linking reads of each file once.
    files: &'index Files<'given>,
    /// The basedirs that each file's statements are read through.
    basedirs: &'index Basedirs<'given>,
}

impl<'index, 'given> Shared<'index, 'given> {
    /// Returns what the pieces of `linking`'s codebase share, `files`
    /// among it.
    fn of(linking: &Linking<'index, 'given>, files: &'index Files<'given>) -> Self {
        Self {
            codebase: linking.codebase,
            index: linking.lookups.index(),
            orders: linking.lookups.orders.clone(),
            files,
            basedirs: linking.basedirs,
        }
    }

    /// Returns the codebase read apart, by lookups of its own, nothing
    /// asked of them yet.
    fn apart(&self) -> Linking<'index, 'given> {
        let lookups = Lookups::new(self.index, self.orders.clone());
        Linking::of(self.codebase, lookups, self.basedirs, self.files)
    }
}

/// Gives `builder` what each import of each file of `linking`'s codebase
/// gives, as [`Linking::edges`] does, the files read in pieces on
/// `spread`, each missing import ignored where `ignored` ignores a path at
/// which its file would stand; where the spread runs one piece at once,
/// every file is read in turn by `linking` itself.
pub(super) fn edges<'index, 'given>(
    (linking, files): (&mut Linking<'index, 'given>, &'index Files<'given>),
    builder: &mut Builder,
    ignored: &dyn Fn(&str) -> bool,
    spread: &impl Spread,
) {
    let runs = pieces(linking.codebase.files.len(), spread.width());
    if runs.len() < 2 {
        linking.edges(builder, ignored);
        return;
    }
    let shared = Shared::of(linking, files);
    let one = |run: Range<usize>| -> Piece {
        let mut own = shared.apart();
        let mut given = Builder::default();
        let (mut pending, mut at_import) = (Vec::new(), Vec::new());
        for file in run {
            own.imports(&mut given, file, (&mut pending, &mut at_import));
        }
        (given, pending, at_import, own.asks)
    };
    let (mut pending, mut at_import) = (Vec::new(), Vec::new());
    for wave in runs.chunks(spread.width().max(1)) {
        let run = |piece: usize| one(wave.get(piece).cloned().unwrap_or_default());
        for (given, waiting, loading, asks) in spread.spread(wave.len(), &run) {
            builder.absorb(given);
            pending.extend(waiting);
            at_import.extend(loading);
            linking.asks.extend(asks);
        }
    }
    let installs = linking
        .codebase
        .files
        .iter()
        .map(|file| file.facts.installs);
    let paths = |file: usize| linking.path(file);
    missing::put(
        builder,
        pending,
        (installs.collect(), &at_import),
        &paths,
        ignored,
    );
}

/// Gives `builder` the edges of each file's strings and declarations, and
/// what they write that gives no edge, as [`strings::give`] gives them for
/// every file, the files read in pieces on `spread`; where the spread runs
/// one piece at once, every file is read in turn by `linking` itself.
pub(super) fn strings<'index, 'given>(
    (linking, files): (&mut Linking<'index, 'given>, &'index Files<'given>),
    builder: &mut Builder,
    spread: &impl Spread,
) {
    let runs = pieces(linking.codebase.files.len(), spread.width());
    if runs.len() < 2 {
        strings::give(linking, builder, (&|_| true, &|_, _| true));
        return;
    }
    let shared = Shared::of(linking, files);
    let one = |run: Range<usize>| {
        let mut own = shared.apart();
        let mut given = Builder::default();
        strings::give(
            &mut own,
            &mut given,
            (&|file| run.contains(&file), &|_, _| true),
        );
        (given, own.asks)
    };
    for wave in runs.chunks(spread.width().max(1)) {
        let run = |piece: usize| one(wave.get(piece).cloned().unwrap_or_default());
        for (given, asks) in spread.spread(wave.len(), &run) {
            builder.absorb(given);
            linking.asks.extend(asks);
        }
    }
}
