// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording as read: every field, the last line feed, the order of paths and places, the fields a reader does not know, and the depth it reads.

use serde_json::json;

use super::example::{EXAMPLE, example, planted, used};
use crate::{Actor, DEPRECATED_RECORDING_VERSION, Ran, Recording, Use};

/// The page's example is read with every field of the first line and of a path's line.
///
/// Scenario: the example recording of 6.5, which holds every key of an actor and every use, is read.
///
/// Expected behavior:
/// - the recording is exactly the one the example states: its producer, name and commit, a whole run, its four actors in their order, and its four paths in the order of the paths, `**` first, each use with its places.
#[test]
fn the_page_s_example_is_read_with_every_field() {
    let read = Recording::read(EXAMPLE.as_bytes());

    assert_eq!(read, Ok(example()));
}

/// A recording of version 0, deprecated, is read as the same recording as one of version 1, but for the version that it states.
///
/// Scenario: the page's example is read with its first line's `format_version` given as `0`, the version that a recorder wrote before the format moved to `1`.
///
/// Expected behavior:
/// - the recording is exactly the one the example states, as where it is of version 1, but that its version is `0`, the deprecated one.
#[test]
fn a_recording_of_version_0_is_read_as_the_same_recording_as_one_of_version_1() {
    let given = planted(1, |value| value["format_version"] = json!(0));

    let read = Recording::read(given.as_bytes());

    assert_eq!(
        read,
        Ok(Recording {
            version: DEPRECATED_RECORDING_VERSION,
            ..example()
        })
    );
}

/// A line whose path is `.` is read as the top folder's, in the order of the paths.
///
/// Scenario: the example gains a line whose path is `.`, listed by the test, its first actor.
///
/// Expected behavior:
/// - the recording is the example's with the path `.`, listed by place `0`, between `**` and `shop/plugins`.
#[test]
fn a_line_whose_path_is_dot_is_read_as_the_top_folder_s() {
    let given = format!("{EXAMPLE}{{\"path\":\".\",\"listed\":[0]}}\n");
    let mut expected = example();
    expected.paths.insert(1, used(".", [&[], &[], &[0], &[]]));

    let read = Recording::read(given.as_bytes());

    assert_eq!(read, Ok(expected));
}

/// A folder whose path is `.` is read as the top folder, an actor of its own.
///
/// Scenario: the example's folder, its second actor, is given as `.`.
///
/// Expected behavior:
/// - the recording is the example's with its second actor the folder `.`.
#[test]
fn a_folder_whose_path_is_dot_is_read_as_the_top_folder() {
    let given = planted(1, |value| value["actors"][1] = json!({ "folder": "." }));
    let mut expected = example();
    expected.actors[1] = Actor::Folder(".".to_owned());

    let read = Recording::read(given.as_bytes());

    assert_eq!(read, Ok(expected));
}

/// A recording of part of a suite, with no path, is read with its last line feed or without it.
///
/// Scenario: the example's first line alone, with `whole` set to `false`, is read once ended by a line feed and once not.
///
/// Expected behavior:
/// - both are read as the same recording: a run of part of the suite, the example's four actors, and no path.
#[test]
fn a_recording_of_part_of_a_suite_with_no_path_is_read_with_or_without_its_last_line_feed() {
    let line = planted(1, |value| value["whole"] = json!(false));
    let first = line.lines().next().unwrap_or_default();
    let mut expected = example();
    expected.ran = Ran::Part;
    expected.paths = Vec::new();

    let ended = Recording::read(format!("{first}\n").as_bytes());
    let unended = Recording::read(first.as_bytes());

    assert_eq!(ended, Ok(expected.clone()));
    assert_eq!(unended, Ok(expected));
}

/// The paths are returned in their order, and each use's places in theirs and once each, whatever order the lines gave.
///
/// Scenario: the example's path lines are given last first, and the line of `shop/prices.yaml` gives `opened` as `[3, 0, 3]`.
///
/// Expected behavior:
/// - the recording is the example's, its paths in their order and `opened` of `shop/prices.yaml` holding `0` then `3`;
/// - `Used::of` returns each use's places: `[0, 3]` opened and `[1]` checked of `shop/prices.yaml`, none loaded or listed.
#[test]
fn paths_and_places_are_returned_in_their_order_whatever_order_the_lines_gave() {
    let mut lines: Vec<&str> = EXAMPLE.lines().collect();
    lines[1..].reverse();
    let given = lines
        .join("\n")
        .replace("\"opened\":[0,3]", "\"opened\":[3,0,3]");

    let read = Recording::read(given.as_bytes());

    assert_eq!(read, Ok(example()));
    let prices = used("shop/prices.yaml", [&[0, 3], &[], &[], &[1]]);
    let of = Use::ALL.map(|each| prices.of(each).to_vec());
    assert_eq!(of, [vec![0, 3], vec![], vec![], vec![1]]);
}

/// A reader ignores a field that it does not know, on the first line, in an actor and on a path's line.
///
/// Scenario: the example is read with a field `seen` added to its first line, to its first actor and to the line of `**`, each holding an object.
///
/// Expected behavior:
/// - the recording is exactly the example's.
#[test]
fn a_reader_ignores_a_field_that_it_does_not_know_on_every_line() {
    let first = planted(1, |value| {
        value["seen"] = json!({ "at": 1 });
        value["actors"][0]["seen"] = json!({ "at": 2 });
    });
    let mut lines: Vec<String> = first.lines().take(1).map(str::to_owned).collect();
    lines.extend(EXAMPLE.lines().skip(1).map(str::to_owned));
    let last = lines.len() - 1;
    lines[last] = r#"{"path":"**","listed":[2],"seen":{"at":3}}"#.to_owned();

    let read = Recording::read(lines.join("\n").as_bytes());

    assert_eq!(read, Ok(example()));
}

/// Each key of an actor is read as its actor, and the run as the run.
///
/// Scenario: a recording whose actors are one of each key, `run` first, and whose one path is opened by all four, is read.
///
/// Expected behavior:
/// - the actors are the run, the test `t/test_a.py`, the folder `t` and the file `a.py`, in that order, and the path's opened places are `0` to `3`.
#[test]
fn each_key_of_an_actor_is_read_as_its_actor() {
    let given = concat!(
        r#"{"format_version":1,"producer":"p","name":"n","commit":"c","whole":true,"actors":[{"run":true},{"test":"t/test_a.py"},{"folder":"t"},{"file":"a.py"}]}"#,
        "\n",
        r#"{"path":"data.json","opened":[0,1,2,3]}"#,
    );

    let read = Recording::read(given.as_bytes()).map(|read| (read.actors, read.paths));

    assert_eq!(
        read,
        Ok((
            vec![
                Actor::Run,
                Actor::Test("t/test_a.py".to_owned()),
                Actor::Folder("t".to_owned()),
                Actor::File("a.py".to_owned()),
            ],
            vec![used("data.json", [&[0, 1, 2, 3], &[], &[], &[]])]
        ))
    );
}
