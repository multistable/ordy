// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid's breach that some graph of the base owes, made new in the whole comparison as 7.17 of `docs/spec/rules.md` says: by a straight hop that no graph of the base holds, or by its rule by imports.

use std::cell::OnceCell;

use graph::{Alignment, Graph, Head, Hop, Node, Witness};
use ordy_rules::{Breach, Proof, Rule};

use super::{Against, Caused, Whole, whole};

/// Returns `breach`, which some graph of the base owes by its identity,
/// made new, as `against`, what each graph of the base says of it, says:
/// by the first straight hop that no graph of the base holds, proved by it
/// alone and caused by it, or else by the rule by imports of `rule`, with
/// the proof and the cause that the whole comparison of that rule, from
/// each of `aligned` to `head`, kept in `by_imports` once made, gives its
/// breach of the same identity and certainty; with whether a straight hop
/// makes it new and whether the rule by imports does; none where it stays
/// owed (7.17).
pub(super) fn made(
    breach: &Breach<Head>,
    against: &[Against],
    (rule, head, aligned): (&Rule, &Graph<'_, Head>, &[Alignment<'_, '_>]),
    by_imports: &OnceCell<Option<Whole>>,
) -> Option<(Caused, bool, bool)> {
    let unheld = |hop: &&Hop<Head>| against.iter().all(|(.., straight)| straight.contains(hop));
    let first = against.first();
    if let Some(hop) = first.and_then(|(.., straight)| straight.iter().find(unheld)) {
        return Some(((alone(breach, *hop), vec![*hop]), true, false));
    }
    let by_imports = by_imports.get_or_init(|| {
        let by_imports = rule.by_imports()?;
        whole(head, aligned, &by_imports).ok()
    });
    let (caused, by_hop) = by_imports.as_ref()?.made(breach)?;
    Some((caused.clone(), by_hop, true))
}

impl Whole {
    /// Returns the new breach of the same identity and certainty as
    /// `breach`, with its cause, and whether a straight hop makes it new;
    /// none where it has none.
    fn made(&self, breach: &Breach<Head>) -> Option<(&Caused, bool)> {
        let caused = self.new.iter().find(|(made, _)| {
            made.identity == breach.identity && made.certainty == breach.certainty
        })?;
        Some((caused, self.straight.contains(&breach.identity)))
    }
}

/// Returns `breach` proved by `hop` alone: a chain of that one hop, or the
/// hop of a forbid with `direct = true`.
fn alone(breach: &Breach<Head>, hop: Hop<Head>) -> Breach<Head> {
    let proof = match &breach.proof {
        Proof::Hop(_) => Proof::Hop(hop),
        Proof::Chain(_) | Proof::Cycle { .. } => Proof::Chain(Witness {
            start: Node::File(hop.from()),
            hops: vec![hop],
        }),
    };
    Breach {
        proof,
        ..breach.clone()
    }
}
