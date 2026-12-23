// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what the tree declares a missing import, as its byte keeps it, and of the stubs that a change leaves, read with the head where it is compared with its bases (2.90 of `docs/spec/graph.md`).

use crate::{Base, Builder, Certainty, Declared, Fails, Graph, Head, Kind, Loads, Snapshot};
use crate::{Role, StubsLeft};

/// Each byte that a snapshot may keep of how a missing import fails opens as what gives it again, and no other opens.
///
/// Scenario: each byte from 0 to 255 is opened as how a missing import fails, and what opens is turned back into a byte.
///
/// Expected behavior:
/// - the bytes below 128 open, but those that hold 64 and not 32, which no declaration gives, and each gives its own byte again;
/// - 32 opens as declared by a stub alone, and 96 as declared by a Cython source.
#[test]
fn each_byte_of_how_a_missing_import_fails_opens_as_what_gives_it_again() {
    let opened: Vec<u8> = (0..=u8::MAX)
        .filter(|byte| Fails::of(*byte).is_some())
        .collect();
    let given: Vec<u8> = (0..128)
        .filter(|byte| byte & 0b0110_0000 != 0b0100_0000)
        .collect();
    assert_eq!(opened, given);
    assert!(
        opened
            .iter()
            .all(|byte| Fails::of(*byte).map(Fails::byte) == Some(*byte))
    );
    let declared = |byte| Fails::of(byte).map(|fails| fails.declared);
    assert_eq!(
        [declared(1), declared(33), declared(97)],
        [
            Some(Declared::Nothing),
            Some(Declared::Stub),
            Some(Declared::Cython)
        ]
    );
}

/// Returns a graph of the package `fast`, its `__init__.py` and each of
/// `files`, each a module of the package by its name, which it gives and
/// is the file's module name, and of `missing`
/// imports of `fast/__init__.py`, each by its name and what the tree
/// declares it.
fn fast(files: &[&str], missing: &[(&str, Declared)]) -> Snapshot {
    let mut builder = Builder::default();
    for (name, path) in [("fast", "__init__")]
        .into_iter()
        .chain(files.iter().map(|it| (*it, *it)))
    {
        let path = format!("fast/{path}.py");
        builder.file(&path, Kind::Source);
        let name = if name == "fast" {
            name.to_owned()
        } else {
            format!("fast.{name}")
        };
        builder.gives(&name, &path);
        builder.module(&path, &name);
    }
    for (name, declared) in missing {
        let fails = Fails {
            declared: *declared,
            ..Fails::default()
        };
        builder.missing("fast/__init__.py", name, Loads::AtImport, None, fails);
    }
    builder.freeze().unwrap()
}

/// Each missing import of a file by its name, whether its stub is left,
/// what the tree declares it and how sure it is that it fails; and the
/// names that the file writes, each with how sure it is.
type Read = (
    Vec<(String, bool, Declared, Certainty)>,
    Vec<(String, Certainty)>,
);

/// Returns what `graph` reads of the missing imports of its
/// `fast/__init__.py`, as [`Read`] holds them.
fn read<R: Role>(graph: &Graph<'_, R>) -> Read {
    let file = graph.file("fast/__init__.py").unwrap();
    let missing = graph.missing_from(file).map(|missing| {
        let fails = graph.missing_fails(missing).unwrap();
        (
            missing.name.to_owned(),
            graph.stub_left(missing),
            fails.declared,
            fails.certainty,
        )
    });
    let written = graph
        .writing_from(file)
        .map(|at| (graph.written(at).unwrap().to_owned(), at.certainty));
    (missing.collect(), written.collect())
}

/// A missing import that a stub alone declares is left where a base gives its missing part as a file, and the kept graph reads as it did.
///
/// Scenario: the head's `fast/__init__.py` has missing imports of `fast.legacy.go`, declared by a stub alone, and of `fast.native`, declared by a Cython source. Its stubs left are found against a base whose `fast.legacy` and `fast.native` give files, against one that gives neither, and against both; the head is read with each, and as it is.
///
/// Expected behavior:
/// - against the first base, and against both, `fast.legacy.go` is left, declared nothing and possible, and writes its name possibly; `fast.native` stays declared by a Cython source and writes nothing;
/// - against the second base alone, and as it is, the head reads as kept: both declared, neither written.
#[test]
fn a_missing_import_that_a_stub_alone_declares_is_left_where_a_base_gives_its_source() {
    let missing = [
        ("fast.legacy.go", Declared::Stub),
        ("fast.native", Declared::Cython),
    ];
    let head = fast(&[], &missing);
    let (sourced, compiled) = (fast(&["legacy", "native"], &[]), fast(&[], &[]));
    let head: Graph<'_, Head> = Graph::of(&head);
    let bases: [Graph<'_, Base>; 2] = [Graph::of(&sourced), Graph::of(&compiled)];

    let (first, second, both) = (
        StubsLeft::of(&head, &bases[..1]),
        StubsLeft::of(&head, &bases[1..]),
        StubsLeft::of(&head, &bases),
    );

    let left = (
        vec![
            (
                "fast.legacy.go".to_owned(),
                true,
                Declared::Nothing,
                Certainty::Possible,
            ),
            (
                "fast.native".to_owned(),
                false,
                Declared::Cython,
                Certainty::Certain,
            ),
        ],
        vec![("fast.legacy.go".to_owned(), Certainty::Possible)],
    );
    assert_eq!(read(&head.with_left(&first)), left);
    assert_eq!(read(&head.with_left(&both)), left);
    let kept = (
        vec![
            (
                "fast.legacy.go".to_owned(),
                false,
                Declared::Stub,
                Certainty::Certain,
            ),
            (
                "fast.native".to_owned(),
                false,
                Declared::Cython,
                Certainty::Certain,
            ),
        ],
        Vec::new(),
    );
    assert_eq!(read(&head.with_left(&second)), kept);
    assert_eq!(read(&head), kept);
}
