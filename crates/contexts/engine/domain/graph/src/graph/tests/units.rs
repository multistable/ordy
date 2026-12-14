// SPDX-License-Identifier: MIT OR Apache-2.0
//! The units that a forest gives a frozen graph: units that nest, the smallest unit of each file, two units that overlap refused, and a forest carried to another graph by the pairing of its files (4.2 and 4.5 of `docs/spec/graph.md`).

use crate::{Base, Builder, FileId, Forest, Graph, Head, Kind, Snapshot, Tangled};

/// Returns a frozen graph of the files at `paths`, with no edge and no unit.
fn files(paths: &[&str]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    builder.freeze().unwrap()
}

/// Returns the files of `graph` at `paths`.
fn at<R: crate::Role>(graph: &Graph<'_, R>, paths: &[&str]) -> Vec<FileId<R>> {
    paths.iter().filter_map(|path| graph.file(path)).collect()
}

/// Units nest: a file's unit is the smallest that holds it, each unit's parent the smallest that holds it, and a file is in each unit on the way up.
///
/// Scenario: `shop` holds `shop/a.py` and `shop/sales/b.py`; `sales` holds `shop/sales/b.py`; `other` holds `c.py`; `d.py` is in none.
///
/// Expected behavior:
/// - `shop/sales/b.py`'s unit is `sales`, and its units are `sales` then `shop`; `shop/a.py`'s is `shop`; `d.py` has none;
/// - `sales`'s parent is `shop`, and `shop` has none.
#[test]
fn a_file_s_unit_is_the_smallest_of_the_units_that_nest_around_it() {
    let snapshot = files(&["c.py", "d.py", "shop/a.py", "shop/sales/b.py"]);
    let plain = Graph::<Head>::of(&snapshot);
    let units = [
        (
            "shop".to_owned(),
            at(&plain, &["shop/a.py", "shop/sales/b.py"]),
        ),
        ("sales".to_owned(), at(&plain, &["shop/sales/b.py"])),
        ("other".to_owned(), at(&plain, &["c.py"])),
    ];
    let forest = Forest::of(&plain, units).unwrap();
    let graph = plain.with_units(&forest);

    let name = |unit| graph.unit_name(unit).map(str::to_owned);
    let of = |path: &str| {
        let file = graph.file(path).unwrap();
        let units: Vec<String> = graph.units_of(file).filter_map(name).collect();
        (graph.unit_of(file).and_then(name), units)
    };
    assert_eq!(
        of("shop/sales/b.py"),
        (
            Some("sales".to_owned()),
            vec!["sales".to_owned(), "shop".to_owned()]
        )
    );
    assert_eq!(
        of("shop/a.py"),
        (Some("shop".to_owned()), vec!["shop".to_owned()])
    );
    assert_eq!(of("d.py"), (None, Vec::new()));
    let parent = |unit: &str| {
        graph
            .unit(unit)
            .and_then(|unit| graph.unit_parent(unit))
            .and_then(name)
    };
    assert_eq!(
        (parent("sales"), parent("shop")),
        (Some("shop".to_owned()), None)
    );
}

/// Two units that share a file and of which neither holds the other make no forest, and nor do two of one name.
///
/// Scenario: `one` holds `a.py` and `b.py`, `two` holds `b.py` and `c.py`; then two units named `one`.
///
/// Expected behavior:
/// - the first is refused as an overlap of `one` and `two`;
/// - the second as a name given twice.
#[test]
fn units_that_overlap_or_share_a_name_make_no_forest() {
    let snapshot = files(&["a.py", "b.py", "c.py"]);
    let graph = Graph::<Head>::of(&snapshot);

    let overlap = Forest::of(
        &graph,
        [
            ("one".to_owned(), at(&graph, &["a.py", "b.py"])),
            ("two".to_owned(), at(&graph, &["b.py", "c.py"])),
        ],
    );
    let twice = Forest::of(
        &graph,
        [
            ("one".to_owned(), at(&graph, &["a.py"])),
            ("one".to_owned(), at(&graph, &["c.py"])),
        ],
    );

    assert_eq!(
        overlap.err(),
        Some(Tangled::Overlap("one".to_owned(), "two".to_owned()))
    );
    assert_eq!(twice.err(), Some(Tangled::SameName("one".to_owned())));
}

/// A forest carried to another graph keeps its names and its nesting, and holds there the files paired with its own: a file the other graph lacks is in no unit there.
///
/// Scenario: the head's `shop` holds `shop/a.py` and `shop/new.py`, and `sales` `shop/sales/b.py` too; the base has `shop/a.py` and `shop/sales/b.py` alone, each paired by its path.
///
/// Expected behavior:
/// - on the base, `shop` holds `shop/a.py` and `shop/sales/b.py`, and `sales` the second;
/// - `shop/sales/b.py`'s unit is `sales`.
#[test]
fn a_forest_carried_to_a_base_holds_the_files_paired_with_its_own() {
    let head = files(&["shop/a.py", "shop/new.py", "shop/sales/b.py"]);
    let base = files(&["shop/a.py", "shop/sales/b.py"]);
    let (head, base) = (Graph::<Head>::of(&head), Graph::<Base>::of(&base));
    let units = [
        (
            "shop".to_owned(),
            at(&head, &["shop/a.py", "shop/new.py", "shop/sales/b.py"]),
        ),
        ("sales".to_owned(), at(&head, &["shop/sales/b.py"])),
    ];
    let forest = Forest::of(&head, units).unwrap();

    let carried = Forest::carried(
        &forest,
        &base,
        |file| base.file(head.path(file)?),
        |_| Vec::new(),
    );
    let base = base.with_units(&carried);

    let files_of = |name: &str| {
        let unit = base.unit(name).unwrap();
        base.unit_files(unit)
            .filter_map(|file| base.path(file))
            .collect::<Vec<_>>()
    };
    assert_eq!(files_of("shop"), ["shop/a.py", "shop/sales/b.py"]);
    assert_eq!(files_of("sales"), ["shop/sales/b.py"]);
    let file = base.file("shop/sales/b.py").unwrap();
    assert_eq!(
        base.unit_of(file).and_then(|unit| base.unit_name(unit)),
        Some("sales")
    );
}
