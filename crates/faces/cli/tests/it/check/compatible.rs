// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks in the compatible reading that the stand-in answers: contracts kept, broken, not judged and warned of.

use run::Checked;
use run::compat::{Checked as Contract, Nominated, Pair, Report, Unseen, Verdict};

/// Returns a contract `id` of the type `kind`, with the verdict `verdict` and nothing else.
pub(super) fn contract(id: &str, kind: &str, verdict: Verdict) -> Contract {
    Contract {
        id: id.to_owned(),
        name: format!("The {id} contract"),
        kind: kind.to_owned(),
        verdict,
        pairs: Vec::new(),
        cycles: Vec::new(),
        undeclared: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    }
}

/// Returns the check of `.importlinter` whose report holds `contracts`, with `twice` given twice.
pub(super) fn checked(contracts: Vec<Contract>, twice: &[&str]) -> Checked {
    Checked {
        file: ".importlinter".to_owned(),
        report: Report {
            files: 7,
            dependencies: 9,
            contracts,
            twice: twice.iter().map(|id| (*id).to_owned()).collect(),
            unseen: Unseen::default(),
        },
    }
}

/// Returns `checked`, whose `files` files import-linter does not see for want of an `__init__.py` in each of `folders`.
fn with_unseen(mut checked: Checked, files: usize, folders: &[&str]) -> Checked {
    checked.report.unseen = Unseen {
        files,
        folders: folders.iter().map(|folder| (*folder).to_owned()).collect(),
    };
    checked
}

/// Returns a check whose contracts are broken: a `layers` contract by one pair with one chain and two children that no layer declares, having left out an import, and an `acyclic_siblings` contract by one nominated import; and a custom one, not judged; with one file that import-linter does not see.
pub(super) fn broken() -> Checked {
    let mut layers = contract("layered", "layers", Verdict::Broken);
    layers.ignored = 1;
    layers.undeclared = vec!["shop.jobs".to_owned(), "shop.misc".to_owned()];
    layers.pairs.push(Pair {
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        chains: vec![vec![
            "shop.db.rows".to_owned(),
            "shop.core".to_owned(),
            "shop.web.views".to_owned(),
        ]],
    });
    let mut siblings = contract("siblings", "acyclic_siblings", Verdict::Broken);
    siblings.cycles.push(Nominated {
        package: "shop".to_owned(),
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        imports: vec![("shop.db.rows".to_owned(), "shop.web.views".to_owned())],
    });
    let custom =
        Verdict::NotJudged("its type, `shop.Custom`, is no type of import-linter's own".to_owned());
    let contracts = vec![layers, siblings, contract("mine", "shop.Custom", custom)];
    with_unseen(checked(contracts, &[]), 1, &["shop/jobs"])
}

/// Returns a check whose contracts give warnings: a `forbidden` one that is kept, of two modules that it does not see, one that gives none, and a `layers` contract, broken by a pair, of an ignored import that matches nothing; with files that import-linter does not see in more folders than a rendering lists.
pub(super) fn warned() -> Checked {
    let mut dead = contract("dead", "forbidden", Verdict::Kept);
    dead.warnings = vec![
        "`shop.kit` forbids nothing: import-linter does not see it, since `shop/kit` has no `__init__.py`.".to_owned(),
        "`shop.gone` forbids nothing here: an import of it loads no file that git lists.".to_owned(),
    ];
    let mut layers = contract("layered", "layers", Verdict::Broken);
    layers.warnings = vec!["No matches for ignored import shop.a -> shop.b.".to_owned()];
    layers.pairs.push(Pair {
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        chains: vec![vec!["shop.db".to_owned(), "shop.web".to_owned()]],
    });
    let quiet = contract("quiet", "forbidden", Verdict::Kept);
    let folders = [
        "shop/api",
        "shop/api/v1",
        "shop/api/v2",
        "shop/bills",
        "shop/kit",
        "shop/mail",
        "shop/pay",
        "shop/pay/cards",
        "shop/search",
        "shop/stock",
        "shop/tax",
        "shop/users",
    ];
    with_unseen(checked(vec![dead, quiet, layers], &[]), 31, &folders)
}
