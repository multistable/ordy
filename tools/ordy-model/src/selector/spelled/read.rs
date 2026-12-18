// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selector that a text writes (8.1 to 8.24 and 8.29 of `docs/spec/selector.md`).

use crate::graph::{Kind, Point};

use super::canonical::canonical;
use super::refused::{Place, Refused, Why};
use super::words::{Placed, Word, words};
use crate::selector::{Own, Selector};

/// How deep parentheses and calls may stand within each other (8.29).
const DEEPEST: usize = 64;

/// Returns the selector that `text` writes, its paths that do not begin with
/// `//` read from its home, the folder `home`, a path of the codebase whose
/// parts are read as a path's.
///
/// # Errors
///
/// Returns why `text` writes none, and at which byte.
pub fn read(text: &str, home: &str) -> Result<Selector, Refused> {
    let (words, unquoted) = words(text);
    let mut reader = Reader {
        words: &words,
        next: 0,
        end: text.len(),
        unquoted,
        home,
    };
    let selector = reader.selector(0)?;
    if reader.peek().is_some() || reader.unquoted.is_some() {
        return Err(reader.missing(Why::NotEnded));
    }
    Ok(selector)
}

/// An operator between two selectors (8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    /// `union`.
    Union,
    /// `intersect`.
    Intersect,
    /// `except`.
    Except,
}

impl Operator {
    /// Returns the operator that `word` is.
    fn of(word: &str) -> Option<Self> {
        match word {
            "union" => Some(Self::Union),
            "intersect" => Some(Self::Intersect),
            "except" => Some(Self::Except),
            _ => None,
        }
    }

    /// Returns the operation of the operator on `first` and `second`.
    fn on(self, first: Selector, second: Selector) -> Selector {
        match self {
            Self::Union => Selector::union(first, second),
            Self::Intersect => Selector::intersection(first, second),
            Self::Except => Selector::difference(first, second),
        }
    }
}

/// The words that are calls (8.6).
const CALLS: [&str; 6] = [
    "reach",
    "dependents",
    "imports",
    "importers",
    "units",
    "files",
];

/// A text being read: its words, the place among them, and the folder from
/// which its paths are read.
struct Reader<'w> {
    words: &'w [Placed],
    next: usize,
    end: usize,
    unquoted: Option<Refused>,
    home: &'w str,
}

impl<'w> Reader<'w> {
    /// Returns the next word, if there is one.
    fn peek(&self) -> Option<&'w Word> {
        self.words.get(self.next).map(|(_, word)| word)
    }

    /// Returns the byte at which the next word starts, or the text ends.
    fn at(&self) -> usize {
        self.words.get(self.next).map_or(self.end, |(at, _)| *at)
    }

    /// Returns the refusal of the next word for `why`, or of a double quote
    /// that is never closed where no word is next.
    fn missing(&self, why: Why) -> Refused {
        match (&self.unquoted, self.peek()) {
            (Some(refused), None) => refused.clone(),
            (Some(_) | None, Some(_)) | (None, None) => why.at(self.at()),
        }
    }

    /// Goes past the next word where it is `word`.
    ///
    /// # Errors
    ///
    /// Returns the refusal for `why` where it is not.
    fn expect(&mut self, word: &Word, why: Why) -> Result<(), Refused> {
        if self.peek() == Some(word) {
            self.next += 1;
            Ok(())
        } else {
            Err(self.missing(why))
        }
    }

    /// Returns the plain word that is next, past it.
    fn plain(&mut self) -> Option<&'w str> {
        if let Some(Word::Plain(word)) = self.peek() {
            self.next += 1;
            Some(word)
        } else {
            None
        }
    }

    /// Reads a selector that stands inside `depth` parentheses and calls.
    fn selector(&mut self, depth: usize) -> Result<Selector, Refused> {
        let mut whole = self.operand(depth)?;
        let mut last = None;
        while let Some(Word::Plain(word)) = self.peek() {
            let at = self.at();
            let Some(operator) = Operator::of(word) else {
                return Err(Why::Unknown(Place::Operator, word.clone()).at(at));
            };
            self.next += 1;
            let operand = self.operand(depth)?;
            match last {
                Some((before, first, second)) if before != operator => {
                    let left = operator.on(whole, operand.clone());
                    let right = Operator::on(before, first, operator.on(second, operand));
                    return Err(mixed(&left, &right).at(at));
                }
                Some(_) | None => {}
            }
            last = Some((operator, whole.clone(), operand.clone()));
            whole = operator.on(whole, operand);
        }
        Ok(whole)
    }

    /// Reads one selector that is no operation, or one in parentheses.
    fn operand(&mut self, depth: usize) -> Result<Selector, Refused> {
        let at = self.at();
        match self.peek() {
            None | Some(Word::Close | Word::Comma | Word::Equals) => {
                Err(self.missing(Why::NoSelector))
            }
            Some(Word::Open) => {
                let inside = self.inside(depth)?;
                let selector = self.selector(inside)?;
                self.expect(&Word::Close, Why::NotClosed)?;
                Ok(selector)
            }
            Some(Word::Quoted(path)) => {
                self.next += 1;
                self.path(path, at)
            }
            Some(Word::Plain(word)) if Operator::of(word).is_some() => Err(Why::NoSelector.at(at)),
            Some(Word::Plain(word)) => {
                self.next += 1;
                self.worded(word, at, depth)
            }
        }
    }

    /// Goes past a `(` that stands inside `depth` parentheses and calls, and
    /// returns how deep what it holds stands.
    fn inside(&mut self, depth: usize) -> Result<usize, Refused> {
        if depth == DEEPEST {
            return Err(Why::TooDeep.at(self.at()));
        }
        self.next += 1;
        Ok(depth + 1)
    }

    /// Reads the selector that starts with `word`, at the byte `at`.
    fn worded(&mut self, word: &str, at: usize, depth: usize) -> Result<Selector, Refused> {
        if CALLS.contains(&word) {
            return self.call(word, depth);
        }
        if word == "self" {
            return Ok(Selector::Member);
        }
        if word == "siblings" {
            if self.peek() != Some(&Word::Open) {
                return Err(self.missing(Why::NotOpened));
            }
            self.inside(depth)?;
            self.expect(&Word::Plain("self".to_owned()), Why::NotSelf)?;
            self.expect(&Word::Close, Why::NotClosed)?;
            return Ok(Selector::Siblings);
        }
        if self.peek() == Some(&Word::Open) {
            return Err(Why::Unknown(Place::Call, word.to_owned()).at(at));
        }
        match word.split_once(':') {
            Some((prefix, rest)) if !prefix.contains('/') => {
                self.prefixed(prefix, rest, at, at + word.len())
            }
            Some(_) | None => self.path(word, at),
        }
    }

    /// Reads the atom of `prefix`, at the byte `at`, followed by `rest`, or
    /// by what stands in double quotes at the byte `end`.
    fn prefixed(
        &mut self,
        prefix: &str,
        rest: &str,
        at: usize,
        end: usize,
    ) -> Result<Selector, Refused> {
        let of: fn(&str) -> Selector = match prefix {
            "unit" => Selector::unit,
            "ext" => Selector::external,
            "missing" => |name: &str| Selector::missing(Some(name)),
            "kind" => {
                return match rest {
                    "source" => Ok(Selector::kind(Kind::Source)),
                    "test" => Ok(Selector::kind(Kind::Test)),
                    other => {
                        let at = at + prefix.len() + 1;
                        Err(Why::Unknown(Place::Kind, other.to_owned()).at(at))
                    }
                };
            }
            "tag" | "changed" => return Err(Why::Kept(prefix.to_owned()).at(at)),
            other => return Err(Why::Unknown(Place::Prefix, other.to_owned()).at(at)),
        };
        let dotted = |name: &str| {
            if matches!(prefix, "ext" | "missing") && name.split('.').any(str::is_empty) {
                Err(Why::NotDotted.at(at))
            } else {
                Ok(of(name))
            }
        };
        if !rest.is_empty() {
            return dotted(rest);
        }
        match self.peek() {
            Some(Word::Quoted(name)) if self.at() == end && !name.is_empty() => {
                self.next += 1;
                dotted(name)
            }
            Some(_) | None if prefix == "missing" => Ok(Selector::missing(None)),
            Some(_) | None => {
                let quoted = self.unquoted.clone().filter(|refused| refused.at == end);
                Err(quoted
                    .filter(|_| self.peek().is_none())
                    .unwrap_or(Why::NoName.at(end)))
            }
        }
    }

    /// Reads the rest of the call `call`, past its word.
    fn call(&mut self, call: &str, depth: usize) -> Result<Selector, Refused> {
        if self.peek() != Some(&Word::Open) {
            return Err(self.missing(Why::NotOpened));
        }
        let inside = self.inside(depth)?;
        let set = Box::new(self.selector(inside)?);
        let mut own = Own::default();
        let taken: &[&str] = match call {
            "reach" | "dependents" => &["when", "avoiding"],
            "imports" | "importers" => &["when"],
            _ => &[],
        };
        while self.peek() == Some(&Word::Comma) {
            self.next += 1;
            let at = self.at();
            let Some(option) = self.plain() else {
                return Err(self.missing(Why::NoOption));
            };
            if !["when", "avoiding"].contains(&option) {
                return Err(Why::Unknown(Place::Option, option.to_owned()).at(at));
            }
            if !taken.contains(&option) {
                return Err(Why::NotTaken(option.to_owned(), call.to_owned()).at(at));
            }
            if (option == "when" && own.when.is_some())
                || (option == "avoiding" && own.avoiding.is_some())
            {
                return Err(Why::Again(option.to_owned()).at(at));
            }
            self.expect(&Word::Equals, Why::NoValue)?;
            if option == "when" {
                own.when = Some(self.point()?);
            } else {
                own.avoiding = Some(Box::new(self.selector(inside)?));
            }
        }
        self.expect(&Word::Close, Why::NotClosed)?;
        Ok(match call {
            "reach" => Selector::Reach(set, own),
            "dependents" => Selector::Dependents(set, own),
            "imports" => Selector::Imports(set, own.when),
            "importers" => Selector::Importers(set, own.when),
            "units" => Selector::Units(set),
            _ => Selector::Files(set),
        })
    }

    /// Reads a point (8.9).
    fn point(&mut self) -> Result<Point, Refused> {
        let at = self.at();
        match self.plain() {
            Some("at-import") => Ok(Point::AtImport),
            Some("loaded") => Ok(Point::Loaded),
            Some("mentioned") => Ok(Point::Mentioned),
            Some(other) => Err(Why::Unknown(Place::Point, other.to_owned()).at(at)),
            None => Err(self.missing(Why::NoValue)),
        }
    }

    /// Returns the selector of the path that `text`, at the byte `at`,
    /// writes (8.15 to 8.18).
    fn path(&self, text: &str, at: usize) -> Result<Selector, Refused> {
        let (mut parts, rest): (Vec<&str>, &str) = match text.strip_prefix("//") {
            Some(rest) => (Vec::new(), rest),
            None if text.starts_with('/') => return Err(Why::OneSlash.at(at)),
            None => (folder(self.home).ok_or(Why::HomeClimbs.at(at))?, text),
        };
        for part in rest.split('/') {
            match part {
                "" | "." => {}
                ".." => match parts.pop() {
                    None => return Err(Why::Climbs.at(at)),
                    Some(last) if last.contains('*') => return Err(Why::UpFromAGlob.at(at)),
                    Some(_) => {}
                },
                part => parts.push(part),
            }
        }
        Ok(Selector::Paths(vec![parts.join("/")]))
    }
}

/// Returns the refusal of two different operators side by side, read as
/// `left` or as `right` (8.5).
fn mixed(left: &Selector, right: &Selector) -> Why {
    Why::Mixed(
        canonical(left).unwrap_or_default(),
        canonical(right).unwrap_or_default(),
    )
}

/// Returns the parts of the folder `home` from the top, read as a path's
/// are (8.16, 8.17); or none where it climbs above the top.
fn folder(home: &str) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    for part in home.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts)
}
