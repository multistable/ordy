// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selector that a text writes (8.1 to 8.24 and 8.29 of `docs/spec/selector.md`).

use super::path::from_the_top;
use super::refusal::{Place, Reason, Refusal};
use super::selector::{Call, Node, Operator, Routes};
use super::words::{Placed, Word, word_at};
use crate::kind::Kind;
use crate::view::Point;

/// How deep parentheses and calls may stand within each other.
const DEEPEST: usize = 64;

/// The key of the option that gives a point.
const WHEN: &str = "when";

/// The key of the option that gives a set to avoid.
const AVOIDING: &str = "avoiding";

/// Returns the node that `text` writes, its paths read from the folder at
/// `home`.
pub(super) fn read(text: &str, home: &str) -> Result<Node, Refusal> {
    let mut reader = Reader {
        text,
        home,
        next: word_at(text, 0),
    };
    let node = reader.selector(0)?;
    if reader.next.word == Word::End {
        Ok(node)
    } else {
        Err(reader.refused(Reason::NotEnded))
    }
}

/// A text being read: the word that is next in it, and the folder from which
/// its paths are read.
struct Reader<'text> {
    text: &'text str,
    home: &'text str,
    next: Placed<'text>,
}

/// A call's word, before its options are read.
#[derive(Clone, Copy)]
enum Called {
    Reach,
    Dependents,
    Imports,
    Importers,
    Units,
    Files,
}

impl Called {
    /// Returns the call that `word` is, with its word.
    fn of(word: &str) -> Option<(Self, &'static str)> {
        Some(match word {
            "reach" => (Self::Reach, "reach"),
            "dependents" => (Self::Dependents, "dependents"),
            "imports" => (Self::Imports, "imports"),
            "importers" => (Self::Importers, "importers"),
            "units" => (Self::Units, "units"),
            "files" => (Self::Files, "files"),
            _ => return None,
        })
    }

    /// Returns whether the call takes the option `key`.
    fn takes(self, key: &str) -> bool {
        match self {
            Self::Reach | Self::Dependents => true,
            Self::Imports | Self::Importers => key == WHEN,
            Self::Units | Self::Files => false,
        }
    }

    /// Returns the call with the options that it was given.
    fn with(self, routes: Routes) -> Call {
        match self {
            Self::Reach => Call::Reach(routes),
            Self::Dependents => Call::Dependents(routes),
            Self::Imports => Call::Imports(routes.when),
            Self::Importers => Call::Importers(routes.when),
            Self::Units => Call::Units,
            Self::Files => Call::Files,
        }
    }
}

/// Returns the operator that `word` is.
fn operator(word: &str) -> Option<Operator> {
    match word {
        "union" => Some(Operator::Union),
        "intersect" => Some(Operator::Intersect),
        "except" => Some(Operator::Except),
        _ => None,
    }
}

impl<'text> Reader<'text> {
    /// Goes past the next word, and returns it.
    fn take(&mut self) -> Placed<'text> {
        let taken = self.next;
        self.next = word_at(self.text, taken.end);
        taken
    }

    /// Returns the refusal of the next word for `reason`, or for its quote
    /// where that is never closed.
    fn refused(&self, reason: Reason) -> Refusal {
        if self.next.word == Word::Unclosed {
            Reason::NotUnquoted.at(self.next.at)
        } else {
            reason.at(self.next.at)
        }
    }

    /// Goes past the next word where it is `word`, and refuses it for
    /// `reason` where it is not.
    fn expect(&mut self, word: Word<'_>, reason: Reason) -> Result<(), Refusal> {
        if self.next.word == word {
            self.take();
            Ok(())
        } else {
            Err(self.refused(reason))
        }
    }

    /// Reads a selector that stands inside `depth` parentheses and calls.
    fn selector(&mut self, depth: usize) -> Result<Node, Refusal> {
        let first = self.operand(depth)?;
        let Some((_, joining)) = self.operator()? else {
            return Ok(first);
        };
        let mut rest = vec![self.operand(depth)?];
        while let Some((at, next)) = self.operator()? {
            let operand = self.operand(depth)?;
            if next != joining {
                return Err(mixed(joining, first, rest, next, operand).at(at));
            }
            rest.push(operand);
        }
        Ok(chain(joining, first, rest))
    }

    /// Reads an operator, with its byte, where a word is next.
    fn operator(&mut self) -> Result<Option<(usize, Operator)>, Refusal> {
        let Word::Plain(word) = self.next.word else {
            return Ok(None);
        };
        let Some(found) = operator(word) else {
            return Err(self.refused(Reason::unknown(Place::Operator, word)));
        };
        Ok(Some((self.take().at, found)))
    }

    /// Reads one selector that is no operation, or one in parentheses.
    fn operand(&mut self, depth: usize) -> Result<Node, Refusal> {
        match self.next.word {
            Word::Close | Word::Comma | Word::Equals | Word::Unclosed | Word::End => {
                Err(self.refused(Reason::NoSelector))
            }
            Word::Open => {
                let inside = self.inside(depth)?;
                let node = self.selector(inside)?;
                self.expect(Word::Close, Reason::NotClosed)?;
                Ok(node)
            }
            Word::Quoted(path) => {
                let at = self.take().at;
                self.path(path, at)
            }
            Word::Plain(word) if operator(word).is_some() => Err(self.refused(Reason::NoSelector)),
            Word::Plain(word) => {
                let taken = self.take();
                self.worded(word, taken, depth)
            }
        }
    }

    /// Goes past a `(` that stands inside `depth` parentheses and calls, and
    /// returns how deep what it holds stands.
    fn inside(&mut self, depth: usize) -> Result<usize, Refusal> {
        if depth == DEEPEST {
            return Err(self.refused(Reason::TooDeep));
        }
        self.take();
        Ok(depth + 1)
    }

    /// Reads the selector that starts with `word`, the word `taken`.
    fn worded(
        &mut self,
        word: &'text str,
        taken: Placed<'text>,
        depth: usize,
    ) -> Result<Node, Refusal> {
        if let Some((called, call)) = Called::of(word) {
            return self.call(called, call, depth);
        }
        if word == "self" {
            return Ok(Node::Member);
        }
        if word == "siblings" {
            if self.next.word != Word::Open {
                return Err(self.refused(Reason::NotOpened));
            }
            self.inside(depth)?;
            self.expect(Word::Plain("self"), Reason::NotSelf)?;
            self.expect(Word::Close, Reason::NotClosed)?;
            return Ok(Node::Siblings);
        }
        if self.next.word == Word::Open {
            return Err(Reason::unknown(Place::Call, word).at(taken.at));
        }
        match word.split_once(':') {
            Some((prefix, rest)) if !prefix.contains('/') => self.prefixed(prefix, rest, taken),
            Some(_) | None => self.path(word, taken.at),
        }
    }

    /// Reads the atom of `prefix` followed by `rest`, both of the word
    /// `taken`, or by what stands in double quotes against them.
    fn prefixed(
        &mut self,
        prefix: &str,
        rest: &str,
        taken: Placed<'text>,
    ) -> Result<Node, Refusal> {
        match prefix {
            "unit" => self.name(rest, taken.end).map(Node::Unit),
            "ext" => match self.name(rest, taken.end)? {
                name if name.split('.').any(str::is_empty) => Err(Reason::NotDotted.at(taken.at)),
                name => Ok(Node::External(name)),
            },
            "missing" if rest.is_empty() && !self.quoted_at(taken.end) => Ok(Node::Missing(None)),
            "missing" => match self.name(rest, taken.end)? {
                name if name.split('.').any(str::is_empty) => Err(Reason::NotDotted.at(taken.at)),
                name => Ok(Node::Missing(Some(name))),
            },
            "kind" => match rest {
                "source" => Ok(Node::Kind(Kind::Source)),
                "test" => Ok(Node::Kind(Kind::Test)),
                other => {
                    let at = taken.end - rest.len();
                    Err(Reason::unknown(Place::Kind, other).at(at))
                }
            },
            "tag" => Err(Reason::Tag.at(taken.at)),
            "changed" => Err(Reason::Changed.at(taken.at)),
            other => Err(Reason::unknown(Place::Prefix, other).at(taken.at)),
        }
    }

    /// Returns whether a word in double quotes stands at the byte `end`,
    /// against the prefix before it.
    fn quoted_at(&self, end: usize) -> bool {
        matches!(self.next.word, Word::Quoted(_)) && self.next.at == end
    }

    /// Returns the name that follows a prefix: `rest`, or what stands in
    /// double quotes at the byte `end`.
    fn name(&mut self, rest: &str, end: usize) -> Result<String, Refusal> {
        if !rest.is_empty() {
            return Ok(rest.to_owned());
        }
        match self.next.word {
            Word::Quoted(name) if self.next.at == end && !name.is_empty() => {
                self.take();
                Ok(name.to_owned())
            }
            Word::Unclosed if self.next.at == end => Err(Reason::NotUnquoted.at(end)),
            Word::Open
            | Word::Close
            | Word::Comma
            | Word::Equals
            | Word::Quoted(_)
            | Word::Plain(_)
            | Word::Unclosed
            | Word::End => Err(Reason::NoName.at(end)),
        }
    }

    /// Reads the rest of the call `called`, past its word `call`.
    fn call(&mut self, called: Called, call: &'static str, depth: usize) -> Result<Node, Refusal> {
        if self.next.word != Word::Open {
            return Err(self.refused(Reason::NotOpened));
        }
        let inside = self.inside(depth)?;
        let set = Box::new(self.selector(inside)?);
        let mut routes = Routes::default();
        while self.next.word == Word::Comma {
            self.take();
            let option = self.option(called, call, &routes)?;
            self.expect(Word::Equals, Reason::NoValue)?;
            if option == WHEN {
                routes.when = Some(self.point()?);
            } else {
                routes.avoiding = Some(Box::new(self.selector(inside)?));
            }
        }
        self.expect(Word::Close, Reason::NotClosed)?;
        Ok(Node::Call(called.with(routes), set))
    }

    /// Reads the key of an option of the call `called`, whose word is
    /// `call`, which has been given the options `given`.
    fn option(
        &mut self,
        called: Called,
        call: &'static str,
        given: &Routes,
    ) -> Result<&'static str, Refusal> {
        let Word::Plain(word) = self.next.word else {
            return Err(self.refused(Reason::NoOption));
        };
        let (option, again) = match word {
            WHEN => (WHEN, given.when.is_some()),
            AVOIDING => (AVOIDING, given.avoiding.is_some()),
            other => return Err(self.refused(Reason::unknown(Place::Option, other))),
        };
        if !called.takes(option) {
            return Err(self.refused(Reason::NotTaken { option, call }));
        }
        if again {
            return Err(self.refused(Reason::Again { option }));
        }
        self.take();
        Ok(option)
    }

    /// Reads a point.
    fn point(&mut self) -> Result<Point, Refusal> {
        let Word::Plain(word) = self.next.word else {
            return Err(self.refused(Reason::NoValue));
        };
        let Some(point) = Point::named(word) else {
            return Err(self.refused(Reason::unknown(Place::Point, word)));
        };
        self.take();
        Ok(point)
    }

    /// Returns the node of the path that `text`, at the byte `at`, writes.
    fn path(&self, text: &str, at: usize) -> Result<Node, Refusal> {
        from_the_top(text, self.home)
            .map(Node::Path)
            .map_err(|reason| reason.at(at))
    }
}

/// Returns the operation of `operator` on `first` and each of `rest`, from
/// the left.
fn chain(operator: Operator, first: Node, rest: Vec<Node>) -> Node {
    rest.into_iter()
        .fold(first, |first, second| Node::joined(operator, first, second))
}

/// Returns why `first` and `rest`, joined by `before`, are not followed by
/// `after` and `operand`: the two readings of them.
fn mixed(
    before: Operator,
    first: Node,
    mut rest: Vec<Node>,
    after: Operator,
    operand: Node,
) -> Reason {
    let whole = chain(before, first.clone(), rest.clone());
    let left = Node::joined(after, whole, operand.clone());
    if let Some(last) = rest.pop() {
        rest.push(Node::joined(after, last, operand));
    }
    Reason::Mixed {
        left: left.to_string(),
        right: chain(before, first, rest).to_string(),
    }
}
