// SPDX-License-Identifier: MIT OR Apache-2.0
//! A question's words read: its point, and each part that writes a selector, read from the home (1.4, 1.5 and 1.8 of `docs/spec/questions.md`).

use graph::{Certainty, Followed, Graph, Head, Point, Selector, Signs};
use ports::Revision;

use super::asked::{Part, Question, Unasked};
use crate::Because;

/// The point of a question that gives none.
const MENTIONED: &str = "mentioned";

/// A question's words read: its point, whether one was given, and its
/// selectors, each where its part is given.
#[derive(Clone, Debug)]
pub(crate) struct Read {
    /// The point that the edges are followed up to.
    pub(crate) point: Point,
    /// The point, where one was given.
    pub(crate) when: Option<Point>,
    /// The set asked of.
    pub(crate) asked: Selector,
    /// The second set of `why`.
    pub(crate) to: Option<Selector>,
    /// The set to avoid.
    pub(crate) avoiding: Option<Selector>,
    /// The set kept.
    pub(crate) only: Option<Selector>,
    /// The set dropped.
    pub(crate) exclude: Option<Selector>,
    /// The commit whose files the graph asked was built of, by the id that
    /// its history gives it, where `--at` named one.
    pub(crate) at: Option<String>,
}

/// Returns the point that `question` gives, `mentioned` where it gives
/// none.
///
/// # Errors
///
/// [`Unasked::NoPoint`], where it gives one that is none of the three.
pub(crate) fn point(question: &Question) -> Result<Point, Unasked> {
    let word = question.when.as_deref().unwrap_or(MENTIONED);
    Point::named(word).ok_or_else(|| Unasked::NoPoint {
        value: word.to_owned(),
    })
}

/// Returns the word of `point`, as a selector writes it.
pub(crate) const fn spelled(point: Point) -> &'static str {
    match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => MENTIONED,
    }
}

/// Returns the signs of a selector asked outside a rule, following what
/// `followed` follows: the possible graph at a positive place, and the
/// certain one at a negative place (3.9 of `docs/spec/selector.md`).
pub(crate) const fn strict(followed: &Followed) -> Signs<'_> {
    Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed,
    }
}

/// Returns the selector that `text`, the part `part`, writes, read from
/// `home`; refused where it writes none, or names the member in hand,
/// which no graph gives, as `empty`, a graph of nothing, shows.
fn selector(
    text: &str,
    home: &str,
    part: Part,
    empty: &Graph<'_, Head>,
) -> Result<Selector, Unasked> {
    let read = Selector::read(text, home).map_err(|refusal| Unasked::NoSelector {
        part,
        at: refusal.at,
        why: Because::of(declarations::Why::selector(refusal.reason)),
    })?;
    let followed = Followed::up_to(Point::Mentioned);
    match read.set(empty, strict(&followed), None) {
        Ok(_) => Ok(read),
        Err(unbound) => Err(Unasked::NoSelector {
            part,
            at: 0,
            why: Because::words(unbound.to_string()),
        }),
    }
}

impl Read {
    /// Returns `question` read, its relative paths from `home`, the
    /// current folder's path from the top, each selector asked of `empty`,
    /// a graph of nothing, to refuse one that names the member in hand.
    ///
    /// # Errors
    ///
    /// [`Unasked::NoPoint`], where its point is none;
    /// [`Unasked::NoSelector`], for the first part, in the order of
    /// [`Part`], that writes no selector or names the member in hand.
    pub(crate) fn of(
        question: &Question,
        home: &str,
        empty: &Graph<'_, Head>,
    ) -> Result<Self, Unasked> {
        let point = point(question)?;
        let given = |text: Option<&String>, part| {
            text.map(|text| selector(text, home, part, empty))
                .transpose()
        };
        Ok(Self {
            point,
            when: question.when.as_ref().map(|_| point),
            asked: selector(&question.asked, home, Part::Asked, empty)?,
            to: given(question.to.as_ref(), Part::To)?,
            avoiding: given(question.avoiding.as_ref(), Part::Avoiding)?,
            only: given(question.only.as_ref(), Part::Only)?,
            exclude: given(question.exclude.as_ref(), Part::Exclude)?,
            at: None,
        })
    }

    /// Returns the question read as asked of the files of `revision`: a
    /// revision that a history holds is the commit that `--at` named, by
    /// its id, and the working tree is named by no option.
    pub(crate) fn of_revision(self, revision: &Revision) -> Self {
        let at = match revision {
            Revision::Fixed(id) => Some(id.clone()),
            Revision::Working => None,
        };
        Self { at, ..self }
    }
}
