// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid's breach that the base owes, made new where the same comparison of its rule by imports, which follows every mechanism of the rule but `parent package`, calls it new (7.17 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Edge, External, Followed, Graph, Loads, Means, Point};
use crate::rules::{Compared, Forbids, Form, Moves, Rule, State, Step, compared};
use crate::selector::{Node, Selector};
use Certainty::{Certain, Possible};

use super::super::given::of_files;
use super::paid::{forbid, step, told};

/// The label of an edge by an import statement.
const IMPORT: &str = "import statement";

/// The label of an edge to a package loaded on the way to a module.
const PARENT: &str = "parent package";

/// The package's `__init__.py`.
const INIT: &str = "pkg/__init__.py";

/// The member of each forbid.
const MODELS: &str = "pkg/models.py";

/// What each forbid's member reaches.
const TRANSPORTS: &str = "pkg/transports.py";

/// Returns the graph of `files` with each of `edges`, from a file to a
/// file, of its certainty and by its mechanism, each loaded at import.
fn known(files: &[&str], edges: &[(&str, &str, Certainty, &str)]) -> Graph {
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges
            .iter()
            .map(|&(from, to, certainty, mechanism)| {
                Edge::known(from, to, certainty, Loads::AtImport, mechanism)
            })
            .collect(),
        Vec::new(),
    )
    .unwrap()
}

/// The edges by which `pkg/models.py` loads `pkg/transports.py` only through
/// the package: it imports `pkg/content.py`, which loads `pkg/__init__.py`
/// on the way, and that file imports `pkg/transports.py`.
const THROUGH: [(&str, &str, Certainty, &str); 3] = [
    (MODELS, "pkg/content.py", Certain, IMPORT),
    (MODELS, INIT, Certain, PARENT),
    (INIT, TRANSPORTS, Certain, IMPORT),
];

/// The files of each graph.
const FILES: [&str; 6] = [
    INIT,
    MODELS,
    "pkg/content.py",
    "pkg/decoders.py",
    "pkg/cookies.py",
    TRANSPORTS,
];

/// Returns `THROUGH` with `more`.
fn through(more: &[(&'static str, &'static str, Certainty, &'static str)]) -> Graph {
    let mut edges = THROUGH.to_vec();
    edges.extend_from_slice(more);
    known(&FILES, &edges)
}

/// Returns the cause of each breach of `compared`'s head, in its order.
fn causes(compared: &Compared) -> Vec<Vec<Step>> {
    compared
        .head
        .iter()
        .map(|stated| stated.cause.clone())
        .collect()
}

/// Returns the forbid of `pkg/models.py` to `to`, following `followed`.
fn following(to: &str, followed: Followed) -> Rule {
    Rule {
        followed,
        ..forbid(&[MODELS], Selector::paths(&[to]))
    }
}

/// A change that joins a forbid's pair by imports, where the base joined it only through a package's `__init__.py`, makes its owed breach new, the hops of that route that the base lacks its cause.
///
/// Scenario: a forbid of `pkg/models.py` to `pkg/transports.py`, which follows every mechanism. The base reaches it only through the package: `pkg/models.py` imports `pkg/content.py`, which loads `pkg/__init__.py` on the way, and `pkg/__init__.py` imports `pkg/transports.py`. The head adds imports `pkg/models.py` to `pkg/decoders.py` and `pkg/decoders.py` to `pkg/transports.py`. It is compared with the base, and with itself.
///
/// Expected behavior:
/// - against the base, the one breach is certain and new, its cause the two hops `pkg/models.py` to `pkg/decoders.py` and on to `pkg/transports.py`, and nothing is paid;
/// - against itself, it is owed, with no cause.
#[test]
fn a_route_by_imports_where_the_base_went_only_through_a_package_is_new() {
    let base = through(&[]);
    let head = through(&[
        (MODELS, "pkg/decoders.py", Certain, IMPORT),
        ("pkg/decoders.py", TRANSPORTS, Certain, IMPORT),
    ]);
    let rule = forbid(&[MODELS], Selector::paths(&[TRANSPORTS]));

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();
    let itself = compared(&rule, &head, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&against),
        (vec![(TRANSPORTS.to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(
        causes(&against),
        [vec![
            step(MODELS, "pkg/decoders.py"),
            step("pkg/decoders.py", TRANSPORTS)
        ]]
    );
    assert_eq!(
        told(&itself),
        (vec![(TRANSPORTS.to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(causes(&itself), [Vec::<Step>::new()]);
}

/// A file that imports the package whose `__init__.py` it only loaded on the way before joins the pair by imports: the breach is new, and its cause is that import, though the base had an edge between the same two files.
///
/// Scenario: the base of the forbid of `pkg/models.py` to `pkg/transports.py` reaches it only through the package, as above. The head adds an import `pkg/models.py` to `pkg/__init__.py`, between the two files that the base joins by a parent package.
///
/// Expected behavior:
/// - the one breach is certain and new;
/// - its cause is the one hop `pkg/models.py` to `pkg/__init__.py`, which the base holds only by a parent package.
#[test]
fn importing_a_package_loaded_before_only_on_the_way_is_new() {
    let base = through(&[]);
    let head = through(&[(MODELS, INIT, Certain, IMPORT)]);
    let rule = forbid(&[MODELS], Selector::paths(&[TRANSPORTS]));

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&against),
        (vec![(TRANSPORTS.to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(causes(&against), [vec![step(MODELS, INIT)]]);
}

/// A route by imports that the base had too leaves the breach owed, through whatever files it goes; and so does a head that joins the pair through the package alone again.
///
/// Scenario: the base of the forbid of `pkg/models.py` to `pkg/transports.py` reaches it through the package and by imports through `pkg/decoders.py`. A first head goes by imports through `pkg/cookies.py` instead; a second drops the route by imports and keeps the package's.
///
/// Expected behavior:
/// - against each head, the one breach is certain and owed, with no cause, and nothing is paid.
#[test]
fn a_route_by_imports_that_the_base_had_too_is_owed() {
    let base = through(&[
        (MODELS, "pkg/decoders.py", Certain, IMPORT),
        ("pkg/decoders.py", TRANSPORTS, Certain, IMPORT),
    ]);
    let other = through(&[
        (MODELS, "pkg/cookies.py", Certain, IMPORT),
        ("pkg/cookies.py", TRANSPORTS, Certain, IMPORT),
    ]);
    let alone = through(&[]);
    let rule = forbid(&[MODELS], Selector::paths(&[TRANSPORTS]));

    for head in [&other, &alone] {
        let against = compared(&rule, &base, head, &Moves::default()).unwrap();

        assert_eq!(
            told(&against),
            (vec![(TRANSPORTS.to_owned(), Certain, State::Owed)], vec![]),
            "{head:?}"
        );
        assert_eq!(causes(&against), [Vec::<Step>::new()], "{head:?}");
    }
}

/// A straight import into a package's `__init__.py`, which the member reached before by imports and loaded straight only on the way, is new: the base holds the hop by a parent package, but the rule by imports finds the hop that it does not hold.
///
/// Scenario: a forbid of `pkg/models.py` to `pkg/__init__.py`. On the base, `pkg/models.py` imports `pkg/content.py`, which imports `pkg/__init__.py`, and loads `pkg/__init__.py` on the way. The head adds an import `pkg/models.py` to `pkg/__init__.py`.
///
/// Expected behavior:
/// - the one breach is certain and new;
/// - its cause is the one hop `pkg/models.py` to `pkg/__init__.py`.
#[test]
fn a_straight_import_where_the_base_loaded_the_file_only_on_the_way_is_new() {
    let edges = [
        (MODELS, "pkg/content.py", Certain, IMPORT),
        ("pkg/content.py", INIT, Certain, IMPORT),
        (MODELS, INIT, Certain, PARENT),
    ];
    let base = known(&FILES, &edges);
    let mut added = edges.to_vec();
    added.push((MODELS, INIT, Certain, IMPORT));
    let head = known(&FILES, &added);
    let rule = forbid(&[MODELS], Selector::paths(&[INIT]));

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&against),
        (vec![(INIT.to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(causes(&against), [vec![step(MODELS, INIT)]]);
}

/// A rule whose mechanisms leave out `parent package`, one that names that mechanism alone, and a forbid with `direct = true` are compared as before: none has a rule by imports to make a breach new.
///
/// Scenario: on the base of the first test, a forbid of `pkg/models.py` to `pkg/__init__.py` that follows the parent package alone, against a head that adds an import `pkg/models.py` to `pkg/__init__.py`; then, against the head of the first test, a forbid of `pkg/models.py` to `pkg/transports.py` that follows the import statement alone; then, on a base where `pkg/models.py` imports `pkg/transports.py` and a head that adds the route through `pkg/decoders.py`, a forbid with `direct = true`.
///
/// Expected behavior:
/// - following the parent package alone, the breach is owed: the import is no edge of the rule;
/// - following the import statement alone, the base has no breach, and the head's is new by its identity;
/// - with `direct = true`, the breach is owed.
#[test]
fn a_rule_with_no_route_by_imports_of_its_own_is_compared_as_before() {
    let base = through(&[]);
    let head = through(&[
        (MODELS, "pkg/decoders.py", Certain, IMPORT),
        ("pkg/decoders.py", TRANSPORTS, Certain, IMPORT),
    ]);
    let parents = following(INIT, Followed::naming(Point::Mentioned, &[PARENT]));
    let imports = following(TRANSPORTS, Followed::naming(Point::Mentioned, &[IMPORT]));
    let straight = (MODELS, TRANSPORTS, Certain, IMPORT);
    let direct = Rule {
        form: Form::Forbid {
            subject: of_files(&[MODELS]),
            to: Selector::paths(&[TRANSPORTS]),
            forbids: Forbids::Naming,
            avoiding: None,
            granted: Vec::new(),
        },
        ..forbid(&[], Selector::paths(&[]))
    };

    let imported = through(&[(MODELS, INIT, Certain, IMPORT)]);
    let by_parents = compared(&parents, &base, &imported, &Moves::default()).unwrap();
    let by_imports = compared(&imports, &base, &head, &Moves::default()).unwrap();
    let named = compared(
        &direct,
        &through(&[straight]),
        &through(&[
            straight,
            (MODELS, "pkg/decoders.py", Certain, IMPORT),
            ("pkg/decoders.py", TRANSPORTS, Certain, IMPORT),
        ]),
        &Moves::default(),
    )
    .unwrap();

    assert_eq!(
        told(&by_parents),
        (vec![(INIT.to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(
        told(&by_imports),
        (vec![(TRANSPORTS.to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(
        told(&named),
        (vec![(TRANSPORTS.to_owned(), Certain, State::Owed)], vec![])
    );
}

/// A route by imports counts on the reading that found the breach: one possible alone leaves a certain breach owed, and makes a possible breach new.
///
/// Scenario: a forbid of `pkg/models.py` to `pkg/transports.py`. First, the base reaches it for certain through the package, and the head adds a possible import `pkg/models.py` to `pkg/decoders.py` and a certain one `pkg/decoders.py` to `pkg/transports.py`. Then the same, the base's edge by a parent package possible.
///
/// Expected behavior:
/// - first, the breach is certain and owed, since the rule by imports reaches it possibly alone;
/// - then, the breach is possible and new, its cause the two hops of the route by imports.
#[test]
fn a_route_by_imports_counts_on_the_reading_that_found_the_breach() {
    let route = [
        (MODELS, "pkg/decoders.py", Possible, IMPORT),
        ("pkg/decoders.py", TRANSPORTS, Certain, IMPORT),
    ];
    let rule = forbid(&[MODELS], Selector::paths(&[TRANSPORTS]));
    let maybe_loaded = [
        (MODELS, "pkg/content.py", Certain, IMPORT),
        (MODELS, INIT, Possible, PARENT),
        (INIT, TRANSPORTS, Certain, IMPORT),
    ];
    let possible_base = known(&FILES, &maybe_loaded);
    let mut possible_head = maybe_loaded.to_vec();
    possible_head.extend_from_slice(&route);

    let certain = compared(&rule, &through(&[]), &through(&route), &Moves::default()).unwrap();
    let possible = compared(
        &rule,
        &possible_base,
        &known(&FILES, &possible_head),
        &Moves::default(),
    )
    .unwrap();

    assert_eq!(
        told(&certain),
        (vec![(TRANSPORTS.to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(
        told(&possible),
        (vec![(TRANSPORTS.to_owned(), Possible, State::New)], vec![])
    );
    assert_eq!(
        causes(&possible),
        [vec![
            step(MODELS, "pkg/decoders.py"),
            step("pkg/decoders.py", TRANSPORTS)
        ]]
    );
}

/// A route by imports into an external package, where the base reached the package only through the package's `__init__.py`, makes the breach new.
///
/// Scenario: a forbid of `pkg/models.py` to the external package `requests`. On the base, `pkg/models.py` loads `pkg/__init__.py` on the way to `pkg/content.py`, and `pkg/__init__.py` imports `requests`. The head adds an import `pkg/models.py` to `pkg/decoders.py`, and `pkg/decoders.py` imports `requests`.
///
/// Expected behavior:
/// - the one breach is certain and new;
/// - its cause is the hop `pkg/models.py` to `pkg/decoders.py` and the hop from `pkg/decoders.py` into `requests`.
#[test]
fn a_route_by_imports_into_an_external_package_is_new() {
    let out = |files: &[&str]| -> Vec<External> {
        files
            .iter()
            .map(|&file| External {
                file: file.to_owned(),
                package: "requests".to_owned(),
                loads: Loads::AtImport,
                means: Means::Statement,
            })
            .collect()
    };
    let edges = [
        (MODELS, "pkg/content.py", Certain, IMPORT),
        (MODELS, INIT, Certain, PARENT),
    ];
    let base = known(&FILES, &edges).with_externals(out(&[INIT])).unwrap();
    let mut added = edges.to_vec();
    added.push((MODELS, "pkg/decoders.py", Certain, IMPORT));
    let head = known(&FILES, &added)
        .with_externals(out(&[INIT, "pkg/decoders.py"]))
        .unwrap();
    let rule = forbid(&[MODELS], Selector::External("requests".to_owned()));

    let against = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&against),
        (vec![("requests".to_owned(), Certain, State::New)], vec![])
    );
    assert_eq!(
        causes(&against),
        [vec![
            step(MODELS, "pkg/decoders.py"),
            Step {
                from: "pkg/decoders.py".to_owned(),
                to: Node::External("requests".to_owned()),
            }
        ]]
    );
}

/// A forbid's member moved, with its route by imports, owes its breach across the move; the same change with no move given is new by its identity, as before.
///
/// Scenario: a forbid of `pkg/models.py` and `pkg/model.py` to `pkg/transports.py`. The base reaches it through the package and by imports through `pkg/decoders.py`, from `pkg/models.py`; the head is the same graph with `pkg/models.py` moved to `pkg/model.py`. It is compared across the move, and with no move given.
///
/// Expected behavior:
/// - across the move, the one breach, of `pkg/model.py`, is certain and owed;
/// - with no move given, it is new, and the base's is paid.
#[test]
fn a_member_moved_with_its_route_by_imports_owes_its_breach() {
    let base = through(&[
        (MODELS, "pkg/decoders.py", Certain, IMPORT),
        ("pkg/decoders.py", TRANSPORTS, Certain, IMPORT),
    ]);
    let moved = |path: &str| (if path == MODELS { "pkg/model.py" } else { path }).to_owned();
    let files: Vec<String> = base.files().iter().map(|file| moved(file)).collect();
    let edges = base
        .edges()
        .iter()
        .map(|edge| Edge {
            from: moved(&edge.from),
            to: moved(&edge.to),
            ..edge.clone()
        })
        .collect();
    let head = Graph::new(files, edges, Vec::new()).unwrap();
    let rule = forbid(&[MODELS, "pkg/model.py"], Selector::paths(&[TRANSPORTS]));

    let across = compared(&rule, &base, &head, &Moves::of(&[(MODELS, "pkg/model.py")])).unwrap();
    let apart = compared(&rule, &base, &head, &Moves::default()).unwrap();

    assert_eq!(
        told(&across),
        (vec![(TRANSPORTS.to_owned(), Certain, State::Owed)], vec![])
    );
    assert_eq!(
        told(&apart),
        (
            vec![(TRANSPORTS.to_owned(), Certain, State::New)],
            vec![(TRANSPORTS.to_owned(), Certain)]
        )
    );
}
