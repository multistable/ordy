// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of the list by project and of the two totals of the standard library: an entry as it is published, each list bounded, the words of a form that is not read cut as a text is, and the totals counted past the packages named.

use super::AT;
use crate::engine::{Asked, InMemory};
use crate::profile::{
    Dropped, Files, Imports, Passed, Profile, Project, Root, Roots, Source, Unread, Why,
};
use crate::spell::profile;

/// Returns the root `folder`, inferred.
fn inferred(folder: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Inferred,
    }
}

/// Returns the published profile of the current folder, for which an engine in memory holds a profile with `roots`.
fn published(roots: Roots) -> formats::Profile {
    let held = Profile::working([0; 32], Files::default(), Vec::new(), Unread::default())
        .with_roots(roots);
    let engine = InMemory::new().with_profile(".", held);
    profile(&engine, &Asked::here(), AT).unwrap()
}

/// A project is spelled with its file, its own roots, each written as a root is, the roots that it dropped, each written as a root dropped is, and, where it was passed over, why with its words; the top that holds no file is spelled without one.
///
/// Scenario: an engine in memory holds, for the current folder, a profile whose list by project is given out of its order: the project of `lib/pyproject.toml`, passed over for a form that is not read, its backend being `maturin`, with `lib/src`, inferred; the project of `app/pyproject.toml`, which is rooted at `app/src`, stated by its file, and dropped `app/data`, judged by `app/data/assets`, and `app/gone`; and the top, which holds no file and is rooted at the top, inferred. The profile of the current folder is asked.
///
/// Expected behavior:
/// - the published list by project is exactly the value below: the top first, with no `file`; then `app`'s project and `lib`'s, in the order of their folders; each with `used` and `dropped` as bounded lists; the root dropped by a path judged with its `judged`; and `lib`'s with `why` and `detail` after its lists.
#[test]
fn a_project_is_spelled_with_its_roots_its_roots_dropped_and_why_it_was_passed_over() {
    let form = Why::Form("the build backend `maturin` is not read".to_owned());
    let dropped = |folder: &str, judged: Option<&str>| Dropped {
        folder: folder.to_owned(),
        file: "app/pyproject.toml".to_owned(),
        judged: judged.map(str::to_owned),
    };
    let stated = Root {
        folder: "app/src".to_owned(),
        source: Source::Stated("app/pyproject.toml".to_owned()),
    };
    let roots = Roots::new(Vec::new(), Vec::new()).with_by_project([
        Project {
            file: Some("lib/pyproject.toml".to_owned()),
            used: vec![inferred("lib/src")],
            dropped: Vec::new(),
            why: Some(form),
        },
        Project {
            file: Some("app/pyproject.toml".to_owned()),
            used: vec![stated],
            dropped: vec![
                dropped("app/data", Some("app/data/assets")),
                dropped("app/gone", None),
            ],
            why: None,
        },
        Project {
            file: None,
            used: vec![inferred(".")],
            dropped: Vec::new(),
            why: None,
        },
    ]);

    let spelled = published(roots).value();

    assert_eq!(
        spelled["roots"]["by_project"].to_string(),
        r#"{"count":3,"total":3,"truncated":false,"projects":[{"used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":".","source":"inferred"}]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]}},{"file":"app/pyproject.toml","used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"app/src","source":"stated","file":"app/pyproject.toml"}]},"dropped":{"count":2,"total":2,"truncated":false,"roots":[{"folder":"app/data","file":"app/pyproject.toml","judged":"app/data/assets"},{"folder":"app/gone","file":"app/pyproject.toml"}]}},{"file":"lib/pyproject.toml","used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"lib/src","source":"inferred"}]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"why":"form","detail":"the build backend `maturin` is not read"}]}"#
    );
}

/// The list by project names its first 100 projects, and each project's own lists their first 100 roots, each truncated only where it counts more.
///
/// Scenario: an engine in memory holds a profile whose list by project counts 101 projects, `p000` to `p100`, each with its inferred root, the first of which, `p000`, also drops 101 roots, `p000/d000` to `p000/d100`, stated by its file. The profile of the current folder is asked.
///
/// Expected behavior:
/// - the list by project states the total 101, names 100 projects, the first `p000/pyproject.toml` and the last `p099/pyproject.toml`, and is truncated;
/// - the first project's roots dropped state the total 101, name 100, the last `p000/d099`, and are truncated;
/// - its roots given state the total 1 and are not truncated.
#[test]
fn a_list_by_project_of_101_names_its_first_100_and_so_does_a_project_s_own_list() {
    let many: Vec<Dropped> = (0..101)
        .map(|at| Dropped {
            folder: format!("p000/d{at:03}"),
            file: "p000/pyproject.toml".to_owned(),
            judged: None,
        })
        .collect();
    let projects = (0..101).map(|at| Project {
        file: Some(format!("p{at:03}/pyproject.toml")),
        used: vec![inferred(&format!("p{at:03}"))],
        dropped: if at == 0 { many.clone() } else { Vec::new() },
        why: None,
    });

    let spelled = published(Roots::new(Vec::new(), Vec::new()).with_by_project(projects)).value();

    let list = &spelled["roots"]["by_project"];
    let named = list["projects"].as_array().unwrap();
    assert_eq!(list["count"], 100);
    assert_eq!(list["total"], 101);
    assert_eq!(list["truncated"], true);
    assert_eq!(named.len(), 100);
    assert_eq!(named[0]["file"], "p000/pyproject.toml");
    assert_eq!(named[99]["file"], "p099/pyproject.toml");
    let dropped = &named[0]["dropped"];
    assert_eq!(dropped["count"], 100);
    assert_eq!(dropped["total"], 101);
    assert_eq!(dropped["truncated"], true);
    assert_eq!(dropped["roots"][99]["folder"], "p000/d099");
    assert_eq!(named[0]["used"]["total"], 1);
    assert_eq!(named[0]["used"]["truncated"], false);
}

/// A project's own roots are spelled each in the order that the project has them, and past 100 the list names the first 100 and counts them all.
///
/// Scenario: an engine in memory holds a profile whose one project, of `pyproject.toml`, has 130 roots, each stated by its file: `zeta`, `alpha` and `mid`, in that order, and then `k000` to `k126`. The profile of the current folder is asked.
///
/// Expected behavior:
/// - the project's `used` states the total 130, names 100 roots and is truncated;
/// - its first three roots are `zeta`, `alpha` and `mid`, in that order, each `stated` with the file `pyproject.toml`;
/// - its last root named is `k096`.
#[test]
fn a_project_s_own_roots_are_spelled_in_their_order_and_named_to_the_hundredth() {
    let stated = |folder: String| Root {
        folder,
        source: Source::Stated("pyproject.toml".to_owned()),
    };
    let first = ["zeta", "alpha", "mid"].map(str::to_owned);
    let rest = (0..127).map(|at| format!("k{at:03}"));
    let project = Project {
        file: Some("pyproject.toml".to_owned()),
        used: first.into_iter().chain(rest).map(stated).collect(),
        dropped: Vec::new(),
        why: None,
    };

    let spelled = published(Roots::new(Vec::new(), Vec::new()).with_by_project([project])).value();

    let used = &spelled["roots"]["by_project"]["projects"][0]["used"];
    assert_eq!(used["total"], 130);
    assert_eq!(used["count"], 100);
    assert_eq!(used["roots"].as_array().map(Vec::len), Some(100));
    assert_eq!(used["truncated"], true);
    let root = |folder: &str| {
        format!(r#"{{"folder":"{folder}","source":"stated","file":"pyproject.toml"}}"#)
    };
    let first: Vec<String> = (0..3).map(|at| used["roots"][at].to_string()).collect();
    assert_eq!(first, [root("zeta"), root("alpha"), root("mid")]);
    assert_eq!(used["roots"][99].to_string(), root("k096"));
}

/// The words of a form that is not read are carried no longer than their first 128 characters, among the projects passed over and in the list by project alike.
///
/// Scenario: an engine in memory holds a profile whose one project, `lib/pyproject.toml`, is passed over for a form that is not read, with words of 200 letters `y`, both among the projects passed over and in the list by project. The profile of the current folder is asked.
///
/// Expected behavior:
/// - the project passed over carries the `why` `form` and, as its `detail`, 128 letters `y` and the mark of a cut;
/// - the project of the list by project carries the same two.
#[test]
fn the_words_of_a_form_that_is_not_read_are_cut_as_a_text_is() {
    let form = Why::Form("y".repeat(200));
    let passed = Passed {
        file: "lib/pyproject.toml".to_owned(),
        why: form.clone(),
    };
    let listed = Project {
        file: Some("lib/pyproject.toml".to_owned()),
        used: vec![inferred("lib")],
        dropped: Vec::new(),
        why: Some(form),
    };

    let spelled = published(Roots::new(Vec::new(), [passed]).with_by_project([listed])).value();

    let cut = format!("{}…", "y".repeat(128));
    let flat = &spelled["roots"]["passed_over"]["projects"][0];
    let by_project = &spelled["roots"]["by_project"]["projects"][0];
    assert_eq!(flat["why"], "form");
    assert_eq!(flat["detail"], cut.as_str());
    assert_eq!(by_project["why"], "form");
    assert_eq!(by_project["detail"], cut.as_str());
}

/// The two totals of the standard library are spelled under the external imports, and count the packages that the list does not name.
///
/// Scenario: an engine in memory holds a profile of 203 statements into 103 external packages: `p000` to `p099`, each named by 2 statements, and `json`, `os` and `sys`, each named by 1; 3 statements name a package of the standard library. The profile of the current folder is asked.
///
/// Expected behavior:
/// - the list of packages states the total 103, names the first 100, none of them of the standard library, and is truncated;
/// - `standard_library` is exactly `{"packages":3,"statements":3}`, standing after the list.
#[test]
fn the_two_totals_of_the_standard_library_count_the_packages_past_the_hundredth() {
    let others = (0..100).map(|at| (format!("p{at:03}"), 2));
    let library = ["json", "os", "sys"].map(|name| (name.to_owned(), 1));
    let imports = Imports::new(203, others.chain(library), 0, 0).with_standard_library(3);
    let held = Profile::working([0; 32], Files::default(), Vec::new(), Unread::default())
        .with_imports(imports);
    let engine = InMemory::new().with_profile(".", held);

    let spelled = profile(&engine, &Asked::here(), AT).unwrap().value();

    let external = &spelled["imports"]["external"];
    let named = external["packages"]["names"].as_array().unwrap();
    assert_eq!(external["packages"]["total"], 103);
    assert_eq!(named.len(), 100);
    assert_eq!(external["packages"]["truncated"], true);
    assert!(
        named
            .iter()
            .all(|package| package["standard_library"] == false)
    );
    assert_eq!(
        external["standard_library"].to_string(),
        r#"{"packages":3,"statements":3}"#
    );
    let keys: Vec<&String> = external.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["statements", "packages", "standard_library"]);
}
