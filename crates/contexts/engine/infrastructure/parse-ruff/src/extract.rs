// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor: one file's bytes read into its facts.

use std::borrow::Cow;
use std::ops::Range;

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus};

use crate::encoding::declared;
use crate::folded::{Folds, folds};
use crate::installs::installs;
use crate::syntax::{DEPTH, fits, parse, pragmas, stopped, too_deep, too_long};
use crate::text::Lines;
use crate::walk::{Read, read};

/// The extractor that this crate is, by the version that its facts state.
///
/// Every change to what [`extract`] gives for some bytes raises it: a change
/// to what is read, to the parser's pin, to the version of one of Unicode's
/// tables that the parser reads names with, to the grammar that a file is
/// read under, or to a bound.
pub const EXTRACTOR: Extractor = Extractor::new(19);

/// What [`extract`] gives over the fixed inputs of `src/pinned.rs`, as a
/// digest, with the number of the extractor that gave it. A change to what
/// it gives moves the digest, and the test there fails until [`EXTRACTOR`]
/// is raised and this pin is written again at the raised number, as the
/// test's message gives it; a digest moved with nothing that it gives
/// changed, by the toolchain, the random generator, the seal or the inputs,
/// is written again at the same number, with the reason in that change.
#[cfg(test)]
pub(crate) const PINNED: (u32, &str) = (19, "06d8df2516f81fb7");

/// The crates of Unicode's tables that the parser reads names with, each at
/// the version that [`EXTRACTOR`] was made with: which characters a name
/// may hold, the form that a name is normalised to, and the names of
/// characters. A table that moves may read a file otherwise, so a test
/// holds the lock file to each of these versions, and fails until
/// [`EXTRACTOR`] is raised with the table.
#[cfg(test)]
pub(crate) const TABLES: [(&str, &str); 3] = [
    ("ruff_unicode_names2", "0.0.23"),
    ("unicode-ident", "1.0.27"),
    ("unicode-normalization", "0.1.26"),
];

/// The stack that a file is parsed and read on, in bytes: 16 MiB, twice and
/// more what a statement at the bound, [`DEPTH`], takes in the way of
/// nesting that costs most, read without optimisation. [`extract`] reads on
/// the thread that calls it, and [`Ruff`](crate::Ruff) states this stack, which a
/// caller gives that thread.
pub(crate) const STACK: usize = 16 << 20;

/// Returns the facts of the file whose bytes are `bytes`: a function of the
/// bytes and of [`EXTRACTOR`] alone, which takes no path, no setting and no
/// other file, and keeps nothing from one call to the next.
///
/// The parse status says how far the bytes were read:
///
/// - a file that declares an encoding other than UTF-8, in a comment on its
///   first or its second line as Python reads one, is not read, save where
///   every byte is ASCII and the encoding, by a short list of names, reads
///   each as that character; and neither are bytes that are not UTF-8: the
///   facts of a file not read hold nothing but their header;
/// - a file of more bytes than the parser counts, 4,294,967,295, is not read
///   either, and is refused on its first line in the parser's words;
/// - any other file is read whole under the grammar of Python 3.15, whatever
///   the parser meets, with each place that the grammar refuses.
///
/// A statement at the top of the file that nests deeper than [`DEPTH`] is
/// not read, and the reading goes on after it: the facts hold what stands
/// outside each statement not read, and a [`Cap::Depth`] with the line of
/// each, in the order of the file. From a statement that holds the first
/// place where the text is not well formed, the rest of the file is one
/// statement, not read where it could nest deeper than the bound. The
/// parser and the walk run on the thread that calls, whose stack must hold
/// what `Ruff` states, 16 MiB, which a statement at the bound fits in, so
/// that no input outruns it; a parser that stops with a panic is answered
/// as a place that it refuses. Nothing that Python refuses for where a statement
/// stands is refused here: the parser admits a `lazy import` inside a
/// function, and the facts say where it stands.
///
/// # Examples
///
/// ```
/// use ordy_parse_ruff::{EXTRACTOR, extract};
///
/// let facts = extract(b"import typing\nif typing.TYPE_CHECKING:\n    from os import PathLike\nlazy import json\n");
///
/// assert!(facts.whole(EXTRACTOR));
/// assert_eq!(facts.imports.len(), 3);
/// assert_eq!(facts.imports[1].binds(), Some("PathLike"));
/// assert!(facts.imports[2].lazy);
/// ```
#[must_use]
pub fn extract(bytes: &[u8]) -> Facts {
    let content = ContentId::of(bytes);
    if let Some(encoding) = declared(bytes) {
        return facts(
            content,
            ParseStatus::Encoded { encoding },
            Vec::new(),
            Read::default(),
        );
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            let offset = u64::try_from(error.valid_up_to()).unwrap_or(u64::MAX);
            return facts(
                content,
                ParseStatus::NotUtf8 { offset },
                Vec::new(),
                Read::default(),
            );
        }
    };
    if !fits(text.len()) {
        return facts(content, too_long(), Vec::new(), Read::default());
    }
    // What is read is the text with each statement not read made its line
    // ends, so that every line after it is where it is in the file; each
    // starts a line, its cap's.
    let left_out = too_deep(text);
    let (within, starts) = blanked(text, &left_out);
    let lines = Lines::of(&within);
    let caps = starts
        .iter()
        .map(|start| Cap::Depth {
            bound: DEPTH,
            line: lines.place(*start).line,
        })
        .collect();
    // A parser that stops with a panic is answered as a place that it
    // refuses, in the words that it stopped with.
    let (parse, said) = caught(|| reading(&within, &lines, &starts))
        .unwrap_or_else(|said| (stopped(said), Read::default()));
    facts(content, parse, caps, said)
}

/// Returns `text` with each statement of `left_out` made as many line ends
/// as it holds, each a bare carriage return, which no line end before it
/// joins as a line feed would join a carriage return: the statements are
/// read as blank lines, and each line after them is where it is in the
/// file. Returns too where each of them starts in that text. Each place of
/// `left_out` starts and ends between two characters, in the order of the
/// text.
fn blanked<'a>(text: &'a str, left_out: &[Range<usize>]) -> (Cow<'a, str>, Vec<usize>) {
    if left_out.is_empty() {
        return (Cow::Borrowed(text), Vec::new());
    }
    let (mut within, mut starts, mut kept) = (String::new(), Vec::new(), 0);
    for statement in left_out {
        within.push_str(text.get(kept..statement.start).unwrap_or_default());
        starts.push(within.len());
        let held = text.get(statement.clone()).unwrap_or_default();
        let ends = (held.matches('\n').count() + held.matches('\r').count())
            .saturating_sub(held.matches("\r\n").count());
        within.push_str(&"\r".repeat(ends));
        kept = statement.end;
    }
    within.push_str(text.get(kept..).unwrap_or_default());
    (Cow::Owned(within), starts)
}

/// Returns what `read` gives, or, where it stops with a panic, the words
/// that it stopped with. It reads on the thread that calls it, which spends
/// there the depth of a text: a caller gives that thread [`STACK`]. What it
/// read before the panic is let go whole, and nothing that it borrows is
/// written, so no value that a caller sees again is left half made. A
/// build that aborts on a panic, as the program's does under the
/// workspace's profile `dist`, ends the process there, and this catch is
/// idle: the bounds that the reading keeps are what stand between an input
/// and the end of the process.
pub(crate) fn caught<T>(read: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).map_err(|stopped| {
        stopped
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| stopped.downcast_ref::<&str>().copied())
            .unwrap_or("The parser stopped before the end of the file")
            .to_owned()
    })
}

/// Returns the parse status of `text` and what its statements say, a
/// statement at the top not read at each of `left_out`.
fn reading(text: &str, lines: &Lines<'_>, left_out: &[usize]) -> (ParseStatus, Read) {
    // A test stops a reading here, as a parser that fails would.
    #[cfg(test)]
    crate::tests::stopping();
    let tree = parse(text);
    let folds = if tree.computes() || tree.names_a_loader(text) {
        folds(tree.statements(), text.len(), left_out)
    } else {
        Folds::default()
    };
    let found = pragmas(text, tree.comments(), lines);
    let mut said = read(tree.statements(), lines, left_out, folds, found);
    said.installs = installs(tree.statements());
    (tree.status(lines), said)
}

/// Returns the facts of the bytes of `content`, read as far as `parse` and
/// `caps` say, with what their statements said.
fn facts(content: ContentId, parse: ParseStatus, caps: Vec<Cap>, said: Read) -> Facts {
    Facts {
        header: Header {
            extractor: EXTRACTOR,
            content,
            parse,
            caps,
        },
        enclosures: said.enclosures,
        definitions: said.definitions,
        imports: said.imports,
        lazy_modules: said.lazy_modules,
        all: said.all,
        strings: said.strings,
        chains: said.chains,
        fixtures: said.fixtures,
        requests: said.requests,
        pytest_plugins: said.pytest_plugins,
        pragmas: said.pragmas,
        folded: said.folded,
        catching: said.catching,
        installs: said.installs,
        main_guards: said.main_guards,
        calls: said.calls,
        pragmas_within: said.pragmas_within,
        named_guards: said.named_guards,
    }
}
