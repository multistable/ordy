// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the environments of a tree, left out of the codebase by their folders, against 1.80 of `docs/spec/graph.md`.

use crate::written::{Entry, Left, Stands, TOP, held};

use super::super::owned;

/// An environment, a folder beneath the top that holds `pyvenv.cfg`, is left out by its folder, the outermost alone, and nothing under it is read; a `pyvenv.cfg` at the top makes none.
///
/// Scenario: a tree holds `app.py` and a `pyvenv.cfg` at its top; the environment `venv`, with a module, a `pyproject.toml`, a nested tree, a link that leads to nothing and the environment `venv/inner` inside it; and `tools/env`, with a module. It is read as given, and again in the reverse order.
///
/// Expected behavior:
/// - the codebase's one file is `app.py`, and the top its one project;
/// - left out are `tools/env` and `venv`, each as an environment, in the order of their paths, and nothing under either;
/// - the entries given in the reverse order are read alike.
#[test]
fn an_environment_is_left_out_by_its_folder_and_nothing_under_it_is_read() {
    let mut entries = vec![
        Entry::at("app.py", Stands::File),
        Entry::at("pyvenv.cfg", Stands::File),
        Entry::at("venv/pyvenv.cfg", Stands::File),
        Entry::at("venv/lib/site.py", Stands::File),
        Entry::at("venv/pyproject.toml", Stands::File),
        Entry::at("venv/src/kit", Stands::Nested),
        Entry::at("venv/gone.py", Stands::Link(b"absent.py".to_vec())),
        Entry::at("venv/inner/pyvenv.cfg", Stands::File),
        Entry::at("venv/inner/x.py", Stands::File),
        Entry::at("tools/env/pyvenv.cfg", Stands::File),
        Entry::at("tools/env/run.py", Stands::File),
    ];

    let read = held(&entries).expect("the entries are a tree's");
    entries.reverse();
    let otherwise = held(&entries).expect("the entries are a tree's");

    assert_eq!(read.files, owned(&["app.py"]));
    assert_eq!(read.projects, owned(&[TOP]));
    assert_eq!(
        read.left_out,
        [
            (b"tools/env".to_vec(), Left::Environment),
            (b"venv".to_vec(), Left::Environment),
        ]
    );
    assert_eq!(read, otherwise);
}
