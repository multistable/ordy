// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether the member units of a rule nest, one holding another: such a rule is judged on no graph (13.10 of `docs/spec/rules.md`). Whether a unit above a member is a member is asked of the members by halves, and every member read, collected or compared, is counted where a test asks.

use graph::{Certainty, Graph, Head, Set, Signs, UnitId};
use rules::{Grain, Rule};

#[cfg(test)]
thread_local! {
    /// How many members this thread's rules read, each time that they
    /// collected one or compared one, asking whether a unit above one of
    /// their members is a member too.
    static MEMBERS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many members this thread's rules read, collecting them or
/// comparing them, asking whether a unit above one of their members is a
/// member too, and starts the count again.
#[cfg(test)]
pub(crate) fn members_read() -> usize {
    MEMBERS_READ.with(std::cell::Cell::take)
}

/// Counts one member read, collected or compared.
fn member_read() {
    #[cfg(test)]
    MEMBERS_READ.with(|read| read.set(read.get() + 1));
}

/// Returns the units of `set` on `head`, in the order of their ids, each
/// counted as read.
fn members(set: &Set<Head>, head: &Graph<'_, Head>) -> Vec<UnitId<Head>> {
    set.units(head).inspect(|_| member_read()).collect()
}

/// Returns the two units of the subject of `rule` on `head` of which the
/// first holds the second, where the rule's members are units and two of
/// them nest: such a rule is judged on no graph (13.10 of
/// `docs/spec/rules.md`). The members come in the order of their names,
/// which is the order of their ids, so that whether a unit above one is a
/// member is found by halves.
pub(super) fn nesting(head: &Graph<'_, Head>, rule: &Rule) -> Option<(String, String)> {
    let subject = rule.form.subject();
    if subject.grain != Grain::Units || !subject.set.names_units() {
        return None;
    }
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &rule.followed,
    };
    // The set is read once, here, and kept by no name.
    let units = members(&subject.set.set(head, signs, None).ok()?, head);
    let member = |outer: UnitId<Head>| {
        let compared = units.binary_search_by(|unit| {
            member_read();
            unit.cmp(&outer)
        });
        compared.is_ok()
    };
    units.iter().find_map(|unit| {
        let mut above = head.unit_parent(*unit);
        while let Some(outer) = above {
            if member(outer) {
                let name = |unit| head.unit_name(unit).unwrap_or_default().to_owned();
                return Some((name(outer), name(*unit)));
            }
            above = head.unit_parent(outer);
        }
        None
    })
}
