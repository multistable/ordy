// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each breach of the head new or owed, and the base's breaches that the head pays, each new breach with its cause, a breach compared by its identity named in the other graph's paths, and a forbid's owed breach made new by a straight hop that the base does not hold or by what its rule by imports calls new (7.1 to 7.12 and 7.17 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Alignment, Base, Certainty, Head, Hop, Packages, Role, Unbound};

use super::cause::Causes;
use crate::breach::{Breach, Forbidden, Identity, Member};
use crate::judge::Straight;
use crate::judge::judge_all;
use crate::rule::Rule;
use crate::verdict::Judgment;

/// The state of a breach of the head (7.2, 7.17, 16.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The base has no breach of its identity on its reading, or, of a
    /// forbid, the head has a straight hop of it that the base does not
    /// hold, or its rule by imports calls its breach of that identity new.
    New,
    /// The base has a breach of its identity on its reading.
    Owed,
    /// An accept takes it on: owed, whatever the base holds, and never new.
    Accepted,
}

/// A breach of the head, with its state, and its cause where it is new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stated<'j> {
    /// The breach, as the head's judgment holds it.
    pub breach: &'j Breach<Head>,
    /// Its state (7.2 to 7.4, 7.17).
    pub state: State,
    /// Its state by its identity alone (7.2 to 7.4): owed where the base
    /// has a breach of its identity on its reading, whatever straight hops
    /// the head adds.
    pub by_identity: State,
    /// The hops of its proof whose edges the base does not hold, in the
    /// proof's order (7.8); none for an owed breach; of a breach that a
    /// straight hop makes new, that hop, and of one that its rule by imports
    /// makes new, the cause that that comparison gives (7.17). Where no
    /// package of either
    /// graph is paired with two of the other's, a new breach with no cause
    /// is one whose member, or what it reaches, is new to the rule's sets
    /// (7.9), though such a breach may have a cause too.
    pub cause: Vec<Hop<Head>>,
    /// Of a forbid's breach, its straight hops on the head that the base
    /// does not hold, in the order of their files' paths (7.17); none of
    /// another breach.
    pub straight: Vec<Hop<Head>>,
}

/// One rule's breaches of a head compared with those of its base (section
/// 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compared<'j> {
    /// Each breach of the head, in the order of the head's judgment.
    pub head: Vec<Stated<'j>>,
    /// Each breach of the base that the head pays, in the order of the
    /// base's judgment (7.6).
    pub paid: Vec<&'j Breach<Base>>,
}

/// Returns, for each rule of `rules`, the head's judgment of `head` compared
/// with the base's of `base`, the two judgments each given in the order of
/// the rules, of the graphs that `aligned` aligns: each breach of the head
/// new or owed against the base's breaches on its reading, a file through
/// the alignment's pairing of the two graphs' files, by their paths and
/// across its moves, and an external package through the pairing of their
/// packages, each new one with its cause, and a forbid's breach that the
/// base owes so new where the head has a straight hop of it that the base
/// does not hold, that hop its cause, or else where the same comparison of
/// the rule by imports calls its breach of that identity and certainty new,
/// with the cause that it gives (7.17); and each breach of the base that
/// the head pays. A rule unbound on either graph is unbound here.
///
/// # Examples
///
/// ```
/// use graph::{Alignment, Base, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Selector};
/// use ordy_rules::{Forbids, Form, Grain, Rule, State, Subject, Universe, compare, judge_all};
///
/// let frozen = |edges: &[(&str, &str)]| {
///     let mut builder = Builder::default();
///     for path in ["web/page.py", "web/hub.py", "store/db.py"] {
///         builder.file(path, Kind::Source);
///     }
///     for (from, to) in edges {
///         builder.edge(from, to, Certainty::Certain, Loads::AtImport, "import statement", None);
///     }
///     builder.freeze()
/// };
/// let old = frozen(&[("web/page.py", "web/hub.py")])?;
/// let new = frozen(&[("web/page.py", "web/hub.py"), ("web/hub.py", "store/db.py")])?;
/// let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
/// let rules = [Rule {
///     id: "web-loads-no-store".to_owned(),
///     form: Form::Forbid {
///         subject: Subject { set: Selector::read("//web/page.py", "")?, grain: Grain::Files },
///         to: Selector::read("//store/db.py", "")?,
///         forbids: Forbids::Reaching,
///         avoiding: None,
///         granted: Vec::new(),
///     },
///     followed: Followed::up_to(Point::Mentioned),
///     universe: Universe::Sources,
/// }];
///
/// let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
/// let compared = compare(&Alignment::of(base, head), &rules, &on_base, &on_head);
///
/// let one = compared[0].as_ref().map_err(|_| "the rule is bound")?;
/// assert_eq!(one.head[0].state, State::New);
/// assert_eq!(one.head[0].cause.len(), 1);
/// assert_eq!(head.path(one.head[0].cause[0].from()), Some("web/hub.py"));
/// assert!(one.paid.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn compare<'j>(
    aligned: &Alignment<'_, '_>,
    rules: &[Rule],
    base: &'j [Result<Judgment<Base>, Unbound>],
    head: &'j [Result<Judgment<Head>, Unbound>],
) -> Vec<Result<Compared<'j>, Unbound>> {
    let packages = aligned.packages();
    let mut causes = Causes::new(aligned, &packages);
    let mut straight = Straight::new(&aligned.head());
    let across = Across {
        aligned,
        packages: &packages,
    };
    rules
        .iter()
        .zip(base.iter().zip(head))
        .map(|(rule, judged)| match judged {
            (Ok(base), Ok(head)) => {
                let reading = (&mut causes, &mut straight);
                Ok(compared(rule, (base, head), across, reading))
            }
            (Err(Unbound), _) | (_, Err(Unbound)) => Err(Unbound),
        })
        .collect()
}

/// Each breach of one judgment by its identity, with its certainty.
pub(crate) type Certainties<'j> = BTreeMap<&'j Identity, Certainty>;

/// Returns each breach of `judgment` by its identity, with its certainty.
fn certainties<R: Role>(judgment: &Judgment<R>) -> Certainties<'_> {
    judgment
        .breaches
        .iter()
        .map(|breach| (&breach.identity, breach.certainty))
        .collect()
}

/// Returns whether `certainties`, of the other graph, hold a breach of one
/// of `identities` on the reading of a breach of `certainty`: a certain
/// breach of it for a certain one, any breach of it for a possible one.
fn held(certainties: &Certainties<'_>, identities: &[Identity], certainty: Certainty) -> bool {
    identities.iter().any(|identity| {
        certainties
            .get(identity)
            .is_some_and(|other| certainty == Certainty::Possible || *other == Certainty::Certain)
    })
}

/// Returns `identity`, of one graph, with each file that names it, its
/// member at the grain of files, the file that it reaches and each member
/// of an acyclic pair, read through `paired` into the other graph's file
/// paired with it, an acyclic pair's members in the order of their new
/// names; none where a file has none paired with it (7.12). A unit, an
/// external package and a missing name are named as they are.
fn named(identity: &Identity, paired: impl Fn(&str) -> Option<String>) -> Option<Identity> {
    let member = |member: &Member| match member {
        Member::File(path) => paired(path).map(Member::File),
        Member::Unit(name) => Some(Member::Unit(name.clone())),
    };
    match identity {
        Identity::Forbid {
            rule,
            member: one,
            reached,
        } => Some(Identity::Forbid {
            rule: rule.clone(),
            member: member(one)?,
            reached: match reached {
                Forbidden::File(path) => Forbidden::File(paired(path)?),
                Forbidden::Package(name) => Forbidden::Package(name.clone()),
                Forbidden::Missing(name) => Forbidden::Missing(name.clone()),
            },
        }),
        Identity::Acyclic {
            rule,
            first,
            second,
        } => {
            let (one, other) = (member(first)?, member(second)?);
            let (first, second) = if one <= other {
                (one, other)
            } else {
                (other, one)
            };
            Some(Identity::Acyclic {
                rule: rule.clone(),
                first,
                second,
            })
        }
    }
}

/// Returns `identity` with each name that `names` gives in place of the
/// external package that it reaches; `identity` alone where it reaches
/// none.
fn through(identity: &Identity, names: impl Fn(&str) -> Vec<String>) -> Vec<Identity> {
    let Identity::Forbid {
        rule,
        member,
        reached: Forbidden::Package(name),
    } = identity
    else {
        return vec![identity.clone()];
    };
    names(name)
        .into_iter()
        .map(|name| Identity::Forbid {
            rule: rule.clone(),
            member: member.clone(),
            reached: Forbidden::Package(name),
        })
        .collect()
}

/// How the breaches of one graph are found in the other: the files paired
/// by an alignment, and the external packages.
#[derive(Clone, Copy)]
pub(crate) struct Across<'a> {
    /// The two graphs aligned.
    pub(crate) aligned: &'a Alignment<'a, 'a>,
    /// Their external packages paired.
    pub(crate) packages: &'a Packages,
}

impl Across<'_> {
    /// Returns whether the base, whose breaches are `on_base`, owes the
    /// breach of the head of `identity` and `certainty` (7.2 to 7.4, 7.12).
    pub(crate) fn owes(
        self,
        on_base: &Certainties<'_>,
        (identity, certainty): (&Identity, Certainty),
    ) -> bool {
        let (old, new) = (self.aligned.base(), self.aligned.head());
        let bases = |name: &str| -> Vec<String> {
            new.external(name).map_or_else(Vec::new, |package| {
                self.packages
                    .bases(package)
                    .filter_map(|paired| old.external_name(paired).map(str::to_owned))
                    .collect()
            })
        };
        let to_base = |path: &str| {
            let file = self.aligned.base_file(new.file(path)?)?;
            old.path(file).map(str::to_owned)
        };
        let as_base = if self.aligned.holds_moves() {
            named(identity, to_base)
        } else {
            Some(identity.clone())
        };
        as_base.is_some_and(|identity| held(on_base, &through(&identity, bases), certainty))
    }

    /// Returns whether the head, whose breaches are `on_head`, pays the
    /// breach of the base of `identity` and `certainty` (7.6, 7.12).
    pub(crate) fn pays(
        self,
        on_head: &Certainties<'_>,
        (identity, certainty): (&Identity, Certainty),
    ) -> bool {
        let (old, new) = (self.aligned.base(), self.aligned.head());
        let heads = |name: &str| -> Vec<String> {
            old.external(name).map_or_else(Vec::new, |package| {
                self.packages
                    .heads(package)
                    .filter_map(|paired| new.external_name(paired).map(str::to_owned))
                    .collect()
            })
        };
        let to_head = |path: &str| {
            let file = self.aligned.head_file(old.file(path)?)?;
            new.path(file).map(str::to_owned)
        };
        let as_head = if self.aligned.holds_moves() {
            named(identity, to_head)
        } else {
            Some(identity.clone())
        };
        !as_head.is_some_and(|identity| held(on_head, &through(&identity, heads), certainty))
    }
}

/// What the comparison of a rule by imports calls new: each such breach by
/// its identity and its certainty, with its cause (7.17).
type Imported = BTreeMap<(Identity, Certainty), Vec<Hop<Head>>>;

/// Returns what the comparison of `rule` by imports calls new, the graphs
/// that `across` pairs, the base read by `causes`; nothing of a rule that
/// has no rule by imports (7.17).
fn imported(rule: &Rule, across: Across<'_>, causes: &mut Causes<'_>) -> Imported {
    let Some(by_imports) = rule.by_imports() else {
        return Imported::new();
    };
    let rules = std::slice::from_ref(&by_imports);
    let (on_base, on_head) = (
        judge_all(&across.aligned.base(), rules),
        judge_all(&across.aligned.head(), rules),
    );
    let (Some(Ok(base)), Some(Ok(head))) = (on_base.first(), on_head.first()) else {
        return Imported::new();
    };
    let mut straight = Straight::new(&across.aligned.head());
    let reading = (causes, &mut straight);
    compared(&by_imports, (base, head), across, reading)
        .head
        .into_iter()
        .filter(|stated| stated.state == State::New)
        .map(|stated| {
            let breach = stated.breach;
            ((breach.identity.clone(), breach.certainty), stated.cause)
        })
        .collect()
}

/// Returns the judgments of `rule` on the base and the head compared, the
/// graphs that `across` pairs, the base read by `causes` and the head's
/// straight hops by `straight`.
fn compared<'j>(
    rule: &Rule,
    (base, head): (&'j Judgment<Base>, &'j Judgment<Head>),
    across: Across<'_>,
    (causes, straight): (&mut Causes<'_>, &mut Straight<'_>),
) -> Compared<'j> {
    let (on_base, on_head) = (certainties(base), certainties(head));
    let read: Vec<(bool, Vec<Hop<Head>>)> = head
        .breaches
        .iter()
        .map(|breach| {
            let owed = across.owes(&on_base, (&breach.identity, breach.certainty));
            let read = causes.read(rule, breach.certainty);
            let hops = straight.of(rule, (&breach.identity, breach.certainty));
            let added = hops
                .into_iter()
                .filter(|hop| causes.adds(&read, hop))
                .collect();
            (owed, added)
        })
        .collect();
    let asked = read.iter().any(|(owed, added)| *owed && added.is_empty());
    let imported = if asked {
        imported(rule, across, causes)
    } else {
        Imported::new()
    };
    let head_stated = head
        .breaches
        .iter()
        .zip(read)
        .map(|(breach, (owed, added))| {
            let key = (breach.identity.clone(), breach.certainty);
            let (by_identity, state, cause) = match (owed, added.first(), imported.get(&key)) {
                (true, None, None) => (State::Owed, State::Owed, Vec::new()),
                (true, Some(first), _) => (State::Owed, State::New, vec![*first]),
                (true, None, Some(cause)) => (State::Owed, State::New, cause.clone()),
                (false, _, _) => (State::New, State::New, causes.of(rule, breach)),
            };
            Stated {
                breach,
                state,
                by_identity,
                cause,
                straight: added,
            }
        })
        .collect();
    let paid = base
        .breaches
        .iter()
        .filter(|breach| across.pays(&on_head, (&breach.identity, breach.certainty)))
        .collect();
    Compared {
        head: head_stated,
        paid,
    }
}
