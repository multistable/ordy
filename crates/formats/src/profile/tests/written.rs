// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value that a line carries, and the committed schema of a profile.

use serde_json::{Value, json};

use super::example::{EXAMPLE, Plant, example, meets, planted, refused_at};
use crate::{
    Cycles, LISTED, PROFILE_SCHEMA, PROFILE_VERSION, Possible, Revision, WHEN, profile_schema,
};

/// A profile is written with its fields in the page's order, and meets its committed schema.
///
/// Scenario: a profile that `ordy 0.1.0` wrote of the files as they stand, of 6 source files and 1 test file, read under two roots with one project passed over, with 5 statements into two external packages and one statement missing two names, 2 cycles whose largest has 3 files and none that only possible edges close, one file that is not admitted, none at a cap and one link left out, is written as its value; so is the same profile with no cycle of either kind, read at the revision `3f3e5f9`.
///
/// Expected behavior:
/// - the first value is exactly the example's line: `format_version`, `producer`, `revision` as `working`, `files`, `roots` with `used` and `passed_over`, `imports` with `external` and `missing`, `cycles` with `when`, `count`, `largest` and `possible`, then `unread`, with `left_out` last, each list as `count`, `total`, `truncated` and its items;
/// - the second states a count of 0, carries no `largest`, nor does its `possible`, and states its revision as `fixed` with its id;
/// - both meet the committed schema of a profile.
#[test]
fn a_profile_is_written_with_its_fields_in_the_page_s_order_and_meets_its_schema() {
    let with_cycles = example();
    let mut without = example();
    without.cycles = Cycles {
        count: 0,
        largest: None,
        possible: Possible {
            count: 0,
            largest: None,
        },
    };
    without.revision = Revision::Fixed {
        id: "3f3e5f9".to_owned(),
    };

    assert_eq!(with_cycles.value().to_string(), EXAMPLE);
    assert_eq!(
        without.value()["cycles"].to_string(),
        r#"{"when":"at-import","count":0,"possible":{"count":0}}"#
    );
    assert_eq!(
        without.value()["revision"].to_string(),
        r#"{"fixed":{"id":"3f3e5f9"}}"#
    );
    assert!(meets(&with_cycles.value()));
    assert!(meets(&without.value()));
}

/// The schema states the format `profile.v1`, holds the version and the point to their constants, and bounds each list at 100 paths.
///
/// Scenario: the schema that the code states is read, with the constants of the format.
///
/// Expected behavior:
/// - the version is `1`, the point `at-import`, and the bound of a list 100;
/// - the schema names the dialect of 2020-12 and states `profile.v1` as its `$id`;
/// - it holds `format_version` to the constant `1` and `cycles.when` to the constant `at-import`;
/// - the files of the largest cycle, of each list of what was not read and of each list of what was left out are 100 paths at most, as are the roots, the projects passed over, the projects of the list by project, a project's own roots and those that it dropped, and the external packages, each `count` 100 at most, and the largest cycle's `total` is 2 at least.
#[test]
fn the_schema_states_the_format_its_constants_and_the_bound_of_each_list() {
    let schema = profile_schema();

    assert_eq!((PROFILE_VERSION, WHEN, LISTED), (1, "at-import", 100));
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(schema["$id"], "profile.v1");
    assert_eq!(schema["properties"]["format_version"]["const"], 1);
    assert_eq!(
        schema["$defs"]["Cycles"]["properties"]["when"]["const"],
        "at-import"
    );
    for part in ["Largest", "Listed", "Entries"] {
        let properties = &schema["$defs"][part]["properties"];
        assert_eq!(properties["files"]["maxItems"], 100, "{part}");
        assert_eq!(properties["count"]["maximum"], 100, "{part}");
    }
    let roots = &schema["$defs"]["Roots"]["properties"];
    let packages = &schema["$defs"]["Imports"]["properties"]["external"]["properties"]["packages"];
    let project = &roots["by_project"]["properties"]["projects"]["items"]["properties"];
    for (list, items) in [
        (&roots["used"], "roots"),
        (&roots["passed_over"], "projects"),
        (&roots["by_project"], "projects"),
        (&project["used"], "roots"),
        (&project["dropped"], "roots"),
        (packages, "names"),
    ] {
        assert_eq!(list["properties"][items]["maxItems"], 100, "{items}");
        assert_eq!(list["properties"]["count"]["maximum"], 100, "{items}");
    }
    assert_eq!(
        schema["$defs"]["Largest"]["properties"]["total"]["minimum"],
        2
    );
}

/// Each field of the example's profile that the committed schema must require, by the place of the object that holds it and its key: every field that the page has always present, save the cycles' `count`, which the test takes out with the largest cycle; a list's fields are taken out of one list of each kind that the schema defines.
const LACKING: [(&[&str], &str); 87] = [
    (&[], "format_version"),
    (&[], "producer"),
    (&[], "revision"),
    (&[], "files"),
    (&["files"], "source"),
    (&["files"], "test"),
    (&[], "roots"),
    (&["roots"], "used"),
    (&["roots"], "dropped"),
    (&["roots"], "passed_over"),
    (&["roots", "used"], "count"),
    (&["roots", "used"], "total"),
    (&["roots", "used"], "truncated"),
    (&["roots", "used"], "roots"),
    (&["roots", "used", "roots", "0"], "folder"),
    (&["roots", "passed_over"], "count"),
    (&["roots", "passed_over"], "total"),
    (&["roots", "passed_over"], "truncated"),
    (&["roots", "passed_over"], "projects"),
    (&["roots", "passed_over", "projects", "0"], "file"),
    (&["roots", "dropped"], "count"),
    (&["roots", "dropped"], "total"),
    (&["roots", "dropped"], "truncated"),
    (&["roots", "dropped"], "roots"),
    (&["roots", "dropped", "roots", "0"], "folder"),
    (&["roots", "dropped", "roots", "0"], "file"),
    (&["roots", "used", "roots", "0"], "source"),
    (&["roots", "passed_over", "projects", "0"], "why"),
    (&[], "imports"),
    (&["imports"], "external"),
    (&["imports"], "missing"),
    (&["imports", "external"], "statements"),
    (&["imports", "external"], "packages"),
    (&["imports", "external", "packages"], "count"),
    (&["imports", "external", "packages"], "total"),
    (&["imports", "external", "packages"], "truncated"),
    (&["imports", "external", "packages"], "names"),
    (&["imports", "external", "packages", "names", "0"], "name"),
    (
        &["imports", "external", "packages", "names", "0"],
        "statements",
    ),
    (
        &["imports", "external", "packages", "names", "0"],
        "standard_library",
    ),
    (&["imports", "missing"], "statements"),
    (&["imports", "missing"], "names"),
    (&[], "cycles"),
    (&["cycles"], "when"),
    (&["cycles"], "possible"),
    (&["cycles", "possible"], "count"),
    (&["cycles", "largest"], "count"),
    (&["cycles", "largest"], "total"),
    (&["cycles", "largest"], "truncated"),
    (&["cycles", "largest"], "files"),
    (&["unread", "capped"], "count"),
    (&["unread", "capped"], "total"),
    (&["unread", "capped"], "truncated"),
    (&["unread", "capped"], "files"),
    (&[], "unread"),
    (&["unread"], "not_admitted"),
    (&["unread"], "capped"),
    (&["unread"], "left_out"),
    (&["unread", "left_out"], "links"),
    (&["unread", "left_out"], "nested"),
    (&["unread", "left_out"], "not_text"),
    (&["unread", "left_out", "links"], "count"),
    (&["unread", "left_out", "links"], "total"),
    (&["unread", "left_out", "links"], "truncated"),
    (&["unread", "left_out", "links"], "links"),
    (&["unread", "left_out", "links", "links", "0"], "path"),
    (&["unread", "left_out", "links", "links", "0"], "why"),
    (&["unread"], "cut_at_bound"),
    (&["files"], "through_links"),
    (&["imports"], "several"),
    (&["imports", "several"], "names"),
    (&["roots"], "by_project"),
    (&["roots", "by_project"], "count"),
    (&["roots", "by_project"], "total"),
    (&["roots", "by_project"], "truncated"),
    (&["roots", "by_project"], "projects"),
    (&["roots", "by_project", "projects", "0"], "used"),
    (&["roots", "by_project", "projects", "0"], "dropped"),
    (&["roots", "by_project", "projects", "0", "used"], "count"),
    (&["roots", "by_project", "projects", "0", "used"], "total"),
    (
        &["roots", "by_project", "projects", "0", "used"],
        "truncated",
    ),
    (&["roots", "by_project", "projects", "0", "used"], "roots"),
    (&["roots", "passed_over", "projects", "0"], "detail"),
    (&["roots", "by_project", "projects", "1"], "detail"),
    (&["imports", "external"], "standard_library"),
    (&["imports", "external", "standard_library"], "packages"),
    (&["imports", "external", "standard_library"], "statements"),
];

/// The committed schema refuses a profile that lacks a field of the page.
///
/// Scenario: the example's profile loses one field at a time: `format_version`; `producer`; `revision`; `files` and each of its two counts; `roots`, each of its three parts, each of the four fields of each of their lists, both fields of a root, of a root dropped and of a project passed over; `imports`, each of its parts and their fields, each of the four fields of its list of packages, and the three fields of a package; `cycles`, its `when`, its `possible` and the `count` of that, and its own `count` with its largest cycle; and `unread`, and, of the largest cycle, of a list of what was not read, of `unread`, of `left_out` and of its list of links, each field in turn; and then the list by project, each of its four fields, the two lists of its first project and each field of the first of them, the `detail` of the project passed over and of the second project of the list by project, which carries `why`, and the two totals of the standard library with each of their counts.
///
/// Expected behavior:
/// - the example as it is meets the schema;
/// - each of the eighty-seven profiles that lack a field does not, nor does the profile that lacks the cycles' `count` and their largest cycle, which the schema would otherwise refuse for its largest alone.
#[test]
fn the_committed_schema_refuses_a_profile_that_lacks_a_field_of_the_page() {
    assert!(meets(&planted(|_| {})));
    for (place, field) in LACKING {
        let without = planted(|profile| {
            let part = place
                .iter()
                .fold(profile, |part, key| match key.parse::<usize>() {
                    Ok(at) => &mut part[at],
                    Err(_) => &mut part[*key],
                });
            part.as_object_mut().unwrap().remove(field);
        });
        assert!(!meets(&without), "{place:?} without `{field}`");
    }
    let uncounted = planted(|profile| {
        let cycles = profile["cycles"].as_object_mut().unwrap();
        cycles.remove("count");
        cycles.remove("largest");
    });
    assert!(!meets(&uncounted), "`cycles` without `count`");
}

/// The committed schema refuses a profile that gives a field a value that the page does not.
///
/// Scenario: the example's profile is changed one way at a time: another version; a count that is negative; a count that is text; another point; a largest cycle of one file; 101 paths in a list; a list that says it names 101; a path that is empty; a producer that is empty, that is the program's name alone, that ends at its space, that names another program, and whose version holds a space; a revision that names no state; a revision that names both; a revision that names the working state beside a `fixed` that is null; and a fixed revision with no `id`.
///
/// Expected behavior:
/// - each of the seventeen changed profiles does not meet the schema.
#[test]
fn the_committed_schema_refuses_a_profile_that_misstates_a_field() {
    let long: Vec<String> = (0..101).map(|number| format!("f{number:03}.py")).collect();
    let plants: [fn(&mut Value, &[String]); 17] = [
        |profile, _| profile["format_version"] = json!(0),
        |profile, _| profile["files"]["source"] = json!(-1),
        |profile, _| profile["files"]["test"] = json!("1"),
        |profile, _| profile["cycles"]["when"] = json!("loaded"),
        |profile, _| profile["cycles"]["largest"]["total"] = json!(1),
        |profile, long| profile["unread"]["capped"]["files"] = json!(long),
        |profile, _| profile["unread"]["capped"]["count"] = json!(101),
        |profile, _| profile["unread"]["not_admitted"]["files"] = json!([""]),
        |profile, _| profile["producer"] = json!(""),
        |profile, _| profile["producer"] = json!("ordy"),
        |profile, _| profile["producer"] = json!("ordy "),
        |profile, _| profile["producer"] = json!("other 0.1.0"),
        |profile, _| profile["producer"] = json!("ordy 0.1.0 dirty"),
        |profile, _| profile["revision"] = json!({}),
        |profile, _| profile["revision"] = json!({ "working": {}, "fixed": { "id": "r1" } }),
        |profile, _| profile["revision"] = json!({ "working": {}, "fixed": null }),
        |profile, _| profile["revision"] = json!({ "fixed": {} }),
    ];

    for (place, plant) in plants.iter().enumerate() {
        assert!(!meets(&planted(|profile| plant(profile, &long))), "{place}");
    }
}

/// The committed schema holds the largest cycle to the count: none where there is no cycle, and one where there is.
///
/// Scenario: the example's profile, of 2 cycles, is given a count of 0 while its largest cycle stands; it loses its largest cycle while the count is 2; and it is given a count of 0 with no largest cycle.
///
/// Expected behavior:
/// - the profile of no cycle that carries a largest one does not meet the schema;
/// - the profile of 2 cycles that carries no largest one does not meet it;
/// - the profile of no cycle and no largest one meets it.
#[test]
fn the_committed_schema_holds_the_largest_cycle_to_the_count() {
    let none_with_largest = planted(|profile| profile["cycles"]["count"] = json!(0));
    let two_without = planted(|profile| {
        profile["cycles"].as_object_mut().unwrap().remove("largest");
    });
    let none = planted(|profile| {
        profile["cycles"]["count"] = json!(0);
        profile["cycles"].as_object_mut().unwrap().remove("largest");
    });

    assert!(!meets(&none_with_largest));
    assert!(!meets(&two_without));
    assert!(meets(&none));
}

/// A count written with a fraction meets the schema, which compares numbers by value, and the reader refuses it.
///
/// Scenario: the example's profile is written with one count at a time as the same number with a fraction of zero: the source files as `6.0`, the cycles as `2.0`, the largest cycle's `total` as `3.0`, the `count` of a list as `1.0`, and the missing imports' statements as `1.0`.
///
/// Expected behavior:
/// - each of the five profiles meets the committed schema;
/// - the reader refuses each at the field that holds the count: `files.source`, `cycles.count`, `cycles.largest`, `unread.not_admitted` and `imports.missing.statements`.
#[test]
fn a_count_written_with_a_fraction_meets_the_schema_and_the_reader_refuses_it() {
    let plants: [(Plant, &str); 5] = [
        (
            |profile| profile["files"]["source"] = json!(6.0),
            "files.source",
        ),
        (
            |profile| profile["cycles"]["count"] = json!(2.0),
            "cycles.count",
        ),
        (
            |profile| profile["cycles"]["largest"]["total"] = json!(3.0),
            "cycles.largest",
        ),
        (
            |profile| profile["unread"]["not_admitted"]["count"] = json!(1.0),
            "unread.not_admitted",
        ),
        (
            |profile| profile["imports"]["missing"]["statements"] = json!(1.0),
            "imports.missing.statements",
        ),
    ];

    for (plant, at) in plants {
        assert!(meets(&planted(plant)), "{at}");
        assert_eq!(refused_at(plant), Some(at));
    }
}

/// No object of a profile is closed in the schema.
///
/// Scenario: the example's profile gains a field that the page does not list in the profile itself, in `revision`, in the object under `working`, in `files`, in `cycles`, in the largest cycle, in `unread`, in a list of what was not read, in `left_out`, in a list of what was left out, in `roots`, in a root, in `imports`, in a package and in the cycles that only possible edges close, each alone; the schema's text is searched for the keyword that closes an object.
///
/// Expected behavior:
/// - each of the fifteen profiles meets the committed schema;
/// - the schema holds no `additionalProperties`.
#[test]
fn no_object_of_a_profile_is_closed_in_the_schema() {
    let places: [fn(&mut Value) -> &mut Value; 15] = [
        |profile| profile,
        |profile| &mut profile["revision"],
        |profile| &mut profile["revision"]["working"],
        |profile| &mut profile["files"],
        |profile| &mut profile["cycles"],
        |profile| &mut profile["cycles"]["largest"],
        |profile| &mut profile["unread"],
        |profile| &mut profile["unread"]["capped"],
        |profile| &mut profile["unread"]["left_out"],
        |profile| &mut profile["unread"]["left_out"]["not_text"],
        |profile| &mut profile["roots"],
        |profile| &mut profile["roots"]["used"]["roots"][0],
        |profile| &mut profile["imports"],
        |profile| &mut profile["imports"]["external"]["packages"]["names"][0],
        |profile| &mut profile["cycles"]["possible"],
    ];

    for (place, at) in places.iter().enumerate() {
        let grown = planted(|profile| at(profile)["later"] = json!({ "added": true }));
        assert!(meets(&grown), "{place}");
    }
    assert!(!PROFILE_SCHEMA.contains("additionalProperties"));
}

/// The committed schema refuses a part of the roots, the imports or the cycles that only possible edges close where it gives a value that the page does not.
///
/// Scenario: the example's profile is changed one way at a time: a package that no statement names, `statements` 0; a project passed over for a why that the page does not list, `lost`, and for `empty_root`, which this version does not give; a root found in a way that it does not list, `guessed`; one cycle that only possible edges close, with no largest; and none, with a largest of two files.
///
/// Expected behavior:
/// - none of the six changed profiles meets the schema.
#[test]
fn the_committed_schema_refuses_roots_imports_and_possible_cycles_that_the_page_does_not_give() {
    let changed: [Plant; 6] = [
        |profile| profile["imports"]["external"]["packages"]["names"][1]["statements"] = json!(0),
        |profile| profile["roots"]["passed_over"]["projects"][0]["why"] = json!("lost"),
        |profile| profile["roots"]["passed_over"]["projects"][0]["why"] = json!("empty_root"),
        |profile| profile["roots"]["used"]["roots"][1]["source"] = json!("guessed"),
        |profile| profile["cycles"]["possible"] = json!({ "count": 1 }),
        |profile| {
            profile["cycles"]["possible"] = json!({
                "count": 0,
                "largest": { "count": 2, "total": 2, "truncated": false, "files": ["w.py", "x.py"] }
            });
        },
    ];

    let met: Vec<bool> = changed
        .into_iter()
        .map(|plant| meets(&planted(plant)))
        .collect();

    assert_eq!(met, [false; 6]);
}
