// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule: its id, its form, its subject and its grain, the edges that it follows, and its universe (section 1 of `docs/spec/rules.md`).

use graph::{Followed, MECHANISMS, PARENT_PACKAGE, Position, Selector};

/// A rule: an id, a form, the edges that it follows, and the files that it
/// judges (1.1, 1.2, 1.9, 1.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule's id: short, scoped to the unit that declares it, and never
    /// a file's path (1.1).
    pub id: String,
    /// What the rule says.
    pub form: Form,
    /// The edges that the rule follows: up to its point, and of the
    /// mechanisms that it names, or of every one where it names none (1.9).
    pub followed: Followed,
    /// The files that the rule judges (1.10, 1.11, 1.18).
    pub universe: Universe,
}

/// What a forbid says that no member does (1.5, 1.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Forbids {
    /// Reach a file of the second set, by a route: what a member loads.
    Reaching,
    /// Name a file of the second set, by one edge of an import statement: a
    /// forbid with `direct = true`.
    Naming,
}

/// The forms of a rule that this crate judges: a forbid and an acyclic
/// rule (1.2, 1.5, 1.6). A bound is the third form of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// No member of `subject` reaches a file of `to` (1.5), or, with
    /// `direct = true`, names one (1.13).
    Forbid {
        /// The members.
        subject: Subject,
        /// The second set, which may hold `self` and `siblings(self)`.
        to: Selector,
        /// Whether the forbid judges what its members reach or what they
        /// name.
        forbids: Forbids,
        /// The set to avoid, where the forbid has one: a member breaches only
        /// by a route no step of which is in it (1.32).
        avoiding: Option<Selector>,
        /// What a forbid with `direct = true` lets through: each file of a
        /// grant's path that a file of its `to` names, as a unit's closure
        /// publishes to its consumers (13.5 of `docs/spec/rules.md`). A
        /// forbid on reaching holds none.
        granted: Vec<Grant>,
    },
    /// No two members of `subject` reach each other (1.6), or, with a set
    /// to avoid, by routes that take no step in it (1.32).
    Acyclic {
        /// The members.
        subject: Subject,
        /// The set to avoid, where the rule has one: two members breach
        /// only by routes there and back no step of which is in it (1.32).
        avoiding: Option<Selector>,
    },
}

impl Form {
    /// Returns the rule's set to avoid, where it has one (1.32).
    #[must_use]
    pub const fn avoiding(&self) -> Option<&Selector> {
        match self {
            Self::Forbid { avoiding, .. } | Self::Acyclic { avoiding, .. } => avoiding.as_ref(),
        }
    }

    /// Returns the rule's subject.
    #[must_use]
    pub const fn subject(&self) -> &Subject {
        match self {
            Self::Forbid { subject, .. } | Self::Acyclic { subject, .. } => subject,
        }
    }
}

/// A grant of a forbid with `direct = true`: the files of `path` that the
/// files of `to` may name, which the forbid's second set holds for the
/// others (13.5 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The files granted.
    pub path: Selector,
    /// The files that may name them.
    pub to: Selector,
}

/// A rule's subject: a set, and the grain of its members (1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    /// The set.
    pub set: Selector,
    /// The grain of the members.
    pub grain: Grain,
}

/// The grain of a subject's members (1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grain {
    /// Each file of the set is a member, which holds itself.
    Files,
    /// Each unit that holds a file of the set is a member, which holds the
    /// files of the set that are in it.
    Units,
}

/// A rule's universe: the files that it judges (1.10, 1.11, 1.18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Universe {
    /// The source files alone: what a rule judges where it says nothing of
    /// tests.
    Sources,
    /// The files of both kinds: what a rule judges where it says that it
    /// judges the tests too.
    WithTests,
    /// The files that a selector names, of either kind: what a rule judges
    /// where it names its universe.
    Named(Named),
}

/// The selector that names a universe: one that follows no edge, names no
/// member and no external package, so that the universe is one set on both
/// readings and on every graph of the same files, kinds and units (1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named(Selector);

impl Rule {
    /// Returns the rule **by imports**: the same rule following each
    /// mechanism that it follows but `parent package`, or each that this
    /// version reads but that one where it names none, so that none of its
    /// routes takes a hop through a package's `__init__.py` alone (7.17 of
    /// `docs/spec/rules.md`). None of a forbid with `direct = true`, which
    /// follows import statements alone, nor of an acyclic rule, nor of a
    /// rule that follows no edge by a parent package or none but those.
    #[must_use]
    pub fn by_imports(&self) -> Option<Self> {
        let Form::Forbid {
            forbids: Forbids::Reaching,
            ..
        } = self.form
        else {
            return None;
        };
        let named: Vec<&str> = if self.followed.labels().len() == 0 {
            MECHANISMS.to_vec()
        } else {
            self.followed.labels().collect()
        };
        if !named.contains(&PARENT_PACKAGE) {
            return None;
        }
        let others: Vec<&str> = named
            .into_iter()
            .filter(|label| *label != PARENT_PACKAGE)
            .collect();
        (!others.is_empty()).then(|| Self {
            followed: Followed::naming(self.followed.point(), &others),
            ..self.clone()
        })
    }

    /// Returns whether the rule judges what its members name: a forbid with
    /// `direct = true` (1.13).
    #[must_use]
    pub const fn names(&self) -> bool {
        match &self.form {
            Form::Forbid { forbids, .. } => match forbids {
                Forbids::Naming => true,
                Forbids::Reaching => false,
            },
            Form::Acyclic { .. } => false,
        }
    }

    /// Returns whether the rule holds missing names in any of its sets.
    #[must_use]
    pub fn holds_missing(&self) -> bool {
        self.sets().any(Selector::holds_missing)
    }

    /// Returns where the rule holds missing names that this version does
    /// not read there, the first in the order of [`Misplaced`] that it
    /// does; none where it holds them only in the second set of a forbid
    /// with `direct = true`, outside every reach, dependents, imports and
    /// importers (1.38). A universe that holds them is no [`Named`].
    #[must_use]
    pub fn misplaced(&self) -> Option<Misplaced> {
        let subject = self.form.subject().set.holds_missing();
        let to = match &self.form {
            Form::Forbid { to, forbids, .. } => Some((to, *forbids)),
            Form::Acyclic { .. } => None,
        };
        let avoiding = self.form.avoiding().is_some_and(Selector::holds_missing);
        let reaching =
            to.is_some_and(|(to, forbids)| forbids == Forbids::Reaching && to.holds_missing());
        let walked = to.is_some_and(|(to, _)| to.walks_missing());
        [
            (subject, Misplaced::Subject),
            (reaching, Misplaced::Reaching),
            (avoiding, Misplaced::Avoiding),
            (walked, Misplaced::Walk),
        ]
        .into_iter()
        .find_map(|(held, place)| held.then_some(place))
    }

    /// Returns the rule's sets: its subject's, then a forbid's second set
    /// and its set to avoid.
    fn sets(&self) -> impl Iterator<Item = &Selector> {
        let to = match &self.form {
            Form::Forbid { to, .. } => Some(to),
            Form::Acyclic { .. } => None,
        };
        std::iter::once(&self.form.subject().set)
            .chain(to)
            .chain(self.form.avoiding())
    }
}

/// Where a refused rule holds missing names (1.38): a missing name is
/// reached by no route, and this version asks no route of one, so it reads
/// them only in the second set of a forbid with `direct = true`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Misplaced {
    /// In the rule's subject.
    Subject,
    /// In the second set of a forbid that judges what its members reach.
    Reaching,
    /// In a forbid's set to avoid.
    Avoiding,
    /// In the set of a reach, a dependents, an imports or an importers, or
    /// a set that one avoids.
    Walk,
}

impl std::fmt::Display for Misplaced {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let place = match self {
            Self::Subject => "in the rule's subject",
            Self::Reaching => "in the second set of a forbid that judges what its members reach",
            Self::Avoiding => "in a set to avoid",
            Self::Walk => "inside a reach, a dependents, an imports or an importers",
        };
        write!(
            formatter,
            "The rule holds `missing:` {place}. A missing name is reached by no route, so this version reads `missing:` only in the second set of a forbid with `direct = true`, outside every walk: move it there or remove it."
        )
    }
}

impl Named {
    /// Returns `selector` as one that names a universe, or `None` where it
    /// holds a reach, a dependents, an imports or an importers, which follow
    /// edges, an external package or missing names, which are no file, or
    /// `self` or `siblings(self)`, which name a member (1.38).
    #[must_use]
    pub fn of(selector: Selector) -> Option<Self> {
        let plain = selector
            .positions()
            .iter()
            .all(|(position, _)| match position {
                Position::Path(_) | Position::Unit(_) | Position::Kind(_) => true,
                Position::External(_)
                | Position::Missing(_)
                | Position::Member
                | Position::Siblings
                | Position::Walk => false,
            });
        plain.then_some(Self(selector))
    }

    /// Returns the selector.
    #[must_use]
    pub const fn selector(&self) -> &Selector {
        &self.0
    }
}
