// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that one selector names on a frozen graph, each member with how surely: what `query` answers, and a graph opened again to `select` (section 3 of `docs/spec/questions.md`, section 7 of `docs/spec/python.md`).

use graph::{Graph, Head, Node};

use super::answer::{Found, Members};
use super::ask::{On, Place, given, named, one_file};
use super::asked::{Part, Unasked};
use super::reached::{Lenient, counted};
use super::read::{Read, spelled};

/// Returns whether the set asked of `read` is one that a list of files and
/// external packages answers, judged on the selector as it is written.
///
/// # Errors
///
/// [`Unasked::HoldsUnits`], where the selector holds a unit at any depth,
/// which no graph that a question builds holds, since it reads no
/// configuration (1.4 of `docs/spec/profile.md`);
/// [`Unasked::HoldsMissing`], where it holds missing names, which no
/// question lists (section 5 of `docs/spec/selector.md`).
pub(crate) fn listable(read: &Read) -> Result<(), Unasked> {
    let selector = || read.asked.to_string();
    if read.asked.holds_units() {
        return Err(Unasked::HoldsUnits {
            selector: selector(),
        });
    }
    if read.asked.holds_missing() {
        return Err(Unasked::HoldsMissing {
            selector: selector(),
        });
    }
    Ok(())
}

/// Returns every file and package that the set asked of `read` names on
/// `graph` at its strict reading, the first `most` of each sort listed, as
/// a selector asked outside a rule is read (3.9 of
/// `docs/spec/selector.md`), each certain where the set's lenient reading
/// names it too, and possible otherwise, as a breach is (5.1 and 5.3 of
/// `docs/spec/rules.md`).
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where a name of the set names nothing of the
/// graph.
pub(crate) fn selected(
    graph: &Graph<'_, Head>,
    read: &Read,
    most: usize,
) -> Result<Members, Unasked> {
    let on = On::of(graph, read);
    let strict = on.named(&read.asked, Part::Asked, Place::Kept)?;
    let lenient = Lenient::of(&on, &read.asked);
    let files: Vec<_> = strict
        .files(graph)
        .map(|file| (file, lenient.file(graph, file)))
        .collect();
    let packages: Vec<_> = strict
        .externals()
        .map(|package| (package, lenient.package(package)))
        .collect();
    Ok(Members {
        selector: read.asked.to_string(),
        when: spelled(read.point).to_owned(),
        files: counted(
            &files,
            most,
            |_| true,
            |file| named(graph, Node::File(file)),
        ),
        packages: counted(
            &packages,
            most,
            |_| true,
            |package| graph.external_name(package).unwrap_or_default().to_owned(),
        ),
        unresolved: None,
        found: Found {
            asked: one_file(graph, &strict),
            to: None,
            given: given(read),
        },
    })
}
