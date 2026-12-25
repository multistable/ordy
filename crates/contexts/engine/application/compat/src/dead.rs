// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forbidden modules of a check that forbid nothing, since import-linter sees no module of their name: each told in the warnings of its contract, whose verdict stays, with why it is dead and what to do about it (4.2 of `docs/spec/compat.md`).

use graph::{Graph, Role};

use crate::contract::{Contract, Form};
use crate::modules::Scope;
use crate::report::{Report, Verdict};
use crate::table::{Held, Lookup, Table};
use crate::translate::within;

/// Returns the warning of the forbidden module `name`, which an import
/// loads and import-linter does not see, as `held` says of one folder of its
/// root package; none where every folder on the way has its `__init__.py`.
/// What it says to do never has import-linter refuse a root package of
/// `table`.
fn unread<R: Role>(table: &Table<R>, name: &str, held: &Held) -> Option<String> {
    let (highest, below) = held.bare.split_first()?;
    let (bare, add) = match below {
        [] => (format!("`{highest}` has"), "one there"),
        [other] => (format!("`{highest}` and `{other}` have"), "one to each"),
        below => (
            format!("`{highest}` and {} folders below it have", below.len()),
            "one to each",
        ),
    };
    let mend = table.barred(&held.bare).map_or_else(
        || format!("Add {add}"),
        |(folder, package, root)| {
            format!(
                "Make `{package}` a root package, and add no `__init__.py` to `{folder}`, which would put the root package `{root}` inside a package"
            )
        },
    );
    Some(format!(
        "`{name}` forbids nothing: import-linter does not see it, since {bare} no `__init__.py`. {mend}: import-linter 2.16 and later refuse the whole file for this name, and judge none of its contracts."
    ))
}

/// Returns the warnings of the forbidden module `name`, read in `scope`,
/// which grimp does not name: one for each of its root package's folders in
/// `table` that holds a file of it that an import loads, as `lookup` says,
/// or one where none does.
fn told<R: Role>(table: &Table<R>, lookup: &Lookup, name: &str, scope: Scope) -> Vec<String> {
    let held = lookup.unseen(&table.tops, name, scope);
    if held.is_empty() {
        return vec![format!(
            "`{name}` forbids nothing here: an import of it loads no file that git lists, and ordy reads no other. If it is gone, take it out, or name what took its place."
        )];
    }
    held.iter()
        .filter_map(|held| unread(table, name, held))
        .collect()
}

/// Gives each contract of `report` that is judged, one for each of
/// `contracts`, a warning for each forbidden module of it that is written
/// with no wildcard, inside a root package, and that `table`, grimp's modules
/// of `graph`, does not hold.
pub(crate) fn warned<R: Role>(
    graph: &Graph<'_, R>,
    table: &Table<R>,
    contracts: &[Contract],
    report: &mut Report,
) {
    let rooted = |name: &str| table.tops.iter().any(|(root, _)| within(name, root));
    let mut lookup = None;
    for (contract, checked) in contracts.iter().zip(&mut report.contracts) {
        let (Form::Forbidden(form), Verdict::Kept | Verdict::Broken) =
            (&contract.form, &checked.verdict)
        else {
            continue;
        };
        for target in &form.targets {
            let name = &target.0;
            if !target.is_wild() && rooted(name) && !table.holds(name) {
                let lookup = lookup.get_or_insert_with(|| Lookup::of(graph, table));
                let told = told(table, lookup, name, form.scope);
                checked.warnings.extend(told);
            }
        }
    }
}
