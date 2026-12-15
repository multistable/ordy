// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every rule of a set judged on a head and on each graph of its base: what it counts of each, the breaches that stand for the new ones, and a breach built where it is asked for.

use graph::{Alignment, Base, Certainty, Cut, Graph, Head, Hop, Packages, Unbound};

use super::aside::Aside;
use super::groups::Walked;
use super::listed::Listed;
use super::mutual::{Mutual, mutual};
use super::tangled::{Tangled, tangled};
use crate::breach::{Breach, Identity};
use crate::compare::{Across, Causes, State};
use crate::rule::Rule;
use crate::verdict::Verdict;

/// How many breaches of one standing a rule has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Split {
    /// The certain ones.
    pub certain: usize,
    /// The possible ones.
    pub possible: usize,
}

impl Split {
    /// Adds `many` breaches of `certainty`.
    pub(super) const fn add(&mut self, certainty: Certainty, many: usize) {
        let counted = match certainty {
            Certainty::Certain => &mut self.certain,
            Certainty::Possible => &mut self.possible,
        };
        *counted = counted.saturating_add(many);
    }

    /// Returns how many there are.
    #[must_use]
    pub const fn total(self) -> usize {
        self.certain.saturating_add(self.possible)
    }
}

/// What a rule counts of a change: its verdict on the head, and its
/// breaches by their standing against every graph of the base (7.2, 7.6,
/// 7.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    /// Its verdict on the head.
    pub verdict: Verdict,
    /// The head's breaches that no graph of the base owes.
    pub new: Split,
    /// The head's breaches that some graph of the base owes.
    pub owed: Split,
    /// The base's breaches that the head pays, each counted once, as
    /// certain where some graph of the base holds it as certain.
    pub paid: Split,
    /// The head's breaches that an accept takes on, each counted among the
    /// owed too (16.6 of `docs/spec/rules.md`).
    pub accepted: Split,
}

impl Standing {
    /// Returns the head's breaches of `state`.
    pub(super) const fn of(&mut self, state: State) -> &mut Split {
        match state {
            State::New => &mut self.new,
            State::Owed | State::Accepted => &mut self.owed,
        }
    }
}

/// One breach of the head, counted and not built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    /// The place of its rule among those judged.
    pub(super) rule: usize,
    /// Which of the rule's breaches it is.
    pub(super) breach: Which,
    /// How surely it holds.
    pub certainty: Certainty,
    /// Whether it is new or owed.
    pub state: State,
}

/// Which breach of its rule a handle is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Which {
    /// The two members of an acyclic rule, by the places of their files on
    /// the head, the one first by its path first.
    Pair(graph::FileId<Head>, graph::FileId<Head>),
    /// The two members of an acyclic rule held by the sets of its members,
    /// by the places of their keys among those of every graph, the one first
    /// by its name first.
    Members(usize, usize),
    /// The breach at a place of the rule's judgment.
    At(usize),
}

/// A breach of the head, built: with its proof and, where it is new, what
/// the change adds to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    /// The breach.
    pub breach: Breach<Head>,
    /// Its cause: each hop of its proof that no graph of the base holds,
    /// in the proof's order (7.8, 7.13); none of an owed breach.
    pub cause: Vec<Hop<Head>>,
    /// The import that the change adds between the breach's own two ends,
    /// the first of its cause that is one, where there is one: the breach
    /// stands for what that import causes.
    pub import: Option<Hop<Head>>,
}

/// One rule judged, or its set that names the member in hand where none
/// is.
enum Of<'a> {
    /// An acyclic rule at the grain of files with no set to avoid.
    Tangled(Tangled),
    /// An acyclic rule at the grain of units, or with a set to avoid,
    /// which holds its views.
    Mutual(Box<Mutual<'a>>),
    /// A forbid, which holds the head's judgment of it.
    Listed(Listed<'a>),
}

/// A rule set judged on a head and on each graph of its base, its breaches
/// counted and none of them built.
///
/// # Examples
///
/// ```
/// use graph::{Alignment, Base, Builder, Certainty, Graph, Head, Kind, Loads};
/// use ordy_rules::{Changes, defaults};
///
/// let frozen = |edges: &[(&str, &str)]| {
///     let mut builder = Builder::default();
///     for path in ["a.py", "b.py", "c.py"] {
///         builder.file(path, Kind::Source);
///     }
///     for (from, to) in edges {
///         builder.edge(from, to, Certainty::Certain, Loads::AtImport, "import statement", None);
///     }
///     builder.freeze()
/// };
/// let old = frozen(&[("a.py", "b.py"), ("b.py", "c.py")])?;
/// let new = frozen(&[("a.py", "b.py"), ("b.py", "c.py"), ("c.py", "a.py")])?;
/// let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
/// let rules: Vec<_> = defaults().into_iter().map(|default| default.rule).collect();
/// let aligned = [Alignment::of(base, head)];
///
/// let changes = Changes::of(&head, &aligned, &rules);
///
/// let cycles = changes.standing(0).ok_or("the rule is judged")?;
/// assert_eq!((cycles.new.certain, changes.leads(0).len()), (3, 1));
/// let built = changes.built(changes.leads(0));
/// assert_eq!(built[0].breach.identity.fingerprint(), ["a.py", "c.py"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Changes<'a> {
    /// The head, with the components of each view asked of it.
    head: Walked<'a, Head>,
    /// The head aligned with each graph of the base.
    aligned: &'a [Alignment<'a, 'a>],
    /// The external packages of each pair of graphs, paired.
    packages: Vec<Packages>,
    /// The rules.
    rules: &'a [Rule],
    /// What declarations set aside of each rule, in their order; none past
    /// the end.
    asides: &'a [Aside],
    /// Each rule judged, in their order.
    each: Vec<Result<Of<'a>, Unbound>>,
    /// The new breaches of each rule that stand for the others.
    leads: Vec<Vec<Handle>>,
}

impl<'a> Changes<'a> {
    /// Returns `rules` judged on `head` and on the base of each of
    /// `aligned`, one at least, each the head aligned with one graph of
    /// its base.
    #[must_use]
    pub fn of(head: &Graph<'a, Head>, aligned: &'a [Alignment<'a, 'a>], rules: &'a [Rule]) -> Self {
        Self::set_aside(head, aligned, (rules, &[]))
    }

    /// Returns `rules` judged as [`Changes::of`] judges them, each with
    /// what `asides`, at its own place, sets aside of it: a rule with a cut
    /// on some graph, or an accept, is judged with its cut on each graph and
    /// its breaches listed, each that an accept takes on accepted, owed and
    /// never new (16.4 to 16.6 of `docs/spec/rules.md`). A rule past the
    /// end of `asides` has none.
    #[must_use]
    pub fn set_aside(
        head: &Graph<'a, Head>,
        aligned: &'a [Alignment<'a, 'a>],
        (rules, asides): (&'a [Rule], &'a [Aside]),
    ) -> Self {
        let aside = |at: usize| asides.get(at).is_some_and(Aside::sets_aside);
        let packages: Vec<Packages> = aligned.iter().map(Alignment::packages).collect();
        let mut on_head = Walked::new(head);
        let mut on_bases: Vec<_> = aligned
            .iter()
            .map(|aligned| Walked::new(&aligned.base()))
            .collect();
        let counted = |(at, rule): &(usize, &Rule)| !aside(*at) && (tangled(rule) || mutual(rule));
        let mut listed: Vec<Rule> = Vec::new();
        let none = Aside::default();
        let mut set: Vec<&Aside> = Vec::new();
        for (at, rule) in rules.iter().enumerate() {
            if !counted(&(at, rule)) {
                listed.push(rule.clone());
                set.push(asides.get(at).unwrap_or(&none));
            }
        }
        let across: Vec<Across<'_>> = aligned
            .iter()
            .zip(&packages)
            .map(|(aligned, packages)| Across { aligned, packages })
            .collect();
        let mut listed = Listed::all(head, &across, &listed, &set).into_iter();
        let each: Vec<Result<Of<'a>, Unbound>> = rules
            .iter()
            .enumerate()
            .map(|(at, rule)| {
                if !counted(&(at, rule)) {
                    listed.next().unwrap_or(Err(Unbound)).map(Of::Listed)
                } else if tangled(rule) {
                    Tangled::of(rule, &mut on_head, &mut on_bases, aligned).map(Of::Tangled)
                } else {
                    Mutual::of(rule, &mut on_head, &mut on_bases, aligned)
                        .map(|mutual| Of::Mutual(Box::new(mutual)))
                }
            })
            .collect();
        let mut changes = Self {
            head: on_head,
            aligned,
            packages,
            rules,
            asides,
            each,
            leads: Vec::new(),
        };
        changes.leads = changes.led();
        changes
    }

    /// Returns what the base holds of a breach, read for each graph of it,
    /// nothing asked yet.
    fn causes(&self) -> Vec<Causes<'_>> {
        let pairs = self.aligned.iter().zip(&self.packages).enumerate();
        pairs
            .map(|(at, (aligned, packages))| {
                let cuts: Vec<(String, Cut<Base>)> = self
                    .rules
                    .iter()
                    .zip(self.asides)
                    .map(|(rule, aside)| (rule.id.clone(), aside.base(at)))
                    .filter(|(_, cut)| !cut.is_empty())
                    .collect();
                Causes::new(aligned, packages).without(cuts)
            })
            .collect()
    }

    /// Returns the leads of each rule, in the order of the rules.
    fn led(&self) -> Vec<Vec<Handle>> {
        let mut causes = self.causes();
        let each = self.rules.iter().zip(&self.each).enumerate();
        each.map(|(at, (rule, of))| match of {
            Ok(Of::Tangled(tangled)) => tangled.leads((at, rule), &self.head, &mut causes),
            Ok(Of::Mutual(mutual)) => mutual.leads((at, rule), &mut causes),
            Ok(Of::Listed(listed)) => listed.leads((at, rule), &mut causes),
            Err(Unbound) => Vec::new(),
        })
        .collect()
    }

    /// Returns what the rule at `at` counts; none where it is judged on no
    /// graph, its subject naming the member in hand where none is.
    #[must_use]
    pub fn standing(&self, at: usize) -> Option<Standing> {
        match self.each.get(at)?.as_ref().ok()? {
            Of::Tangled(tangled) => Some(tangled.standing),
            Of::Mutual(mutual) => Some(mutual.standing),
            Of::Listed(listed) => Some(listed.standing),
        }
    }

    /// Returns the **leads** of the rule at `at`, the new breaches that
    /// stand for all of its new ones: each whose own two ends an import
    /// that the change adds joins, at its certainty, of an acyclic rule its
    /// two members, from a file of one to a file of the other; of a forbid,
    /// also each whose chain holds an import that the change adds and that
    /// no lead before it holds, the certain before the possible, then the
    /// shorter proof before the longer, then by fingerprint; or, where the
    /// rule has new breaches and none of those, its first. The certain ones
    /// come before the possible, and then each by its fingerprint.
    #[must_use]
    pub fn leads(&self, at: usize) -> &[Handle] {
        self.leads.get(at).map_or(&[], Vec::as_slice)
    }

    /// Returns the first `many` owed breaches of the rule at `at`, those
    /// that an accept takes on among them, in the order of their
    /// fingerprints.
    #[must_use]
    pub fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        match self.each.get(at) {
            Some(Ok(Of::Tangled(tangled))) => tangled.owed(at, many),
            Some(Ok(Of::Mutual(mutual))) => mutual.owed(at, many),
            Some(Ok(Of::Listed(listed))) => listed.owed(at, many),
            Some(Err(Unbound)) | None => Vec::new(),
        }
    }

    /// Returns how many breaches of the head each accept of the rule at
    /// `at` takes on, in the order of its accepts; none of a rule judged on
    /// no graph.
    #[must_use]
    pub fn taken(&self, at: usize) -> Vec<usize> {
        match self.each.get(at) {
            Some(Ok(Of::Listed(listed))) => listed.taken.clone(),
            Some(Ok(Of::Tangled(_) | Of::Mutual(_)) | Err(Unbound)) | None => Vec::new(),
        }
    }

    /// Returns the identities of the first `many` breaches of the base
    /// that the head pays of the rule at `at`, in the order of their
    /// fingerprints.
    #[must_use]
    pub fn paid(&self, at: usize, many: usize) -> Vec<Identity> {
        let rule = self.rules.get(at).map_or("", |rule| rule.id.as_str());
        match self.each.get(at) {
            Some(Ok(Of::Tangled(tangled))) => tangled.paid(rule, self.aligned, many),
            Some(Ok(Of::Mutual(mutual))) => mutual.paid(rule, many),
            Some(Ok(Of::Listed(listed))) => listed.paid(many),
            Some(Err(Unbound)) | None => Vec::new(),
        }
    }

    /// Returns each breach of `handles`, handles of this rule set, built:
    /// its proof as the judgment of its rule proves it, and, of a new one,
    /// its cause against every graph of the base.
    #[must_use]
    pub fn built(&self, handles: &[Handle]) -> Vec<Built> {
        let mut causes = self.causes();
        handles
            .iter()
            .filter_map(|handle| {
                let rule = self.rules.get(handle.rule)?;
                let breach = match self.each.get(handle.rule)?.as_ref().ok()? {
                    Of::Tangled(tangled) => tangled.built(rule, &self.head, *handle)?,
                    Of::Mutual(mutual) => mutual.built(rule, *handle)?,
                    Of::Listed(listed) => listed.built(*handle)?,
                };
                Some(caused(rule, breach, handle.state, &mut causes))
            })
            .collect()
    }
}

/// Returns `breach`, of `rule`, built, with what the head adds to it
/// against every one of `causes` where its `state` is new.
fn caused(rule: &Rule, breach: Breach<Head>, state: State, causes: &mut [Causes<'_>]) -> Built {
    let against: Vec<Vec<Hop<Head>>> = match state {
        State::New => causes
            .iter_mut()
            .map(|cause| cause.of(rule, &breach))
            .collect(),
        State::Owed | State::Accepted => Vec::new(),
    };
    let cause: Vec<Hop<Head>> = against
        .split_first()
        .map_or_else(Vec::new, |(first, others)| {
            first
                .iter()
                .filter(|hop| others.iter().all(|cause| cause.contains(hop)))
                .copied()
                .collect()
        });
    let import = breach.proof.routes().find_map(|route| match route {
        [hop] if cause.contains(hop) => Some(*hop),
        _ => None,
    });
    Built {
        breach,
        cause,
        import,
    }
}
