// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one small graph that the snapshot's tests share: its content as it is given to a builder, its 32 sections written out by hand, and a snapshot put together from sections with a writer of the tests' own.

use crate::line::numbered as line;
use crate::{Builder, Certainty, Given, Graph, Head, Kind, Loads, Means, Section, Snapshot};
use crate::{Declared, Fails, Raised};

/// How a missing import fails that is caught and looked up in no module,
/// raising `ModuleNotFoundError`.
pub(super) const CAUGHT: Fails = Fails {
    caught: true,
    in_a_module: false,
    raised: Raised::ModuleNotFoundError,
    installed: false,
    declared: Declared::Nothing,
    certainty: Certainty::Certain,
};

/// How a missing import fails that is caught and looked up in a module,
/// raising a plain `ImportError`.
pub(super) const LOOKED_UP: Fails = Fails {
    caught: true,
    in_a_module: true,
    raised: Raised::ImportError,
    installed: false,
    declared: Declared::Nothing,
    certainty: Certainty::Certain,
};

/// The number that stands for "none" in a section, written out.
pub(super) const NONE: u32 = 0xFFFF_FFFF;

/// Returns the small graph, frozen: three files, `a.py` and `b.py` source
/// files and `t.py` a test file; five edges of two mechanisms, every hop
/// word and both certainties, two of them one edge row into a target set
/// of `a.py` and `b.py`; the unit `lib` of `a.py` and `b.py`, and the
/// unit `old` of no file; the module names `a` and `pkg.b`, which give
/// those files, and the dotted name `pkg`, which gives a package with no
/// file; three edges into the external packages `httpx`
/// and `pytest`, one by an import statement, one by a call and one by a
/// declaration; and two missing imports of `a.py`, both of `pkg.gone`:
/// at import, caught by nothing and looked up in no module, and later,
/// caught and looked up in a module. The content is given out of its
/// order, and some of it twice: the edge from `a.py` to `b.py` at import
/// as possible on line 2 and as certain on line 9, the edge from `t.py`
/// into `httpx` on lines 12 and 6, and the later missing import caught
/// both times, looked up in a module once and in none once. One
/// edge, one edge into an external package and one missing import are
/// given with no line.
pub(super) fn frozen() -> Snapshot {
    let mut builder = Builder::default();
    builder.unit("old", &[]);
    let declared = (Loads::AtImport, Means::Declaration);
    builder.external_by("t.py", "pytest", declared, None);
    builder.edge(
        "t.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        "import statement",
        line(7),
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::Later,
        "parent package",
        line(4),
    );
    builder.gives("pkg.b", "b.py");
    builder.file("t.py", Kind::Test);
    builder.missing("a.py", "pkg.gone", Loads::Later, None, CAUGHT);
    builder.module("b.py", "pkg.b");
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        "import statement",
        line(2),
    );
    let called = (Loads::Later, Means::Call);
    builder.external_by("t.py", "httpx", called, line(12));
    builder.file("b.py", Kind::Source);
    builder.package("pkg");
    builder.edge(
        "t.py",
        "a.py",
        Certainty::Certain,
        Loads::ForTypes,
        "import statement",
        None,
    );
    builder.edge(
        "t.py",
        "b.py",
        Certainty::Certain,
        Loads::ForTypes,
        "import statement",
        None,
    );
    builder.unit("lib", &["b.py", "a.py"]);
    builder.missing(
        "a.py",
        "pkg.gone",
        Loads::AtImport,
        line(5),
        Fails::default(),
    );
    builder.file("a.py", Kind::Source);
    builder.external("a.py", "httpx", Loads::AtImport, line(3));
    builder.missing("a.py", "pkg.gone", Loads::Later, None, LOOKED_UP);
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        "import statement",
        line(9),
    );
    builder.gives("a", "a.py");
    builder.external_by("t.py", "httpx", called, line(6));
    builder.module("a.py", "a");
    builder.freeze().unwrap()
}

/// Returns `numbers` as a section of numbers of 4 bytes, the lowest byte
/// of each first.
pub(super) fn numbers(numbers: &[u32]) -> Vec<u8> {
    numbers
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

/// The 32 sections of a snapshot, each as its bytes, in the table's order.
#[derive(Clone)]
pub(super) struct Parts(pub(super) Vec<Vec<u8>>);

impl Parts {
    /// Returns the sections of the snapshot `bytes`, each read where the
    /// table of 32 entries says that it lies.
    pub(super) fn of_snapshot(bytes: &[u8]) -> Self {
        let number = |at: usize| {
            let number = u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
            usize::try_from(number).unwrap()
        };
        let section = |entry: usize| {
            let (start, length) = (number(28 + 16 * entry), number(36 + 16 * entry));
            bytes[start..start + length].to_vec()
        };
        Self((0..32).map(section).collect())
    }

    /// Returns the bytes of `section`, to be changed.
    pub(super) fn of(&mut self, section: Section) -> &mut Vec<u8> {
        let at = Section::ALL
            .iter()
            .position(|listed| *listed == section)
            .unwrap();
        &mut self.0[at]
    }

    /// Sets the number at `at` of `section` to `number`.
    pub(super) fn set(&mut self, section: Section, at: usize, number: u32) {
        self.of(section)[at * 4..at * 4 + 4].copy_from_slice(&number.to_le_bytes());
    }

    /// Removes the last number of `section`.
    pub(super) fn pop(&mut self, section: Section) {
        let bytes = self.of(section);
        bytes.truncate(bytes.len() - 4);
    }

    /// Returns the snapshot of the sections: the signature, the major 1,
    /// the minor 0, the seal, the table and the sections, as the layout
    /// states them.
    pub(super) fn assembled(&self) -> Vec<u8> {
        let mut bytes = b"frozen graph\x01\x00\x00\x00\x00\x00\x00\x00".to_vec();
        bytes.extend([0; 8]);
        let mut start = 28 + 16 * self.0.len() as u64;
        for part in &self.0 {
            bytes.extend(start.to_le_bytes());
            bytes.extend((part.len() as u64).to_le_bytes());
            start += part.len() as u64;
        }
        bytes.extend(self.0.iter().flatten());
        resealed(bytes)
    }
}

/// Returns the sections of the small graph, written out by hand from the
/// layout: the files `a.py`, `b.py` and `t.py` are 0, 1 and 2; the labels
/// `import statement` and `parent package` 0 and 1; the units `lib` and
/// `old` 0 and 1; the external packages `httpx` and `pytest` 0 and 1; the
/// one target set, of `a.py` and `b.py`, 0. A row into one file holds the
/// file with the highest bit set: `b.py` alone is `0x8000_0001`. A row's
/// manner is four bytes, lowest first: 0 certain or 1 possible; 0 at
/// import, 1 later or 2 for types only; then its label in two. A line is its
/// number, and 0 where none is kept.
pub(super) fn parts() -> Parts {
    Parts(vec![
        // The paths' offsets: three paths of four bytes each.
        numbers(&[0, 4, 8, 12]),
        // Where each file's rows start: two of `a.py`, none of `b.py`, two of `t.py`.
        numbers(&[0, 2, 2, 4]),
        // Each row's target, by its manner and then its line: `a.py`'s two to `b.py`
        // alone; `t.py`'s to `b.py` alone, then to the target set of `a.py` and `b.py`.
        numbers(&[0x8000_0001, 0x8000_0001, 0x8000_0001, 0]),
        // Their manners: certain at import by label 0; possible later by label 1;
        // possible at import by label 0; certain for types only by label 0.
        numbers(&[0x0000_0000, 0x0001_0101, 0x0000_0001, 0x0000_0200]),
        // Their lines: 9, where the edge is given as certain, and not 2, where it
        // is given as possible; 4; 7; none.
        numbers(&[9, 4, 7, 0]),
        // Where the one target set's files start, and end: two files.
        numbers(&[0, 2]),
        // Its files: `a.py` and `b.py`.
        numbers(&[0, 1]),
        // The labels' offsets: 16 bytes, then 14.
        numbers(&[0, 16, 30]),
        // The units' names' offsets: `lib`, `old`.
        numbers(&[0, 3, 6]),
        // Where each unit's files start: two in `lib`, none in `old`.
        numbers(&[0, 2, 2]),
        // The files of `lib`.
        numbers(&[0, 1]),
        // Each file's unit: `lib`, `lib`, none.
        numbers(&[0, 0, NONE]),
        // The offsets of the dotted names that give something: `a`, `pkg`, `pkg.b`.
        numbers(&[0, 1, 4, 9]),
        // What each gives: `a.py`, a package with no file, `b.py`.
        numbers(&[0, NONE, 1]),
        // Each file's module name: `a`, `pkg.b`, none.
        numbers(&[0, 2, NONE]),
        // The import roots' offsets: `httpx`, `pytest`.
        numbers(&[0, 5, 11]),
        // Where each file's edges into external packages start: one from `a.py`, two from `t.py`.
        numbers(&[0, 1, 1, 3]),
        // The package of each: `httpx`; then `httpx` and `pytest`.
        numbers(&[0, 0, 1]),
        // Their lines: 3; 6, the lesser of 12 and 6; none.
        numbers(&[3, 6, 0]),
        // Where each file's missing imports start: two of `a.py`.
        numbers(&[0, 2, 2, 2]),
        // The offsets of their names: `pkg.gone` twice.
        numbers(&[0, 8, 16]),
        // Their lines: 5 at import; none later.
        numbers(&[5, 0]),
        // The kinds: source, source, test.
        vec![0, 0, 1],
        // The hop word and the means of each edge into an external package:
        // at import by a statement, 0; later by a call, 4 and 2; at import by
        // a declaration, 1.
        vec![0, 6, 1],
        // The hop word of each missing import: at import; later.
        vec![0, 1],
        // How each fails: caught by nothing, 1; caught, looked up in a
        // module and raising a plain `ImportError`, 6.
        vec![1, 6],
        b"a.pyb.pyt.py".to_vec(),
        b"import statementparent package".to_vec(),
        b"libold".to_vec(),
        b"apkgpkg.b".to_vec(),
        b"httpxpytest".to_vec(),
        b"pkg.gonepkg.gone".to_vec(),
    ])
}

/// Returns `bytes` sealed again as the layout states: bytes 20 to 27 are
/// the seal of the 20 bytes before them and of every byte after them.
/// Bytes shorter than a header are returned as they are.
pub(super) fn resealed(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() >= 28 {
        let seal = facts::seal(&[&bytes[..20], &bytes[28..]]);
        bytes[20..28].copy_from_slice(&seal);
    }
    bytes
}

/// Returns the content of `graph` given to a fresh builder and frozen: the
/// bytes that a freeze writes for what the graph's methods answer.
pub(super) fn frozen_again(graph: &Graph<'_, Head>) -> Vec<u8> {
    let mut builder = Builder::default();
    let path = |file| graph.path(file).unwrap();
    for file in graph.files() {
        builder.file(path(file), graph.kind(file).unwrap());
        if let Some(module) = graph.module(file) {
            builder.module(path(file), module);
        }
        for edge in graph.edges_from(file) {
            let label = graph.label(edge.mechanism).unwrap();
            builder.edge(
                path(edge.from),
                path(edge.to),
                edge.certainty,
                edge.loads,
                label,
                graph.line(edge),
            );
        }
        for edge in graph.externals_from(file) {
            let root = graph.import_root(edge.package).unwrap();
            let entry = (edge.loads, edge.means);
            builder.external_by(path(file), root, entry, graph.external_line(edge));
        }
        for missing in graph.missing_from(file) {
            builder.missing(
                path(file),
                missing.name,
                missing.loads,
                graph.missing_line(missing),
                graph.missing_fails(missing).unwrap(),
            );
        }
    }
    for unit in graph.units() {
        let files: Vec<&str> = graph.unit_files(unit).map(path).collect();
        builder.unit(graph.unit_name(unit).unwrap(), &files);
    }
    for (name, given) in graph.given() {
        match given {
            Given::File(file) => builder.gives(name, path(file)),
            Given::Several(several) => {
                for file in graph.several(several) {
                    builder.gives(name, path(file));
                }
            }
            Given::Package | Given::Nothing => builder.package(name),
        }
    }
    builder.freeze().unwrap().into_bytes()
}
