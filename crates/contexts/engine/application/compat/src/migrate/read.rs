// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract file read for its migration: the options and each contract as the compatible reading makes them, and what the file's comments say of each, the lines above its section and above each of its ignored imports, whose label, `# <label>[ (<note>)]: <reason>`, says what the import is written as.

use crate::contract::{Contract, Form, IGNORED, made};
use crate::fields::{Import, import};
use crate::given::Given;
use crate::ini::{Ini, Kept};
use crate::options::{Options, Raw};

/// The section of the session, and the prefix of a contract's.
const SECTION: &str = "importlinter";

/// The key of the words that import-linter shows for a broken contract.
const GUIDANCE: &str = "broken_contract_guidance";

/// A contract file, read.
pub(super) struct Read {
    /// Its options.
    pub(super) options: Options,
    /// Its root packages.
    pub(super) roots: Vec<String>,
    /// Each contract, made, with what the file says of it, in order.
    pub(super) contracts: Vec<(Contract, Notes)>,
}

/// What the file says of a contract beside its options.
#[derive(Debug, Default)]
pub(super) struct Notes {
    /// The comment lines directly above its section, joined.
    pub(super) why: Option<String>,
    /// Its guidance for a broken contract.
    pub(super) fix: Option<String>,
    /// The line of its section.
    pub(super) line: Option<usize>,
    /// The lines of its values, each with its key and its text.
    pub(super) lines: Vec<(String, String, usize)>,
    /// Each of its ignored imports as written, with its line and its label.
    pub(super) ignores: Vec<(Import, Option<usize>, Labelled)>,
    /// Whether the file's comments go unread, as those of the TOML form do.
    pub(super) unread: bool,
}

impl Notes {
    /// Returns the line and the label of the ignored import `import`.
    pub(super) fn of(&self, import: &Import) -> (Option<usize>, Labelled) {
        self.ignores
            .iter()
            .find(|(written, _, _)| written == import)
            .map_or((None, Labelled::default()), |(_, line, labelled)| {
                (*line, labelled.clone())
            })
    }
}

/// Returns the text of `raw`, a list's items joined by spaces.
fn words(raw: &Raw) -> Option<String> {
    match raw {
        Raw::One(text) | Raw::Number(text) => Some(text.clone()),
        Raw::Many(lines) => Some(lines.join(" ")),
        Raw::Neither => None,
    }
}

/// Returns what `ini` says of the section `name`, the guidance aside.
fn noted(ini: &Ini, name: &str) -> Notes {
    let kept = ini.kept();
    let Some(at) = kept
        .iter()
        .position(|(_, line)| matches!(line, Kept::Header(header) if header == name))
    else {
        return Notes::default();
    };
    let line = kept.get(at).map(|(number, _)| *number);
    let mut above: Vec<&str> = Vec::new();
    let mut expected = line.and_then(|number| number.checked_sub(1));
    for (number, kept) in kept.iter().take(at).rev() {
        match kept {
            Kept::Comment(text) if Some(*number) == expected => {
                above.push(text.trim());
                expected = number.checked_sub(1);
            }
            Kept::Comment(_) | Kept::Header(_) | Kept::Value { .. } => break,
        }
    }
    above.reverse();
    let why = (!above.is_empty()).then(|| above.join(" "));
    let mut lines = Vec::new();
    let mut ignores = Vec::new();
    let mut labelled = Labelled::default();
    let mut key: Option<&str> = None;
    for (number, kept) in kept.iter().skip(at + 1) {
        match kept {
            Kept::Header(_) => break,
            Kept::Comment(text) => labelled = labelled.then(text),
            Kept::Value { key: of, text } => {
                lines.push((of.clone(), text.clone(), *number));
                if key != Some(of.as_str()) {
                    key = Some(of.as_str());
                    labelled = Labelled::default();
                }
                if (of == IGNORED.0 || of == IGNORED.1)
                    && !text.is_empty()
                    && let Ok(read) = import(text)
                {
                    ignores.push((read, Some(*number), labelled.clone()));
                }
            }
        }
    }
    Notes {
        why,
        fix: None,
        line,
        lines,
        ignores,
        unread: false,
    }
}

/// Returns `given` read for its migration.
///
/// # Errors
///
/// Why the file does not read, or holds no options of import-linter's.
pub(super) fn read(given: &Given) -> Result<Read, String> {
    let options = crate::given::options(given)?
        .ok_or_else(|| "the file holds no section of import-linter's".to_owned())?;
    let ini = match given {
        Given::Ini(text) => Some(Ini::read(text).map_err(|unread| unread.0)?),
        Given::Toml(_) => None,
    };
    let custom = options.custom();
    let prefix = format!("{SECTION}:");
    let sections: Vec<&str> = ini.as_ref().map_or_else(Vec::new, |ini| {
        ini.sections()
            .filter(|name| name.starts_with(&prefix))
            .collect()
    });
    let mut contracts = Vec::new();
    for (at, declared) in options.contracts.iter().enumerate() {
        let contract = made(declared, &custom);
        let mut notes = match (&ini, sections.get(at)) {
            (Some(ini), Some(name)) => noted(ini, name),
            (Some(_) | None, _) => Notes::default(),
        };
        notes.fix = declared.options.get(GUIDANCE).and_then(words);
        notes.unread = ini.is_none();
        if matches!(contract.form, Form::NotJudged(_)) {
            notes.ignores.clear();
        }
        contracts.push((contract, notes));
    }
    let roots = options.roots();
    Ok(Read {
        options,
        roots,
        contracts,
    })
}

/// What the comments above an ignored import say of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Labelled {
    /// Its label: one word before `:`, or before a note in parentheses and
    /// `:`; none where no comment opens with one.
    pub(super) label: Option<String>,
    /// The note in parentheses after the label.
    pub(super) note: Option<String>,
    /// The reason: the words after the label's `:`, or the comment's whole
    /// text where it has no label, with each comment that carries it on.
    pub(super) reason: Option<String>,
}

/// What an ignored import is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Aside {
    /// An exception: design, which masks the import.
    Exception,
    /// An accept: debt, which takes on the breaches that its ends name.
    Accept,
}

/// The label that marks debt.
const DEBT: &str = "debt";

/// The word of a note that names the owner of debt.
const OWNER: &str = "owner:";

/// Returns whether `c` may stand in a label's word.
fn worded(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Returns the label, the note and the reason of `comment`, a comment's
/// text after its `#`, where it opens with a label: one word directly
/// followed by `:`, or by a space, a note in parentheses and `:`.
pub(super) fn label(comment: &str) -> Option<(String, Option<String>, String)> {
    let end = comment.find(|c: char| !worded(c)).unwrap_or(comment.len());
    let (word, rest) = comment.split_at(end);
    if word.is_empty() {
        return None;
    }
    let (note, rest) = match rest.strip_prefix(" (") {
        Some(inner) => {
            let (note, after) = inner.split_once(')')?;
            (Some(note.trim().to_owned()), after)
        }
        None => (None, rest),
    };
    let reason = rest.strip_prefix(':')?;
    Some((word.to_owned(), note, reason.trim().to_owned()))
}

impl Labelled {
    /// Returns what the comment `comment` makes of the comments read so
    /// far above the next ignored import: a comment that opens with white
    /// space carries the reason on; one that opens with a label gives the
    /// label, its note and its reason; any other gives a reason and no
    /// label.
    pub(super) fn then(self, comment: &str) -> Self {
        if comment.starts_with(char::is_whitespace) {
            let more = comment.trim();
            let reason = match self.reason {
                Some(reason) if !reason.is_empty() => format!("{reason} {more}"),
                Some(_) | None => more.to_owned(),
            };
            return Self {
                reason: Some(reason),
                ..self
            };
        }
        match label(comment) {
            Some((label, note, reason)) => Self {
                label: Some(label),
                note,
                reason: Some(reason),
            },
            None => Self {
                label: None,
                note: None,
                reason: Some(comment.trim().to_owned()),
            },
        }
    }

    /// Returns what the import is written as: an accept where its label is
    /// `debt`, with any note; an exception where it has any other, or none.
    pub(super) fn aside(&self) -> Aside {
        match self.label.as_deref() {
            Some(DEBT) => Aside::Accept,
            Some(_) | None => Aside::Exception,
        }
    }

    /// Returns the owner that its note names, `owner: <text>`.
    pub(super) fn owner(&self) -> Option<String> {
        let note = self.note.as_deref()?;
        let owner = note.strip_prefix(OWNER)?.trim();
        (!owner.is_empty()).then(|| owner.to_owned())
    }
}
