// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a text writes no selector (8.5, 8.8, 8.11, 8.18, 8.19, 8.22 to 8.24 and 8.29 of `docs/spec/selector.md`).

/// A refusal of a text: the byte at which the text is refused, counted from
/// 0, and why (8.22).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The byte.
    pub at: usize,
    /// Why.
    pub why: Why,
}

/// Where a word stands that is not known there (8.23).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Before a `(`, where a call stands.
    Call,
    /// After a selector, where an operator stands.
    Operator,
    /// After a `,`, where an option stands.
    Option,
    /// The value of `when`.
    Point,
    /// What follows `kind:`.
    Kind,
    /// Before a `:`.
    Prefix,
}

/// Why a text is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// A selector is missing.
    NoSelector,
    /// The `(` of a call, or of `siblings(self)`, is missing.
    NotOpened,
    /// A `)` is missing.
    NotClosed,
    /// The text goes on after a selector that nothing continues.
    NotEnded,
    /// A double quote is not closed.
    NotUnquoted,
    /// What follows `unit:` or `ext:` is missing.
    NoName,
    /// What follows `ext:` is no dotted name: one of its parts is empty (8.12).
    NotDotted,
    /// An option is missing after a `,`.
    NoOption,
    /// The `=` or the value of an option is missing.
    NoValue,
    /// `siblings` is given something other than `self` (8.13).
    NotSelf,
    /// A word is not known in its place (8.23).
    Unknown(Place, String),
    /// Two different operators stand side by side: the two readings, each in
    /// its canonical form (8.5).
    Mixed(String, String),
    /// The prefix is kept for a later version (8.24).
    Kept(String),
    /// The call does not take the option (8.11): the option, and the call.
    NotTaken(String, String),
    /// The option is given again (8.8).
    Again(String),
    /// The path climbs above the codebase's top (8.18).
    Climbs,
    /// The path is read from a home that climbs above the codebase's top (8.18).
    HomeClimbs,
    /// The path begins with one `/` (8.18).
    OneSlash,
    /// A `..` of the path would take away a part that holds `*` (8.18).
    UpFromAGlob,
    /// Parentheses and calls stand within each other too deep (8.29).
    TooDeep,
}

impl Why {
    /// Returns the refusal for this reason at the byte `at`.
    pub(crate) const fn at(self, at: usize) -> Refused {
        Refused { at, why: self }
    }
}
