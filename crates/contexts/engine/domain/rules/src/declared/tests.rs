// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid whose second set names files with no module name, on a graph written by hand: the first such file named, and every rule whose second set names a module, or more than files, passed over (1.39 of `docs/spec/rules.md`).

use graph::{Atoms, Builder, Followed, Graph, Head, Kind, Point, Selector, Snapshot};

use super::unimportable;
use crate::rule::{Forbids, Form, Grain, Rule, Subject, Universe};

type Fault = Box<dyn std::error::Error>;

/// Returns a graph of `src/mypkg/__init__.py`, whose module name is `mypkg`, and of `shop/prices.py`, `shop/database.py` and `shop/zones.py`, with no module name, in the unit `shop`; and of the test `tests/test_shop.py`, with no module name either.
fn written() -> Result<Snapshot, Fault> {
    let mut builder = Builder::default();
    for path in [
        "src/mypkg/__init__.py",
        "shop/prices.py",
        "shop/database.py",
        "shop/zones.py",
    ] {
        builder.file(path, Kind::Source);
    }
    builder.file("tests/test_shop.py", Kind::Test);
    builder.module("src/mypkg/__init__.py", "mypkg");
    builder.unit(
        "shop",
        &["shop/prices.py", "shop/database.py", "shop/zones.py"],
    );
    Ok(builder.freeze()?)
}

/// Returns the forbid `stated` from `shop/prices.py` to what `to` selects, over the sources.
fn forbid(to: &str) -> Result<Rule, Fault> {
    Ok(Rule {
        id: "stated".to_owned(),
        form: Form::Forbid {
            subject: Subject {
                set: Selector::read("shop/prices.py", "")?,
                grain: Grain::Files,
            },
            to: Selector::read(to, "")?,
            forbids: Forbids::Reaching,
            avoiding: None,
            granted: Vec::new(),
        },
        followed: Followed::up_to(Point::Loaded),
        universe: Universe::Sources,
    })
}

/// Returns the path of the file that `unimportable` names of the forbid to `to`, on the graph written by hand.
fn named(to: &str) -> Result<Option<String>, Fault> {
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let atoms = Atoms::of(&graph);
    let file = unimportable(&forbid(to)?, &atoms);
    Ok(file.and_then(|file| graph.path(file).map(str::to_owned)))
}

/// A forbid whose second set names, by paths, units and kinds, files with no module name alone is named with the first of them in the order of paths, a file outside its universe left out.
///
/// Scenario: on the graph written by hand, a forbid from `shop/prices.py` names, in its second set: `shop/database.py`; `shop/zones.py` and then `shop/database.py`; the unit `shop`; `shop/zones.py` and `tests/test_shop.py`, a test outside the sources; and every file under `shop/` but `shop/database.py`.
///
/// Expected behavior:
/// - each is named, with `shop/database.py`, `shop/database.py`, `shop/database.py`, `shop/zones.py` and `shop/prices.py`.
#[test]
fn a_forbid_whose_second_set_names_no_module_is_named_with_its_first_file() -> Result<(), Fault> {
    let asked = [
        "shop/database.py",
        "shop/zones.py union shop/database.py",
        "unit:shop",
        "shop/zones.py union tests/test_shop.py",
        "shop/** except shop/database.py",
    ];

    let found = asked.map(named);

    let paths: Vec<Option<String>> = found.into_iter().collect::<Result<_, _>>()?;
    let expected = [
        "shop/database.py",
        "shop/database.py",
        "shop/database.py",
        "shop/zones.py",
        "shop/prices.py",
    ];
    assert_eq!(paths, expected.map(|path| Some(path.to_owned())));
    Ok(())
}

/// A forbid whose second set names a module, names nothing, or holds more than paths, units and kinds at its own sign is not named; nor is a rule of another form.
///
/// Scenario: on the graph written by hand, a forbid from `shop/prices.py` names, in its second set: `shop/database.py` and `src/mypkg/__init__.py`, which has a module name; `shop/gone.py`, which is not there; `tests/test_shop.py`, outside its universe; `shop/database.py` and the external package `httpx`; and every kind of source, which holds `src/mypkg/__init__.py`. Then an acyclic rule whose members are `shop`'s files.
///
/// Expected behavior:
/// - none is named.
#[test]
fn a_forbid_whose_second_set_names_a_module_or_more_than_files_is_not_named() -> Result<(), Fault> {
    let asked = [
        "shop/database.py union src/mypkg/__init__.py",
        "shop/gone.py",
        "tests/test_shop.py",
        "shop/database.py union ext:httpx",
        "kind:source",
    ];
    let snapshot = written()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let acyclic = Rule {
        form: Form::Acyclic {
            subject: Subject {
                set: Selector::read("shop/**", "")?,
                grain: Grain::Files,
            },
            avoiding: None,
        },
        ..forbid("shop/database.py")?
    };

    let found = asked.map(named);
    let cyclic = unimportable(&acyclic, &Atoms::of(&graph));

    let paths: Vec<Option<String>> = found.into_iter().collect::<Result<_, _>>()?;
    assert_eq!(paths, [None, None, None, None, None]);
    assert_eq!(cyclic, None);
    Ok(())
}
