// SPDX-License-Identifier: MIT OR Apache-2.0
//! Facts and bytes drawn at random from a seed, so that a fuzz case is the
//! same on every run: the numbers come from `fastrand`'s generator, fixed
//! by its seed, each drawn as 32 bits so that no platform's width of
//! `usize` changes them.

use std::num::NonZeroU32;

use super::super::catching::is_try;
use super::super::guarded::is_main_branch;
use super::super::silenced::{not_read, silence};
use crate::{
    Anchor, Autouse, Body, Cap, Catches, Catching, Chain, Change, Clause, ContentId, Defined,
    Definition, Enclosure, Extent, Extractor, Facts, Fixture, FixtureName, FixtureValue, Guard,
    Header, Import, Imported, Literal, Names, Origin, ParseStatus, Place, Pragma, Request,
    Requested, Unparsed, Values, Within,
};

/// Texts that reach each length of a varint's first byte and each width of UTF-8.
pub(super) const TEXTS: [&str; 8] = [
    "",
    "a",
    "os.path",
    "__future__",
    "café",
    "日本語",
    "a\u{0}b\u{1f600}",
    "a_name_of_more_than_one_hundred_and_twenty_seven_bytes_so_that_its_length_is_written_as_a_varint_of_two_bytes_and_not_of_one_byte",
];

/// Numbers at each end of a varint's widths, of 32 bits.
pub(super) const NUMBERS: [u32; 7] = [0, 1, 127, 128, 16_383, 16_384, u32::MAX];

/// Offsets at each end of a varint's widths, of 64 bits.
pub(super) const OFFSETS: [u64; 5] = [0, 1, 127, 128, u64::MAX];

/// Small bytes, 0 twenty-nine times in thirty-two: drawn from them, the
/// bytes after a content id often read as facts, a length as 0 and an index
/// as one that its sum has, even with the six lists of minor 1 and the lists
/// of minor 2, minor 3, minor 4, minor 5 and minor 6 to read past minor 0's.
pub(super) const LOW: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3,
];

/// A source of random draws, fixed by its seed.
pub(super) struct Random(fastrand::Rng);

impl Random {
    /// Returns the source of `seed`.
    pub(super) const fn new(seed: u64) -> Self {
        Self(fastrand::Rng::with_seed(seed))
    }

    /// Returns a number below `bound`, which is not 0.
    pub(super) fn below(&mut self, bound: usize) -> usize {
        let drawn = self.0.u32(..u32::try_from(bound).unwrap());
        usize::try_from(drawn).unwrap()
    }

    /// Returns a byte.
    pub(super) fn byte(&mut self) -> u8 {
        self.0.u8(..)
    }

    /// Returns one of `items`.
    pub(super) fn pick<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }

    /// Returns a text of [`TEXTS`].
    pub(super) fn text(&mut self) -> String {
        self.pick(&TEXTS).to_owned()
    }

    /// Returns a number of [`NUMBERS`].
    pub(super) fn number(&mut self) -> u32 {
        self.pick(&NUMBERS)
    }

    /// Returns a line or a column: a number of [`NUMBERS`], and 1 for 0.
    fn counted(&mut self) -> NonZeroU32 {
        NonZeroU32::new(self.number()).unwrap_or(NonZeroU32::MIN)
    }

    /// Returns a text, or none, each half the time.
    pub(super) fn maybe_text(&mut self) -> Option<String> {
        (self.below(2) == 0).then(|| self.text())
    }

    /// Returns up to three items that `make` draws.
    pub(super) fn some<T>(&mut self, make: impl Fn(&mut Self) -> T) -> Vec<T> {
        let count = self.below(4);
        (0..count).map(|_| make(self)).collect()
    }

    /// Returns a place.
    pub(super) fn place(&mut self) -> Place {
        Place {
            line: self.counted(),
            column: self.counted(),
        }
    }

    /// Returns a guard of any of the seven kinds, a `try` of any of the four
    /// clauses, with a `finally` or without.
    fn guard(&mut self) -> Guard {
        let finally = self.below(2) == 0;
        let clause = self.pick(&[
            Clause::Try { finally },
            Clause::Except { finally },
            Clause::Else { finally },
            Clause::Finally,
        ]);
        self.pick(&[
            Guard::TypeChecking,
            Guard::Try(clause),
            Guard::If,
            Guard::With,
            Guard::For,
            Guard::While,
            Guard::Match,
        ])
    }

    /// Returns a body or a guard of any kind.
    fn within(&mut self) -> Within {
        let name = self.text();
        match self.below(4) {
            0 => Within::Body(Body::Class { name }),
            1 => Within::Body(Body::Function { name }),
            2 => Within::Body(Body::Method { name }),
            _ => Within::Guard(self.guard()),
        }
    }

    /// Returns up to three enclosures, each at the top or inside one before
    /// it.
    fn enclosures(&mut self) -> Vec<Enclosure> {
        let count = self.below(4);
        (0..count)
            .map(|at| Enclosure {
                within: self.within(),
                inside: self.stands(at),
            })
            .collect()
    }

    /// Returns the top, or one of the first `held` enclosures, each half
    /// the time where there is one.
    fn stands(&mut self, held: usize) -> Option<u32> {
        if held == 0 || self.below(2) == 0 {
            return None;
        }
        u32::try_from(self.below(held)).ok()
    }

    /// Returns a module that `from` names, from the top or by any level.
    fn origin(&mut self) -> Origin {
        if self.below(2) == 0 {
            Origin::Absolute {
                module: self.text(),
            }
        } else {
            Origin::Relative {
                level: NonZeroU32::new(self.number()).unwrap_or(NonZeroU32::MIN),
                module: self.maybe_text(),
            }
        }
    }

    /// Returns an import of any form.
    fn import(&mut self) -> Import {
        let imported = match self.below(3) {
            0 => Imported::Module {
                module: self.text(),
                alias: self.maybe_text(),
            },
            1 => Imported::Name {
                origin: self.origin(),
                name: self.text(),
                alias: self.maybe_text(),
            },
            _ => Imported::Star {
                origin: self.origin(),
            },
        };
        Import {
            imported,
            place: self.place(),
            within: None,
            lazy: self.below(2) == 0,
            used_while_loading: (self.below(2) == 0).then(|| self.place()),
        }
    }

    /// Returns a definition of any kind.
    fn definition(&mut self) -> Definition {
        Definition {
            defined: self.pick(&[Defined::Class, Defined::Function, Defined::Assignment]),
            name: self.text(),
            place: self.place(),
            within: None,
        }
    }

    /// Returns a statement of a list of names.
    fn names(&mut self) -> Names {
        Names {
            place: self.place(),
            guards: self.some(Self::guard),
            change: self.pick(&[
                Change::Sets,
                Change::Extends,
                Change::Removes,
                Change::Deletes,
            ]),
            names: self.some(Self::text),
            extent: self.pick(&[Extent::Whole, Extent::Partial]),
        }
    }

    /// Returns a string of a text, at a place.
    fn literal(&mut self) -> Literal {
        Literal {
            text: self.text(),
            place: self.place(),
            within: None,
        }
    }

    /// Returns a chain of a text, at a place.
    fn chain(&mut self) -> Chain {
        Chain {
            text: self.text(),
            place: self.place(),
            within: None,
        }
    }

    /// Returns a fixture of any name, autouse and options, its body the
    /// first enclosure.
    fn fixture(&mut self) -> Fixture {
        let given = self.text();
        Fixture {
            function: self.text(),
            decorator: self.maybe_text(),
            name: self.pick(&[
                FixtureName::Function,
                FixtureName::Given(given),
                FixtureName::Computed,
            ]),
            autouse: self.pick(&[
                Autouse::Absent,
                Autouse::False,
                Autouse::True,
                Autouse::Computed,
            ]),
            options: self.pick(&[Extent::Whole, Extent::Partial]),
            body: 0,
            place: self.place(),
            within: None,
        }
    }

    /// Returns a request of any of the three kinds.
    fn request(&mut self) -> Request {
        let requested = match self.below(3) {
            0 => Requested::Parameter {
                name: self.text(),
                defaulted: self.below(2) == 0,
            },
            1 => Requested::UseFixtures {
                called: self.maybe_text(),
                names: self.some(Self::text),
                extent: self.pick(&[Extent::Whole, Extent::Partial]),
            },
            _ => Requested::Value {
                called: self.maybe_text(),
                value: if self.below(2) == 0 {
                    FixtureValue::Named(self.text())
                } else {
                    FixtureValue::Computed
                },
            },
        };
        Request {
            requested,
            place: self.place(),
            within: None,
        }
    }

    /// Returns a pragma of any tool, verb and arguments.
    fn pragma(&mut self) -> Pragma {
        Pragma {
            tool: self.text(),
            verb: self.text(),
            arguments: self.some(Self::text),
            place: self.place(),
        }
    }

    /// Returns a parse status of any of the four kinds.
    fn parse(&mut self) -> ParseStatus {
        match self.below(4) {
            0 => ParseStatus::Valid,
            1 => ParseStatus::NotUtf8 {
                offset: self.pick(&OFFSETS),
            },
            2 => ParseStatus::Encoded {
                encoding: self.text(),
            },
            _ => ParseStatus::Invalid(self.some(|random| Unparsed {
                line: random.counted(),
                message: random.text(),
            })),
        }
    }

    /// Returns facts of any shape, of the bytes of a text drawn from
    /// [`TEXTS`], whose every definition and import stands at the top or in
    /// an enclosure that the facts hold, and each of whose `try` clauses is
    /// said to catch half the time, every failure or `ModuleNotFoundError`
    /// alone as likely, each of whose `if` branches at the top level is a
    /// main guard half the time, which install names at load half the time,
    /// and each of whose pragmas is given a place, at the top or in an
    /// enclosure that the facts hold, whether or not a file whose text was
    /// not read says something.
    fn shaped(&mut self) -> Facts {
        let bytes = self.text();
        let mut facts = Facts {
            header: Header {
                extractor: Extractor::new(self.number()),
                content: ContentId::of(bytes.as_bytes()),
                parse: self.parse(),
                caps: self.some(|random| Cap::Depth {
                    bound: random.number(),
                    line: random.counted(),
                }),
            },
            enclosures: self.enclosures(),
            definitions: self.some(Self::definition),
            imports: self.some(Self::import),
            lazy_modules: self.some(Self::names),
            all: self.some(Self::names),
            strings: self.some(Self::literal),
            chains: self.some(Self::chain),
            fixtures: Vec::new(),
            requests: self.some(Self::request),
            pytest_plugins: self.some(Self::names),
            pragmas: self.some(Self::pragma),
            folded: self.some(Self::folded),
            catching: Vec::new(),
            installs: self.below(2) == 0,
            main_guards: Vec::new(),
            calls: self.some(Self::call),
            pragmas_within: Vec::new(),
        };
        facts.calls.sort_by_key(|call| call.place);
        let tries = facts.enclosures.iter().zip(0_u32..);
        let caught = tries.filter(|(held, _)| is_try(held)).map(|(_, at)| at);
        let mut catching = Vec::new();
        for clause in caught {
            if self.below(2) == 0 {
                let catches = match self.below(2) {
                    0 => Catches::ImportError,
                    _ => Catches::ModuleNotFoundError,
                };
                catching.push(Catching { clause, catches });
            }
        }
        facts.catching = catching;
        facts.main_guards = self.main_guards(&facts.enclosures);
        let held = facts.enclosures.len();
        if held > 0 {
            facts.fixtures = self.some(Self::fixture);
        }
        for definition in &mut facts.definitions {
            definition.within = self.stands(held);
        }
        for import in &mut facts.imports {
            import.within = self.stands(held);
        }
        for string in &mut facts.strings {
            string.within = self.stands(held);
        }
        for chain in &mut facts.chains {
            chain.within = self.stands(held);
        }
        for fixture in &mut facts.fixtures {
            fixture.within = self.stands(held);
            fixture.body = u32::try_from(self.below(held)).unwrap();
        }
        for request in &mut facts.requests {
            request.within = self.stands(held);
        }
        let imports = facts.imports.len();
        for folded in &mut facts.folded {
            folded.within = self.stands(held);
            if let Some(Anchor::Imported(index)) = &mut folded.start {
                if imports == 0 {
                    folded.start = Some(Anchor::Package);
                } else {
                    *index = u32::try_from(self.below(imports)).unwrap();
                }
            }
        }
        self.place_calls(&mut facts);
        facts.pragmas_within = (0..facts.pragmas.len())
            .map(|_| self.stands(held))
            .collect();
        facts
    }

    /// Puts each call of `facts` at the top or in an enclosure that they
    /// hold, and names an import that they hold where it starts with one.
    fn place_calls(&mut self, facts: &mut Facts) {
        let held = facts.enclosures.len();
        let imports = facts.imports.len();
        for call in &mut facts.calls {
            call.within = self.stands(held);
            if let Some(Anchor::Imported(index)) = &mut call.start {
                if imports == 0 {
                    call.start = Some(Anchor::Package);
                } else {
                    *index = u32::try_from(self.below(imports)).unwrap();
                }
            }
        }
    }

    /// Returns the main guards of facts whose enclosures are `enclosures`:
    /// each branch of an `if` at the top level among them, half the time.
    fn main_guards(&mut self, enclosures: &[Enclosure]) -> Vec<u32> {
        let ifs = enclosures.iter().zip(0_u32..);
        let tops = ifs.filter(|(held, _)| is_main_branch(held));
        let mut main_guards = Vec::new();
        for (_, branch) in tops {
            if self.below(2) == 0 {
                main_guards.push(branch);
            }
        }
        main_guards
    }

    /// Returns facts of any shape that holds together: those of a file
    /// whose text was not read hold nothing but their header.
    pub(super) fn holding_together(&mut self) -> Facts {
        let mut facts = self.shaped();
        if not_read(&facts) {
            silence(&mut facts);
        }
        facts
    }

    /// Returns facts of any shape, those that do not hold together among
    /// them: of the facts of a file whose text was not read, half hold
    /// nothing but their header, and half whatever was drawn; one in eight
    /// of the others has its first import, where it has one, name an
    /// enclosure past those that the facts hold; and one in eight has its
    /// first folded string, where it has one, start with an import past
    /// those that the facts hold, or, where its known strings are two or
    /// more, list them in the other order; one in six of the rest says
    /// that an enclosure past those held catches; and one in five of the
    /// rest has its first call, where it has one, end on a line before its
    /// first; and one in four of the rest gives a place to one pragma more
    /// than it holds. The writer refuses each.
    pub(super) fn facts(&mut self) -> Facts {
        let mut facts = self.shaped();
        if not_read(&facts) {
            if self.below(2) == 0 {
                silence(&mut facts);
            }
        } else if self.below(8) == 0 {
            let past = u32::try_from(facts.enclosures.len()).ok();
            if let Some(import) = facts.imports.first_mut() {
                import.within = past;
            }
        } else if self.below(7) == 0 {
            let past = u32::try_from(facts.imports.len()).unwrap();
            if let Some(folded) = facts.folded.first_mut() {
                match &mut folded.value {
                    Values::Known(strings) if strings.len() > 1 => strings.reverse(),
                    Values::Known(_) | Values::Open { .. } => {
                        folded.start = Some(Anchor::Imported(past));
                    }
                }
            }
        } else if self.below(6) == 0 {
            facts.catching.push(Catching {
                clause: u32::try_from(facts.enclosures.len()).unwrap(),
                catches: Catches::ImportError,
            });
        } else if self.below(5) == 0
            && let Some(call) = facts.calls.first_mut()
            && let Some(earlier) = NonZeroU32::new(call.place.line.get() - 1)
        {
            call.last = earlier;
        } else if self.below(4) == 0 {
            facts.pragmas_within.push(None);
        }
        facts
    }
}
