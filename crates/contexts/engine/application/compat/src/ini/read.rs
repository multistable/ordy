// SPDX-License-Identifier: MIT OR Apache-2.0
//! An INI file read line by line into its sections and their keys, as `configparser` reads it.

/// The section whose keys every other section holds too, as Python names
/// it.
const DEFAULT: &str = "DEFAULT";

/// A file read: each section with its keys and their values as written,
/// a value carried over several lines joined by line breaks, before any
/// `%` is read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ini {
    /// The keys of the section `DEFAULT`, in the order first written.
    defaults: Vec<(String, String)>,
    /// Each other section, in the order first written, with its keys in
    /// theirs.
    sections: Vec<(String, Vec<(String, String)>)>,
    /// Each line that opens a section, opens a key, carries a value on or
    /// is a comment, by its number from 1, in the order of the file: kept
    /// beside the reading, which they change nothing of.
    kept: Vec<(usize, Kept)>,
}

/// A line of the file as the reading met it, kept beside what it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Kept {
    /// A comment, its text after its `#` or `;`, its white space at either
    /// end taken off where it holds no more than one space before its
    /// words, and else kept before them.
    Comment(String),
    /// The opening of the section of this name.
    Header(String),
    /// A line of the value of this key: the line that opens it, with the
    /// text after its sign, or a line that carries it on, stripped.
    Value {
        /// The key, in lower case.
        key: String,
        /// The text.
        text: String,
    },
}

/// Why a file, or a section asked of it, has no reading: in Python's
/// terms, an error of `configparser`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unread(pub String);

/// Where the lines being read go.
#[derive(Clone, Copy)]
enum Place {
    /// Nowhere: no section has opened yet.
    Before,
    /// Into `DEFAULT`'s keys.
    Defaults,
    /// Into the section at this place.
    Section(usize),
}

/// The state of a reading at one line.
struct Reading {
    /// The file read so far.
    read: Ini,
    /// Where the lines go.
    section: Place,
    /// The key whose value an indented line carries on, with its lines.
    key: Option<(String, Vec<String>)>,
    /// How far the line of the last key or section stands in.
    indent: usize,
    /// The first line that is neither a section, a key nor a comment.
    stray: Option<usize>,
}

/// Returns whether `c` is white space as Python's `str.isspace` reads it.
fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Returns `text` without the white space that Python's `str.strip` takes
/// from either end.
pub(crate) fn strip(text: &str) -> &str {
    text.trim_matches(space)
}

impl Ini {
    /// Returns `text` read as `configparser` reads a file: its line breaks
    /// first made `\n`, as Python's reading of a text file makes them.
    ///
    /// # Errors
    ///
    /// Returns [`Unread`] where Python refuses the file: a line before any
    /// section, a section or a key given twice, or a line that is neither a
    /// section, a key, a comment nor a value carried on.
    pub(crate) fn read(text: &str) -> Result<Self, Unread> {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut reading = Reading {
            read: Self::default(),
            section: Place::Before,
            key: None,
            indent: 0,
            stray: None,
        };
        for (number, line) in text.split('\n').enumerate() {
            reading.line(number + 1, line)?;
        }
        reading.close()?;
        if let Some(line) = reading.stray {
            return Err(Unread(format!(
                "line {line} is neither a section, a key nor a comment"
            )));
        }
        Ok(reading.read)
    }

    /// Returns the lines that the reading kept, each by its number, in the
    /// order of the file.
    pub(crate) fn kept(&self) -> &[(usize, Kept)] {
        &self.kept
    }

    /// Returns the names of the sections, `DEFAULT` left out, in the order
    /// first written, as `ConfigParser.sections()` gives them.
    pub(crate) fn sections(&self) -> impl Iterator<Item = &str> {
        self.sections.iter().map(|(name, _)| name.as_str())
    }

    /// Returns the keys of the section `name` and their values, each `%`
    /// read, as `dict(parser[name])` gives them: its own keys in the order
    /// written, and then those of `DEFAULT` that it does not hold. None
    /// where the file has no such section.
    ///
    /// # Errors
    ///
    /// Returns [`Unread`] where a value's `%` is refused, as
    /// `BasicInterpolation` refuses it.
    pub(crate) fn section(&self, name: &str) -> Result<Option<Vec<(String, String)>>, Unread> {
        let Some((_, own)) = self.sections.iter().find(|(held, _)| held == name) else {
            return Ok(None);
        };
        let mut keys: Vec<(String, String)> = own.clone();
        for (key, value) in &self.defaults {
            if !keys.iter().any(|(held, _)| held == key) {
                keys.push((key.clone(), value.clone()));
            }
        }
        let read = keys
            .iter()
            .map(|(key, value)| Ok((key.clone(), super::interpolate::read(key, value, &keys)?)))
            .collect::<Result<Vec<_>, Unread>>()?;
        Ok(Some(read))
    }
}

impl Reading {
    /// Reads the line numbered `number`.
    fn line(&mut self, number: usize, line: &str) -> Result<(), Unread> {
        let trimmed = strip(line);
        let comment = trimmed.starts_with('#') || trimmed.starts_with(';');
        if comment {
            self.read
                .kept
                .push((number, Kept::Comment(remark(trimmed))));
        }
        let clean = if comment { "" } else { trimmed };
        if clean.is_empty() {
            if !comment && let Some((_, lines)) = &mut self.key {
                lines.push(String::new());
            }
            return Ok(());
        }
        let indent = line.chars().take_while(|c| space(*c)).count();
        if !matches!(self.section, Place::Before)
            && indent > self.indent
            && let Some((key, lines)) = &mut self.key
        {
            lines.push(clean.to_owned());
            let text = clean.to_owned();
            let key = key.clone();
            self.read.kept.push((number, Kept::Value { key, text }));
            return Ok(());
        }
        self.indent = indent;
        if let Some(header) = header(clean) {
            return self.header(number, header);
        }
        let section = self.section;
        if matches!(section, Place::Before) {
            return Err(Unread(format!(
                "line {number} stands before the first section"
            )));
        }
        self.close()?;
        let Some((key, value)) = option(clean) else {
            self.stray.get_or_insert(number);
            return Ok(());
        };
        if key.is_empty() {
            self.stray.get_or_insert(number);
        }
        let key = key.to_lowercase();
        let keys = match section {
            Place::Before => return Ok(()),
            Place::Defaults => &self.read.defaults,
            Place::Section(at) => match self.read.sections.get(at) {
                Some((_, keys)) => keys,
                None => return Ok(()),
            },
        };
        if keys.iter().any(|(held, _)| *held == key) {
            return Err(Unread(format!(
                "line {number} gives the key `{key}` a second time in its section"
            )));
        }
        let text = strip(value).to_owned();
        self.read.kept.push((
            number,
            Kept::Value {
                key: key.clone(),
                text: text.clone(),
            },
        ));
        self.key = Some((key, vec![text]));
        Ok(())
    }

    /// Opens the section `name`, at the line numbered `number`.
    fn header(&mut self, number: usize, name: &str) -> Result<(), Unread> {
        self.close()?;
        self.read.kept.push((number, Kept::Header(name.to_owned())));
        if name == DEFAULT {
            self.section = Place::Defaults;
            return Ok(());
        }
        if self.read.sections.iter().any(|(held, _)| held == name) {
            return Err(Unread(format!(
                "line {number} opens the section `{name}` a second time"
            )));
        }
        self.read.sections.push((name.to_owned(), Vec::new()));
        self.section = Place::Section(self.read.sections.len() - 1);
        Ok(())
    }

    /// Closes the key whose value is being carried on: its lines joined by
    /// line breaks, with the white space at its end taken off.
    fn close(&mut self) -> Result<(), Unread> {
        let Some((key, lines)) = self.key.take() else {
            return Ok(());
        };
        let value = lines.join("\n").trim_end_matches(space).to_owned();
        let keys = match self.section {
            Place::Defaults => &mut self.read.defaults,
            Place::Section(at) => match self.read.sections.get_mut(at) {
                Some((_, keys)) => keys,
                None => return Ok(()),
            },
            Place::Before => {
                return Err(Unread("a key stands before the first section".to_owned()));
            }
        };
        keys.push((key, value));
        Ok(())
    }
}

/// Returns the text of the comment `trimmed`, after its `#` or `;`: with
/// no white space at its end, and none before its words where it holds no
/// more than one space there, so that a line that carries a comment on,
/// as `#   …`, keeps the white space that tells it.
fn remark(trimmed: &str) -> String {
    let text = trimmed.get(1..).unwrap_or_default().trim_end_matches(space);
    let words = text.trim_start_matches(space);
    if text.len() - words.len() <= 1 {
        words.to_owned()
    } else {
        text.to_owned()
    }
}

/// Returns the name of the section that `clean` opens, as the pattern
/// `\[(?P<header>.+)\]` matches it from its start: up to its last `]`.
fn header(clean: &str) -> Option<&str> {
    let inner = clean.strip_prefix('[')?;
    let end = inner.rfind(']')?;
    let name = inner.get(..end)?;
    (!name.is_empty()).then_some(name)
}

/// Returns the key and the value of `clean`, split at its first `=` or
/// `:`, the key without the white space at its end and the value as
/// written after the white space that follows the sign.
fn option(clean: &str) -> Option<(&str, &str)> {
    let at = clean.find(['=', ':'])?;
    let key = clean.get(..at)?.trim_end_matches(space);
    let value = clean.get(at + 1..)?.trim_start_matches(space);
    Some((key, value))
}
