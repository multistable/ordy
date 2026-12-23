// SPDX-License-Identifier: MIT OR Apache-2.0
//! What finding roots gives, by hand: the roots as given, each project with how it is rooted, a root that a project states more than once and drops, a root that two projects give, the three lists read from it, and a folder written twice.

use super::{itself, root};
use crate::{Dropped, Found, Passed, Project, Rooted, Source, StatedRoot, States, Why, roots};

/// Returns the texts `texts`, each owned.
fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

/// Returns the project at `project`, rooted as `rooted` says.
fn at(project: &str, rooted: Rooted) -> (String, Rooted) {
    (project.to_owned(), rooted)
}

/// Returns a project rooted at `root` and then `more`, which its file states, with `dropped` dropped.
fn stating(root: &str, more: &[&str], dropped: &[&str]) -> Rooted {
    Rooted::Stated {
        root: root.to_owned(),
        more: owned(more),
        dropped: itself(dropped),
    }
}

/// Returns a project rooted at `roots`, inferred, with `dropped` dropped.
fn inferring(roots: &[&str], dropped: &[&str]) -> Rooted {
    Rooted::Inferred {
        roots: owned(roots),
        dropped: itself(dropped),
    }
}

/// Returns a project passed over for `why`, rooted at `roots`, inferred.
fn passing(roots: &[&str], why: Why) -> Rooted {
    Rooted::PassedOver {
        roots: owned(roots),
        why,
    }
}

/// Returns the source of a root that the file at `file` states.
fn by(file: &str) -> Source {
    Source::Stated(file.to_owned())
}

/// Where roots are given, what is found is those roots, in the order given and each once, and no project.
///
/// Scenario: a codebase holds `app.py`, `src/kit/tool.py`, `lib/x.py` and `docs/conf.py`. The roots `lib`, `docs`, the top, `lib` again and `src` are given, beside the project `lib`, whose file is invalid.
///
/// Expected behavior:
/// - what is found is the roots given, `lib`, `docs`, the top and then `src`, `lib` once at its first place, and no project;
/// - the roots read from it are those four in that order, each given;
/// - no stated root is dropped, and no project is passed over.
#[test]
fn where_roots_are_given_they_are_kept_in_the_order_given_each_once_and_no_project_is_kept() {
    let files = ["app.py", "src/kit/tool.py", "lib/x.py", "docs/conf.py"];
    let invalid = Project {
        folder: "lib",
        states: States::Invalid,
    };

    let found = roots(&files, &["lib", "docs", ".", "lib", "src"], &[invalid]).unwrap();

    let kept = ["lib", "docs", ".", "src"];
    assert_eq!(found, Found::Given(owned(&kept)));
    assert_eq!(
        found.roots(),
        kept.map(|folder| root(folder, Source::Given))
    );
    assert_eq!((found.dropped(), found.passed()), (Vec::new(), Vec::new()));
}

/// Where no root is given, each project is kept, the top first and then in the order of their paths, with how it is rooted: at the roots that it states, in the order stated, at those inferred, or passed over.
///
/// Scenario: a codebase holds `-old/a.py`, `app.py`, `lib/app/m.py`, `lib/kit/k.py`, `lib/src/kit/tool.py`, `svc/x.py` and `tool/src/t.py`. Its projects are given in an order that is neither that of their paths nor its reverse: `svc`, whose file is invalid; `-old`, which states nothing; `tool`, whose file is of a form not read; and `lib`, which states `lib/src`, `lib/gone`, `lib/src` again, `lib/kit` and `lib/app`. The top is given as no project.
///
/// Expected behavior:
/// - the projects stand the top first, then `-old`, `lib`, `svc` and `tool`, and the top is kept though it was not given;
/// - the top and `-old` are each rooted at their own folder, inferred, and drop nothing;
/// - `lib` is rooted at `lib/src`, `lib/kit` and then `lib/app`, in the order stated and `lib/src` once, and drops `lib/gone`;
/// - `svc` is passed over for an invalid file, rooted at its own folder;
/// - `tool` is passed over for a form not read, rooted at its own folder and then `tool/src`, inferred.
#[test]
fn each_project_is_kept_in_the_order_of_its_path_with_how_it_is_rooted() {
    let files = [
        "-old/a.py",
        "app.py",
        "lib/app/m.py",
        "lib/kit/k.py",
        "lib/src/kit/tool.py",
        "svc/x.py",
        "tool/src/t.py",
    ];
    let says = |folder, states| Project { folder, states };
    let lib = itself(&["lib/src", "lib/gone", "lib/src", "lib/kit", "lib/app"]);
    let projects = [
        says("svc", States::Invalid),
        says("-old", States::Nothing),
        says("tool", States::NotRead),
        says("lib", States::Roots(lib)),
    ];

    let found = roots(&files, &[], &projects);

    let expected = vec![
        at(".", inferring(&["."], &[])),
        at("-old", inferring(&["-old"], &[])),
        at(
            "lib",
            stating("lib/src", &["lib/kit", "lib/app"], &["lib/gone"]),
        ),
        at("svc", passing(&["svc"], Why::Invalid)),
        at("tool", passing(&["tool", "tool/src"], Why::NotRead)),
    ];
    assert_eq!(found, Ok(Found::Projects(expected)));
}

/// A root that a project states more than once with one path judged, and that holds no file there, is dropped once for that path, at its first place in the order stated.
///
/// Scenario: a codebase holds `svc/api.py` and `kit/src/tool.py`. The project `svc` states `old`, `svc`, `old` again, `ext` judged by `ext/one`, `ext` judged by `ext/two`, and `ext` judged by `ext/one` again; the project `kit` states `spare` three times.
///
/// Expected behavior:
/// - `kit` is rooted at its own folder and then `kit/src`, inferred, and drops `spare` once;
/// - `svc` is rooted at `svc`, stated, and drops `old` once, then `ext` for `ext/one` and `ext` for `ext/two`, each once;
/// - the stated roots dropped, read from it, are those four, `kit`'s and then `svc`'s, each with its project and its path judged.
#[test]
fn a_root_stated_more_than_once_with_one_path_judged_is_dropped_once_for_it() {
    let files = ["svc/api.py", "kit/src/tool.py"];
    let by = |root: &str, judged: &str| StatedRoot::judged_by(root, judged).unwrap();
    let own = StatedRoot::itself;
    let says = |folder, stated: Vec<StatedRoot>| Project {
        folder,
        states: States::Roots(stated),
    };
    let twice = vec![
        own("old"),
        own("svc"),
        own("old"),
        by("ext", "ext/one"),
        by("ext", "ext/two"),
        by("ext", "ext/one"),
    ];
    let projects = [says("svc", twice), says("kit", itself(&["spare"; 3]))];

    let found = roots(&files, &[], &projects).unwrap();

    let once = Rooted::Stated {
        root: "svc".to_owned(),
        more: Vec::new(),
        dropped: vec![own("old"), by("ext", "ext/one"), by("ext", "ext/two")],
    };
    let expected = vec![
        at(".", inferring(&["."], &[])),
        at("kit", inferring(&["kit", "kit/src"], &["spare"])),
        at("svc", once),
    ];
    assert_eq!(found, Found::Projects(expected));
    let of = |project: &str, root: &str, judged: &str| Dropped {
        project: project.to_owned(),
        root: root.to_owned(),
        judged: judged.to_owned(),
    };
    let dropped = [
        of("kit", "spare", "spare"),
        of("svc", "old", "old"),
        of("svc", "ext", "ext/one"),
        of("svc", "ext", "ext/two"),
    ];
    assert_eq!(found.dropped(), dropped);
}

/// A project is rooted at each root that it gives, also at one that an earlier project gives, and the codebase holds that root once, at its first place.
///
/// Scenario: a codebase holds `shared/kit.py` and `a/x.py`. The top states `shared`; the project `a` states `shared` and then `a`; and the project `shared` states nothing.
///
/// Expected behavior:
/// - the top is rooted at `shared`, stated; `a` at `shared` and then `a`, stated; and `shared` at its own folder, inferred: each keeps the root though an earlier project gives it;
/// - the roots read from it are `shared`, stated by `pyproject.toml`, and then `a`, stated by `a/pyproject.toml`: `shared` once, with the source that it has at its first place.
#[test]
fn a_project_is_rooted_at_a_root_that_an_earlier_project_gives_and_the_codebase_holds_it_once() {
    let files = ["shared/kit.py", "a/x.py"];
    let says = |folder, states| Project { folder, states };
    let projects = [
        says("shared", States::Nothing),
        says("a", States::Roots(itself(&["shared", "a"]))),
        says(".", States::Roots(itself(&["shared"]))),
    ];

    let found = roots(&files, &[], &projects).unwrap();

    let expected = vec![
        at(".", stating("shared", &[], &[])),
        at("a", stating("shared", &["a"], &[])),
        at("shared", inferring(&["shared"], &[])),
    ];
    assert_eq!(found, Found::Projects(expected));
    let read = [
        root("shared", by("pyproject.toml")),
        root("a", by("a/pyproject.toml")),
    ];
    assert_eq!(found.roots(), read);
}

/// The stated roots dropped and the projects passed over are read by project, in the order of the projects, each root dropped in the order stated, and each root with the source that its project gives it.
///
/// Scenario: what is found is written out: the top, rooted at itself, inferred, which drops `gone` and then `none`; `a`, passed over for an invalid file, rooted at itself; `b`, rooted at `b/src`, stated, which drops `lost`; and `c`, passed over for a form not read, rooted at `c/src`.
///
/// Expected behavior:
/// - the stated roots dropped are `gone` and then `none`, of the top, and then `lost`, of `b`;
/// - the projects passed over are `a`, for an invalid file, and then `c`, for a form not read;
/// - the roots are the top and `a`, inferred; `b/src`, stated by `b/pyproject.toml`; and `c/src`, inferred.
#[test]
fn the_roots_dropped_and_the_projects_passed_over_are_read_in_the_order_of_the_projects() {
    let found = Found::Projects(vec![
        at(".", inferring(&["."], &["gone", "none"])),
        at("a", passing(&["a"], Why::Invalid)),
        at("b", stating("b/src", &[], &["lost"])),
        at("c", passing(&["c/src"], Why::NotRead)),
    ]);

    let (dropped, passed, roots) = (found.dropped(), found.passed(), found.roots());

    let of = |project: &str, root: &str| Dropped {
        project: project.to_owned(),
        root: root.to_owned(),
        judged: root.to_owned(),
    };
    let over = |project: &str, why| Passed {
        project: project.to_owned(),
        why,
    };
    assert_eq!(dropped, [of(".", "gone"), of(".", "none"), of("b", "lost")]);
    assert_eq!(passed, [over("a", Why::Invalid), over("c", Why::NotRead)]);
    let expected = [
        root(".", Source::Inferred),
        root("a", Source::Inferred),
        root("b/src", by("b/pyproject.toml")),
        root("c/src", Source::Inferred),
    ];
    assert_eq!(roots, expected);
}

/// A folder that is written twice in what is found, which finding roots never writes, is read as one root, at its first place and with the source that it has there.
///
/// Scenario: two values are written out. The roots `a`, `b`, `a` again and `c`, as given. And three projects: the top, rooted at `x`, `y` and `x` again, stated; `p`, rooted at `y`, inferred; and `q`, rooted at `z`, inferred.
///
/// Expected behavior:
/// - the roots read from the first are `a`, `b` and `c`, each given;
/// - the roots read from the second are `x` and `y`, each stated by `pyproject.toml`, and `z`, inferred.
#[test]
fn a_folder_written_twice_is_read_as_one_root_at_its_first_place() {
    let given = Found::Given(owned(&["a", "b", "a", "c"]));
    let projects = Found::Projects(vec![
        at(".", stating("x", &["y", "x"], &[])),
        at("p", inferring(&["y"], &[])),
        at("q", inferring(&["z"], &[])),
    ]);

    let (first, second) = (given.roots(), projects.roots());

    assert_eq!(
        first,
        ["a", "b", "c"].map(|folder| root(folder, Source::Given))
    );
    let expected = [
        root("x", by("pyproject.toml")),
        root("y", by("pyproject.toml")),
        root("z", Source::Inferred),
    ];
    assert_eq!(second, expected);
}
