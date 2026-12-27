// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions `why`, `reach`, `dependents` and `query`: an engine's answer, spelled as the published chain or set, or as its refusal (`docs/spec/questions.md`).

use formats::{Edge, HopWord as Word, Member, PROGRAM, Refusal, Revision, Selection, echo};

use crate::calls::UnresolvedCalls;
use crate::engine::{Asked, Engine};
use crate::question::{
    Chain, Counted, Found, Given, Hop, HopWord, Members, Part, Question, Sure, Unasked, Witness,
};

use crate::spell::refused::{Refused, quoting};

/// What a face is handed for a question that is answered: the answer in
/// the published language, and what its sets name where each is one node,
/// which a next action may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered<T> {
    /// The answer, in the published language.
    pub answer: T,
    /// What the sets name, where each is one node.
    pub found: Found,
}

/// Names the question spelled, which names its parts in its own way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::spell) enum Of {
    /// `query`, and `select` of a graph opened again, which asks the same.
    Select,
    /// `why`.
    Why,
    /// `reach`.
    Reach,
    /// `dependents`.
    Dependents,
    /// `profile`, whose cut writes two sets.
    Profile,
}

impl Of {
    /// Returns `part` as the published refusal names it: the set asked of
    /// as `<from>`, as `<to>` for `dependents`, as `<selector>` for
    /// `query` and `select`, or as `--cut` for `profile`, and every other
    /// part by its option.
    const fn part(self, part: Part) -> &'static str {
        match part {
            Part::Asked => match self {
                Self::Select => "<selector>",
                Self::Why | Self::Reach => "<from>",
                Self::Dependents => "<to>",
                Self::Profile => "--cut",
            },
            Part::To => "--to",
            Part::Avoiding => "--avoiding",
            Part::Only => "--only",
            Part::Exclude => "--exclude",
        }
    }
}

/// The option that gives a question's point.
const WHEN: &str = "--when";

/// Returns how surely, as a format writes it.
pub(in crate::spell) const fn edge(sure: Sure) -> Edge {
    match sure {
        Sure::Certain => Edge::Certain,
        Sure::Possible => Edge::Possible,
    }
}

/// How surely, as a format writes it, for a face that names a member's.
impl From<Sure> for Edge {
    fn from(sure: Sure) -> Self {
        edge(sure)
    }
}

/// Returns a hop word, as a format writes it.
const fn word(word: HopWord) -> Word {
    match word {
        HopWord::AtImport => Word::AtImport,
        HopWord::Later => Word::Later,
        HopWord::ForTypes => Word::ForTypes,
    }
}

/// Returns `hop` in the published language.
pub(in crate::spell) fn hop(hop: &Hop) -> formats::Hop {
    formats::Hop {
        file: hop.file.clone(),
        line: hop.line.map(u64::from),
        imports: hop.imports.clone(),
        edge: edge(hop.sure),
        when: word(hop.when),
        mechanism: hop.mechanism.clone(),
    }
}

/// Returns the producer of the program at `version`.
fn producer(version: &str) -> String {
    format!("{PROGRAM} {version}")
}

/// Returns the state of the files that a question asked with `given` read:
/// the commit that `--at` named, by its id, and the working tree where none
/// was named.
fn revision(given: &Given) -> Revision {
    given
        .at
        .clone()
        .map_or(Revision::Working, |id| Revision::Fixed { id })
}

/// Returns how many unresolved calls an answer leaves unchecked, and in how many files, in the published language.
pub(in crate::spell) fn unresolved(calls: UnresolvedCalls) -> formats::Unresolved {
    let count = |many: usize| u64::try_from(many).unwrap_or(u64::MAX);
    formats::Unresolved {
        calls: count(calls.calls),
        files: count(calls.files),
    }
}

/// Returns `chain` in the published language, as the program at `version` wrote it.
fn chain(chain: &Chain, version: &str) -> formats::Chain {
    formats::Chain {
        producer: producer(version),
        revision: revision(&chain.found.given),
        from: chain.from.clone(),
        to: chain.to.clone(),
        when: chain.when.clone(),
        avoiding: chain.avoiding.clone(),
        witness: chain.witness.as_ref().map(formats::Witness::from),
        unresolved: chain.unresolved.map(unresolved),
    }
}

/// The witness in the published language.
impl From<&Witness> for formats::Witness {
    fn from(witness: &Witness) -> Self {
        Self {
            certainty: edge(witness.sure),
            weakest: witness.weakest.map(word),
            start: witness.start.clone(),
            end: witness.end.clone(),
            hops: witness.hops.iter().map(hop).collect(),
        }
    }
}

/// The members that an engine's answer lists are as many as a published
/// list names.
const _: () = assert!(Counted::FIRST == formats::LISTED);

/// Returns `members` in the published language, as the program at `version` wrote it.
fn selection(members: &Members, version: &str) -> Selection {
    let listed = |members: &Counted| {
        formats::Members::counted(
            members
                .listed
                .iter()
                .map(|(name, sure)| Member {
                    name: name.clone(),
                    certainty: edge(*sure),
                })
                .collect(),
            members.total,
            members.certain,
        )
    };
    Selection {
        producer: producer(version),
        revision: revision(&members.found.given),
        selector: members.selector.clone(),
        when: members.when.clone(),
        files: listed(&members.files),
        packages: listed(&members.packages),
        unresolved: members.unresolved.map(unresolved),
    }
}

/// Returns the refusal of the question `of` asked from `folder`, as
/// `unasked` says why it is not answered, each text of the caller's that
/// it carries cut as an output cuts one, and the program's own words whole.
pub(in crate::spell) fn refused(of: Of, folder: &str, unasked: Unasked) -> Box<Refused> {
    let (refusal, nearest, posed) = match unasked {
        Unasked::Unanswered(unanswered) => return Box::new(Refused::of(folder, unanswered)),
        Unasked::NoPoint { value } => (
            Refusal::invalid_point(WHEN, &echo(&value)),
            Vec::new(),
            None,
        ),
        Unasked::NoSelector { part, at, why } => (
            Refusal::invalid_selector(of.part(part), &at.to_string(), quoting(&why)),
            Vec::new(),
            None,
        ),
        Unasked::NamesNothing {
            part,
            selector,
            name,
            nearest,
            posed,
        } => (
            Refusal::names_nothing(of.part(part), &echo(&selector), &echo(&name)),
            nearest,
            Some(*posed),
        ),
        Unasked::HoldsUnits { selector } => (
            Refusal::holds_units(of.part(Part::Asked), &echo(&selector)),
            Vec::new(),
            None,
        ),
        Unasked::HoldsMissing { selector } => (
            Refusal::holds_missing(of.part(Part::Asked), &echo(&selector)),
            Vec::new(),
            None,
        ),
    };
    Box::new(Refused {
        refusal,
        found: None,
        nearest,
        posed,
        offered: Vec::new(),
        test: None,
    })
}

/// Returns the witness that `question` asks from the folder that `asked`
/// names, as `engine` answers it, in the published language, for the
/// program at `version`, with what its sets name where each is one node.
///
/// # Errors
///
/// The refusal of the reason that the engine's answer names, in the order
/// of 4.7 of `docs/spec/questions.md`: `invalid_point`; the refusals of
/// `profile` that finding the repository gives, and then those of the
/// revision that `asked` names, where it names one; `invalid_selector`; the
/// refusals of reading and building the graph; `names_nothing`, with the
/// set's name replaced by each nearest name where it is one path or one
/// package. A refusal is handed in a box.
pub fn why(
    engine: &dyn Engine,
    asked: &Asked,
    question: &Question,
    version: &str,
) -> Result<Answered<formats::Chain>, Box<Refused>> {
    match engine.why(asked, question) {
        Ok(answer) => Ok(Answered {
            answer: chain(&answer, version),
            found: answer.found,
        }),
        Err(unasked) => Err(refused(Of::Why, asked.folder(), unasked)),
    }
}

/// Returns what the set of `question` reaches, asked from the folder that
/// `asked` names, as `engine` answers it, in the published language, for
/// the program at `version`.
///
/// # Errors
///
/// Those of [`why`].
pub fn reach(
    engine: &dyn Engine,
    asked: &Asked,
    question: &Question,
    version: &str,
) -> Result<Answered<Selection>, Box<Refused>> {
    match engine.reach(asked, question) {
        Ok(answer) => Ok(Answered {
            answer: selection(&answer, version),
            found: answer.found,
        }),
        Err(unasked) => Err(refused(Of::Reach, asked.folder(), unasked)),
    }
}

/// Returns what reaches the set of `question`, asked from the folder that
/// `asked` names, as `engine` answers it, in the published language, for
/// the program at `version`.
///
/// # Errors
///
/// Those of [`why`].
pub fn dependents(
    engine: &dyn Engine,
    asked: &Asked,
    question: &Question,
    version: &str,
) -> Result<Answered<Selection>, Box<Refused>> {
    match engine.dependents(asked, question) {
        Ok(answer) => Ok(Answered {
            answer: selection(&answer, version),
            found: answer.found,
        }),
        Err(unasked) => Err(refused(Of::Dependents, asked.folder(), unasked)),
    }
}

/// Returns the set that the selector of `question` names, asked from the
/// folder that `asked` names, as `engine` answers it, in the published
/// language, for the program at `version`.
///
/// # Errors
///
/// Those of [`why`] but `invalid_point`, the selector named `<selector>`;
/// and, after `invalid_selector`, `holds_units` and `holds_missing`.
pub fn query(
    engine: &dyn Engine,
    asked: &Asked,
    question: &Question,
    version: &str,
) -> Result<Answered<Selection>, Box<Refused>> {
    match engine.query(asked, question) {
        Ok(answer) => Ok(Answered {
            answer: selection(&answer, version),
            found: answer.found,
        }),
        Err(unasked) => Err(refused(Of::Select, asked.folder(), unasked)),
    }
}
