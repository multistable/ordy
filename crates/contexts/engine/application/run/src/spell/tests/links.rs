// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of what a codebase holds through its tree's links: each link left out with why, the mark of a reading cut at the bound, the files at paths through links, the names that several files bear, a `pyproject.toml` that founds no project, and the refusal of entries that are no tree's.

use formats::Code;

use super::AT;
use crate::engine::{Asked, InMemory, Unanswered};
use crate::profile::{
    Files, Imports, LeftOut, NotThrough, Passed, Profile, Project, Root, Roots, Source, Unread, Why,
};
use crate::spell::profile;

/// Each link left out is spelled with its path and its why, the reading cut at the bound with its mark, and the files at paths through links and the names that several files bear with their counts.
///
/// Scenario: an engine in memory holds, for the current folder, a profile of 5 source files and 2 test files, 3 of them at paths through links; whose statements name nothing outside it, and 2 of whose module names several files bear; with four links left out, one for each why, given out of their order, `venv` as leading outside, `self` as a loop, `late` as past the bound and `gone` as leading to nothing; and cut at the bound. The profile is asked.
///
/// Expected behavior:
/// - `files` is exactly `{"source":5,"test":2,"through_links":3}`;
/// - `imports.several` is exactly `{"names":2}`;
/// - `unread.left_out.links` is exactly the value below, each link with its `path` and its `why`, in the order of the paths;
/// - `unread.cut_at_bound` is `true`, and the published profile reads back by the format's reader.
#[test]
fn what_stands_through_links_and_each_link_left_out_are_spelled_with_their_counts_and_whys() {
    let links = [
        ("venv", NotThrough::Outside),
        ("self", NotThrough::Loop),
        ("late", NotThrough::Bound),
        ("gone", NotThrough::Nothing),
    ]
    .map(|(path, why)| (path.to_owned(), why));
    let unread = Unread::new(Vec::new(), Vec::new())
        .with_left_out(LeftOut::new(links, Vec::new(), Vec::new()))
        .cut_at_the_bound();
    let files = Files {
        source: 5,
        test: 2,
        through_links: 3,
    };
    let held = Profile::working([0; 32], files, Vec::new(), unread)
        .with_imports(Imports::new(0, Vec::new(), 0, 0).with_several(2));
    let engine = InMemory::new().with_profile(".", held);

    let value = profile(&engine, &Asked::here(), AT).unwrap().value();

    assert_eq!(
        value["files"].to_string(),
        r#"{"source":5,"test":2,"through_links":3}"#
    );
    assert_eq!(value["imports"]["several"].to_string(), r#"{"names":2}"#);
    assert_eq!(
        value["unread"]["left_out"]["links"].to_string(),
        r#"{"count":4,"total":4,"truncated":false,"links":[{"path":"gone","why":"nothing"},{"path":"late","why":"bound"},{"path":"self","why":"loop"},{"path":"venv","why":"outside"}]}"#
    );
    assert_eq!(value["unread"]["cut_at_bound"].to_string(), "true");
    assert!(formats::Profile::read(&value).is_ok());
}

/// A `pyproject.toml` at a path through a link is spelled among what was passed over and in the list by project, with the why `link` and the path at which the tree lists the file, written whole.
///
/// Scenario: an engine in memory holds, for the current folder, a profile whose one root is the top, inferred, of the top that holds no file, and which keeps `pyproject.toml`, at the path of a link at the top, as passed over for standing at a path through a link, the tree listing the file at a path of 200 characters, `conf/` and 195 times `c`; the list by project is given with that entry before the top. The profile is asked.
///
/// Expected behavior:
/// - `roots.passed_over` names the file once, with `why` `link` and `listed_at` the whole path, and no `detail`;
/// - the list by project names the top first, with no `file`, and then the file, with no root, `why` `link` and the same `listed_at`;
/// - the published profile reads back by the format's reader.
#[test]
fn a_pyproject_toml_at_a_path_through_a_link_is_spelled_with_where_the_tree_lists_it() {
    let listed_at = format!("conf/{}", "c".repeat(195));
    let top = Root {
        folder: ".".to_owned(),
        source: Source::Inferred,
    };
    let entry = |file: Option<&str>, used: Vec<Root>, why: Option<Why>| Project {
        file: file.map(str::to_owned),
        used,
        dropped: Vec::new(),
        why,
    };
    let link = || Why::Link(listed_at.clone());
    let passed = Passed {
        file: "pyproject.toml".to_owned(),
        why: link(),
    };
    let roots = Roots::new(vec![top.clone()], [passed]).with_by_project([
        entry(Some("pyproject.toml"), Vec::new(), Some(link())),
        entry(None, vec![top], None),
    ]);
    let held = Profile::working([0; 32], Files::default(), Vec::new(), Unread::default())
        .with_roots(roots);
    let engine = InMemory::new().with_profile(".", held);

    let value = profile(&engine, &Asked::here(), AT).unwrap().value();

    let written = format!(r#"{{"file":"pyproject.toml","why":"link","listed_at":"{listed_at}"}}"#);
    assert_eq!(
        value["roots"]["passed_over"]["projects"].to_string(),
        format!("[{written}]")
    );
    let empty = r#"{"count":0,"total":0,"truncated":false,"roots":[]}"#;
    assert_eq!(
        value["roots"]["by_project"]["projects"].to_string(),
        format!(
            r#"[{{"used":{{"count":1,"total":1,"truncated":false,"roots":[{{"folder":".","source":"inferred"}}]}},"dropped":{empty}}},{{"file":"pyproject.toml","used":{empty},"dropped":{empty},"why":"link","listed_at":"{listed_at}"}}]"#
        )
    );
    assert!(formats::Profile::read(&value).is_ok());
}

/// Entries that are no tree's are spelled as the refusal `not_a_tree`, with the folder as it was asked, the path that the engine names, and which of the two it is.
///
/// Scenario: an engine in memory answers `t` as a tree that lists `pkg/core.py` twice, and `b` as one that lists a path of 200 times `p` beneath an entry, each folder known to the engine by a path under `/w`. The profile of each is asked.
///
/// Expected behavior:
/// - `t` is refused `not_a_tree`, code `generic`, with `folder` `t`, `path` `pkg/core.py` and `why` `twice`;
/// - `b` is refused `not_a_tree`, with `folder` `b`, `why` `beneath`, and `path` as its first 128 characters and `…`;
/// - neither hands a folder that a next action may name.
#[test]
fn entries_that_are_no_tree_s_are_spelled_as_the_refusal_not_a_tree() {
    let long = "p".repeat(200);
    let torn = |folder: &str, path: &str, twice: bool| Unanswered::NotATree {
        folder: format!("/w/{folder}"),
        path: path.to_owned(),
        twice,
    };
    let engine = InMemory::new()
        .with_unanswered("t", torn("t", "pkg/core.py", true))
        .with_unanswered("b", torn("b", &long, false));

    let refused = |folder: &str| *profile(&engine, &Asked::at(folder), AT).unwrap_err();
    let (twice, beneath) = (refused("t"), refused("b"));

    let said = |refused: &crate::Refused, key: &str| {
        let details = refused.refusal.details();
        details
            .get(key)
            .and_then(|value| value.as_str())
            .map(str::to_owned)
    };
    assert_eq!(twice.refusal.reason(), "not_a_tree");
    assert_eq!(twice.refusal.code(), Code::Generic);
    let keys: Vec<&String> = twice.refusal.details().keys().collect();
    assert_eq!(keys, ["folder", "path", "why"]);
    assert_eq!(said(&twice, "folder").as_deref(), Some("t"));
    assert_eq!(said(&twice, "path").as_deref(), Some("pkg/core.py"));
    assert_eq!(said(&twice, "why").as_deref(), Some("twice"));
    assert_eq!(beneath.refusal.reason(), "not_a_tree");
    assert_eq!(said(&beneath, "folder").as_deref(), Some("b"));
    assert_eq!(said(&beneath, "why").as_deref(), Some("beneath"));
    assert_eq!(
        said(&beneath, "path"),
        Some(format!("{}…", "p".repeat(128)))
    );
    assert_eq!((twice.found, beneath.found), (None, None));
}
