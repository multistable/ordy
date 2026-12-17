// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the reading of a tree through its links, each against a statement of 1.33 to 1.66 of `docs/spec/graph.md`: where a link leads, here; what stands at each path, and the links left out, in `links/standing.rs`; the bound, in `links/bound.rs`, and what it counts, in paths and in bytes, in `links/counted.rs`; entries that are no tree's, in `links/refused.rs`; and what a codebase holds through its tree's links (1.13, 1.14, 1.67 to 1.78), in `links/codebase.rs`.
//!
//! Where Python has an answer for a tree, the test's doc states it: Python 3.15.2 was asked, isolated, for the module at each link's path of the tree as it stands on a disk, and for the file that the module was loaded from as the system resolves it.

use crate::written::{Entry, NotThrough, Stands, Through, through};

mod bound;
mod codebase;
mod counted;
mod founded;
mod refused;
mod standing;

/// Returns `entries` read through their links; a test that calls it gives
/// a tree's entries.
fn read(entries: &[Entry]) -> Through {
    through(entries).expect("the entries are a tree's")
}

/// Returns the entry of a file at `path`.
fn file(path: &str) -> Entry {
    Entry::at(path, Stands::File)
}

/// Returns the entry of a link at `path` whose target is `target`.
fn link(path: &str, target: &str) -> Entry {
    Entry::at(path, Stands::Link(target.as_bytes().to_vec()))
}

/// Returns the entry of a nested tree at `path`.
fn nested(path: &str) -> Entry {
    Entry::at(path, Stands::Nested)
}

/// Returns each path with the path of the file whose bytes it holds, as
/// bytes.
fn standing(files: &[(&str, &str)]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let bytes = |(path, of): &(&str, &str)| (path.as_bytes().to_vec(), of.as_bytes().to_vec());
    files.iter().map(bytes).collect()
}

/// Returns each path with why the link there is left out, as bytes.
fn left(links: &[(&str, NotThrough)]) -> Vec<(Vec<u8>, NotThrough)> {
    let bytes = |(path, why): &(&str, NotThrough)| (path.as_bytes().to_vec(), *why);
    links.iter().map(bytes).collect()
}

/// Returns the links that `read` leaves out, each path as text.
fn left_out(read: &Through) -> Vec<(String, NotThrough)> {
    let text =
        |(path, why): &(Vec<u8>, NotThrough)| (String::from_utf8_lossy(path).into_owned(), *why);
    read.left_out.iter().map(text).collect()
}

/// Returns the paths at which `read` gives a file that the tree does not
/// list there, each with the path of the file whose bytes it holds.
fn at_links(read: &Through) -> Vec<(Vec<u8>, Vec<u8>)> {
    let linked = |(path, of): &&(Vec<u8>, Vec<u8>)| path != of;
    read.files.iter().filter(linked).cloned().collect()
}

/// A link to a link, and a link through a link, lead where those links lead.
///
/// Scenario: a tree holds `pkg/__init__.py`, `pkg/kept.py` and `pkg/sub/deep.py`, and four links at its top: `folder` to `pkg`; `again` to `folder`, a link; `through.py` to `folder/kept.py`, through a link; and `tolink.py` to `through.py`. Python loads `folder.kept`, `again.kept`, `through` and `tolink` from `pkg/kept.py`, and `again.sub.deep` from `pkg/sub/deep.py`.
///
/// Expected behavior:
/// - under `again` and under `folder` stands each file of `pkg`, at the same path from it, with that file's path;
/// - `through.py` and `tolink.py` are files that hold the bytes of `pkg/kept.py`;
/// - no link is left out, and the reading is not cut at the bound.
#[test]
fn a_link_to_a_link_and_a_link_through_a_link_lead_where_those_links_lead() {
    let tree = [
        file("pkg/__init__.py"),
        file("pkg/kept.py"),
        file("pkg/sub/deep.py"),
        link("folder", "pkg"),
        link("again", "folder"),
        link("through.py", "folder/kept.py"),
        link("tolink.py", "through.py"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("again/__init__.py", "pkg/__init__.py"),
            ("again/kept.py", "pkg/kept.py"),
            ("again/sub/deep.py", "pkg/sub/deep.py"),
            ("folder/__init__.py", "pkg/__init__.py"),
            ("folder/kept.py", "pkg/kept.py"),
            ("folder/sub/deep.py", "pkg/sub/deep.py"),
            ("through.py", "pkg/kept.py"),
            ("tolink.py", "pkg/kept.py"),
        ])
    );
    assert_eq!((left_out(&read), read.cut), (Vec::new(), false));
}

/// A target's parts `.` and empty count for nothing, a part `..` names the folder above, and a `/` after a file leads to nothing.
///
/// Scenario: a tree holds `pkg/__init__.py`, `pkg/kept.py` and `pkg/sub/deep.py`, and seven links: `slash` to `pkg/`; `dots.py` to `./pkg//sub/../kept.py`; `pkg/sub/up.py` to `../kept.py`; `fileslash.py` to `pkg/kept.py/`; `onfile.py` to `pkg/kept.py/../kept.py`; `dotfile.py` to `pkg/kept.py/.`; and `linkslash.py` to `dots.py/`, a `/` after a link to a file. Python loads `slash.kept` from `pkg/kept.py`, and finds no module `fileslash` and none `onfile`.
///
/// Expected behavior:
/// - under `slash` stands each file of `pkg`, and `dots.py` and `pkg/sub/up.py` hold the bytes of `pkg/kept.py`;
/// - the four links whose targets write a `/` after a file are left out, each as leading to nothing.
#[test]
fn a_target_is_read_part_by_part_and_a_slash_after_a_file_leads_to_nothing() {
    let tree = [
        file("pkg/__init__.py"),
        file("pkg/kept.py"),
        file("pkg/sub/deep.py"),
        link("slash", "pkg/"),
        link("dots.py", "./pkg//sub/../kept.py"),
        link("pkg/sub/up.py", "../kept.py"),
        link("fileslash.py", "pkg/kept.py/"),
        link("onfile.py", "pkg/kept.py/../kept.py"),
        link("dotfile.py", "pkg/kept.py/."),
        link("linkslash.py", "dots.py/"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("dots.py", "pkg/kept.py"),
            ("pkg/sub/up.py", "pkg/kept.py"),
            ("slash/__init__.py", "pkg/__init__.py"),
            ("slash/kept.py", "pkg/kept.py"),
            ("slash/sub/deep.py", "pkg/sub/deep.py"),
            ("slash/sub/up.py", "pkg/kept.py"),
        ])
    );
    assert_eq!(
        read.left_out,
        left(&[
            ("dotfile.py", NotThrough::Nothing),
            ("fileslash.py", NotThrough::Nothing),
            ("linkslash.py", NotThrough::Nothing),
            ("onfile.py", NotThrough::Nothing),
        ])
    );
}

/// A link whose target names what the tree does not hold, by its exact bytes, leads to nothing.
///
/// Scenario: a tree holds `pkg/kept.py` and a file whose name is the bytes `caf\xe9.py`, which are no UTF-8, and six links: `nothing.py` to `pkg/absent.py`; `case` to `PKG`, the folder's name in another case; `empty.py`, whose target is empty; `bytes.py`, whose target is the bytes `caf\xe9.py`; `other.py`, whose target is `caf\xc3\xa9.py`, the same letter as UTF-8; and `beyond.py` to `pkg/absent/../kept.py`. Python finds no module `nothing`; on a disk that folds case it loads `case.kept`, which this reading does not follow.
///
/// Expected behavior:
/// - `bytes.py` holds the bytes of the file named by those exact bytes;
/// - the other five are left out, each as leading to nothing.
#[test]
fn a_link_to_what_the_tree_does_not_hold_by_its_exact_bytes_leads_to_nothing() {
    let named = b"caf\xe9.py".to_vec();
    let tree = [
        file("pkg/kept.py"),
        Entry {
            path: named.clone(),
            stands: Stands::File,
        },
        link("nothing.py", "pkg/absent.py"),
        link("case", "PKG"),
        link("empty.py", ""),
        Entry::at("bytes.py", Stands::Link(named.clone())),
        link("other.py", "caf\u{e9}.py"),
        link("beyond.py", "pkg/absent/../kept.py"),
    ];

    let read = read(&tree);

    assert_eq!(at_links(&read), [(b"bytes.py".to_vec(), named)]);
    assert_eq!(
        read.left_out,
        left(&[
            ("beyond.py", NotThrough::Nothing),
            ("case", NotThrough::Nothing),
            ("empty.py", NotThrough::Nothing),
            ("nothing.py", NotThrough::Nothing),
            ("other.py", NotThrough::Nothing),
        ])
    );
}

/// A link whose target is written from a system's root, climbs above the top, or meets a nested tree leads outside.
///
/// Scenario: a tree holds `pkg/__init__.py` and a nested tree at `vendor/kept`, and seven links: `whole.py` to `/srv/far.py`; `dots.py` to `../far.py`, from the top; `back.py` to `../tree/pkg/__init__.py`, which climbs above the top and names the tree's own folder again; `pkg/deep.py` to `../../far.py`; `vendored` to `vendor/kept`; `under.py` to `vendor/kept/inside.py`; and `across.py` to `vendor/kept/../../pkg/__init__.py`, which comes back out of the nested tree. On the disk where they were made, Python loads `dots`, `whole` and `back`, each from a file that the system reaches: this reading follows none of them.
///
/// Expected behavior:
/// - no file stands at a path through a link;
/// - each of the seven is left out as leading outside.
#[test]
fn a_link_that_leaves_the_tree_by_its_root_by_a_climb_or_by_a_nested_tree_leads_outside() {
    let tree = [
        file("pkg/__init__.py"),
        nested("vendor/kept"),
        link("whole.py", "/srv/far.py"),
        link("dots.py", "../far.py"),
        link("back.py", "../tree/pkg/__init__.py"),
        link("pkg/deep.py", "../../far.py"),
        link("vendored", "vendor/kept"),
        link("under.py", "vendor/kept/inside.py"),
        link("across.py", "vendor/kept/../../pkg/__init__.py"),
    ];

    let read = read(&tree);

    assert_eq!(at_links(&read), Vec::new());
    assert_eq!(
        read.left_out,
        left(&[
            ("across.py", NotThrough::Outside),
            ("back.py", NotThrough::Outside),
            ("dots.py", NotThrough::Outside),
            ("pkg/deep.py", NotThrough::Outside),
            ("under.py", NotThrough::Outside),
            ("vendored", NotThrough::Outside),
            ("whole.py", NotThrough::Outside),
        ])
    );
}

/// A link whose target comes back to the link itself leads nowhere, and a link whose target meets a link that does not lead inside the tree leads as that one does.
///
/// Scenario: a tree holds `pkg/kept.py` and eleven links: `one` to `two` and `two` to `one`; `self.py` to `self.py`; `third.py` to `one/kept.py`; `ring/a` to `b/x`, `ring/b` to `c/x` and `ring/c` to `a/x`, three that lead round; `out` to `/srv` and `via_out.py` to `out/kept.py`; `gone` to `absent` and `via_gone.py` to `gone/kept.py`. Python finds no module `one`.
///
/// Expected behavior:
/// - `one`, `two`, `self.py` and the three of `ring` are loops, and so is `third.py`, whose way meets one;
/// - `out` and `via_out.py` lead outside, and `gone` and `via_gone.py` to nothing;
/// - no file stands at a path through a link.
#[test]
fn a_link_back_to_itself_is_a_loop_and_a_way_that_meets_a_link_leads_as_that_link() {
    let tree = [
        file("pkg/kept.py"),
        link("one", "two"),
        link("two", "one"),
        link("self.py", "self.py"),
        link("third.py", "one/kept.py"),
        link("ring/a", "b/x"),
        link("ring/b", "c/x"),
        link("ring/c", "a/x"),
        link("out", "/srv"),
        link("via_out.py", "out/kept.py"),
        link("gone", "absent"),
        link("via_gone.py", "gone/kept.py"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[
            ("gone", NotThrough::Nothing),
            ("one", NotThrough::Loop),
            ("out", NotThrough::Outside),
            ("ring/a", NotThrough::Loop),
            ("ring/b", NotThrough::Loop),
            ("ring/c", NotThrough::Loop),
            ("self.py", NotThrough::Loop),
            ("third.py", NotThrough::Loop),
            ("two", NotThrough::Loop),
            ("via_gone.py", NotThrough::Nothing),
            ("via_out.py", NotThrough::Outside),
        ])
    );
    assert_eq!(at_links(&read), Vec::new());
}

/// A link to the folder in which it stands, or to a folder above that one, is a loop.
///
/// Scenario: a tree holds `pkg/helper.py` and `pkg/sub/deep.py`, and five links: `pkg/loop` to `.`, the folder in which it stands; `pkg/sub/up` to `..`, the folder above; `pkg/sub/top` to `../..`, the tree's top; `pkg/sub/down` to `../sub/../../pkg/sub`, its own folder by another way; and `pkg/below` to `sub`, a folder beneath its own, which is none of these. `CPython` 3.15.2, asked on a disk for a package whose folder holds a link to the folder itself, loaded a module under the link's name and went on so through 32 links one under another, and found no module through a 33rd: this reading leaves each of the four out at every path.
///
/// Expected behavior:
/// - each of the first four is left out as a loop, at its own path and at its path under `pkg/below`;
/// - `pkg/below` is read through: `pkg/below/deep.py` holds the bytes of `pkg/sub/deep.py`, and no other file stands at a path through a link.
#[test]
fn a_link_to_the_folder_in_which_it_stands_or_to_one_above_is_a_loop() {
    let tree = [
        file("pkg/helper.py"),
        file("pkg/sub/deep.py"),
        link("pkg/loop", "."),
        link("pkg/sub/up", ".."),
        link("pkg/sub/top", "../.."),
        link("pkg/sub/down", "../sub/../../pkg/sub"),
        link("pkg/below", "sub"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[
            ("pkg/below/down", NotThrough::Loop),
            ("pkg/below/top", NotThrough::Loop),
            ("pkg/below/up", NotThrough::Loop),
            ("pkg/loop", NotThrough::Loop),
            ("pkg/sub/down", NotThrough::Loop),
            ("pkg/sub/top", NotThrough::Loop),
            ("pkg/sub/up", NotThrough::Loop),
        ])
    );
    assert_eq!(
        at_links(&read),
        standing(&[("pkg/below/deep.py", "pkg/sub/deep.py")])
    );
}

/// Two links that lead to each other's folders are each read through once.
///
/// Scenario: a tree holds `left/l.py` and `right/r.py`, the link `left/to_right` to `../right` and the link `right/to_left` to `../left`. `CPython` 3.15.2, asked on a disk for two packages whose folders each hold a link to the other's, loaded `left.to_right`, `left.to_right.to_left` and so on through 32 links one under another, and found no module through a 33rd: this reading leaves a link out at a path where it leads to a folder in which the tree lists a link that is read through on the way.
///
/// Expected behavior:
/// - `left/to_right/r.py` holds the bytes of `right/r.py`, and `right/to_left/l.py` those of `left/l.py`;
/// - the link `right/to_left` stands at `left/to_right/to_left`, and is left out there as a loop, as `left/to_right` is at `right/to_left/to_right`;
/// - neither link is left out at its own path.
#[test]
fn two_links_that_lead_to_each_other_s_folders_are_each_read_through_once() {
    let tree = [
        file("left/l.py"),
        file("right/r.py"),
        link("left/to_right", "../right"),
        link("right/to_left", "../left"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("left/to_right/r.py", "right/r.py"),
            ("right/to_left/l.py", "left/l.py")
        ])
    );
    assert_eq!(
        read.left_out,
        left(&[
            ("left/to_right/to_left", NotThrough::Loop),
            ("right/to_left/to_right", NotThrough::Loop),
        ])
    );
}

/// A link met under a link that is read through leads from the folder in which it stands itself.
///
/// Scenario: a tree holds `lib/x.py` and `store/y.py`, the link `store/alias` to `../lib`, and the link `app/s` to `../store`. Read from the folder `app/s`, where it is met, `../lib` would name `app/lib`, which the tree does not hold. Python loads `app.s.y` from `store/y.py`, and `app.s.alias.x` and `store.alias.x` from `lib/x.py`.
///
/// Expected behavior:
/// - `app/s/y.py` holds the bytes of `store/y.py`;
/// - `app/s/alias/x.py` and `store/alias/x.py` hold the bytes of `lib/x.py`;
/// - no link is left out.
#[test]
fn a_link_met_under_a_link_read_through_leads_from_the_folder_in_which_it_stands() {
    let tree = [
        file("lib/x.py"),
        file("store/y.py"),
        link("store/alias", "../lib"),
        link("app/s", "../store"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("app/s/alias/x.py", "lib/x.py"),
            ("app/s/y.py", "store/y.py"),
            ("store/alias/x.py", "lib/x.py"),
        ])
    );
    assert_eq!(left_out(&read), Vec::new());
}

/// A file's name in a target is matched by its exact bytes, as a folder's is: a name that the tree holds in another case of its letters names nothing.
///
/// Scenario: a tree holds `pkg/kept.py` and `data/Notes.txt`, and three links: `shout.py` to `pkg/KEPT.py`; `quiet.txt` to `data/notes.txt`; and `exact.py` to `pkg/kept.py`.
///
/// Expected behavior:
/// - `shout.py` and `quiet.txt`, each of which writes a file's name in another case, are left out as leading to nothing;
/// - `exact.py` is read through, with the path `pkg/kept.py`.
#[test]
fn a_file_s_name_in_another_case_of_its_letters_names_nothing() {
    let tree = [
        file("pkg/kept.py"),
        file("data/Notes.txt"),
        link("shout.py", "pkg/KEPT.py"),
        link("quiet.txt", "data/notes.txt"),
        link("exact.py", "pkg/kept.py"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[
            ("quiet.txt", NotThrough::Nothing),
            ("shout.py", NotThrough::Nothing),
        ])
    );
    assert_eq!(at_links(&read), standing(&[("exact.py", "pkg/kept.py")]));
}

/// A NUL byte in a target is a byte of a name as any other: the target is not cut at it.
///
/// Scenario: a tree holds `conf/base.toml`, the link `conf/live.toml` whose target is the bytes `base.toml`, a NUL byte and `.old`, and the link `conf/plain.toml` to `base.toml`. Git 2.50.1 stored such a target whole, and its checkout wrote the link cut at the NUL byte, which the system then followed to the file.
///
/// Expected behavior:
/// - `conf/live.toml` is left out as leading to nothing, since the tree holds no entry of that whole name;
/// - `conf/plain.toml` is read through, with the path `conf/base.toml`.
#[test]
fn a_nul_byte_in_a_target_is_a_byte_of_a_name_as_any_other() {
    let tree = [
        file("conf/base.toml"),
        Entry::at("conf/live.toml", Stands::Link(b"base.toml\0.old".to_vec())),
        link("conf/plain.toml", "base.toml"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[("conf/live.toml", NotThrough::Nothing)])
    );
    assert_eq!(
        at_links(&read),
        standing(&[("conf/plain.toml", "conf/base.toml")])
    );
}

/// A target that names, on its way, a link to the folder above leads on from that folder: that link leads inside the tree, though it is left out at its own path.
///
/// Scenario: a tree holds `pkg/core.py` and `pkg/sub/x.py`, and three links in `pkg/sub`: `up` to `..`, the folder above its own; `via.py` to `up/core.py`; and `round.py` to `up/sub/up/core.py`, which names `up` twice.
///
/// Expected behavior:
/// - `via.py` and `round.py` are read through, each with the path `pkg/core.py`;
/// - `up` alone is left out, as a loop at its own path, and nothing stands under it.
#[test]
fn a_target_that_names_a_link_to_the_folder_above_leads_on_from_that_folder() {
    let tree = [
        file("pkg/core.py"),
        file("pkg/sub/x.py"),
        link("pkg/sub/up", ".."),
        link("pkg/sub/via.py", "up/core.py"),
        link("pkg/sub/round.py", "up/sub/up/core.py"),
    ];

    let read = read(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("pkg/sub/round.py", "pkg/core.py"),
            ("pkg/sub/via.py", "pkg/core.py"),
        ])
    );
    assert_eq!(read.left_out, left(&[("pkg/sub/up", NotThrough::Loop)]));
}

/// Each byte of a name counts: a `\`, a space at a name's end and a letter in another normal form of Unicode each make another name.
///
/// Scenario: a tree holds `lib/core.py` and `lib/caf\u{e9}.py`, named with a composed letter, and four links in `links`: `back.py`, whose target writes `\` where a path has `/`; `spaced.py`, whose target is that of `plain.py` with a space after it; `other_form.py`, whose target names the second file with its letter decomposed, a plain letter and a combining accent; and `plain.py` to `../lib/core.py`.
///
/// Expected behavior:
/// - `back.py`, `spaced.py` and `other_form.py` are each left out as leading to nothing: the tree holds no entry of those bytes;
/// - `plain.py` is read through, with the path `lib/core.py`.
#[test]
fn a_backslash_a_space_and_another_normal_form_each_make_another_name() {
    let tree = [
        file("lib/core.py"),
        file("lib/caf\u{e9}.py"),
        link("links/back.py", "..\\lib\\core.py"),
        link("links/spaced.py", "../lib/core.py "),
        link("links/other_form.py", "../lib/cafe\u{301}.py"),
        link("links/plain.py", "../lib/core.py"),
    ];

    let read = read(&tree);

    assert_eq!(
        read.left_out,
        left(&[
            ("links/back.py", NotThrough::Nothing),
            ("links/other_form.py", NotThrough::Nothing),
            ("links/spaced.py", NotThrough::Nothing),
        ])
    );
    assert_eq!(
        at_links(&read),
        standing(&[("links/plain.py", "lib/core.py")])
    );
}
