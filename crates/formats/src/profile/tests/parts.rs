// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots, the imports and the cycles that only possible edges close, as a reader reads them and refuses what does not hold together; in `unresolved.rs`, the graph's digest and the calls whose names their files do not work out; and in `typical.rs`, what a profile says of a typical change.

use serde_json::{Value, json};

use super::example::{DETAIL, Plant, drop_at_the_top, example, planted, refused_at, whole};
use crate::{Listed, Possible, Profile, RootSource};

mod typical;
mod unresolved;

/// A profile with the roots, the imports and the cycles that only possible edges close reads back as it was written.
///
/// Scenario: the example's profile, with one cycle of three files, `w.py`, `x.py` and `y.py`, that only possible edges close, is written as its value and read.
///
/// Expected behavior:
/// - the value is read as the profile, its roots, its imports and its cycles of both kinds as they were.
#[test]
fn a_profile_with_its_roots_imports_and_possible_cycles_reads_back() {
    let mut profile = example();
    profile.cycles.possible = Possible {
        count: 1,
        largest: Some(Listed::of(&[
            "w.py".to_owned(),
            "x.py".to_owned(),
            "y.py".to_owned(),
        ])),
    };

    assert_eq!(Profile::read(&profile.value()), Ok(profile));
}

/// Returns the plant that puts `value` at the root at `at` of `roots.used`.
fn root_at(profile: &mut Value, at: usize, value: Value) {
    profile["roots"]["used"]["roots"][at] = value;
}

/// A reader refuses roots and projects passed over that do not hold together.
///
/// Scenario: the example's profile is read with one thing changed at a time: the second root named as the first; a root stated with no file; a root given with a file; a root of another source; the projects passed over out of the order of their files' paths; a project passed over as invalid with no detail; one passed over for a form that is not read with none; one passed over for `empty_root`, a why that this version does not give; one passed over for another word; and a list of roots that says it names 3 and names 2. Each project passed over that stands beside the one changed carries its `why` and its `detail`.
///
/// Expected behavior:
/// - each of the first four, and the last, is refused at `roots.used`;
/// - the other five are each refused at `roots.passed_over`.
#[test]
fn a_reader_refuses_roots_and_projects_passed_over_that_do_not_hold_together() {
    let two = |second: Value| {
        move |profile: &mut Value| {
            profile["roots"]["passed_over"] = json!({
                "count": 2, "total": 2, "truncated": false,
                "projects": [{ "file": "z/pyproject.toml", "why": "form", "detail": DETAIL }, second]
            });
        }
    };
    let used: [Plant; 4] = [
        |profile| root_at(profile, 1, json!({ "folder": "src", "source": "inferred" })),
        |profile| root_at(profile, 0, json!({ "folder": "src", "source": "stated" })),
        |profile| {
            root_at(
                profile,
                1,
                json!({ "folder": "tools", "source": "given", "file": "pyproject.toml" }),
            );
        },
        |profile| {
            root_at(
                profile,
                1,
                json!({ "folder": "tools", "source": "guessed" }),
            );
        },
    ];

    for plant in used {
        assert_eq!(refused_at(plant), Some("roots.used"));
    }
    assert_eq!(
        refused_at(|profile| profile["roots"]["used"]["count"] = json!(3)),
        Some("roots.used")
    );
    assert_eq!(
        refused_at(two(
            json!({ "file": "a/pyproject.toml", "why": "form", "detail": DETAIL })
        )),
        Some("roots.passed_over")
    );
    for project in [
        json!({ "file": "zz/pyproject.toml", "why": "invalid" }),
        json!({ "file": "zz/pyproject.toml", "why": "form" }),
        json!({ "file": "zz/pyproject.toml", "why": "empty_root", "detail": DETAIL }),
        json!({ "file": "zz/pyproject.toml", "why": "lost" }),
    ] {
        assert_eq!(refused_at(two(project)), Some("roots.passed_over"));
    }
}

/// A reader refuses external packages that are out of their order, or named by no statement or by more statements than name any.
///
/// Scenario: the example's profile, whose 5 statements name `requests` by 3 and `yaml` by 2, is read with one thing changed at a time: the two packages in the other order; `yaml` named by 3, as many as `requests`, after it; `yaml` named by 0; `requests` named by 6, more than the 5 statements; and `imports.missing.names` missing.
///
/// Expected behavior:
/// - the first four are refused at `imports.external.packages`; the order of two packages of as many statements is that of their names, so `requests` and then `yaml`, each named by 3, is read;
/// - the last is refused at `imports.missing.names`.
#[test]
fn a_reader_refuses_external_packages_out_of_their_order_or_over_the_statements() {
    let names = |names: Value| {
        move |profile: &mut Value| {
            profile["imports"]["external"]["packages"]["names"] = names.clone();
        }
    };
    let package = super::example::package;

    let swapped = names(json!([package("yaml", 2), package("requests", 3)]));
    let tied = names(json!([package("requests", 3), package("yaml", 3)]));
    let tied_back = names(json!([package("yaml", 3), package("requests", 3)]));
    let none = names(json!([package("requests", 3), package("yaml", 0)]));
    let over = names(json!([package("requests", 6), package("yaml", 2)]));

    assert_eq!(refused_at(swapped), Some("imports.external.packages"));
    assert_eq!(refused_at(tied_back), Some("imports.external.packages"));
    assert_eq!(refused_at(none), Some("imports.external.packages"));
    assert_eq!(refused_at(over), Some("imports.external.packages"));
    assert!(Profile::read(&planted(tied)).is_ok());
    assert_eq!(
        refused_at(|profile| {
            profile["imports"]["missing"]
                .as_object_mut()
                .map(|missing| missing.remove("names"));
        }),
        Some("imports.missing.names")
    );
}

/// A reader holds the cycles that only possible edges close to their count and to the source files, as it holds the certain ones.
///
/// Scenario: the example's profile, of 6 source files, is read with its possible cycles changed one way at a time: a count of 1 with no largest; a count of 0 with a largest; a largest of one file; and two cycles whose largest holds 6 files, which with two files for the other do not fit.
///
/// Expected behavior:
/// - the first three are refused at `cycles.possible.largest`;
/// - the last is refused at `cycles.possible`.
#[test]
fn a_reader_holds_the_possible_cycles_to_their_count_and_the_source_files() {
    let possible =
        |cycles: Value| move |profile: &mut Value| profile["cycles"]["possible"] = cycles.clone();
    let largest = |files: &[&str]| json!({ "count": files.len(), "total": files.len(), "truncated": false, "files": files });

    let missing = possible(json!({ "count": 1 }));
    let extra = possible(json!({ "count": 0, "largest": largest(&["w.py", "x.py"]) }));
    let alone = possible(json!({ "count": 1, "largest": largest(&["w.py"]) }));
    let unfit = possible(json!({
        "count": 2,
        "largest": largest(&["a.py", "b.py", "c.py", "d.py", "e.py", "f.py"])
    }));

    for plant in [missing, extra, alone] {
        assert_eq!(refused_at(plant), Some("cycles.possible.largest"));
    }
    assert_eq!(refused_at(unfit), Some("cycles.possible"));
}

/// A reader refuses roots dropped that do not hold together, and reads two of one file in the order stated.
///
/// Scenario: the example's profile, which drops `plugins` of `pyproject.toml`, is read with its roots dropped changed one way at a time: a root with no file; a root whose folder is empty; two roots whose files' paths are out of their order, `z/pyproject.toml` before `a/pyproject.toml`; a list that says it names 2 and names 1; and two roots of `pyproject.toml`, `z` and then `a`, in the order stated, which that file's project lists too.
///
/// Expected behavior:
/// - each of the first four is refused at `roots.dropped`;
/// - the last is read, its two roots in the order written.
#[test]
fn a_reader_refuses_roots_dropped_that_do_not_hold_together() {
    let dropped = |roots: Value| {
        move |profile: &mut Value| {
            let count = roots.as_array().map_or(0, Vec::len);
            profile["roots"]["dropped"] =
                json!({ "count": count, "total": count, "truncated": false, "roots": roots });
        }
    };
    let pair = |first: &str, second: &str| json!([{ "folder": "x", "file": first }, { "folder": "y", "file": second }]);

    let refused = [
        refused_at(dropped(json!([{ "folder": "plugins" }]))),
        refused_at(dropped(json!([{ "folder": "", "file": "pyproject.toml" }]))),
        refused_at(dropped(pair("z/pyproject.toml", "a/pyproject.toml"))),
        refused_at(|profile| profile["roots"]["dropped"]["count"] = json!(2)),
    ];
    let kept = planted(|profile| {
        let two = json!([
            { "folder": "z", "file": "pyproject.toml" },
            { "folder": "a", "file": "pyproject.toml" }
        ]);
        drop_at_the_top(profile, &two);
    });
    let read = Profile::read(&kept).map(|profile| {
        profile
            .roots
            .dropped
            .items()
            .iter()
            .map(|root| root.folder.clone())
            .collect::<Vec<_>>()
    });

    assert_eq!(refused, [Some("roots.dropped"); 4]);
    assert_eq!(read, Ok(vec!["z".to_owned(), "a".to_owned()]));
}

/// A reader reads a profile in which one folder stands both as a root and as a root dropped, whichever file drops it.
///
/// Scenario: the example's profile, whose root `tools` is inferred, is read twice with no project passed over and with `tools` dropped too, after `plugins` of `pyproject.toml`: once as stated by `tools/pyproject.toml`, the file of the project that the root is inferred for, and once as stated by `pyproject.toml`, another project's; each time the project of that file lists the root among those that it drops, and the project `tools` carries no `why`.
///
/// Expected behavior:
/// - each is read, with `tools` in `roots.used` as inferred and in `roots.dropped` under the file that it was given.
#[test]
fn a_reader_reads_a_folder_that_stands_both_as_a_root_and_as_a_root_dropped() {
    let both = |file: &str| {
        let dropped = json!([
            { "folder": "plugins", "file": "pyproject.toml" },
            { "folder": "tools", "file": file }
        ]);
        let tools = json!({ "folder": "tools", "file": file });
        let (of_top, of_tools) = if file == "pyproject.toml" {
            (
                json!([{ "folder": "plugins", "file": "pyproject.toml" }, tools]),
                json!([]),
            )
        } else {
            (
                json!([{ "folder": "plugins", "file": "pyproject.toml" }]),
                json!([tools]),
            )
        };
        planted(move |profile| {
            profile["roots"]["passed_over"] = whole("projects", &json!([]));
            profile["roots"]["dropped"] = whole("roots", &dropped);
            let projects = &mut profile["roots"]["by_project"]["projects"];
            projects[0]["dropped"] = whole("roots", &of_top);
            projects[1]["dropped"] = whole("roots", &of_tools);
            let passed = projects[1].as_object_mut().unwrap();
            passed.remove("why");
            passed.remove("detail");
        })
    };
    let held = |value: &Value| {
        Profile::read(value).map(|profile| {
            let inferred = profile
                .roots
                .used
                .items()
                .iter()
                .any(|root| root.folder == "tools" && root.source == RootSource::Inferred);
            let dropped = profile
                .roots
                .dropped
                .items()
                .iter()
                .find(|root| root.folder == "tools")
                .map(|root| root.file.clone());
            (inferred, dropped)
        })
    };

    let own = held(&both("tools/pyproject.toml"));
    let other = held(&both("pyproject.toml"));

    assert_eq!(own, Ok((true, Some("tools/pyproject.toml".to_owned()))));
    assert_eq!(other, Ok((true, Some("pyproject.toml".to_owned()))));
}

/// A reader refuses a package named twice, whatever the counts of the two.
///
/// Scenario: the example's profile, whose 5 statements name `requests` by 3 and `yaml` by 2, is read with `yaml` renamed `requests`, so that `requests` stands by 3 and then by 2.
///
/// Expected behavior:
/// - it is refused at `imports.external.packages`.
#[test]
fn a_reader_refuses_a_package_named_twice_whatever_its_counts() {
    let twice = refused_at(|profile| {
        profile["imports"]["external"]["packages"]["names"][1]["name"] = json!("requests");
    });

    assert_eq!(twice, Some("imports.external.packages"));
}

/// A reader refuses a root that carries a `file` where its source states none, whatever the `file` holds, and a stated root whose `file` is an empty text.
///
/// Scenario: the example's profile, whose second root `tools` is inferred, is read with that root given a `file` of the empty text, of the number 7 and of `null`, and with it given and a `file` of `null`; and with its first root, `src`, stated, given a `file` of the empty text.
///
/// Expected behavior:
/// - each of the five is refused at `roots.used`.
#[test]
fn a_reader_refuses_a_root_whose_file_does_not_follow_its_source() {
    let tools = |source: &'static str, file: Value| {
        move |profile: &mut Value| {
            root_at(
                profile,
                1,
                json!({ "folder": "tools", "source": source, "file": file }),
            );
        }
    };

    let refused = [
        refused_at(tools("inferred", json!(""))),
        refused_at(tools("inferred", json!(7))),
        refused_at(tools("inferred", Value::Null)),
        refused_at(tools("given", Value::Null)),
        refused_at(|profile| {
            root_at(
                profile,
                0,
                json!({ "folder": "src", "source": "stated", "file": "" }),
            );
        }),
    ];

    assert_eq!(refused, [Some("roots.used"); 5]);
}

/// A reader refuses a profile that lacks a part of its roots, its imports or its cycles, at that part, and reads none of them as empty.
///
/// Scenario: the example's profile is read with one part taken out at a time: `roots.used`, `roots.dropped`, `roots.passed_over`, `imports.external.statements`, `imports.external.packages`, `imports.missing.statements`, `imports.missing.names` and `cycles.possible`.
///
/// Expected behavior:
/// - each of the eight is refused at the part that it lacks.
#[test]
fn a_reader_refuses_a_profile_that_lacks_a_part_of_its_roots_imports_or_cycles() {
    let parts: [(&[&str], &str, &str); 8] = [
        (&["roots"], "used", "roots.used"),
        (&["roots"], "dropped", "roots.dropped"),
        (&["roots"], "passed_over", "roots.passed_over"),
        (
            &["imports", "external"],
            "statements",
            "imports.external.statements",
        ),
        (
            &["imports", "external"],
            "packages",
            "imports.external.packages",
        ),
        (
            &["imports", "missing"],
            "statements",
            "imports.missing.statements",
        ),
        (&["imports", "missing"], "names", "imports.missing.names"),
        (&["cycles"], "possible", "cycles.possible"),
    ];

    let refused: Vec<Option<&str>> = parts
        .iter()
        .map(|(place, key, _)| {
            refused_at(|profile| {
                let part = place.iter().fold(profile, |part, at| &mut part[*at]);
                part.as_object_mut().map(|fields| fields.remove(*key));
            })
        })
        .collect();

    let expected: Vec<Option<&str>> = parts.iter().map(|(_, _, field)| Some(*field)).collect();
    assert_eq!(refused, expected);
}

/// A reader holds each of a bounded list's three checks alone: the items named are as many as `count`, `count` is the lesser of `total` and 100, and `truncated` says whether `total` is more.
///
/// Scenario: the example's profile, which drops one root, is read with its list of roots dropped changed one way at a time, each change failing one of the reader's checks alone, the reader taking `truncated` to be whether fewer items are named than `total` counts: a `count` of 2 over a `total` of 2 with one root named, `truncated` true; a `count` of 1 over a `total` of 2 with one root named, `truncated` true; and a `count` and a `total` of 1 with one root named, `truncated` true.
///
/// Expected behavior:
/// - each of the three is refused at `roots.dropped`.
#[test]
fn a_reader_holds_each_check_of_a_bounded_list_alone() {
    let list = |count: u64, total: u64, truncated: bool| {
        move |profile: &mut Value| {
            profile["roots"]["dropped"] = json!({
                "count": count, "total": total, "truncated": truncated,
                "roots": [{ "folder": "plugins", "file": "pyproject.toml" }]
            });
        }
    };

    let refused = [
        refused_at(list(2, 2, true)),
        refused_at(list(1, 2, true)),
        refused_at(list(1, 1, true)),
    ];

    assert_eq!(refused, [Some("roots.dropped"); 3]);
}

/// A reader holds the largest cycle that only possible edges close to the graph's files, beside the other lists of them.
///
/// Scenario: the example's profile, of 7 files, whose largest cycle names 3 and whose files not admitted name 1, is read with one cycle that only possible edges close, its largest of the four files `p/a.py` to `p/d.py`, which no other list names.
///
/// Expected behavior:
/// - it is refused at `files`: the three lists name 8 files, more than the graph holds.
#[test]
fn a_reader_holds_the_largest_possible_cycle_to_the_files() {
    let refused = refused_at(|profile| {
        profile["cycles"]["possible"] = json!({
            "count": 1,
            "largest": {
                "count": 4, "total": 4, "truncated": false,
                "files": ["p/a.py", "p/b.py", "p/c.py", "p/d.py"]
            }
        });
    });

    assert_eq!(refused, Some("files"));
}
