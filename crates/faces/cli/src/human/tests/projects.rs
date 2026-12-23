// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's lines of the list by project: a line for each project with its own roots, each text of a repository's own file escaped, and no more than the first ten of a list.

use std::fmt::Write as _;

use formats::{Bounded, DroppedRoot, Outcome, Output, PassedOver, RootSource, UsedRoot, Why};
use serde_json::Map;

use super::made::{profile, project, top, unread};
use crate::render;

/// Returns the rendering of the result of `ordy profile` that carries `held`, with no next action.
pub(super) fn rendered(held: &formats::Profile) -> String {
    render(&Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: held.value(),
        },
        Vec::new(),
    ))
}

/// Returns the root `folder`, inferred.
fn inferred(folder: &str) -> UsedRoot {
    UsedRoot {
        folder: folder.to_owned(),
        source: RootSource::Inferred,
    }
}

/// Returns the root `folder`, stated by `file`.
fn stated(folder: &str, file: &str) -> UsedRoot {
    UsedRoot {
        folder: folder.to_owned(),
        source: RootSource::Stated {
            file: file.to_owned(),
        },
    }
}

/// Each project is rendered on a line of its own: its file, or that it is the top with none; its own roots and whether they are stated or inferred; the roots that it dropped, each with the path judged for it where it has one; and why it was passed over.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action. Its top holds no file and is rooted at the top, inferred; the project of `app/pyproject.toml` is rooted at `app/src` and `app/lib`, stated, and dropped `app/data`, judged by `app/data/assets`, and `app/gone`; and the project of `lib/pyproject.toml` is rooted at `lib` and then `lib/src`, inferred, and was passed over for a form that is not read, its backend being `maturin`.
///
/// Expected behavior:
/// - under `projects: 3` stand three lines, in the list's order, exactly as below: the top named as holding no `pyproject.toml`; `app`'s two roots and then `stated`, and after `dropped` its two roots, the first `through` the path judged; and `lib`'s two roots, `inferred`, and after `passed over` the why and its words.
#[test]
fn each_project_is_rendered_on_one_line_with_its_own_roots() {
    let by = "app/pyproject.toml";
    let form = Why::Form {
        detail: "the build backend `maturin` is not read".to_owned(),
    };
    let drop = |folder: &str, judged: Option<&str>| DroppedRoot {
        folder: folder.to_owned(),
        file: by.to_owned(),
        judged: judged.map(str::to_owned),
    };
    let given = vec![stated("app/src", by), stated("app/lib", by)];
    let dropped = vec![
        drop("app/data", Some("app/data/assets")),
        drop("app/gone", None),
    ];
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(vec![
        top(),
        given[0].clone(),
        given[1].clone(),
        inferred("lib"),
        inferred("lib/src"),
    ]);
    held.roots.dropped = Bounded::of(dropped.clone());
    held.roots.passed_over = Bounded::of(vec![PassedOver {
        file: "lib/pyproject.toml".to_owned(),
        why: form.clone(),
    }]);
    held.roots.by_project = Bounded::of(vec![
        project(None, vec![top()], Vec::new(), None),
        project(Some(by), given, dropped, None),
        project(
            Some("lib/pyproject.toml"),
            vec![inferred("lib"), inferred("lib/src")],
            Vec::new(),
            Some(form),
        ),
    ]);

    let text = rendered(&held);

    assert!(
        text.contains(
            "  projects: 3
    (the top, no pyproject.toml): ., inferred
    app/pyproject.toml: app/src, app/lib, stated; dropped app/data through app/data/assets, app/gone
    lib/pyproject.toml: lib, lib/src, inferred; passed over, a form that is not read: the build backend `maturin` is not read
"
        ),
        "{text}"
    );
}

/// A project's line writes its file, its roots, the roots that it dropped with their paths judged, and the words of its why each as a text of a repository's own file is written: a character that would move the terminal is escaped.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action, with, after the top, two projects: that of `con\rf/pyproject.toml`, a carriage return in its folder's name, which is rooted at that folder, inferred, and dropped `li\u{1b}[2Jb`, an escape character in it, judged by `li\u{1b}[2Jb/sh\nop`, a line feed in it; and that of `z\u{202e}/pyproject.toml`, a bidirectional override in its folder's name, which is rooted at that folder, inferred, and was passed over for an invalid file, with the words `bad\u{7}key`, a bell in them.
///
/// Expected behavior:
/// - the first project's line writes the carriage return as `\u000d`, the escape character as `\u001b` and the line feed as `\u000a`;
/// - the second's writes the override as `\u202e` and the bell as `\u0007`;
/// - the text holds none of the five characters but the line feeds that end its lines.
#[test]
fn a_project_s_line_is_rendered_with_its_steering_characters_escaped() {
    let (first, second) = ("con\rf/pyproject.toml", "z\u{202e}/pyproject.toml");
    let dropped = DroppedRoot {
        folder: "li\u{1b}[2Jb".to_owned(),
        file: first.to_owned(),
        judged: Some("li\u{1b}[2Jb/sh\nop".to_owned()),
    };
    let invalid = Why::Invalid {
        detail: "bad\u{7}key".to_owned(),
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(vec![top(), inferred("con\rf"), inferred("z\u{202e}")]);
    held.roots.dropped = Bounded::of(vec![dropped.clone()]);
    held.roots.passed_over = Bounded::of(vec![PassedOver {
        file: second.to_owned(),
        why: invalid.clone(),
    }]);
    held.roots.by_project = Bounded::of(vec![
        project(None, vec![top()], Vec::new(), None),
        project(Some(first), vec![inferred("con\rf")], vec![dropped], None),
        project(
            Some(second),
            vec![inferred("z\u{202e}")],
            Vec::new(),
            Some(invalid),
        ),
    ]);

    let text = rendered(&held);

    assert!(
        text.contains(
            "    con\\u000df/pyproject.toml: con\\u000df, inferred; dropped li\\u001b[2Jb through li\\u001b[2Jb/sh\\u000aop\n"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "    z\\u202e/pyproject.toml: z\\u202e, inferred; passed over, invalid: bad\\u0007key\n"
        ),
        "{text}"
    );
    assert!(
        !text.contains(['\r', '\u{1b}', '\u{202e}', '\u{7}']) && !text.contains("sh\nop"),
        "{text:?}"
    );
}

/// The list by project shows its first ten projects and counts the rest from its total, and a project's line its first ten roots and counts the rest.
///
/// Scenario: two results of `ordy profile` for a graph of 2 source files are rendered with no next action: one whose top's `pyproject.toml` states twelve roots, `r00` to `r11`; and one of twelve projects after the top, `p00` to `p11`, each with its inferred root.
///
/// Expected behavior:
/// - the first's one line names `r00` to `r09`, says that 2 more are in the list, and then `stated`;
/// - the second says `projects: 13`, shows the top's line and the lines of `p00` to `p08`, and then that 3 more are in the list.
#[test]
fn the_list_by_project_and_a_project_s_roots_show_their_first_ten_and_count_the_rest() {
    let roots: Vec<UsedRoot> = (0..12)
        .map(|at| stated(&format!("r{at:02}"), "pyproject.toml"))
        .collect();
    let mut wide = profile((2, 0), 0, &[], unread(&[], &[]));
    wide.roots.used = Bounded::of(roots.clone());
    wide.roots.by_project = Bounded::of(vec![project(
        Some("pyproject.toml"),
        roots,
        Vec::new(),
        None,
    )]);
    let folders: Vec<String> = (0..12).map(|at| format!("p{at:02}")).collect();
    let mut long = profile((2, 0), 0, &[], unread(&[], &[]));
    long.roots.used = Bounded::of(
        std::iter::once(top())
            .chain(folders.iter().map(|folder| inferred(folder)))
            .collect(),
    );
    long.roots.by_project = Bounded::of(
        std::iter::once(project(None, vec![top()], Vec::new(), None))
            .chain(folders.iter().map(|folder| {
                project(
                    Some(&format!("{folder}/pyproject.toml")),
                    vec![inferred(folder)],
                    Vec::new(),
                    None,
                )
            }))
            .collect(),
    );

    let (wide, long) = (rendered(&wide), rendered(&long));

    assert!(
        wide.contains(
            "    pyproject.toml: r00, r01, r02, r03, r04, r05, r06, r07, r08, r09 … and 2 more, stated\n"
        ),
        "{wide}"
    );
    let shown = (0..9).fold(String::new(), |mut shown, at| {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(shown, "    p{at:02}/pyproject.toml: p{at:02}, inferred");
        shown
    });
    assert!(
        long.contains(&format!(
            "  projects: 13\n    (the top, no pyproject.toml): ., inferred\n{shown}    … and 3 more\n"
        )),
        "{long}"
    );
}

/// The words of a form that is not read are rendered as an invalid file's are: a character that would move the terminal is escaped, among the projects passed over and in the project's own line.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action, with, after the top, the project of `lib/pyproject.toml`, which has `lib`, inferred, and is passed over for a form that is not read, in words that hold an escape character and a line feed: that the build backend `ab\u{1b}[31mc\nd` is not read.
///
/// Expected behavior:
/// - the line of the projects passed over writes the escape character as `\u001b` and the line feed as `\u000a`;
/// - the project's own line writes them so too;
/// - the text holds no escape character, and no line feed inside the words.
#[test]
fn the_words_of_a_form_that_is_not_read_are_rendered_with_their_steering_characters_escaped() {
    let file = "lib/pyproject.toml";
    let form = Why::Form {
        detail: "the build backend `ab\u{1b}[31mc\nd` is not read".to_owned(),
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(vec![top(), inferred("lib")]);
    held.roots.passed_over = Bounded::of(vec![PassedOver {
        file: file.to_owned(),
        why: form.clone(),
    }]);
    held.roots.by_project = Bounded::of(vec![
        project(None, vec![top()], Vec::new(), None),
        project(Some(file), vec![inferred("lib")], Vec::new(), Some(form)),
    ]);

    let text = rendered(&held);

    let words = "a form that is not read: the build backend `ab\\u001b[31mc\\u000ad` is not read";
    assert!(
        text.contains(&format!("    lib/pyproject.toml, {words}\n")),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "    lib/pyproject.toml: lib, inferred; passed over, {words}\n"
        )),
        "{text}"
    );
    assert!(
        !text.contains('\u{1b}') && !text.contains("c\nd"),
        "{text:?}"
    );
}

/// A project's line counts the roots that it does not show from the list's total, not from the roots that the list names.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files is rendered with no next action, with one project, of `pyproject.toml`, that states 150 roots, `s000` to `s149`, of which its list names 100, as `roots.used` does.
///
/// Expected behavior:
/// - the project's line shows `s000` to `s009`, says that 140 more are in the list, and then `stated`.
#[test]
fn a_project_s_line_counts_the_roots_that_it_does_not_show_from_the_list_s_total() {
    let roots: Vec<UsedRoot> = (0..150)
        .map(|at| stated(&format!("s{at:03}"), "pyproject.toml"))
        .collect();
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.roots.used = Bounded::of(roots.clone());
    held.roots.by_project = Bounded::of(vec![project(
        Some("pyproject.toml"),
        roots,
        Vec::new(),
        None,
    )]);

    let text = rendered(&held);

    assert!(
        text.contains(
            "    pyproject.toml: s000, s001, s002, s003, s004, s005, s006, s007, s008, s009 … and 140 more, stated\n"
        ),
        "{text}"
    );
}
