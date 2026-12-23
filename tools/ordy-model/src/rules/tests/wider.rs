// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a rule whose sets hold folders, globs, units, files and sets to avoid (1.18, 1.19, 1.23, 1.24 and 4.4 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Edge, Files, Graph, Unit};
use crate::laws::{Implementation, Model};
use crate::rules::{Form, Holds, Plain, Rule, Side, Universe, Unmatched};
use crate::selector::Selector;

/// Returns a graph of `app/a.py`, which imports `app/b.py`, and of
/// `lib/c.py`, its first two in the unit `src/app`.
fn graph() -> Graph {
    Graph::new(
        ["app/a.py", "app/b.py", "lib/c.py"]
            .map(str::to_owned)
            .to_vec(),
        vec![Edge::new("app/a.py", "app/b.py", Certainty::Certain)],
        vec![
            Unit::new("src/app", &["app/a.py", "app/b.py"]),
            Unit::new("src/bare", &[]),
        ],
    )
    .unwrap()
}

/// Returns the rule with no subject whose upper side says that `count` holds
/// no file.
fn counting(count: Selector, universe: Universe) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form: Form::Bound {
            subject: None,
            count,
            side: Side::Upper,
            limit: 0,
        },
        followed: crate::graph::Followed::default(),
        universe,
    }
}

/// Returns the files of the universe that `set` names.
fn universe(set: &Selector) -> Option<Files> {
    Plain::of(set).map(|plain| Universe::Named(plain).of(&graph()).file_set())
}

/// Returns the set of `paths`.
fn files(paths: &[&str]) -> Files {
    paths.iter().map(|&path| path.to_owned()).collect()
}

/// A universe is named by a folder, a glob, the units and the files of a set too, and by no external package and no set to avoid.
///
/// Scenario: universes are named by a folder, a glob, a unit's glob, the units of a path, and the files of the units of one less a file; then by an external package, by the units of one, by the files of a reach and by a reach that avoids a set.
///
/// Expected behavior:
/// - the folder and each of the next three name the two files of `app`, the glob of every `c.py` the third, and the last one of the two;
/// - each of the other four names no universe.
#[test]
fn a_universe_is_named_by_folders_globs_units_and_files_and_no_package_or_reach() {
    let app = || files(&["app/a.py", "app/b.py"]);
    let a = || Selector::paths(&["app/a.py"]);

    assert_eq!(universe(&Selector::paths(&["app"])), Some(app()));
    assert_eq!(
        universe(&Selector::paths(&["**/c.py"])),
        Some(files(&["lib/c.py"]))
    );
    assert_eq!(universe(&Selector::unit("src/*")), Some(app()));
    assert_eq!(universe(&Selector::units_of(a())), Some(app()));
    assert_eq!(
        universe(&Selector::difference(
            Selector::files_of(Selector::units_of(a())),
            a()
        )),
        Some(files(&["app/b.py"]))
    );
    for refused in [
        Selector::external("httpx"),
        Selector::units_of(Selector::external("httpx")),
        Selector::files_of(Selector::reach(a())),
        Selector::reach_avoiding(a(), a()),
    ] {
        assert_eq!(universe(&refused), None, "{refused:?}");
    }
}

/// A folder, a glob and a unit's glob match nothing where they name no file, wherever a set holds them.
///
/// Scenario: a count holds the folder `app`, a glob that names a file, and the glob of a unit, then a folder that the graph lacks, a glob that names none and a unit's glob that names only the unit with no file, each inside the units of a set, as a set to avoid, or as the files of one; and a universe holds a folder that the graph lacks inside the files of the units of it.
///
/// Expected behavior:
/// - the first three have no finding;
/// - each of the next three has a finding, of the path or of the unit as it is written;
/// - the universe's folder has one.
#[test]
fn a_folder_and_a_glob_match_nothing_where_they_name_no_file_wherever_they_stand() {
    let found = |count: Selector| {
        Model
            .declared(&counting(count, Universe::Sources), None, &graph())
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>()
    };
    let a = || Selector::paths(&["app/a.py"]);

    for named in [
        Selector::paths(&["app", "**/c.py"]),
        Selector::unit("src/a*"),
        Selector::unit("**"),
    ] {
        assert_eq!(found(named.clone()), [], "{named:?}");
    }
    assert_eq!(
        found(Selector::units_of(Selector::paths(&["ap"]))),
        [Unmatched::Path("ap".to_owned())]
    );
    assert_eq!(
        found(Selector::reach_avoiding(a(), Selector::paths(&["*.py"]))),
        [Unmatched::Path("*.py".to_owned())]
    );
    assert_eq!(
        found(Selector::files_of(Selector::unit("src/b*"))),
        [Unmatched::Unit("src/b*".to_owned())]
    );
    let named = Plain::Files(Box::new(Plain::Units(Box::new(Plain::paths(&["web"])))));
    assert_eq!(
        Model
            .declared(&counting(a(), Universe::Named(named)), None, &graph())
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        [Unmatched::Path("web".to_owned())]
    );
}

/// A set to avoid takes the other sign, and the units and the files of a set keep the sign of their place.
///
/// Scenario: the signs are asked of the upper side of a bound with no subject whose count is the reach of a path, that reach avoiding a path, that reach and the dependents of the path each avoiding the dependents of a path, the units of the dependents of a path, the files of it less that, and a path less the units of it.
///
/// Expected behavior:
/// - the first two and the units hold on smaller graphs, a set to avoid that reads no edge adding no sign;
/// - the reach and the dependents that avoid the dependents read at both signs, and their sign is unknown;
/// - the files less the units of dependents read at both signs, unknown too, and the path less the units of dependents holds on larger graphs.
#[test]
fn a_set_to_avoid_takes_the_other_sign_and_units_and_files_keep_theirs() {
    let a = || Selector::paths(&["app/a.py"]);
    let dependents = || Selector::dependents(a());
    let sign = |count| Model.holds(&counting(count, Universe::Sources));

    assert_eq!(sign(Selector::reach(a())), Holds::OnSmaller);
    assert_eq!(sign(Selector::reach_avoiding(a(), a())), Holds::OnSmaller);
    assert_eq!(
        sign(Selector::reach_avoiding(a(), dependents())),
        Holds::Unknown
    );
    assert_eq!(
        sign(Selector::dependents_avoiding(a(), dependents())),
        Holds::Unknown
    );
    assert_eq!(sign(Selector::units_of(dependents())), Holds::OnSmaller);
    assert_eq!(
        sign(Selector::difference(
            Selector::files_of(dependents()),
            Selector::units_of(dependents())
        )),
        Holds::Unknown
    );
    assert_eq!(
        sign(Selector::difference(a(), Selector::units_of(dependents()))),
        Holds::OnLarger
    );
}

/// The graph that a rule judges keeps the edges into external packages from its own files, and none from a file outside its universe.
///
/// Scenario: a graph whose `app/a.py` names `httpx` and whose `lib/c.py` names `yaml` is judged by each universe: the source files, both kinds, and the folder `app`.
///
/// Expected behavior:
/// - the source files and both kinds keep both edges into a package;
/// - the folder `app` keeps `app/a.py`'s edge into `httpx` alone.
#[test]
fn the_graph_that_a_rule_judges_keeps_the_edges_into_packages_of_its_own_files() {
    let outward = |file: &str, package: &str| crate::graph::External {
        file: file.to_owned(),
        package: package.to_owned(),
        loads: crate::graph::Loads::AtImport,
        means: crate::graph::Means::Statement,
    };
    let graph = graph()
        .with_externals(vec![
            outward("app/a.py", "httpx"),
            outward("lib/c.py", "yaml"),
        ])
        .unwrap();
    let both = [outward("app/a.py", "httpx"), outward("lib/c.py", "yaml")];

    for universe in [Universe::Sources, Universe::WithTests] {
        assert_eq!(universe.of(&graph).externals(), both, "{universe:?}");
    }
    assert_eq!(
        Universe::Named(Plain::paths(&["app"]))
            .of(&graph)
            .externals(),
        [outward("app/a.py", "httpx")]
    );
}
