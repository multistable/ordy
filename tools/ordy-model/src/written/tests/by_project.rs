// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what finding roots gives: the roots as given, each project with how it is rooted, a root that a project states more than once and drops, a root that two projects give, the three lists read from it, and a folder written twice, against 1.16 to 1.20 and 1.32 of `docs/spec/graph.md`.

use crate::written::{
    Dropped, Found, Passed, Root, Rooted, Source, StatedRoot, States, TOP, Why, roots,
};

use super::{itself, owned, project, stated};

/// Returns the root `folder`, of the source `source`.
fn root(folder: &str, source: Source) -> Root {
    Root {
        folder: folder.to_owned(),
        source,
    }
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

/// Where roots are given, what is found is those roots, in the order given and each once, and no project (1.16).
///
/// Scenario: the codebase holds `lib/a.py`, `src/shop/__init__.py` and `tools/gen.py`, under a project at the top that states the root `src`, and a project at `lib` whose file is invalid. Its roots are found with `tools`, `lib`, the top, `tools` again and `src` given.
///
/// Expected behavior:
/// - what is found is the roots given, `tools`, `lib`, the top and then `src`, `tools` once at its first place, and no project;
/// - the roots read from it are those four in that order, each given;
/// - no stated root is dropped, and no project is passed over.
#[test]
fn roots_that_are_given_are_kept_in_the_order_given_each_once_and_no_project_is_kept() {
    let files = owned(&["lib/a.py", "src/shop/__init__.py", "tools/gen.py"]);
    let projects = [
        project(TOP, States::Roots(itself(&["src"]))),
        project("lib", States::Invalid),
    ];
    let given = owned(&["tools", "lib", TOP, "tools", "src"]);

    let found = roots(&files, &given, &projects).unwrap();

    let kept = ["tools", "lib", TOP, "src"];
    assert_eq!(found, Found::Given(owned(&kept)));
    assert_eq!(
        found.roots(),
        kept.map(|folder| root(folder, Source::Given))
    );
    assert_eq!((found.dropped(), found.passed()), (Vec::new(), Vec::new()));
}

/// Where no root is given, each project is kept, the top first and then in the order of their paths, with how it is rooted: at the roots that it states, in the order stated, at those inferred, or passed over (1.17 to 1.19, 1.32).
///
/// Scenario: the codebase holds `-old/a.py`, `main.py`, `packages/alpha/app/m.py`, `packages/alpha/lib/x.py`, `packages/alpha/src/alpha/__init__.py`, `packages/beta/b.py` and `tools/src/gen.py`. Its projects are given in an order that is neither that of their paths nor its reverse: `packages/beta`, whose file is invalid; `-old`, which states nothing; `tools`, whose file is of a form not read; and `packages/alpha`, which states `packages/alpha/src`, `packages/alpha/gone`, `packages/alpha/src` again, `packages/alpha/lib` and `packages/alpha/app`. The top is given as no project.
///
/// Expected behavior:
/// - the projects stand the top first, then `-old`, `packages/alpha`, `packages/beta` and `tools`, and the top is kept though it was not given;
/// - the top and `-old` are each rooted at their own folder, inferred, and drop nothing;
/// - `packages/alpha` is rooted at `packages/alpha/src`, `packages/alpha/lib` and then `packages/alpha/app`, in the order stated and `src` once, and drops `packages/alpha/gone`;
/// - `packages/beta` is passed over for an invalid file, rooted at its own folder;
/// - `tools` is passed over for a form not read, rooted at its own folder and then `tools/src`, inferred.
#[test]
fn each_project_is_kept_in_the_order_of_its_path_with_how_it_is_rooted() {
    let files = owned(&[
        "-old/a.py",
        "main.py",
        "packages/alpha/app/m.py",
        "packages/alpha/lib/x.py",
        "packages/alpha/src/alpha/__init__.py",
        "packages/beta/b.py",
        "tools/src/gen.py",
    ]);
    let alpha = [
        "packages/alpha/src",
        "packages/alpha/gone",
        "packages/alpha/src",
        "packages/alpha/lib",
        "packages/alpha/app",
    ];
    let projects = [
        project("packages/beta", States::Invalid),
        project("-old", States::Nothing),
        project("tools", States::NotRead),
        project("packages/alpha", States::Roots(itself(&alpha))),
    ];

    let found = roots(&files, &[], &projects);

    let stated = stating(
        "packages/alpha/src",
        &["packages/alpha/lib", "packages/alpha/app"],
        &["packages/alpha/gone"],
    );
    let expected = vec![
        at(TOP, inferring(&[TOP], &[])),
        at("-old", inferring(&["-old"], &[])),
        at("packages/alpha", stated),
        at("packages/beta", passing(&["packages/beta"], Why::Invalid)),
        at("tools", passing(&["tools", "tools/src"], Why::NotRead)),
    ];
    assert_eq!(found, Ok(Found::Projects(expected)));
}

/// A root that a project states more than once with one path judged, and that holds no file there, is dropped once for that path, at its first place in the order stated (1.32).
///
/// Scenario: the codebase holds `web/app.py` and `core/src/base.py`. The project `web` states `gen` judged by `gen/stubs`, `web`, `gen` judged by `gen/stubs` again, `gen` judged by `gen/proto`, `past` and `past` again; the project `core` states `vendor` twice.
///
/// Expected behavior:
/// - `core` is rooted at its own folder and then `core/src`, inferred, and drops `vendor` once;
/// - `web` is rooted at `web`, stated, and drops `gen` for `gen/stubs`, `gen` for `gen/proto` and `past`, each once;
/// - the stated roots dropped, read from it, are those four, `core`'s and then `web`'s, each with its project and its path judged.
#[test]
fn a_root_stated_more_than_once_with_one_path_judged_is_dropped_once_for_it() {
    let files = owned(&["web/app.py", "core/src/base.py"]);
    let by = |root: &str, judged: &str| StatedRoot::judged_by(root, judged).unwrap();
    let own = StatedRoot::itself;
    let again = vec![
        by("gen", "gen/stubs"),
        own("web"),
        by("gen", "gen/stubs"),
        by("gen", "gen/proto"),
        own("past"),
        own("past"),
    ];
    let projects = [
        project("web", States::Roots(again)),
        project("core", States::Roots(itself(&["vendor", "vendor"]))),
    ];

    let found = roots(&files, &[], &projects).unwrap();

    let once = Rooted::Stated {
        root: "web".to_owned(),
        more: Vec::new(),
        dropped: vec![by("gen", "gen/stubs"), by("gen", "gen/proto"), own("past")],
    };
    let expected = vec![
        at(TOP, inferring(&[TOP], &[])),
        at("core", inferring(&["core", "core/src"], &["vendor"])),
        at("web", once),
    ];
    assert_eq!(found, Found::Projects(expected));
    let of = |project: &str, root: &str, judged: &str| Dropped {
        project: project.to_owned(),
        root: root.to_owned(),
        judged: judged.to_owned(),
    };
    let dropped = [
        of("core", "vendor", "vendor"),
        of("web", "gen", "gen/stubs"),
        of("web", "gen", "gen/proto"),
        of("web", "past", "past"),
    ];
    assert_eq!(found.dropped(), dropped);
}

/// A project is rooted at each root that it gives, also at one that an earlier project gives, and the codebase holds that root once, at its first place (1.20).
///
/// Scenario: the codebase holds `common/kit.py` and `svc/x.py`. The top states `common`; the project `svc` states `common` and then `svc`; and the project `common` states nothing.
///
/// Expected behavior:
/// - the top is rooted at `common`, stated; `common` at its own folder, inferred; and `svc` at `common` and then `svc`, stated: each keeps the root though an earlier project gives it;
/// - the roots read from it are `common`, stated by `pyproject.toml`, and then `svc`, stated by `svc/pyproject.toml`: `common` once, with the source that it has at its first place.
#[test]
fn a_project_is_rooted_at_a_root_that_an_earlier_project_gives_and_the_codebase_holds_it_once() {
    let files = owned(&["common/kit.py", "svc/x.py"]);
    let projects = [
        project("svc", States::Roots(itself(&["common", "svc"]))),
        project("common", States::Nothing),
        project(TOP, States::Roots(itself(&["common"]))),
    ];

    let found = roots(&files, &[], &projects).unwrap();

    let expected = vec![
        at(TOP, stating("common", &[], &[])),
        at("common", inferring(&["common"], &[])),
        at("svc", stating("common", &["svc"], &[])),
    ];
    assert_eq!(found, Found::Projects(expected));
    let read = [
        stated("common", "pyproject.toml"),
        stated("svc", "svc/pyproject.toml"),
    ];
    assert_eq!(found.roots(), read);
}

/// The stated roots dropped and the projects passed over are read by project, in the order of the projects, each root dropped in the order stated, and each root with the source that its project gives it (1.16, 1.19, 1.32).
///
/// Scenario: what is found is written out: the top, rooted at itself, inferred, which drops `gone` and then `none`; `a`, passed over for an invalid file, rooted at itself; `b`, rooted at `b/src`, stated, which drops `lost`; and `c`, passed over for a form not read, rooted at itself and then `c/src`.
///
/// Expected behavior:
/// - the stated roots dropped are `gone` and then `none`, of the top, and then `lost`, of `b`;
/// - the projects passed over are `a`, for an invalid file, and then `c`, for a form not read;
/// - the roots are the top and `a`, inferred; `b/src`, stated by `b/pyproject.toml`; and `c` and then `c/src`, inferred.
#[test]
fn the_roots_dropped_and_the_projects_passed_over_are_read_in_the_order_of_the_projects() {
    let found = Found::Projects(vec![
        at(TOP, inferring(&[TOP], &["gone", "none"])),
        at("a", passing(&["a"], Why::Invalid)),
        at("b", stating("b/src", &[], &["lost"])),
        at("c", passing(&["c", "c/src"], Why::NotRead)),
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
    assert_eq!(dropped, [of(TOP, "gone"), of(TOP, "none"), of("b", "lost")]);
    assert_eq!(passed, [over("a", Why::Invalid), over("c", Why::NotRead)]);
    let expected = [
        root(TOP, Source::Inferred),
        root("a", Source::Inferred),
        stated("b/src", "b/pyproject.toml"),
        root("c", Source::Inferred),
        root("c/src", Source::Inferred),
    ];
    assert_eq!(roots, expected);
}

/// A folder that is written twice in what is found, which finding roots never writes, is read as one root, at its first place and with the source that it has there (1.20).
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
        at(TOP, stating("x", &["y", "x"], &[])),
        at("p", inferring(&["y"], &[])),
        at("q", inferring(&["z"], &[])),
    ]);

    let (first, second) = (given.roots(), projects.roots());

    assert_eq!(
        first,
        ["a", "b", "c"].map(|folder| root(folder, Source::Given))
    );
    let expected = [
        stated("x", "pyproject.toml"),
        stated("y", "pyproject.toml"),
        root("z", Source::Inferred),
    ];
    assert_eq!(second, expected);
}
