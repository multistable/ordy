// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that an answer on import-linter's contracts rests on and that were not read whole: the first of them, with why it was not and how many there are (5.5 of `docs/spec/compat.md`).

use facts::{Cap, Header, ParseStatus};
use formats::echo;
use ports::{Caches, Parser, Projects, Tree, WorkingTrees};

use super::Building;
use crate::build::Said;

/// The first of the files that an answer rests on and that were not read whole.
pub(in crate::engine) struct UnreadFile {
    /// Its path from the top.
    pub(in crate::engine) file: String,
    /// Why it was not read whole, and how many such files there are where there are several.
    pub(in crate::engine) why: String,
}

/// Returns the text of the line `line` of `bytes`, counted from 1 as Python counts lines, less the spaces around it; empty where there is none.
fn text(bytes: &[u8], line: usize) -> String {
    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    let mut lines = text.split(['\n', '\r']);
    let held = line.checked_sub(1).and_then(|before| lines.nth(before));
    echo(held.unwrap_or_default().trim())
}

/// Returns why the file at `path`, whose bytes are `bytes`, was not read whole, as `header` says: import-linter's words where Python's grammar refuses it, and the program's own where the program does not read what Python may.
fn why(path: &str, bytes: &[u8], header: &Header) -> String {
    let path = echo(path);
    match (&header.parse, header.caps.first()) {
        (ParseStatus::Invalid(places), _) => {
            let line = places.iter().map(|place| place.line.get()).min();
            let line = line.unwrap_or(1);
            let held = text(bytes, usize::try_from(line).unwrap_or(usize::MAX));
            let said = format!("Syntax error in {path}, line {line}: {held}");
            said.trim_end_matches(": ").to_owned()
        }
        (ParseStatus::NotUtf8 { offset }, _) => format!(
            "ordy could not read {path}: it is not UTF-8 at its byte {offset}, counted from 0."
        ),
        (ParseStatus::Encoded { encoding }, _) => format!(
            "ordy could not read {path}: it declares the encoding {}, and ordy reads UTF-8 alone.",
            echo(encoding)
        ),
        (ParseStatus::Valid, Some(Cap::Depth { line, .. })) => format!(
            "ordy could not read {path} whole: the statement at its line {line} nests deeper than ordy reads."
        ),
        (ParseStatus::Valid, None) => format!("ordy could not read {path} whole."),
    }
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the first, in the order of their paths, of the files of `tree` that `rests` says an answer rests on and that were not read whole, as `said` says of its codebase; none where each was. The file is read again for why, on the engine's readers, whose stack its reading may take.
    pub(in crate::engine) fn unread_file<T: Tree + Sync>(
        &self,
        (tree, said): (&T, &Said),
        rests: impl Fn(&str) -> bool,
    ) -> Option<UnreadFile> {
        let unread = said.not_admitted.iter().chain(&said.capped);
        let mut unread: Vec<&String> = unread.filter(|path| rests(path.as_str())).collect();
        unread.sort();
        unread.dedup();
        let file = (*unread.first()?).clone();
        let at = said.bytes_of.iter().find(|(path, _)| *path == file);
        let read = at.and_then(|(_, at)| {
            let parser = &self.outside().parser;
            let one = |at: &_| {
                let bytes = tree.bytes(at).ok()?;
                Some(why(&file, &bytes, &parser.facts(&bytes).header))
            };
            let read = self.readers().each(&[at], &one).ok()?;
            read.into_values().next().flatten()
        });
        let why = read.unwrap_or_else(|| format!("ordy could not read {} whole.", echo(&file)));
        let why = match unread.len() {
            1 => why,
            count => format!("{count} files were not read whole, the first: {why}"),
        };
        Some(UnreadFile { file, why })
    }
}

#[cfg(test)]
mod tests;
