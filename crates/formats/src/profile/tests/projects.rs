// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list by project, as it is written and as a reader reads it and refuses it: what holds within the list, and what holds between it and the other lists of the roots (9.7 to 9.9, 2.9 and 2.10 of `docs/spec/profile.md`); `entry.rs` and `flat.rs` beside it hold more of each.

use serde_json::{Value, json};

use super::example::{DETAIL, example, expected_at, meets, planted, whole};
use super::flat::{ADDS, FIRST, HELD_DROPPED, HELD_PASSED, HELD_USED};
use crate::Profile;

/// The list by project, by its path in a profile.
const FIELD: &str = "roots.by_project";

/// What the reader says that it expected where the projects do not stand in their order, each once.
pub(super) const ORDER: &str = "projects each once, the top first and then in the order of their folders' paths, only the first without a `file`";
/// What it says where a project's roots do not hold together.
pub(super) const GIVES: &str = "projects that each have one root or more of their own, each once, none `given`, each `stated` by the project's own `file`, and `inferred` ones alone, the project's folder and then its `src` where two; and no root for a `why` of `link`";
/// What it says where a project's roots dropped are not its own.
pub(super) const DROPS: &str = "projects whose roots dropped are each stated by the project's own `file`, each once for a path judged, none of a folder that is a `stated` root of the project's own";
/// What it says where a project passed over does not hold together.
pub(super) const PASSED: &str = "projects that carry `why` only with a `file` and no root dropped: with their `inferred` roots for `form` or `invalid`, and with a `listed_at` that is another path than the `file` for `link`";
/// What it says where a project, or one of its two lists, is not written as the page writes it.
pub(super) const LIST: &str = "`count`, how many items it names, the lesser of `total` and 100; `total`, how many there are; `truncated`, whether `total` is more than `count`; and the items";
/// What it says, at `roots`, where something stands beside a root given.
pub(super) const GIVEN: &str =
    "no project, no root dropped and no project passed over beside a root that is `given`";

/// Returns what the reader says that it expected where it refuses the example's profile changed by `plant` at `roots.by_project`, or `None` when it reads it or refuses it elsewhere.
pub(super) fn said(plant: impl FnOnce(&mut Value)) -> Option<&'static str> {
    expected_at(FIELD, plant)
}

/// Returns the projects of the example's profile, the top's and then `tools`', to change.
pub(super) fn projects(profile: &mut Value) -> &mut Value {
    &mut profile["roots"]["by_project"]["projects"]
}

/// Returns a project of the list by project as a line writes one that was not passed over: `file`, with the roots `used` and the roots dropped `dropped`.
pub(super) fn project(file: &str, used: &Value, dropped: &Value) -> Value {
    json!({ "file": file, "used": whole("roots", used), "dropped": whole("roots", dropped) })
}

/// Returns the root `folder`, inferred, as a line writes one.
pub(super) fn inferred(folder: &str) -> Value {
    json!({ "folder": folder, "source": "inferred" })
}

/// Returns the root `folder`, stated by `file`, as a line writes one.
pub(super) fn stated(folder: &str, file: &str) -> Value {
    json!({ "folder": folder, "source": "stated", "file": file })
}

/// The list by project is written after the three other parts of the roots, each project with its file, its two lists and, where it was passed over, why, and reads back as it was written.
///
/// Scenario: the example's profile, whose top's project is rooted at `src`, stated, and dropped `plugins`, and whose project `tools` was passed over for a form that is not read, is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - the roots' keys are `used`, `dropped`, `passed_over` and `by_project`, in that order;
/// - the list by project is exactly the value below: each project's `file`, then `used` and `dropped` as bounded lists of roots, and, for `tools`, `why` and `detail` last;
/// - the value meets the committed schema;
/// - the value reads back as the profile.
#[test]
fn the_list_by_project_is_written_and_read_back() {
    let profile = example();

    let value = profile.value();

    let keys: Vec<&String> = value["roots"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["used", "dropped", "passed_over", "by_project"]);
    assert_eq!(
        value["roots"]["by_project"].to_string(),
        r#"{"count":2,"total":2,"truncated":false,"projects":[{"file":"pyproject.toml","used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"src","source":"stated","file":"pyproject.toml"}]},"dropped":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"plugins","file":"pyproject.toml"}]}},{"file":"tools/pyproject.toml","used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"tools","source":"inferred"}]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"why":"form","detail":"the build backend `maturin` is not read"}]}"#
    );
    assert!(meets(&value), "{value}");
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// A reader refuses projects that do not stand each once, the top first and then in the order of their folders' paths, or of which another than the first has no file.
///
/// Scenario: the example's profile is read with its list by project changed one way at a time: its two projects in the other order; the top's project twice; `tools`' project without its `file`, after the top's; and the top's project without its `file`, though its own root is `stated`, as only a file states one.
///
/// Expected behavior:
/// - each of the first three is refused at `roots.by_project`, for the order of its projects;
/// - the fourth is refused there for its roots: a project with no file has no stated root.
#[test]
fn a_reader_refuses_projects_out_of_their_order_or_a_later_one_without_a_file() {
    let swapped = said(|profile| {
        let list = projects(profile).as_array_mut().unwrap();
        list.swap(0, 1);
    });
    let twice = said(|profile| {
        let top = projects(profile)[0].clone();
        projects(profile)[1] = top;
    });
    let later = said(|profile| {
        projects(profile)[1].as_object_mut().unwrap().remove("file");
    });
    let first = said(|profile| {
        projects(profile)[0].as_object_mut().unwrap().remove("file");
    });

    assert_eq!([swapped, twice, later], [Some(ORDER); 3]);
    assert_eq!(first, Some(GIVES));
}

/// A reader reads a top that holds no file as the first project, with no `file`, where it has its inferred root for its own, drops nothing and carries no `why`.
///
/// Scenario: the example's profile is read with its roots changed to the top, inferred, and `tools`, inferred, nothing dropped, and its list by project to the top's project with no `file` and the top as its one inferred root, before `tools`' project as it was.
///
/// Expected behavior:
/// - the profile is read, its first project with no file.
#[test]
fn a_reader_reads_the_top_that_holds_no_file_as_the_first_project() {
    let bare = planted(|profile| {
        let roots = json!([inferred("."), inferred("tools")]);
        profile["roots"]["used"] = whole("roots", &roots);
        profile["roots"]["dropped"] = whole("roots", &json!([]));
        let top = json!({
            "used": whole("roots", &json!([inferred(".")])),
            "dropped": whole("roots", &json!([]))
        });
        projects(profile)[0] = top;
    });

    let read = Profile::read(&bare).map(|profile| {
        profile
            .roots
            .by_project
            .items()
            .iter()
            .map(|project| project.file.clone())
            .collect::<Vec<_>>()
    });

    assert_eq!(
        read,
        Ok(vec![None, Some("tools/pyproject.toml".to_owned())])
    );
}

/// A reader refuses a project whose roots do not hold together: none, one twice, one given, one stated by another file, an inferred one beside a stated one, and inferred ones other than the project's folder and then its `src`.
///
/// Scenario: the example's profile is read with the roots of its top's project, which is rooted at `src`, stated by `pyproject.toml`, changed one way at a time: no root; `src` twice; `src` as `given`; `src` as stated by `tools/pyproject.toml`; `src`, stated, beside `lib`, inferred; `src` alone, inferred, which is not the top; the top and `lib`, each inferred; and `src` and then the top, each inferred.
///
/// Expected behavior:
/// - each of the eight is refused at `roots.by_project`, for a project's own roots.
#[test]
fn a_reader_refuses_a_project_whose_roots_do_not_hold_together() {
    let own = || stated("src", "pyproject.toml");
    let lists = [
        json!([]),
        json!([own(), own()]),
        json!([{ "folder": "src", "source": "given" }]),
        json!([stated("src", "tools/pyproject.toml")]),
        json!([own(), inferred("lib")]),
        json!([inferred("src")]),
        json!([inferred("."), inferred("lib")]),
        json!([inferred("src"), inferred(".")]),
    ];

    let refused = lists
        .map(|roots| said(move |profile| projects(profile)[0]["used"] = whole("roots", &roots)));

    assert_eq!(refused, [Some(GIVES); 8]);
}

/// A reader reads a project whose roots are inferred as its own folder and then its folder `src`.
///
/// Scenario: the example's profile is read with its roots changed to the top, `src` and `tools`, each inferred, nothing dropped, and its top's project, `pyproject.toml`, rooted at the top and then `src`, each inferred.
///
/// Expected behavior:
/// - the profile is read, its top's project with the two roots, in that order.
#[test]
fn a_reader_reads_a_project_inferred_at_its_folder_and_then_its_src() {
    let both = json!([inferred("."), inferred("src")]);
    let twice = planted(|profile| {
        let roots = json!([inferred("."), inferred("src"), inferred("tools")]);
        profile["roots"]["used"] = whole("roots", &roots);
        profile["roots"]["dropped"] = whole("roots", &json!([]));
        projects(profile)[0] = project("pyproject.toml", &both, &json!([]));
    });

    let read = Profile::read(&twice).map(|profile| {
        let top = profile.roots.by_project.items().first().cloned();
        top.map(|project| {
            project
                .used
                .items()
                .iter()
                .map(|root| root.folder.clone())
                .collect::<Vec<_>>()
        })
    });

    assert_eq!(read, Ok(Some(vec![".".to_owned(), "src".to_owned()])));
}

/// A reader refuses a project whose roots dropped are not its own: one stated by another file, or one of a folder that is a stated root of the project's own; and it reads a project that drops its own inferred root.
///
/// Scenario: the example's profile is read with its list by project changed one way at a time: the top's project, whose root `src` is stated, dropping `plugins` as stated by `tools/pyproject.toml`; the same project dropping `src`, its own stated root; and, with no project passed over and `tools` among the roots dropped too, `tools`' project, whose root `tools` is inferred, dropping `tools` as stated by its own file.
///
/// Expected behavior:
/// - each of the first two is refused at `roots.by_project`, for the roots that a project drops;
/// - the third is read.
#[test]
fn a_reader_refuses_a_root_dropped_that_is_not_its_project_s_own() {
    let other = said(|profile| {
        let dropped = json!([{ "folder": "plugins", "file": "tools/pyproject.toml" }]);
        projects(profile)[0]["dropped"] = whole("roots", &dropped);
    });
    let given = said(|profile| {
        let dropped = json!([{ "folder": "src", "file": "pyproject.toml" }]);
        profile["roots"]["dropped"] = whole("roots", &dropped);
        projects(profile)[0]["dropped"] = whole("roots", &dropped);
    });
    let inferred_again = planted(|profile| {
        let own = json!({ "folder": "tools", "file": "tools/pyproject.toml" });
        let both = json!([{ "folder": "plugins", "file": "pyproject.toml" }, own.clone()]);
        profile["roots"]["dropped"] = whole("roots", &both);
        profile["roots"]["passed_over"] = whole("projects", &json!([]));
        projects(profile)[1] = project(
            "tools/pyproject.toml",
            &json!([inferred("tools")]),
            &json!([own]),
        );
    });

    assert_eq!([other, given], [Some(DROPS); 2]);
    assert!(Profile::read(&inferred_again).is_ok());
}

/// A reader refuses a project passed over that does not hold together: one whose root is stated, one that drops a root, one whose `why` is another word or lacks its `detail`, and a `detail` that stands with no `why`.
///
/// Scenario: the example's profile is read with `tools`' project, passed over for a form that is not read with its inferred root, changed one way at a time: its root stated by its own file; a root dropped, `tools/gone`, stated by its file; the `why` `lost`; no `detail`; and no `why`, its `detail` left. Then it is read with the top, inferred, in the place of `src`, nothing dropped, and the top's project with no file, its inferred root, and a `why` of its own.
///
/// Expected behavior:
/// - the first two are refused at `roots.by_project`, for what a project passed over carries;
/// - the next three are refused there as a project that is not written as the page writes one;
/// - the project with no file that carries a `why` is refused for what a project passed over carries.
#[test]
fn a_reader_refuses_a_project_passed_over_that_does_not_hold_together() {
    let stating = said(|profile| {
        let own = json!([stated("tools", "tools/pyproject.toml")]);
        projects(profile)[1]["used"] = whole("roots", &own);
    });
    let dropping = said(|profile| {
        let gone = json!([{ "folder": "tools/gone", "file": "tools/pyproject.toml" }]);
        projects(profile)[1]["dropped"] = whole("roots", &gone);
    });
    let lost = said(|profile| projects(profile)[1]["why"] = json!("lost"));
    let silent = said(|profile| {
        projects(profile)[1]
            .as_object_mut()
            .unwrap()
            .remove("detail");
    });
    let unasked = said(|profile| {
        projects(profile)[1].as_object_mut().unwrap().remove("why");
    });

    let fileless = said(|profile| {
        let roots = json!([inferred("."), inferred("tools")]);
        profile["roots"]["used"] = whole("roots", &roots);
        profile["roots"]["dropped"] = whole("roots", &json!([]));
        projects(profile)[0] = json!({
            "used": whole("roots", &json!([inferred(".")])),
            "dropped": whole("roots", &json!([])),
            "why": "form",
            "detail": DETAIL
        });
    });

    assert_eq!([stating, dropping], [Some(PASSED); 2]);
    assert_eq!([lost, silent, unasked], [Some(LIST); 3]);
    assert_eq!(fileless, Some(PASSED));
}

/// A reader refuses a root given beside a project, beside a root dropped and beside a project passed over, each alone, and reads roots given where the three lists are empty.
///
/// Scenario: the example's profile is read with its two roots as `src` and `tools`, each `given`, four ways: with one project alone, the top's with no file and the top as its inferred root; with one root dropped alone, `plugins` of `pyproject.toml`; with one project passed over alone, that of `tools/pyproject.toml`; and with none of the three.
///
/// Expected behavior:
/// - each of the first three is refused at `roots`, for what stands beside a root given;
/// - the fourth is read, its list by project empty.
#[test]
fn a_reader_refuses_a_root_given_beside_a_project() {
    let given = |beside: fn(&mut Value)| {
        move |profile: &mut Value| {
            let roots = json!([
                { "folder": "src", "source": "given" },
                { "folder": "tools", "source": "given" }
            ]);
            profile["roots"]["used"] = whole("roots", &roots);
            profile["roots"]["dropped"] = whole("roots", &json!([]));
            profile["roots"]["passed_over"] = whole("projects", &json!([]));
            profile["roots"]["by_project"] = whole("projects", &json!([]));
            beside(profile);
        }
    };
    let project = expected_at(
        "roots",
        given(|profile| {
            let top = json!({
                "used": whole("roots", &json!([inferred(".")])),
                "dropped": whole("roots", &json!([]))
            });
            profile["roots"]["by_project"] = whole("projects", &json!([top]));
        }),
    );
    let dropped = expected_at(
        "roots",
        given(|profile| {
            let plugins = json!([{ "folder": "plugins", "file": "pyproject.toml" }]);
            profile["roots"]["dropped"] = whole("roots", &plugins);
        }),
    );
    let passed = expected_at(
        "roots",
        given(|profile| {
            let tools =
                json!([{ "file": "tools/pyproject.toml", "why": "form", "detail": DETAIL }]);
            profile["roots"]["passed_over"] = whole("projects", &tools);
        }),
    );
    let alone = planted(given(|_| {}));

    assert_eq!([project, dropped, passed], [Some(GIVEN); 3]);
    assert_eq!(
        Profile::read(&alone).map(|profile| profile.roots.by_project.total()),
        Ok(0)
    );
}

/// A reader refuses an item of a flat list that names the file of a listed project whose own lists do not hold it.
///
/// Scenario: the example's profile is read with a flat list changed one way at a time, its list by project left as it is: a second root dropped, `gone`, stated by `pyproject.toml`, which the top's project does not drop; its one root dropped given `plugins/extra` as the path judged, which the project's own has not; a second root, `lib`, stated by `pyproject.toml`, which the top's project does not give; and its project passed over given the `why` `invalid`, where the list by project says `form`.
///
/// Expected behavior:
/// - the first two are refused at `roots.by_project`, for roots dropped that are not the first of their project's;
/// - the third is refused there for a root that its file's project does not hold;
/// - the fourth is refused there for a project passed over that its project does not carry so.
#[test]
fn a_reader_refuses_an_item_that_its_project_s_own_lists_do_not_hold() {
    let more = said(|profile| {
        let two = json!([
            { "folder": "plugins", "file": "pyproject.toml" },
            { "folder": "gone", "file": "pyproject.toml" }
        ]);
        profile["roots"]["dropped"] = whole("roots", &two);
    });
    let judged = said(|profile| {
        profile["roots"]["dropped"]["roots"][0]["judged"] = json!("plugins/extra");
    });
    let root = said(|profile| {
        let three = json!([
            stated("src", "pyproject.toml"),
            stated("lib", "pyproject.toml"),
            inferred("tools")
        ]);
        profile["roots"]["used"] = whole("roots", &three);
    });
    let why = said(|profile| {
        profile["roots"]["passed_over"]["projects"][0]["why"] = json!("invalid");
    });

    assert_eq!([more, judged], [Some(HELD_DROPPED); 2]);
    assert_eq!([root, why], [Some(HELD_USED), Some(HELD_PASSED)]);
}

/// A reader refuses totals that the projects do not add up to, where the list by project names every project.
///
/// Scenario: the example's profile, whose two projects drop one root together and of which one is passed over, is read with a flat list changed one way at a time: no root dropped; a second root dropped, `gone`, stated by `web/pyproject.toml`, the file of no project that the list names; no project passed over; a second project passed over, of `web/pyproject.toml`; and a third root, `lib`, inferred, so that the roots are more than the two that the projects give.
///
/// Expected behavior:
/// - each of the five is refused at `roots.by_project`, for the totals that the projects add up to.
#[test]
fn a_reader_refuses_totals_that_the_projects_do_not_add_up_to() {
    let undropped = said(|profile| profile["roots"]["dropped"] = whole("roots", &json!([])));
    let overdropped = said(|profile| {
        let two = json!([
            { "folder": "plugins", "file": "pyproject.toml" },
            { "folder": "gone", "file": "web/pyproject.toml" }
        ]);
        profile["roots"]["dropped"] = whole("roots", &two);
    });
    let unpassed = said(|profile| {
        profile["roots"]["passed_over"] = whole("projects", &json!([]));
    });
    let another = said(|profile| {
        let two = json!([
            { "file": "tools/pyproject.toml", "why": "form", "detail": DETAIL },
            { "file": "web/pyproject.toml", "why": "form", "detail": DETAIL }
        ]);
        profile["roots"]["passed_over"] = whole("projects", &two);
    });
    let third = said(|profile| {
        let three = json!([
            stated("src", "pyproject.toml"),
            inferred("tools"),
            inferred("lib")
        ]);
        profile["roots"]["used"] = whole("roots", &three);
    });

    assert_eq!(
        [undropped, overdropped, unpassed, another, third],
        [Some(ADDS); 5]
    );
}

/// A reader refuses a root of the codebase whose source is not the one that it has under the first project whose own root its folder is, a root that is no project's own, and a project's root that the codebase's roots lack; and it reads a folder that is a root of two projects, held under each.
///
/// Scenario: the example's profile is read with its roots and its projects changed one way at a time. A third project, of `web/pyproject.toml`, states `src` too: read once with `src` among the roots as stated by `pyproject.toml`, the first project's, and once as stated by `web/pyproject.toml`. With that third project still, a third root, `lib`, inferred, which is no project's own; and, the roots as the example has them, that third project with `lib` as a root of its own, which the roots lack. Then, the list by project as the example has it: `tools` among the roots as stated by `tools/pyproject.toml`, where its project infers it.
///
/// Expected behavior:
/// - the folder that is a root of two projects is read where the roots hold it with the first project's source;
/// - it is refused at `roots.by_project`, for the projects' own roots, where they hold it with the later project's;
/// - so are the root that is no project's own and the project's root that the roots lack;
/// - the root that its own file's project infers is refused there for a root that its file's project does not hold.
#[test]
fn a_reader_refuses_a_root_whose_source_is_not_its_first_project_s() {
    let shared = |file: &'static str| {
        move |profile: &mut Value| {
            let web = project(
                "web/pyproject.toml",
                &json!([stated("src", "web/pyproject.toml")]),
                &json!([]),
            );
            projects(profile).as_array_mut().unwrap().push(web);
            profile["roots"]["by_project"]["count"] = json!(3);
            profile["roots"]["by_project"]["total"] = json!(3);
            profile["roots"]["used"]["roots"][0] = stated("src", file);
        }
    };
    let first = Profile::read(&planted(shared("pyproject.toml")));
    let later = said(shared("web/pyproject.toml"));
    let unowned = said(|profile| {
        shared("pyproject.toml")(profile);
        let three = json!([
            stated("src", "pyproject.toml"),
            inferred("tools"),
            inferred("lib")
        ]);
        profile["roots"]["used"] = whole("roots", &three);
    });
    let lacked = said(|profile| {
        shared("pyproject.toml")(profile);
        let lib = json!([stated("lib", "web/pyproject.toml")]);
        projects(profile)[2]["used"] = whole("roots", &lib);
    });
    let restated = said(|profile| {
        profile["roots"]["used"]["roots"][1] = stated("tools", "tools/pyproject.toml");
    });

    assert!(first.is_ok(), "{first:?}");
    assert_eq!([later, unowned, lacked], [Some(FIRST); 3]);
    assert_eq!(restated, Some(HELD_USED));
}

/// Where the list by project is truncated, a reader holds it to the other lists' totals from below alone, and still to each item that names a project that it lists.
///
/// Scenario: the example's profile is read with its list by project said to count 150 projects, truncated, four ways: naming its two alone; naming 100, its two and 98 more, `u000` to `u097`, each with its inferred root, `roots.used` counting 150 and naming the roots of those 100, the other lists as they are; naming those 100, with `roots.dropped` holding 41 roots, the example's one and 40 that files of projects that the list does not name state; naming those 100, with no root dropped in `roots.dropped`, where the projects named drop one; naming those 100, with no project passed over in `roots.passed_over`, where one of the projects named carries `why`; and naming 100 of which one, `u000`, stands twice.
///
/// Expected behavior:
/// - the first is refused at `roots.by_project`, as a list that is not written as the page writes one: a list of 150 names its first 100, and this one names 2;
/// - the second is read;
/// - the third is read: `roots.dropped` counts more than the projects named drop;
/// - the fourth and the fifth are refused there for the totals: `roots.dropped` and `roots.passed_over` count fewer than the projects named;
/// - the sixth is refused there for the order of its projects, each of which stands once.
#[test]
fn a_truncated_list_by_project_is_held_to_the_totals_from_below_alone() {
    let hundred = |profile: &mut Value| {
        let more = (0..98).map(|at| {
            let folder = format!("u{at:03}");
            project(
                &format!("{folder}/pyproject.toml"),
                &json!([inferred(&folder)]),
                &json!([]),
            )
        });
        let list = projects(profile).as_array_mut().unwrap();
        list.extend(more);
        profile["roots"]["by_project"]["count"] = json!(100);
        profile["roots"]["by_project"]["total"] = json!(150);
        profile["roots"]["by_project"]["truncated"] = json!(true);
        let used = profile["roots"]["used"]["roots"].as_array_mut().unwrap();
        used.extend((0..98).map(|at| inferred(&format!("u{at:03}"))));
        profile["roots"]["used"]["count"] = json!(100);
        profile["roots"]["used"]["total"] = json!(150);
        profile["roots"]["used"]["truncated"] = json!(true);
    };
    let short = said(|profile| {
        profile["roots"]["by_project"]["total"] = json!(150);
        profile["roots"]["by_project"]["truncated"] = json!(true);
    });
    let whole_flat = Profile::read(&planted(hundred));
    let more_dropped = Profile::read(&planted(|profile| {
        hundred(profile);
        let others = (0..40).map(|at| {
            json!({ "folder": format!("z{at:02}/gone"), "file": format!("z{at:02}/pyproject.toml") })
        });
        let own = json!({ "folder": "plugins", "file": "pyproject.toml" });
        let all: Vec<Value> = std::iter::once(own).chain(others).collect();
        profile["roots"]["dropped"] = whole("roots", &json!(all));
    }));
    let none_dropped = said(|profile| {
        hundred(profile);
        profile["roots"]["dropped"] = whole("roots", &json!([]));
    });

    let none_passed = said(|profile| {
        hundred(profile);
        profile["roots"]["passed_over"] = whole("projects", &json!([]));
    });
    let twice = said(|profile| {
        hundred(profile);
        let list = projects(profile).as_array_mut().unwrap();
        list[3] = list[2].clone();
    });

    assert_eq!(short, Some(LIST));
    assert!(whole_flat.is_ok(), "{whole_flat:?}");
    assert!(more_dropped.is_ok(), "{more_dropped:?}");
    assert_eq!([none_dropped, none_passed], [Some(ADDS); 2]);
    assert_eq!(twice, Some(ORDER));
}
