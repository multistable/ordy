// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase's statements, strings, declarations and calls read in pieces, each a run of files in the codebase's order, on what runs the pieces: a [`Spread`], which a caller gives, since nothing here starts a thread. Each piece reads through the lookups that read the names, kept and shared, and gives its content numbered as the one builder numbers its paths; what each gives is given to the builder in the order of the pieces, and what the lookups of each piece read beyond those kept is kept in its turn, once its wave is done, so that each later wave reads through all that the earlier ones read. The imports are read first by one piece alone, which reads the names that most files import before any wave reads them.

use std::ops::Range;

use super::super::codebase::Codebase;
use super::super::fold::Pending;
use super::super::pytest::Basedirs;
use super::super::strings;
use super::super::walk::{Learnt, Lookups};
use super::{Declaring, Files, Linking, missing};
use crate::build::{AskedBy, Builder, Piece};
use crate::spread::Spread;

/// How many pieces linking reads the files in: four for each that it reads
/// at once, in waves of as many as it reads at once, each given to the
/// builder and kept before the next starts, so that a piece of slow files
/// holds up its wave alone, what waits to be given is one wave's, and a
/// name that several pieces of one wave read is read by each of them and
/// by no later wave.
const PIECES_A_RUNNER: usize = 4;

/// The most pieces that linking reads at once, whatever the spread's
/// width: past eight, a link of home-assistant's 20,686 files after an
/// edit fell little more in wall time, and each piece more read again what
/// its wave's others read.
const MOST_AT_ONCE: usize = 8;

/// Returns how many pieces linking reads at once on `spread`: as many as
/// it runs, up to [`MOST_AT_ONCE`].
fn at_once(spread: &impl Spread) -> usize {
    spread.width().clamp(1, MOST_AT_ONCE)
}

/// Returns the runs of files, by their places among `files`, that linking
/// reads `width` at once: one where it reads them in turn, else
/// [`PIECES_A_RUNNER`] for each that it reads at once, each of as many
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

/// What a piece of the codebase gives: what its files give, each path
/// numbered as the builder numbers it, the missing imports that wait for
/// every file, the edges at import, each its file and its target, the
/// names that its files' lookups asked, and what its lookups read beyond
/// those kept.
type Given = (
    Piece,
    Vec<Pending>,
    Vec<(usize, usize)>,
    Vec<(usize, String, AskedBy)>,
    Learnt,
);

/// What every piece of a codebase linked apart reads and none changes:
/// the codebase, the lookups that read its names, kept, what linking reads
/// of each file once, and the basedirs.
struct Shared<'s, 'index, 'given> {
    /// The codebase.
    codebase: &'index Codebase<'given>,
    /// The lookups that read its names, kept.
    lookups: &'s Lookups<'index, 'given>,
    /// What linking reads of each file once.
    files: &'index Files<'given>,
    /// The basedirs that each file's statements are read through.
    basedirs: &'index Basedirs<'given>,
}

impl<'index, 'given> Shared<'_, 'index, 'given> {
    /// Returns the codebase read apart, by lookups that read through those
    /// kept, nothing read since.
    fn apart(&self) -> Linking<'index, 'given> {
        Linking::of(
            self.codebase,
            self.lookups.over(),
            self.basedirs,
            self.files,
        )
    }

    /// Returns what the imports of the files at `run` give, each path
    /// numbered as `builder` numbers it.
    fn imports(&self, run: Range<usize>, builder: &Builder) -> Given {
        let mut own = self.apart();
        let mut giving = builder.piece();
        let (mut pending, mut at_import) = (Vec::new(), Vec::new());
        for file in run {
            own.imports(&mut giving, file, (&mut pending, &mut at_import));
        }
        let learnt = own.lookups.learnt();
        (giving.given(), pending, at_import, own.asks, learnt)
    }

    /// Returns what the strings, declarations and calls of the files at
    /// `run` give, each path numbered as `builder` numbers it, and the
    /// names that their lookups asked.
    fn strings(
        &self,
        run: Range<usize>,
        builder: &Builder,
    ) -> (Piece, Vec<(usize, String, AskedBy)>, Learnt) {
        let mut own = self.apart();
        let mut giving = builder.piece();
        let linked = |file: usize| run.contains(&file);
        strings::give(&mut own, &mut giving, (&linked, &|_, _| true));
        let learnt = own.lookups.learnt();
        (giving.given(), own.asks, learnt)
    }
}

/// Gives `builder` each name that the lookups of a piece of `linking`'s
/// codebase asked, by its file's path, as the names that linking asked in
/// turn are given it once every file is read: the builder keeps each once,
/// so that a piece's names are let go as it is given.
fn asked(builder: &mut Builder, linking: &Linking<'_, '_>, asks: Vec<(usize, String, AskedBy)>) {
    for (file, name, by) in asks {
        if let Some(path) = linking.path(file) {
            builder.asked(path, &name, by);
        }
    }
}

/// Gives `builder` what each import of each file of `linking`'s codebase
/// gives, as [`Linking::edges`] does, the files read in pieces on
/// `spread`, each missing import ignored where `ignored` ignores a path at
/// which its file would stand and an extension module where `declaring`
/// declares one there; where the spread runs one piece at once,
/// every file is read in turn by `linking` itself. The pieces read
/// through what `linking`'s lookups read of the names, kept, and each
/// gives its content numbered as `builder` numbers its paths; the first
/// piece is read alone, and each wave's pieces are kept in their order
/// before the next wave.
pub(super) fn edges<'index, 'given>(
    (linking, files): (&mut Linking<'index, 'given>, &'index Files<'given>),
    builder: &mut Builder,
    (ignored, declaring): (&dyn Fn(&str) -> bool, &Declaring<'_>),
    spread: &impl Spread,
) {
    let runs = pieces(linking.codebase.files.len(), at_once(spread));
    if runs.len() < 2 {
        linking.edges(builder, (ignored, declaring));
        return;
    }
    linking.lookups.keep();
    let (mut pending, mut at_import) = (Vec::new(), Vec::new());
    let (lead, rest) = runs.split_at(1.min(runs.len()));
    for wave in std::iter::once(lead).chain(rest.chunks(at_once(spread))) {
        let given = {
            let shared = Shared {
                codebase: linking.codebase,
                lookups: &linking.lookups,
                files,
                basedirs: linking.basedirs,
            };
            let numbering: &Builder = builder;
            spread.each(wave, &|run| shared.imports(run.clone(), numbering))
        };
        for (piece, waiting, loading, asks, learnt) in given {
            builder.absorb(piece);
            pending.extend(waiting);
            at_import.extend(loading);
            asked(builder, linking, asks);
            linking.lookups.fold(learnt);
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
        (ignored, declaring),
    );
}

/// Gives `builder` the edges of each file's strings and declarations, and
/// what they write that gives no edge, as [`strings::give`] gives them for
/// every file, the files read in pieces on `spread`, in waves, each kept
/// before the next, as [`edges`] reads them; where the spread runs one
/// piece at once, every file is read in turn by `linking` itself.
pub(super) fn strings<'index, 'given>(
    (linking, files): (&mut Linking<'index, 'given>, &'index Files<'given>),
    builder: &mut Builder,
    spread: &impl Spread,
) {
    let runs = pieces(linking.codebase.files.len(), at_once(spread));
    if runs.len() < 2 {
        strings::give(linking, builder, (&|_| true, &|_, _| true));
        return;
    }
    linking.lookups.keep();
    for wave in runs.chunks(at_once(spread)) {
        let given = {
            let shared = Shared {
                codebase: linking.codebase,
                lookups: &linking.lookups,
                files,
                basedirs: linking.basedirs,
            };
            let numbering: &Builder = builder;
            spread.each(wave, &|run| shared.strings(run.clone(), numbering))
        };
        for (piece, asks, learnt) in given {
            builder.absorb(piece);
            asked(builder, linking, asks);
            linking.lookups.fold(learnt);
        }
    }
}
