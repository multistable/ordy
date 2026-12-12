// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads a text under the one grammar of the extractor, and gives its
//! statements and its parse status in the facts' words.

use std::ops::Range;

use facts::{ParseStatus, Unparsed};
use ruff_python_ast::token::{Token, TokenKind};
use ruff_python_ast::{Mod, PythonVersion, Stmt};
use ruff_python_parser::{Mode, ParseOptions, Parsed};

use crate::folded::opens_a_program;
use crate::text::Lines;

/// The grammar that every file is read under: Python 3.15's, the latest
/// that the parser reads, which admits `lazy import`. It is part of what
/// the extractor's version names, and no setting of a run.
const GRAMMAR: PythonVersion = PythonVersion::PY315;

/// What the parser says of a file that it does not read for its size, in
/// its own words.
const TOO_LONG: &str = "Lexer only supports files with a size up to 4GB";

/// Holds what the parser read of one text.
pub(crate) struct Tree(Parsed<Mod>);

impl Tree {
    /// Returns the statements of the module, in the order written.
    pub(crate) fn statements(&self) -> &[Stmt] {
        match self.0.syntax() {
            Mod::Module(module) => &module.body,
            Mod::Expression(_) => &[],
        }
    }

    /// Returns where each comment of the text stands, from its `#` to the
    /// end of its line, in the order written.
    pub(crate) fn comments(&self) -> impl Iterator<Item = Range<usize>> {
        self.0.tokens().iter().filter_map(|token| {
            let (kind, range) = token.as_tuple();
            (kind == TokenKind::Comment).then(|| range.start().to_usize()..range.end().to_usize())
        })
    }

    /// Returns whether the text may hold a computed string that the folding
    /// reads (`folded/`): an f-string; a string literal beside a `+` or a
    /// `%`, an operand of either; or one before a `.`, the receiver of a
    /// `.format` or a `.join`; with nothing but parentheses, comments and
    /// line ends inside brackets between them. A text that holds none holds
    /// no computed string, and its folding is skipped, so that most files
    /// are not gone through twice.
    pub(crate) fn computes(&self) -> bool {
        let tokens: &[Token] = self.0.tokens();
        let between = |token: &&Token| {
            matches!(
                token.kind(),
                TokenKind::Lpar
                    | TokenKind::Rpar
                    | TokenKind::NonLogicalNewline
                    | TokenKind::Comment
            )
        };
        tokens.iter().enumerate().any(|(index, token)| {
            if token.kind() == TokenKind::FStringStart {
                return true;
            }
            if token.kind() != TokenKind::String {
                return false;
            }
            let after = tokens
                .get(index + 1..)
                .unwrap_or_default()
                .iter()
                .find(|token| !between(token));
            let before = tokens
                .get(..index)
                .unwrap_or_default()
                .iter()
                .rev()
                .find(|token| !between(token));
            after.is_some_and(|token| {
                matches!(
                    token.kind(),
                    TokenKind::Plus | TokenKind::Percent | TokenKind::Dot
                )
            }) || before
                .is_some_and(|token| matches!(token.kind(), TokenKind::Plus | TokenKind::Percent))
        })
    }

    /// Returns whether `text`, the text parsed, names a function that
    /// imports, lists or runs modules by their names (`folded/called.rs`):
    /// a name token that is one of theirs, `monkeypatch`, whose `setattr`
    /// is one, `exec`, `executable` or a function that runs a program given
    /// its arguments one by one; or holds a string literal that is an
    /// option of Python's that runs code or a module, which a program's
    /// arguments hold (`folded/forms/argv.rs`). A text that names none
    /// calls none, and runs no program.
    pub(crate) fn names_a_loader(&self, text: &str) -> bool {
        let tokens: &[Token] = self.0.tokens();
        tokens.iter().any(|token| {
            let (kind, range) = token.as_tuple();
            let written = text.get(range.start().to_usize()..range.end().to_usize());
            if kind == TokenKind::String {
                return written.is_some_and(runs_an_option);
            }
            kind == TokenKind::Identifier
                && matches!(
                    written,
                    Some(
                        "walk_packages"
                            | "iter_modules"
                            | "resolve_name"
                            | "import_module"
                            | "__import__"
                            | "importorskip"
                            | "find_spec"
                            | "patch"
                            | "monkeypatch"
                            | "exec"
                            | "executable"
                            | "create_subprocess_exec"
                            | "spawnl"
                            | "spawnle"
                            | "spawnlp"
                            | "spawnlpe"
                            | "execl"
                            | "execle"
                            | "execlp"
                            | "execlpe"
                            | "execv"
                            | "execve"
                            | "execvp"
                            | "execvpe"
                            | "spawnv"
                            | "spawnve"
                            | "spawnvp"
                            | "spawnvpe"
                    )
                )
        })
    }

    /// Returns the parse status: valid, or refused at each place that the
    /// parser names, in the order of their lines and, on one line, in the
    /// parser's own order. A place that the grammar of an earlier version
    /// alone admits is refused like any other, in the parser's words.
    pub(crate) fn status(&self, lines: &Lines<'_>) -> ParseStatus {
        let refused = self.0.errors().iter().map(|error| Unparsed {
            line: lines.refused(error.location.start().to_usize()),
            message: error.error.to_string(),
        });
        let removed = self
            .0
            .unsupported_syntax_errors()
            .iter()
            .map(|error| Unparsed {
                line: lines.refused(error.range.start().to_usize()),
                message: error.to_string(),
            });
        let mut places: Vec<Unparsed> = refused.chain(removed).collect();
        if places.is_empty() {
            return ParseStatus::Valid;
        }
        places.sort_by_key(|place| place.line);
        ParseStatus::Invalid(places)
    }
}

/// Returns whether the parser reads a text of `length` bytes: it counts
/// offsets in 32 bits, and ends the process on a longer text.
pub(crate) fn fits(length: usize) -> bool {
    u32::try_from(length).is_ok()
}

/// Returns the parse status of a text that the parser does not read for its
/// size: refused on its first line, in the parser's words.
pub(crate) fn too_long() -> ParseStatus {
    ParseStatus::Invalid(vec![Unparsed {
        line: std::num::NonZeroU32::MIN,
        message: TOO_LONG.to_owned(),
    }])
}

/// Returns the parse status of a text whose reading stopped with a panic
/// that said `said`: refused on its first line, in those words.
pub(crate) fn stopped(said: String) -> ParseStatus {
    ParseStatus::Invalid(vec![Unparsed {
        line: std::num::NonZeroU32::MIN,
        message: said,
    }])
}

/// Returns what the parser reads of `text`, a module's, whatever it meets:
/// the parser reads a file whole, so every place that the grammar refuses is
/// in its answer, and not only the first.
pub(crate) fn parse(text: &str) -> Tree {
    let options = ParseOptions::from(Mode::Module).with_target_version(GRAMMAR);
    Tree(ruff_python_parser::parse_unchecked(text, options))
}

/// Returns whether `written`, a string literal's token as written, holds
/// an option of Python's that runs code or a module (`opens_a_program`).
fn runs_an_option(written: &str) -> bool {
    let quoted = written.trim_start_matches(['r', 'R', 'u', 'U']);
    opens_a_program(quoted.trim_matches(['"', '\'']))
}
