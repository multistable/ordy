// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check opens and links that tells a guard for type checking by its name, and that a migration tells it by what binds the name (2.10 and 2.11 of `docs/spec/compat.md`).

use std::sync::atomic::Ordering;

use compat::Verdict;
use facts::{Enclosure, Facts, Guard, Within};
use ports::{MemoryCaches, MemoryParser, MemoryProjects};

use super::super::importing;
use super::super::kept_graph::{Stamped, here, projects, tree};
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside, seen_heads};

/// A module that imports `shop.price` under a guard by its name alone.
const GUARDED: &str = "if compat.TYPE_CHECKING:\n    import shop.price\n";

/// The same with a comment, which no fact says.
const NOTED: &str = "if compat.TYPE_CHECKING:  # types\n    import shop.price\n";

/// The same under a test that is none.
const TESTED: &str = "if compat.DEBUG:\n    import shop.price\n";

/// Returns the facts of a file that imports `shop.price` in a branch of an `if`, its named guards `named_guards`.
fn under(named_guards: Vec<u32>) -> Facts {
    let mut facts = importing(&["shop.price"]);
    let (within, inside) = (Within::Guard(Guard::If), None);
    facts.enclosures = vec![Enclosure { within, inside }];
    facts.imports[0].within = Some(0);
    facts.named_guards = named_guards;
    facts
}

/// Returns the engine over a tree whose contract forbids `shop.cart` to import `shop.price` and says `excludes` of leaving out what only a type checker reads, and whose `src/shop/cart.py` and `price.py` hold these texts, with `caches`.
fn engine(
    excludes: &str,
    [cart, price]: [&str; 2],
    caches: &MemoryCaches,
) -> Building<Stamped, MemoryParser, MemoryProjects, MemoryCaches> {
    let contracts = format!(
        "[importlinter]\nroot_package = shop\nexclude_type_checking_imports = {excludes}\n\n[importlinter:contract:apart]\nname = apart\ntype = forbidden\nsource_modules = shop.cart\nforbidden_modules = shop.price\n"
    );
    let files = [
        (".importlinter", contracts.as_str()),
        ("src/shop/__init__.py", ""),
        ("src/shop/cart.py", cart),
        ("src/shop/price.py", price),
    ];
    let parser = MemoryParser::new(importing(&[]))
        .with(GUARDED.as_bytes(), under(vec![0]))
        .with(NOTED.as_bytes(), under(vec![0]))
        .with(TESTED.as_bytes(), under(Vec::new()))
        .with(b"import os", importing(&["os"]));
    Building::new(Outside {
        trees: tree(&files, &[], &[], Some(here())),
        parser,
        projects: projects(),
        caches: caches.clone(),
        threads: Threads::ONE,
    })
}

/// A check that tells a guard by its name opens the files that one that does not opens, links where it does, and judges anew a file whose guard is renamed; and a migration tells a guard by what binds its name, whatever the contracts leave out.
///
/// Scenario: a tree whose `shop/cart.py` imports `shop.price` under `if compat.TYPE_CHECKING:` is checked six times with one cache, which held nothing: first; as it is; with an import added to `shop/price.py`; with a comment added beside the guard; with the guard renamed `compat.DEBUG`; and with its first name. The same is done with a contract file that leaves nothing out, with a cache of its own; and the first tree is migrated from the file that leaves out what only a type checker reads, up to its writing, which the reader of projects' files in memory refuses.
///
/// Expected behavior:
/// - the first contract is kept but for the fifth check, and the second broken in each;
/// - with either, a check opens the three Python files at first, and then the one changed, beside what it opens at the top of the tree, four times a file;
/// - each links but the second and the fourth, which take the graph of the run before them;
/// - the migration links the graph of the first check that leaves nothing out, and not the other's.
#[test]
fn a_check_that_tells_a_guard_by_its_name_opens_no_more_files() {
    let (old, on) = ([GUARDED, ""], |cart| [cart, "import os"]);
    let runs = [old, old, on(GUARDED), on(NOTED), on(TESTED), on(GUARDED)];
    let checked = |excludes| {
        let caches = MemoryCaches::new();
        runs.map(|texts| {
            let building = engine(excludes, texts, &caches);
            let checked = building.check(&Asked::at("shop"), None).unwrap();
            let opened = building.outside().trees.read.load(Ordering::SeqCst);
            let kept = checked.report.contracts[0].verdict == Verdict::Kept;
            (kept, opened, seen_heads()[1].clone())
        })
    };

    let (excluding, including) = (checked("True"), checked("False"));
    let migrating = engine("True", old, &MemoryCaches::new());
    let refused = migrating.migrate(&Asked::at("shop"), None).is_err();
    let migrated = seen_heads()[1].clone();

    let opened = [7, 4, 5, 5, 5, 5];
    let linked = [true, false, true, false, true, true];
    let answered = |runs: &[(bool, usize, Vec<u8>); 6]| {
        let runs = runs.each_ref();
        runs.map(|(kept, opened, linked)| (*kept, *opened, !linked.is_empty()))
    };
    let of = |kept: fn(usize) -> bool| std::array::from_fn(|at| (kept(at), opened[at], linked[at]));
    assert_eq!(answered(&excluding), of(|at| at != 4));
    assert_eq!(answered(&including), of(|_| false));
    assert_eq!((refused, &migrated), (true, &including[0].2));
    assert_ne!(migrated, excluding[0].2);
}
