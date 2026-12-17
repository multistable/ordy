// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lookup where no root is given, held to a second reading that goes over every allowed order: `exact/drawn.rs` draws small codebases of several projects, and `exact/brute.rs` reads each on every order of its roots alone and folds the orders that count; and the lookup held to asking few questions of the order on a tree whose orders no program could go over.

use std::cell::RefCell;
use std::num::NonZeroU32;
use std::ops::Range;

use crate::graph::{Certainty, IMPORT_STATEMENT};
use crate::laws::{Case, Outcome, check};

use super::super::order::counted;
use super::super::{Bound, Given, Imported, Origin, PARENT_PACKAGE, look_up, module_name, read};
use super::namespace::by_project;
use super::reading::module;

mod brute;
mod drawn;

use brute::{Folded, Orders, Told, folded, on_one};
use drawn::{Drawn, Layout};

/// How many statements of the drawn codebases are of each kind that the
/// rule tells apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Census {
    /// Statements compared.
    statements: usize,
    /// Those read with the projects in any order: the name passes
    /// through a namespace package of several `__init__.py`.
    any_order: usize,
    /// Those to which the orders that count give several outcomes.
    several: usize,
    /// Those of a file for which some allowed order does not count.
    uncounted: usize,
    /// Those of a file that has no module name.
    unnamed: usize,
    /// Those with a certain edge over several orders that count.
    certain: usize,
    /// Those with a possible edge.
    possible: usize,
    /// Those that name an external package.
    external: usize,
    /// Those that write a missing import.
    missing: usize,
    /// Those that fail on some orders that count and not on others.
    on_some: usize,
    /// Those that fail on every order that counts, open on some and
    /// closed on others.
    open_and_closed: usize,
    /// Those whose edges go to a module and to an `__init__.py` of one
    /// name: places hold the name as different things.
    mixed: usize,
    /// Those written in an `__init__.py`.
    in_an_init: usize,
    /// Those of a codebase in which one project gives two roots.
    two_roots: usize,
    /// Those of a codebase in which two projects give one root.
    shared: usize,
    /// Those of a codebase in which one project stands inside another.
    inside: usize,
    /// Those with an edge that one order that counts reads as certain
    /// and another as possible (2.24, 2.52).
    sure_on_some: usize,
    /// Those with an edge that is possible since an import of the
    /// package's file binds the name that the statement imports to
    /// another thing than the module, on an order that counts.
    by_an_import: usize,
}

impl Census {
    /// Counts the statement of `file` in `drawn`, which gives `gives`
    /// and of which going over the orders told `told`.
    fn count(&mut self, drawn: &Drawn, file: &str, gives: &Folded, told: &Told, unbound: &Folded) {
        let to = |ending: &str| gives.edges.keys().any(|(to, _)| to.ends_with(ending));
        let sure = |sure: Certainty| gives.edges.values().any(|one| *one == sure);
        let fails = told.open + told.closed;
        let counts = [
            (&mut self.statements, true),
            (&mut self.any_order, told.any_order),
            (&mut self.several, told.outcomes > 1),
            (&mut self.uncounted, told.counted < told.allowed),
            (&mut self.unnamed, gives.module.is_none()),
            (
                &mut self.certain,
                sure(Certainty::Certain) && told.counted > 1,
            ),
            (&mut self.possible, sure(Certainty::Possible)),
            (&mut self.external, !gives.external.is_empty()),
            (&mut self.missing, !gives.missing.is_empty()),
            (&mut self.on_some, fails > 0 && fails < told.counted),
            (
                &mut self.open_and_closed,
                told.open > 0 && told.closed > 0 && fails == told.counted,
            ),
            (&mut self.mixed, to("/p.py") && to("/p/__init__.py")),
            (&mut self.in_an_init, file.ends_with("/__init__.py")),
            (&mut self.two_roots, drawn.layout == Layout::TwoRoots),
            (&mut self.shared, drawn.layout == Layout::Shared),
            (&mut self.inside, drawn.layout == Layout::Inside),
            (&mut self.sure_on_some, told.sure_on_some),
            (&mut self.by_an_import, unbound.edges != gives.edges),
        ];
        for (count, met) in counts {
            *count += usize::from(met);
        }
    }
}

/// Runs the law over the codebases drawn from `seeds`: the model's
/// reading of each file of each codebase, with no root given, is what
/// going over every allowed order gives, its module name, each edge with
/// its label and its certainty, its external packages and its missing
/// imports. A case could fail where the orders that count give one of
/// its statements several outcomes, or where an allowed order does not
/// count for one of its files.
fn law(seeds: Range<u64>) -> (Outcome, Census) {
    let census = RefCell::new(Census::default());
    let outcome = check(seeds, |random| {
        let drawn = drawn::drawn(random);
        let orders = Orders::of(&drawn);
        let codebase = drawn.by_projects();
        let as_read = read(&codebase);
        let mut no_import_binds = codebase.clone();
        for (_, import) in &mut no_import_binds.imports {
            import.binds = None;
        }
        let unbound = read(&no_import_binds);
        let mut telling = false;
        for file in &drawn.files {
            let (brute, told) = folded(&drawn, &orders, file);
            let model = Folded {
                module: module_name(file, &codebase),
                ..on_one(&as_read, file)
            };
            if model != brute {
                return Err(format!(
                    "{file} of {drawn:?}: every allowed order gives {brute:?}, and the model {model:?}"
                ));
            }
            if drawn.imports.iter().any(|(holder, _)| holder == file) {
                let unbound = on_one(&unbound, file);
                census
                    .borrow_mut()
                    .count(&drawn, file, &brute, &told, &unbound);
                telling |= told.outcomes > 1 || told.counted < told.allowed;
            }
        }
        Ok(if telling { Case::TELLING } else { Case::MET })
    });
    (outcome, census.into_inner())
}

impl Census {
    /// Returns each count that is below its floor in `floors`, by its
    /// name, with the count and the floor.
    fn below(&self, floors: &Self) -> Vec<(&'static str, usize, usize)> {
        let counts = [
            ("statements", self.statements, floors.statements),
            ("any order", self.any_order, floors.any_order),
            ("several outcomes", self.several, floors.several),
            (
                "an order that does not count",
                self.uncounted,
                floors.uncounted,
            ),
            ("no module name", self.unnamed, floors.unnamed),
            ("certain over several orders", self.certain, floors.certain),
            ("possible", self.possible, floors.possible),
            ("an external package", self.external, floors.external),
            ("a missing import", self.missing, floors.missing),
            ("fails on some orders", self.on_some, floors.on_some),
            (
                "open and closed",
                self.open_and_closed,
                floors.open_and_closed,
            ),
            ("different things", self.mixed, floors.mixed),
            ("in an `__init__.py`", self.in_an_init, floors.in_an_init),
            ("two roots", self.two_roots, floors.two_roots),
            ("a root of two projects", self.shared, floors.shared),
            ("a project inside a project", self.inside, floors.inside),
            (
                "sure on some orders",
                self.sure_on_some,
                floors.sure_on_some,
            ),
            ("by an import", self.by_an_import, floors.by_an_import),
        ];
        let below = counts.into_iter().filter(|(_, count, floor)| count < floor);
        below.collect()
    }
}

/// The floors of one run of the law over three hundred codebases: how
/// many statements of each kind it must hold at least.
const FLOORS: Census = Census {
    statements: 1700,
    any_order: 550,
    several: 250,
    uncounted: 450,
    unnamed: 80,
    certain: 800,
    possible: 250,
    external: 200,
    missing: 300,
    on_some: 40,
    open_and_closed: 10,
    mixed: 50,
    in_an_init: 150,
    two_roots: 200,
    shared: 200,
    inside: 150,
    sure_on_some: 2,
    by_an_import: 5,
};

/// On three hundred drawn codebases of two to four projects, the model's reading where no root is given is what going over every allowed order gives.
///
/// Scenario: Three hundred codebases are drawn, each of two to four projects under drawn names and listed in a drawn order, each project giving its own folder as its root, save that in four of eight one project gives two roots, two projects give one root, or, twice as often, one project stands inside another. Each root holds one first part as nothing, a folder with no `__init__.py`, a module, a regular package or a package that extends its path, one part under it as one of the five, and files that each ask one import statement, at the top of the root, inside the packages and in an `__init__.py`, each import binding the name that Python binds for it; where one project stands inside another, a file may ask the inner project's package by its name under the outer project's root, and an `__init__.py` may hold `from p import x`, which names the module of its own package on one order and another project's on another. Each file is read by the model with no root given, and by going over every order of the roots: the codebase read under the roots given in each order, the orders that are allowed and that count for the file found, and their outcomes folded.
///
/// Expected behavior:
/// - the law holds on each of the three hundred codebases, and at least a hundred and fifty of them could have failed: each file's module name, each edge of its statement with its label and its certainty, its external packages and its missing imports are the same by both readings;
/// - no kind of statement that the rule tells apart is drawn less often than its floor: read with the projects in any order, given several outcomes, of a file for which an order does not count, of a file with no module name, with a certain edge over several orders, with a possible edge, naming an external package, writing a missing import, failing on some orders alone, failing open on some orders and closed on others, with a name held as different things, written in an `__init__.py`, of each of the three layouts, with an edge that one order reads as certain and another as possible, and with an edge that is possible since an import of the package's file binds the name to another thing than the module.
#[test]
fn the_model_reads_drawn_codebases_as_going_over_every_allowed_order_does() {
    let (outcome, census) = law(0..300);

    assert!(
        matches!(outcome, Outcome::Held { cases: 300, met: 300, telling } if telling >= 150),
        "{outcome:?}"
    );
    assert_eq!(census.below(&FLOORS), [], "{census:?}");
}

/// On three hundred more drawn codebases, the model's reading where no root is given is what going over every allowed order gives.
///
/// Scenario: Three hundred codebases more are drawn as those of the first run are, from the seeds that follow, and each file of each is read by the model with no root given and by going over every order of the roots.
///
/// Expected behavior:
/// - the law holds on each of the three hundred codebases, and at least a hundred and fifty of them could have failed;
/// - no kind of statement that the rule tells apart is drawn less often than its floor.
#[test]
fn the_model_reads_more_drawn_codebases_as_going_over_every_allowed_order_does() {
    let (outcome, census) = law(300..600);

    assert!(
        matches!(outcome, Outcome::Held { cases: 300, met: 300, telling } if telling >= 150),
        "{outcome:?}"
    );
    assert_eq!(census.below(&FLOORS), [], "{census:?}");
}

/// An edge of `from p import x` is possible where the package's file may make the name and loads the module on one allowed order alone.
///
/// Scenario: A codebase of four projects is made by hand. The project `a` holds a regular package `p`, whose `__init__.py` binds the name `x` and holds `import x`, and the module `p.x`; a project inside it gives the package's own folder as its root, so that the bare name `x` gives that same module where that root stands before the root of the project `c`, which holds a module `x` too. A file of a fourth project asks `from p import x`. It is read by the model with no root given, and by going over every order of the roots.
///
/// Expected behavior:
/// - the edge to the package's file is certain, and the edge to the module is possible: on the orders that have the root of `c` first, the package's file binds `x` without loading `p.x`;
/// - going over every allowed order gives the same, over six orders that count and two outcomes.
#[test]
fn an_edge_is_possible_where_the_package_s_file_loads_the_module_on_one_order_alone() {
    let own = |name: &str| (name.to_owned(), vec![name.to_owned()]);
    let name = |name: &str| Imported::Name {
        origin: Origin::Absolute {
            module: "p".to_owned(),
        },
        name: name.to_owned(),
    };
    let bare = Imported::Module {
        module: "x".to_owned(),
    };
    let init = "a/p/__init__.py".to_owned();
    let drawn = Drawn {
        layout: Layout::Inside,
        projects: ["a", "a/p", "c", "d"].map(own).to_vec(),
        files: [init.as_str(), "a/p/x.py", "c/x.py", "d/u.py"]
            .map(str::to_owned)
            .to_vec(),
        imports: vec![("d/u.py".to_owned(), name("x")), (init.clone(), bare)],
        binds: vec![Bound::on_line(&init, "x", NonZeroU32::MIN)],
    };

    let (brute, told) = folded(&drawn, &Orders::of(&drawn), "d/u.py");
    let model = Folded {
        module: module_name("d/u.py", &drawn.by_projects()),
        ..on_one(&read(&drawn.by_projects()), "d/u.py")
    };

    let edge = |to: &str, label: &str, sure| ((to.to_owned(), label.to_owned()), sure);
    let edges = [
        edge("a/p/__init__.py", PARENT_PACKAGE, Certainty::Certain),
        edge("a/p/x.py", IMPORT_STATEMENT, Certainty::Possible),
    ];
    assert_eq!(model.edges, edges.into_iter().collect());
    assert_eq!(model, brute);
    assert_eq!((told.counted, told.outcomes), (6, 2));
}

/// A name that passes through a package of 112 `__init__.py` is looked up with a few hundred questions of the order, and no order is gone over.
///
/// Scenario: A codebase of 112 projects is made, each of one root that holds a package `air` whose `__init__.py` extends its path. Three of them hold a package `air.providers` that extends its path too, and the first of those its module `x`. A file of a fourth project asks `import air.providers.x`, with no root given. The questions that the lookup puts of the order, whether some allowed order stands as a choice assumes, are counted while the name is looked up and the codebase read.
///
/// Expected behavior:
/// - the name has 330 outcomes: one for each of the three `__init__.py` of both packages that may run first, and three for each of the 109 others, by which `__init__.py` of `air.providers` runs;
/// - each of the 112 `__init__.py` of `air` and of the three of `air.providers` gets a possible edge by a parent package, and the module a certain edge by an import statement;
/// - the lookup of the name puts fewer than 1,000 questions and the reading of the whole codebase, each file's module name among it, fewer than 40,000, where the projects stand in more than 10 to the 182 orders.
#[test]
fn a_name_through_a_package_of_many_init_files_is_looked_up_with_few_questions() {
    let folder = |at: usize| format!("p{at:03}");
    let mut files: Vec<String> = Vec::new();
    for at in 0..112 {
        files.push(format!("{}/air/__init__.py", folder(at)));
    }
    for at in 0..3 {
        files.push(format!("{}/air/providers/__init__.py", folder(at)));
    }
    files.push("p000/air/providers/x.py".to_owned());
    files.push("p005/u.py".to_owned());
    let folders: Vec<String> = (0..112).map(folder).collect();
    let projects: Vec<(&str, Vec<&str>)> = folders
        .iter()
        .map(|name| (name.as_str(), vec![name.as_str()]))
        .collect();
    let projects: Vec<(&str, &[&str])> = projects
        .iter()
        .map(|(name, roots)| (*name, roots.as_slice()))
        .collect();
    let paths: Vec<&str> = files.iter().map(String::as_str).collect();
    let inits = paths.iter().filter(|path| path.ends_with("__init__.py"));
    let binds: Vec<(&str, &str)> = inits.map(|init| (*init, "__path__")).collect();
    let imports = [("p005/u.py", module("air.providers.x"))];
    let codebase = by_project(&paths, &projects, &imports, &binds);
    counted::taken();

    let outcomes = look_up("air.providers.x", "p005/u.py", &codebase);
    let of_the_name = counted::taken();
    let read = read(&codebase);
    let of_the_codebase = counted::taken();

    assert_eq!(outcomes.len(), 330);
    let x = Given::File("p000/air/providers/x.py".to_owned());
    assert!(outcomes.iter().all(|looked| looked.gives == x));
    let edges = |sure: Certainty, label: &str| {
        let of = read
            .edges
            .iter()
            .filter(|edge| edge.certainty == sure && edge.mechanism == label);
        of.count()
    };
    assert_eq!(edges(Certainty::Possible, PARENT_PACKAGE), 115);
    assert_eq!(edges(Certainty::Certain, IMPORT_STATEMENT), 1);
    assert_eq!(read.edges.len(), 116);
    assert!(of_the_name < 1000, "{of_the_name}");
    assert!(of_the_codebase < 40_000, "{of_the_codebase}");
}
