// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what stands at each path once links are read through, and of the links that are left out at a path, against 1.49 to 1.58 and 1.64 of `docs/spec/graph.md`.

use super::{at_links, file, left, link, nested, read, standing};
use crate::written::{Entry, NotThrough, Stands};

/// A link to a file is read through at its path: a file stands there, given with the path of the file whose bytes it holds, whatever either is named.
///
/// Scenario: a tree holds `pkg/a.py`, `data.txt` and `helper.py`, and three links: `pkg/b.py` to `a.py`; `x.py` to `data.txt`; and `plain` to `helper.py`. `CPython` 3.15.2 loaded `pkg.a` and `pkg.b` of such a tree on a disk as two modules, the second from `pkg/a.py`, and `x` from `data.txt`.
///
/// Expected behavior:
/// - the files are the three that the tree lists, each with its own path, and one at each link's path, each with the path of the file that its link leads to;
/// - no link is left out, no nested tree stands, and the reading is not cut at the bound.
#[test]
fn a_link_to_a_file_is_read_through_at_its_path_whatever_either_is_named() {
    let tree = [
        file("pkg/a.py"),
        file("data.txt"),
        file("helper.py"),
        link("pkg/b.py", "a.py"),
        link("x.py", "data.txt"),
        link("plain", "helper.py"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.files,
        standing(&[
            ("data.txt", "data.txt"),
            ("helper.py", "helper.py"),
            ("pkg/a.py", "pkg/a.py"),
            ("pkg/b.py", "pkg/a.py"),
            ("plain", "helper.py"),
            ("x.py", "data.txt"),
        ])
    );
    assert_eq!(
        (read.left_out, read.nested, read.cut),
        (Vec::new(), Vec::new(), false)
    );
}

/// A link to a folder is read through at its path: what stands under the folder stands under that path too, a file as a file and a nested tree as a nested tree.
///
/// Scenario: a tree holds `shared/lib/__init__.py`, `shared/lib/core.py`, `shared/lib/deep/more.py`, a nested tree at `shared/lib/vendor`, and the link `app/_shared/lib` to `../../shared/lib`. `CPython` 3.15.2 loaded `app._shared.lib.core` of such a tree on a disk from `shared/lib/core.py`, a module apart from `shared.lib.core`.
///
/// Expected behavior:
/// - under the link's path stand the three files, each at the same path from it and with the path at which the tree lists it;
/// - a nested tree stands at `app/_shared/lib/vendor`, beside the one at `shared/lib/vendor`;
/// - the link is not left out.
#[test]
fn a_link_to_a_folder_gives_its_path_the_files_and_the_nested_trees_under_the_folder() {
    let tree = [
        file("shared/lib/__init__.py"),
        file("shared/lib/core.py"),
        file("shared/lib/deep/more.py"),
        nested("shared/lib/vendor"),
        link("app/_shared/lib", "../../shared/lib"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("app/_shared/lib/__init__.py", "shared/lib/__init__.py"),
            ("app/_shared/lib/core.py", "shared/lib/core.py"),
            ("app/_shared/lib/deep/more.py", "shared/lib/deep/more.py"),
        ])
    );
    assert_eq!(
        read.nested,
        [
            b"app/_shared/lib/vendor".to_vec(),
            b"shared/lib/vendor".to_vec()
        ]
    );
    assert_eq!(read.left_out, Vec::new());
}

/// A link that does not lead inside the tree is left out, with why, at each path at which it stands, in whatever order the entries are given.
///
/// Scenario: a tree holds `pkg/kept.py`; the link `pkg/gone.py` to `absent.py`; the link `mirror` to `pkg`; a link whose name is the bytes `caf\xe9.py`, no UTF-8, to `pkg/kept.py`; and the link `far.py` to `/srv/far.py`. The entries are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - at the path that is no text stands a file with the path of `pkg/kept.py`, and under `mirror` the file that stands under `pkg`;
/// - `far.py` is left out as leading outside, and the link to nothing at its own path, `pkg/gone.py`, and at `mirror/gone.py`, under the link that is read through;
/// - the entries in the reverse order are read alike.
#[test]
fn a_link_that_does_not_lead_inside_is_left_out_with_why_at_each_path_at_which_it_stands() {
    let mut tree = vec![
        file("pkg/kept.py"),
        link("pkg/gone.py", "absent.py"),
        link("mirror", "pkg"),
        Entry {
            path: b"caf\xe9.py".to_vec(),
            stands: Stands::Link(b"pkg/kept.py".to_vec()),
        },
        link("far.py", "/srv/far.py"),
    ];

    let first = read(&tree);
    tree.reverse();
    let otherwise = read(&tree);

    let mut linked = vec![(b"caf\xe9.py".to_vec(), b"pkg/kept.py".to_vec())];
    linked.extend(standing(&[("mirror/kept.py", "pkg/kept.py")]));
    assert_eq!(at_links(&first), linked);
    assert_eq!(
        first.left_out,
        left(&[
            ("far.py", NotThrough::Outside),
            ("mirror/gone.py", NotThrough::Nothing),
            ("pkg/gone.py", NotThrough::Nothing),
        ])
    );
    assert_eq!(first, otherwise);
}

/// A link met under a link is left out as a loop where it leads to the folder in which the tree lists a link read through on the way to it, the one met last among them, or to a folder above such a one.
///
/// Scenario: a tree holds `one/o.py`, `two/in/t.py` and `three/h.py`, and four links: `one/go` to `../two/in`; `two/in/on` to `../../three`; `three/same` to `../two/in`, the folder in which the tree lists `two/in/on`; and `three/up` to `../two`, the folder above that one. Under `one/go` stands `on`, read through there, and under it `same` and `up`.
///
/// Expected behavior:
/// - at `one/go/on/same` and `one/go/on/up` the two links are left out as loops, though neither leads to `one`, the folder of the first link read through, and so they are at `two/in/on/same` and `two/in/on/up`;
/// - at their own paths `three/same` and `three/up` are read through, and `on` is left out as a loop under each, where it leads back to the folder in which the tree lists them;
/// - the files at paths through a link are the five written out, and nothing stands under a path at which a link is left out.
#[test]
fn a_link_met_under_a_link_is_a_loop_where_it_leads_to_the_folder_of_a_link_read_through_on_the_way()
 {
    let tree = [
        file("one/o.py"),
        file("two/in/t.py"),
        file("three/h.py"),
        link("one/go", "../two/in"),
        link("two/in/on", "../../three"),
        link("three/same", "../two/in"),
        link("three/up", "../two"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[
            ("one/go/on/same", NotThrough::Loop),
            ("one/go/on/up", NotThrough::Loop),
            ("three/same/on", NotThrough::Loop),
            ("three/up/in/on", NotThrough::Loop),
            ("two/in/on/same", NotThrough::Loop),
            ("two/in/on/up", NotThrough::Loop),
        ])
    );
    assert_eq!(
        at_links(&read),
        standing(&[
            ("one/go/on/h.py", "three/h.py"),
            ("one/go/t.py", "two/in/t.py"),
            ("three/same/t.py", "two/in/t.py"),
            ("three/up/in/t.py", "two/in/t.py"),
            ("two/in/on/h.py", "three/h.py"),
        ])
    );
}

/// A link that is left out as a loop does not cut the reading at the bound.
///
/// Scenario: a tree holds `pkg/m.py`, the link `pkg/self` to `.`, the folder in which the tree lists it, and the link `mirror` to `pkg`.
///
/// Expected behavior:
/// - `pkg/self` is left out as a loop at its own path and at `mirror/self`;
/// - the reading is not cut at the bound.
#[test]
fn a_link_left_out_as_a_loop_does_not_cut_the_reading_at_the_bound() {
    let tree = [
        file("pkg/m.py"),
        link("pkg/self", "."),
        link("mirror", "pkg"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[
            ("mirror/self", NotThrough::Loop),
            ("pkg/self", NotThrough::Loop),
        ])
    );
    assert!(!read.cut);
}

/// What stands under a folder is told by whole names: a folder whose name only opens with another's holds nothing of that one.
///
/// Scenario: a tree holds `pkg/a.py`, `pkgs_old/b.py`, `pkg-1/c.py` and `pkg01/d.py`, four folders whose names open alike, the last the first path after those under `pkg` in the order of paths, and the link `to` to `pkg`.
///
/// Expected behavior:
/// - under `to` stands `a.py` alone, with the path `pkg/a.py`.
#[test]
fn what_stands_under_a_folder_is_told_by_whole_names() {
    let tree = [
        file("pkg/a.py"),
        file("pkgs_old/b.py"),
        file("pkg-1/c.py"),
        file("pkg01/d.py"),
        link("to", "pkg"),
    ];

    let read = read(&tree);

    assert_eq!(at_links(&read), standing(&[("to/a.py", "pkg/a.py")]));
}

/// A folder above another is told by whole names: a link to a folder whose name only opens the name of its own folder is read through.
///
/// Scenario: a tree holds `store/s.py`, `store2/t.py` and the link `store2/back` to `../store`: `store` is no folder above `store2`, though its name opens that one's.
///
/// Expected behavior:
/// - `store2/back` is read through: under it stands `s.py`, with the path `store/s.py`;
/// - no link is left out.
#[test]
fn a_folder_above_another_is_told_by_whole_names() {
    let tree = [
        file("store/s.py"),
        file("store2/t.py"),
        link("store2/back", "../store"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[("store2/back/s.py", "store/s.py")])
    );
    assert_eq!(read.left_out, Vec::new());
}
