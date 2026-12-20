// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that one selector names on a frozen graph, each member with how surely: what a graph opened again answers to `select` (section 7 of `docs/spec/python.md`).

use std::collections::BTreeSet;

use graph::{Certainty, Graph, Head, Node};

use super::answer::{Counted, Found, Members};
use super::ask::{On, Place, counted, given, named, one_file};
use super::asked::{Part, Unasked};
use super::read::{Read, spelled};

/// Returns every file and package that the set asked of `read` names on
/// `graph` at its strict reading, each listed, as a selector asked outside a rule is
/// read (3.9 of `docs/spec/selector.md`), each certain where the set's
/// lenient reading names it too, and possible otherwise, as a breach is
/// (5.1 and 5.3 of `docs/spec/rules.md`).
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where a name of the set names nothing of the
/// graph.
pub(crate) fn selected(graph: &Graph<'_, Head>, read: &Read) -> Result<Members, Unasked> {
    let on = On::of(graph, read);
    let strict = on.named(&read.asked, Part::Asked, Place::Kept)?;
    let lenient = on.set(&read.asked, Place::Turned);
    let lenient_packages: BTreeSet<_> = lenient.externals().collect();
    let certainty = |sure| {
        if sure {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    };
    let files: Vec<_> = strict
        .files(graph)
        .map(|file| (file, certainty(lenient.holds_file(graph, file))))
        .collect();
    let packages: Vec<_> = strict
        .externals()
        .map(|package| (package, certainty(lenient_packages.contains(&package))))
        .collect();
    Ok(Members {
        selector: read.asked.to_string(),
        when: spelled(read.point).to_owned(),
        files: counted(
            &files,
            Counted::EVERY,
            |_| true,
            |file| named(graph, Node::File(file)),
        ),
        packages: counted(
            &packages,
            Counted::EVERY,
            |_| true,
            |package| graph.external_name(package).unwrap_or_default().to_owned(),
        ),
        found: Found {
            asked: one_file(graph, &strict),
            to: None,
            given: given(read),
        },
    })
}
