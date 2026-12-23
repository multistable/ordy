// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the path judged for a stated root, against 1.32 of `docs/spec/graph.md`: a root judged by a package under it, by a package of one file, by several packages, and a root that is itself the path of a file.

use crate::written::{Dropped, Found, Root, Rooted, Source, StatedRoot, States, TOP, roots};

use super::{owned, project, stated};

/// Returns the root `root` as a file states it, with `judged` as the path judged for it.
fn by(root: &str, judged: &str) -> StatedRoot {
    StatedRoot::judged_by(root, judged).expect("a path judged at or under its root")
}

/// What the top's project gives where it is the one project: how it is rooted, the roots dropped, and the codebase's roots.
type Top = (Rooted, Vec<Dropped>, Vec<Root>);

/// Returns what the top's project gives where its file states `stated` in a codebase of `files`.
fn top_of(files: &[&str], stated: Vec<StatedRoot>) -> Top {
    let found = roots(&owned(files), &[], &[project(TOP, States::Roots(stated))]).unwrap();
    let (dropped, listed) = (found.dropped(), found.roots());
    match found {
        Found::Projects(mut projects) if projects.len() == 1 => {
            (projects.remove(0).1, dropped, listed)
        }
        other @ (Found::Projects(_) | Found::Given(_)) => panic!("{other:?}"),
    }
}

/// Returns the top as the one root, inferred.
fn the_top() -> Vec<Root> {
    vec![Root {
        folder: TOP.to_owned(),
        source: Source::Inferred,
    }]
}

/// Returns the root `root` of the top's project, dropped with `judged` as the path judged for it.
fn dropped(root: &str, judged: &str) -> Dropped {
    Dropped {
        project: TOP.to_owned(),
        root: root.to_owned(),
        judged: judged.to_owned(),
    }
}

/// A root judged by a path under it is a root where a file stands under that path, and is dropped where none does, though a file stands under the root itself.
///
/// Scenario: the codebase holds `data/tool.py` and `lib/shop/cart.py`. The top's file states `data`, judged by `data/assets`, under which no file stands, and then `lib`, judged by `lib/shop`.
///
/// Expected behavior:
/// - the project is rooted at `lib`, stated, and drops `data` with `data/assets` as the path judged;
/// - the roots are `lib` alone, stated by `pyproject.toml`: `data` is none, though `data/tool.py` stands under it;
/// - the root dropped is `data`, of the top, judged by `data/assets`.
#[test]
fn a_root_judged_by_a_path_under_it_is_dropped_where_that_path_holds_no_file() {
    let files = ["data/tool.py", "lib/shop/cart.py"];
    let states = vec![by("data", "data/assets"), by("lib", "lib/shop")];

    let (rooted, lost, listed) = top_of(&files, states);

    assert_eq!(
        rooted,
        Rooted::Stated {
            root: "lib".to_owned(),
            more: Vec::new(),
            dropped: vec![by("data", "data/assets")],
        }
    );
    assert_eq!(listed, [stated("lib", "pyproject.toml")]);
    assert_eq!(lost, [dropped("data", "data/assets")]);
}

/// A path judged that is one file holds a file where the codebase holds that file; a root that is judged by itself holds one only where a file stands under it.
///
/// Scenario: the codebase holds `lib/one.py` and `app.py`. Three files of the top are read: one states `lib`, judged by `lib/one.py`; one states `lib`, judged by `lib/two.py`, which is not there; and one states `app.py`, judged by itself, the path of a file under which nothing stands.
///
/// Expected behavior:
/// - the first is rooted at `lib`, stated, and drops nothing;
/// - the second is rooted at the top, inferred, and drops `lib`, judged by `lib/two.py`;
/// - the third is rooted at the top, inferred, and drops `app.py`: a root is a folder, and the path of a file holds none.
#[test]
fn a_path_judged_that_is_one_file_holds_a_file_where_the_codebase_holds_it() {
    let files = ["lib/one.py", "app.py"];

    let held = top_of(&files, vec![by("lib", "lib/one.py")]);
    let absent = top_of(&files, vec![by("lib", "lib/two.py")]);
    let a_file = top_of(&files, vec![StatedRoot::itself("app.py")]);

    let stated_at = |root: &str| Rooted::Stated {
        root: root.to_owned(),
        more: Vec::new(),
        dropped: Vec::new(),
    };
    let inferred = |lost: StatedRoot| Rooted::Inferred {
        roots: vec![TOP.to_owned()],
        dropped: vec![lost],
    };
    let by_the_file = vec![stated("lib", "pyproject.toml")];
    assert_eq!(held, (stated_at("lib"), Vec::new(), by_the_file));
    assert_eq!(
        absent,
        (
            inferred(by("lib", "lib/two.py")),
            vec![dropped("lib", "lib/two.py")],
            the_top()
        )
    );
    assert_eq!(
        a_file,
        (
            inferred(StatedRoot::itself("app.py")),
            vec![dropped("app.py", "app.py")],
            the_top()
        )
    );
}

/// A root stated with several paths judged is a root where any of them holds a file, once, and is dropped once for each where none does.
///
/// Scenario: the codebase holds `lib/b/x.py` and `src/other.py`. The top's file states `lib`, judged by `lib/a`; `src`, judged by `src/a`; `lib`, judged by `lib/b`; and `src`, judged by `src/b`. Under `lib/b` alone a file stands.
///
/// Expected behavior:
/// - the project is rooted at `lib`, once, though `lib/a` holds no file: `lib/b` does;
/// - `src` is dropped twice, judged by `src/a` and then by `src/b`, in the order stated, though `src/other.py` stands under it;
/// - the roots are `lib` alone.
#[test]
fn a_root_with_several_paths_judged_is_a_root_where_any_of_them_holds_a_file() {
    let files = ["lib/b/x.py", "src/other.py"];
    let states = vec![
        by("lib", "lib/a"),
        by("src", "src/a"),
        by("lib", "lib/b"),
        by("src", "src/b"),
    ];

    let (rooted, lost, listed) = top_of(&files, states);

    assert_eq!(
        rooted,
        Rooted::Stated {
            root: "lib".to_owned(),
            more: Vec::new(),
            dropped: vec![by("src", "src/a"), by("src", "src/b")],
        }
    );
    assert_eq!(lost, [dropped("src", "src/a"), dropped("src", "src/b")]);
    assert_eq!(listed, [stated("lib", "pyproject.toml")]);
}

/// A project each of whose stated roots is dropped by the path judged for it is rooted where its roots are inferred, among them the folder dropped, and is not passed over.
///
/// Scenario: the codebase holds `src/app.py`. The top's file states `src`, judged by `src/gone`, under which no file stands.
///
/// Expected behavior:
/// - the project is rooted at the top and then `src`, inferred and not passed over, and drops `src`, judged by `src/gone`;
/// - the roots are the top and then `src`, inferred.
#[test]
fn a_project_whose_one_root_is_dropped_by_its_path_judged_is_rooted_where_inferred() {
    let files = ["src/app.py"];
    let states = vec![by("src", "src/gone")];

    let (rooted, lost, listed) = top_of(&files, states);

    assert_eq!(
        rooted,
        Rooted::Inferred {
            roots: vec![TOP.to_owned(), "src".to_owned()],
            dropped: vec![by("src", "src/gone")],
        }
    );
    assert_eq!(lost, [dropped("src", "src/gone")]);
    let inferred = |folder: &str| Root {
        folder: folder.to_owned(),
        source: Source::Inferred,
    };
    assert_eq!(listed, [inferred(TOP), inferred("src")]);
}

/// A stated root is made only with a path judged that is the root itself or a path under it (1.32).
///
/// Scenario: a stated root is asked for with the root `libs/auth` and, in turn, the path judged `libs/auth`, `libs/auth/tokens`, `libs`, `libs/authz`, `libs/auth/../crypto`, `libs/auth/.` and `auth`; and with the top as the root and, in turn, the top, `tokens/jwt.py`, `../tokens` and `tokens/`.
///
/// Expected behavior:
/// - under `libs/auth`, the value is made for the root itself, equal to the root judged by itself, and for `libs/auth/tokens`, each giving back its root and its path judged;
/// - under `libs/auth`, none is made for the folder above it, for a folder beside it whose name begins with its own, for a path that climbs, for a path with a part `.` or for a path that leaves out the root's first part;
/// - under the top, the value is made for the top and for `tokens/jwt.py`, and none for `../tokens` or for `tokens/`.
#[test]
fn a_stated_root_is_made_only_with_a_path_judged_at_or_under_it() {
    let made = StatedRoot::judged_by;

    let own = made("libs/auth", "libs/auth").unwrap();
    let folder = made("libs/auth", "libs/auth/tokens").unwrap();
    assert_eq!(own, StatedRoot::itself("libs/auth"));
    assert_eq!((own.root(), own.judged()), ("libs/auth", "libs/auth"));
    assert_eq!(
        (folder.root(), folder.judged()),
        ("libs/auth", "libs/auth/tokens")
    );

    let outside = [
        "libs",
        "libs/authz",
        "libs/auth/../crypto",
        "libs/auth/.",
        "auth",
    ];
    for judged in outside {
        assert_eq!(made("libs/auth", judged), None, "{judged}");
    }

    assert_eq!(made(TOP, TOP), Some(StatedRoot::itself(TOP)));
    assert_eq!(
        made(TOP, "tokens/jwt.py").map(|top| top.judged().to_owned()),
        Some("tokens/jwt.py".to_owned())
    );
    for judged in ["../tokens", "tokens/"] {
        assert_eq!(made(TOP, judged), None, "{judged}");
    }
}
