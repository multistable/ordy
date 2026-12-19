// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph opened again from the bytes of its snapshot: its files read back, and the bytes that open none, each with why.

use graph::{Builder, Kind};

use super::{Opened, Unopened};

/// Returns the bytes of the snapshot of a graph of two files, `app.py` and `lib/core.py`, given in the other order.
fn two() -> Vec<u8> {
    let mut builder = Builder::default();
    builder.file("lib/core.py", Kind::Source);
    builder.file("app.py", Kind::Source);
    builder.freeze().unwrap().into_bytes()
}

/// A snapshot's bytes open again as the graph frozen, its files in the order of their paths.
///
/// Scenario: the bytes that a graph of `lib/core.py` and `app.py` freezes to are opened.
///
/// Expected behavior:
/// - the graph opens, and its files are `app.py`, then `lib/core.py`.
#[test]
fn a_snapshot_s_bytes_open_again_as_the_graph_frozen() {
    let opened = Opened::read(two()).unwrap();

    assert_eq!(opened.files(), ["app.py", "lib/core.py"]);
}

/// Bytes that are no snapshot, a snapshot of another major, and one damaged each open no graph, and say which.
///
/// Scenario: a line of JSON, the bytes of the snapshot with the first byte of its major raised, and the bytes with their last byte changed are each opened.
///
/// Expected behavior:
/// - the line is `Foreign`;
/// - the snapshot of another major is `OtherLayout`;
/// - the snapshot whose last byte changed is `Damaged`, since it no longer holds its seal.
#[test]
fn bytes_that_are_no_snapshot_of_this_layout_open_no_graph_and_say_which() {
    let foreign = br#"{"format_version":1,"ok":true}"#.to_vec();
    let mut other = two();
    let major = 12;
    other[major] = other[major].wrapping_add(1);
    let mut damaged = two();
    let last = damaged.len() - 1;
    damaged[last] ^= 0xff;

    assert_eq!(Opened::read(foreign).err(), Some(Unopened::Foreign));
    assert_eq!(Opened::read(other).err(), Some(Unopened::OtherLayout));
    assert_eq!(Opened::read(damaged).err(), Some(Unopened::Damaged));
}
