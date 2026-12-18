// SPDX-License-Identifier: MIT OR Apache-2.0
//! A finding: one breach as one diagnostic, with what a record of it needs that the domain knows: its code, its verdict, its fingerprint, where the author acts, and its chain (section 4 of `docs/spec/record.md`).

use std::num::NonZeroU32;

use graph::{Certainty, FileId, Graph, Hop, Node, Role, Witness};

use crate::breach::Member;

use crate::breach::{Breach, Proof};
use crate::verdict::{Judgment, Verdict};

/// Where the author acts on a breach: a file, and the line that states the
/// first edge of its chain, where the chain has one that keeps a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span<R: Role> {
    /// The file.
    pub file: FileId<R>,
    /// The line, from 1.
    pub line: Option<NonZeroU32>,
}

/// One breach as one diagnostic: what a record's finding needs that the
/// domain knows. Its message is spelled where it is written, and its rule's
/// mode, `why` and `fix` are its [`Declaration`](crate::Declaration)'s; its
/// state needs a base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding<'j, R: Role> {
    /// The id of the rule that the breach breaks.
    pub code: &'j str,
    /// `Broken` for a certain breach, `PossiblyBroken` for a possible one.
    pub verdict: Verdict,
    /// With `code`, the breach's identity: a forbid's member and the file
    /// or the external package that it reaches, by its name, or an acyclic
    /// rule's two members, the first first.
    pub fingerprint: [&'j str; 2],
    /// Where the author acts: the first edge of the chain, the file that it
    /// goes from and its line; a breach of no hop at its member's file.
    pub span: Span<R>,
    /// The chain's hops in the route's order: a forbid's chain, a forbid's
    /// one edge with `direct = true`, or each chain of an acyclic rule's
    /// route there and then of its route back.
    pub chain: Vec<Hop<R>>,
    /// The names of the members that an acyclic rule's routes pass, those
    /// of the route there first, each once; none of a route that passes
    /// none, and none of a forbid's breach.
    pub passed: Vec<&'j str>,
}

/// Returns the findings of `judgment` on `graph`, one for each breach, in
/// the order of their identities: each breach of a rule's judgment, whose
/// proof starts at a member's file.
#[must_use]
pub fn findings<'j, R: Role>(
    graph: &Graph<'_, R>,
    judgment: &'j Judgment<R>,
) -> Vec<Finding<'j, R>> {
    judgment
        .breaches
        .iter()
        .filter_map(|breach| finding(graph, breach))
        .collect()
}

/// Returns the finding of `breach` on `graph`; none where its proof starts
/// at no file: a rule's starts at a member's.
#[must_use]
pub fn finding<'j, R: Role>(graph: &Graph<'_, R>, breach: &'j Breach<R>) -> Option<Finding<'j, R>> {
    let (start, chain) = match &breach.proof {
        Proof::Chain(witness) => (start(witness), witness.hops.clone()),
        Proof::Hop(hop) => (Some(hop.from()), vec![*hop]),
        Proof::Cycle { there, .. } => (start(&there.chain), breach.proof.hops().copied().collect()),
    };
    let mut passed: Vec<&str> = Vec::new();
    if let Proof::Cycle { there, back } = &breach.proof {
        let members = there.passed.iter().chain(&back.passed);
        for name in members.map(|(member, _)| Member::name(member)) {
            if !passed.contains(&name) {
                passed.push(name);
            }
        }
    }
    let span = chain.first().map_or(
        Span {
            file: start?,
            line: None,
        },
        |hop| Span {
            file: hop.from(),
            line: match hop {
                Hop::File(edge) => graph.line(*edge),
                Hop::External(edge) => graph.external_line(*edge),
                Hop::Missing(missing) => graph.written_line(*missing),
            },
        },
    );
    let verdict = match breach.certainty {
        Certainty::Certain => Verdict::Broken,
        Certainty::Possible => Verdict::PossiblyBroken,
    };
    Some(Finding {
        code: breach.identity.rule(),
        verdict,
        fingerprint: breach.identity.fingerprint(),
        span,
        chain,
        passed,
    })
}

/// Returns the file that `witness` starts at, where it starts at one: a
/// rule's chain starts at a member's file.
const fn start<R: Role>(witness: &Witness<R>) -> Option<FileId<R>> {
    match witness.start {
        Node::File(file) => Some(file),
        Node::External(_) => None,
    }
}
