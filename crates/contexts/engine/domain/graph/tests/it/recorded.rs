// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held to Python's own answers: the recorded files of the reference model's `tests/python/`, each tree linked with its roots given in each order, and, in `recorded/exact.rs` and `recorded/consequences.rs`, with no root given (2.36 and 2.54 to 2.59 of `docs/spec/graph.md`), so that linking is held by what Python loaded and not by the model's reading.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use facts::{
    Body, Clause, ContentId, Defined, Definition, Enclosure, Extractor, Facts, Guard, Header,
    ParseStatus, Place, Within,
};
use model::recorded::{
    Assigned, BOUNDS, Gives, Judged, Recording, Text, Tree, families, judge, read,
};
use model::{Imported, Origin};
use ordy_graph::{Certainty, Codebase, Found, Graph, Head, LazyMode, Rooted, Written, kind, link};

mod asked;
mod consequences;
mod exact;

/// The recorded files, each with its family's name, in the order of the
/// model's families.
const FILES: [(&str, &str); 18] = [
    (
        "first",
        include_str!("../../../../../../../tools/ordy-model/tests/python/first.txt"),
    ),
    (
        "under-0",
        include_str!("../../../../../../../tools/ordy-model/tests/python/under-0.txt"),
    ),
    (
        "under-1",
        include_str!("../../../../../../../tools/ordy-model/tests/python/under-1.txt"),
    ),
    (
        "under-2-held",
        include_str!("../../../../../../../tools/ordy-model/tests/python/under-2-held.txt"),
    ),
    (
        "under-2-bare",
        include_str!("../../../../../../../tools/ordy-model/tests/python/under-2-bare.txt"),
    ),
    (
        "under-3",
        include_str!("../../../../../../../tools/ordy-model/tests/python/under-3.txt"),
    ),
    (
        "hand",
        include_str!("../../../../../../../tools/ordy-model/tests/python/hand.txt"),
    ),
    (
        "own-first",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-first.txt"),
    ),
    (
        "own-under-0-a",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-0-a.txt"),
    ),
    (
        "own-under-0-b",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-0-b.txt"),
    ),
    (
        "own-under-1-a",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-1-a.txt"),
    ),
    (
        "own-under-1-b",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-1-b.txt"),
    ),
    (
        "own-under-2-a",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-2-a.txt"),
    ),
    (
        "own-under-2-b",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-2-b.txt"),
    ),
    (
        "own-under-2-c",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-2-c.txt"),
    ),
    (
        "own-under-3-a",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-3-a.txt"),
    ),
    (
        "own-under-3-b",
        include_str!("../../../../../../../tools/ordy-model/tests/python/own-under-3-b.txt"),
    ),
    (
        "anywhere",
        include_str!("../../../../../../../tools/ordy-model/tests/python/anywhere.txt"),
    ),
];

/// Where every statement of a recorded tree stands: on the first line.
const PLACE: Place = Place {
    line: NonZeroU32::MIN,
    column: NonZeroU32::MIN,
};

/// Returns the import statement `imported` as a file's facts hold it, at
/// the top level.
fn import(imported: &Imported) -> facts::Import {
    let origin = |origin: &Origin| match origin {
        Origin::Absolute { module } => facts::Origin::Absolute {
            module: module.clone(),
        },
        Origin::Relative { level, module } => facts::Origin::Relative {
            level: *level,
            module: module.clone(),
        },
    };
    let imported = match imported {
        Imported::Module { module } => facts::Imported::Module {
            module: module.clone(),
            alias: None,
        },
        Imported::Name { origin: from, name } => facts::Imported::Name {
            origin: origin(from),
            name: name.clone(),
            alias: None,
        },
        Imported::Star { origin: from } => facts::Imported::Star {
            origin: origin(from),
        },
    };
    facts::Import {
        imported,
        place: PLACE,
        within: None,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns what the assignment to `__path__` that stands as `assigned`
/// says stands in, as a file's facts hold it: nothing at the top level.
fn around(assigned: Assigned) -> Option<Within> {
    match assigned {
        Assigned::Plain | Assigned::Annotated | Assigned::Augmented | Assigned::Itself => None,
        Assigned::Try => Some(Within::Guard(Guard::Try(Clause::Try { finally: false }))),
        Assigned::Except => Some(Within::Guard(Guard::Try(Clause::Except { finally: false }))),
        Assigned::If => Some(Within::Guard(Guard::If)),
        Assigned::Function => Some(Within::Body(Body::Function {
            name: "extend".to_owned(),
        })),
        Assigned::Class => Some(Within::Body(Body::Class {
            name: "Extend".to_owned(),
        })),
        Assigned::TypeChecking => Some(Within::Guard(Guard::TypeChecking)),
    }
}

/// Returns the facts of a file that holds `text`, as the recorder writes
/// it in Python: of each of its statements, its import, or its
/// definitions, an assignment to `__path__` with what it stands in, and
/// none for one in a function's body, whose names a file's facts leave
/// out.
pub(crate) fn facts_of(text: &Text) -> Facts {
    let define = |defined, name: &str, within| Definition {
        defined,
        name: name.to_owned(),
        place: PLACE,
        within,
    };
    let mut enclosures = Vec::new();
    let mut imports = Vec::new();
    let mut definitions = Vec::new();
    for statement in text.statements() {
        match statement {
            Text::Nothing | Text::Two(..) => {}
            Text::Import(imported) => imports.push(import(imported)),
            Text::Binds(name) => definitions.push(define(Defined::Assignment, name, None)),
            Text::Defines(name) => definitions.push(define(Defined::Function, name, None)),
            Text::Path(assigned) => {
                let beside = match assigned {
                    Assigned::Function => Some(Defined::Function),
                    Assigned::Class => Some(Defined::Class),
                    Assigned::TypeChecking => Some(Defined::Assignment),
                    Assigned::Plain
                    | Assigned::Annotated
                    | Assigned::Augmented
                    | Assigned::Try
                    | Assigned::Except
                    | Assigned::If
                    | Assigned::Itself => None,
                };
                let named = beside.zip(assigned.beside());
                definitions.extend(named.map(|(defined, name)| define(defined, name, None)));
                let within = around(*assigned).and_then(|within| {
                    let at = u32::try_from(enclosures.len()).ok();
                    enclosures.push(Enclosure {
                        within,
                        inside: None,
                    });
                    at
                });
                if *assigned != Assigned::Function {
                    definitions.push(define(Defined::Assignment, "__path__", within));
                }
            }
        }
    }
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures,
        definitions,
        imports,
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns what linking gives each file asked of `tree`, its roots given
/// in `order`.
fn linked(tree: &Tree, order: &[String]) -> BTreeMap<String, Gives> {
    linked_as(tree, &Found::Given(order.to_vec()))
}

/// Returns what linking gives each file asked of `tree` where no root is
/// given: each project that the tree's description names, the top first
/// and then in the order of their folders, rooted at the roots that it
/// gives, in its own order; as inferred where its one root is its own
/// folder, and as stated otherwise.
fn linked_by_projects(tree: &Tree) -> BTreeMap<String, Gives> {
    let rooted = |(folder, roots): (String, Vec<String>)| {
        let (root, more) = roots.split_first()?;
        let (root, dropped) = (root.clone(), Vec::new());
        let how = if more.is_empty() && root == folder {
            Rooted::Inferred {
                roots: vec![root],
                dropped,
            }
        } else {
            let more = more.to_vec();
            Rooted::Stated {
                root,
                more,
                dropped,
            }
        };
        Some((folder, how))
    };
    let projects = tree.by_project().into_iter().filter_map(rooted);
    linked_as(tree, &Found::Projects(projects.collect()))
}

/// Returns what linking gives each file asked of `tree`, with `found`
/// found of its roots, read from the frozen graph: its module name, the
/// targets of its certain edges and of the edges that are possible
/// alone, the external packages that it names and the missing imports
/// that it writes; nothing where the tree is not linked or does not
/// freeze.
fn linked_as(tree: &Tree, found: &Found) -> BTreeMap<String, Gives> {
    let facts: Vec<Facts> = tree.files.iter().map(|(_, text)| facts_of(text)).collect();
    let files = tree.files.iter().zip(&facts);
    let codebase = Codebase {
        files: files
            .map(|((path, _), facts)| Written {
                path,
                kind: kind(path),
                facts,
            })
            .collect(),
        found,
        lazy: LazyMode::Normal,
    };
    let Some(snapshot) = link(&codebase)
        .ok()
        .and_then(|builder| builder.freeze().ok())
    else {
        return BTreeMap::new();
    };
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let gives = |path: &String| {
        let file = graph.file(path)?;
        let to = |certainty| -> BTreeSet<String> {
            let edges = graph
                .edges_from(file)
                .filter(|edge| edge.certainty == certainty);
            let paths = edges.filter_map(|edge| graph.path(edge.to));
            paths.map(str::to_owned).collect()
        };
        let certain = to(Certainty::Certain);
        let external = graph.externals_from(file);
        let missing = graph.missing_from(file);
        let gives = Gives {
            module: graph.module(file).map(str::to_owned),
            possible: to(Certainty::Possible)
                .difference(&certain)
                .cloned()
                .collect(),
            certain,
            external: external
                .filter_map(|edge| graph.external_name(edge.package))
                .map(str::to_owned)
                .collect(),
            missing: missing.map(|import| import.name.to_owned()).collect(),
        };
        Some((path.clone(), gives))
    };
    tree.asked.iter().filter_map(gives).collect()
}

/// Returns the recorded file of the family `family`, read; an empty one
/// where no family has that name.
fn recording(family: &str) -> Recording {
    let text = FILES.iter().find(|(name, _)| *name == family);
    let read = text.and_then(|(_, text)| read(text).ok());
    read.unwrap_or_else(|| Recording {
        interpreter: String::new(),
        trees: Vec::new(),
    })
}

/// Returns what holding linking to the recorded file of the family
/// `family` finds, and how many statements that family asks: for each of
/// its trees, one for each order of its roots and each file asked.
fn held(family: &str) -> (Judged, usize) {
    let families = families();
    let made = families.iter().find(|(name, _)| *name == family);
    let trees = made.map_or(&[][..], |(_, trees)| trees.as_slice());
    let asked = |tree: &Tree| tree.orders().len() * tree.asked.len();
    (
        judge(&recording(family), linked),
        trees.iter().map(asked).sum(),
    )
}

/// Under roots given in each order, linking reads each recorded statement of a first part, and of the trees made by hand, as Python answered it, or as a bound of the model's list says.
///
/// Scenario: Two recorded files of the reference model's `tests/python/` are read: what Python loaded for each file asked of the 34 trees of the grid in which a first part is held in each of three places as one of five things, and of the 12 trees made by hand, on each order of each tree's roots. Each tree is given to `link` as files with their facts, written from what the tree says each file holds, with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer and to the model's list of bounds.
///
/// Expected behavior:
/// - no statement of a first part is at odds: its file's module name is the name that Python ran it as, or none; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither;
/// - every statement of that family is judged, 1,806 of them, and none meets a bound;
/// - no statement of the trees made by hand is at odds: each reads so, or gives exactly what the bound that names it says it gives more and less than Python's answer does;
/// - every statement of that family is judged, and every entry of the list of bounds is met there.
#[test]
fn linking_reads_each_recorded_statement_of_a_first_part_and_of_the_trees_made_by_hand_as_python_answered()
 {
    let (first, asked_of_first) = held("first");
    let (hand, asked_by_hand) = held("hand");

    assert_eq!(first.odds, Vec::<String>::new());
    assert_eq!((first.judged, asked_of_first), (1806, 1806));
    assert_eq!(first.met, BTreeSet::new());
    assert_eq!(hand.odds, Vec::<String>::new());
    assert_eq!(hand.judged, asked_by_hand);
    assert_eq!(hand.met, (0..BOUNDS.len()).collect::<BTreeSet<usize>>());
}

/// Under roots given in each order, linking reads each recorded statement of a part inside an outer package whose name no `__init__.py` bears, or one, as Python answered it.
///
/// Scenario: Two recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the eight files asked of the 35 and the 75 trees of the grid in which each of three places holds a folder `ns`, with an `__init__.py` that extends its path in none or in one of them, and `sub` inside it as one of five things, on each of the six orders. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the 35 trees is at odds, as the test of a first part says it, and each of the 1,680 is judged;
/// - none of the 75 trees, and each of the 3,600 is judged.
#[test]
fn linking_reads_each_recorded_statement_inside_a_package_of_one_init_at_most_as_python_answered() {
    for (at, statements) in [("under-0", 1680), ("under-1", 3600)] {
        let (judged, asked) = held(at);

        assert_eq!(judged.odds, Vec::<String>::new(), "{at}");
        assert_eq!((judged.judged, asked), (statements, statements), "{at}");
    }
}

/// Under roots given in each order, linking reads each recorded statement of a part inside an outer package whose name two or three `__init__.py` bear as Python answered it.
///
/// Scenario: Three recorded files of the reference model's `tests/python/` are read: what Python loaded for each of the eight files asked of the 45, the 30 and the 35 trees of the grid in which each of three places holds a folder `ns`, with an `__init__.py` that extends its path in two or in three of them, and `sub` inside it as one of five things, on each of the six orders. Each tree is given to `link` with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer.
///
/// Expected behavior:
/// - no statement of the 45 trees of two `__init__.py` whose third place holds `sub` as a package or a module is at odds, as the test of a first part says it, and each of the 2,160 is judged;
/// - none of the 30 other trees of two, and each of the 1,440 is judged;
/// - none of the 35 trees of three, and each of the 1,680 is judged.
#[test]
fn linking_reads_each_recorded_statement_inside_a_package_of_several_inits_as_python_answered() {
    for (at, statements) in [
        ("under-2-held", 2160),
        ("under-2-bare", 1440),
        ("under-3", 1680),
    ] {
        let (judged, asked) = held(at);

        assert_eq!(judged.odds, Vec::<String>::new(), "{at}");
        assert_eq!((judged.judged, asked), (statements, statements), "{at}");
    }
}
