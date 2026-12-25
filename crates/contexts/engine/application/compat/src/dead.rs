// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forbidden modules of a check that forbid nothing, since import-linter sees no module of their name: each told in the warnings of its contract, whose verdict stays, with why it is dead and what to do about it (4.2 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::{Graph, Role};

use crate::contract::{Contract, Form};
use crate::report::{Report, Verdict};
use crate::table::{Table, Unseen, unseen};
use crate::translate::within;

/// What comes of a name that import-linter does not see, in the versions
/// that refuse one: the end of each warning.
const REFUSED: &str = "import-linter 2.16 and later refuse this contract.";

/// Returns the warning of the forbidden module `name`, of which the tree
/// holds `held` in one folder of its root package.
fn unread(name: &str, held: &Unseen) -> String {
    let files = match held.files {
        1 => "its file".to_owned(),
        many => format!("its {many} files"),
    };
    let (bare, add) = match held.bare.as_slice() {
        [] => {
            return format!(
                "`{name}` forbids nothing: import-linter reads no file in `{}`. Take it out: {REFUSED}",
                held.path
            );
        }
        [one] => (format!("`{one}` has"), "one there"),
        [one, other] => (format!("`{one}` and `{other}` have"), "one to each"),
        [highest, below @ ..] => (
            format!("`{highest}` and {} folders below it have", below.len()),
            "one to each",
        ),
    };
    format!(
        "`{name}` forbids nothing: import-linter does not see {files}, since {bare} no `__init__.py`. Add {add}: {REFUSED}"
    )
}

/// Returns the warnings of the forbidden module `name`, which `table` does
/// not hold: one for each folder of its root package that holds something of
/// it among `files`, the paths of the tree, or one where none does.
fn told<R: Role>(table: &Table<R>, files: &BTreeSet<String>, name: &str) -> Vec<String> {
    let tops = table.tops.iter();
    let tops = tops.map(|(root, folder)| (root.as_str(), folder.as_str()));
    let held = unseen(files, tops, name);
    if held.is_empty() {
        return vec![format!(
            "`{name}` forbids nothing: no `.py` file that git lists goes by that name. Take it out, or name what took its place: {REFUSED}"
        )];
    }
    held.iter().map(|held| unread(name, held)).collect()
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
    let mut files: Option<BTreeSet<String>> = None;
    for (contract, checked) in contracts.iter().zip(&mut report.contracts) {
        let (Form::Forbidden(form), Verdict::Kept | Verdict::Broken) =
            (&contract.form, &checked.verdict)
        else {
            continue;
        };
        for target in &form.targets {
            let name = &target.0;
            if target.is_wild() || !rooted(name) || table.holds(name) {
                continue;
            }
            let files = files.get_or_insert_with(|| {
                let paths = graph.files().filter_map(|file| graph.path(file));
                paths.map(str::to_owned).collect()
            });
            checked.warnings.extend(told(table, files, name));
        }
    }
}
