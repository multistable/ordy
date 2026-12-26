// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run keeps of its graph, by hand: a record read back as it was written, and bytes that are none; the key's context and the key, each moved by each of its inputs; `tests/hashed.rs` the content ids that a kept table gives without reading a file, and what is read for the others.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use facts::{ContentId, Extractor, seal};
use graph::{AskedBy, LINKER, LazyMode, Loads, Statements};
use ports::{Entry, Extent, GraphKey, Ignoring, Reading, Stamp, Stands, StatedRoot, TreePath};

use super::key::{Context, LAZY, context, context_reading, key};
use super::record::{Layer, Record, Row};
use crate::build::link::IgnoredAt;
use crate::build::read::Stated;
use crate::build::reads::Reads;

mod hashed;

/// Returns the path `path`.
fn at(path: &str) -> TreePath {
    TreePath::new(path).unwrap()
}

/// Returns a stamp of a file of `size` bytes, changed at naught.
const fn stamp(size: u64) -> Stamp {
    Stamp {
        size,
        modified: 0,
        changed: 0,
        device: 1,
        record: 2,
        mode: 0o644,
    }
}

/// Returns a record that holds a row with a stamp and one with none, every count, a file not admitted, one capped and one that installs names, a call whose name its file does not work out, a project of each reading, a missing import at an ignored path, and some bytes as its snapshot.
fn record() -> Record {
    let mut statements = Statements {
        external: 3,
        missing: 1,
        standard_library: 2,
        ..Statements::default()
    };
    statements.packages.insert("httpx".to_owned(), 2);
    let stated = |folder: &str, reading: Reading| Stated {
        folder: folder.to_owned(),
        file: format!("{folder}/pyproject.toml"),
        reading,
    };
    Record {
        key: [9; 32],
        begun: 1_700_000_000_000_000_000,
        table: vec![
            Row {
                path: b"a.py".to_vec(),
                content: [1; 32],
                stamp: Some(stamp(5)),
            },
            Row {
                path: b"b/pyproject.toml".to_vec(),
                content: [2; 32],
                stamp: None,
            },
        ],
        statements,
        not_admitted: vec!["broken.py".to_owned()],
        capped: vec!["deep.py".to_owned()],
        installers: vec!["plugins.py".to_owned()],
        unresolved: vec![graph::UnresolvedCall {
            file: "plugins.py".to_owned(),
            called: "importlib.import_module".to_owned(),
            line: std::num::NonZeroU32::new(12).unwrap(),
        }],
        projects: vec![
            stated(
                "a",
                Reading::Roots(vec![
                    StatedRoot::itself("a/src"),
                    StatedRoot::judged_by("a", "a/pkg").unwrap(),
                ]),
            ),
            stated("b", Reading::Nothing),
            stated("c", Reading::NotRead("`x` is given".to_owned())),
            stated(
                "d",
                Reading::Invalid("the file is no TOML: oops".to_owned()),
            ),
        ],
        ignored: vec![IgnoredAt {
            file: "pkg/__init__.py".to_owned(),
            name: "pkg.version".to_owned(),
            loads: Loads::Later,
            at: "pkg/version.py".to_owned(),
            by: Ignoring {
                file: "pkg/.gitignore".to_owned(),
                line: NonZeroU32::new(2).unwrap(),
            },
        }],
        layer: Layer::of(&asked(), &BTreeSet::from(["pkg/__init__.py".to_owned()])),
        snapshot: b"the snapshot's bytes".to_vec(),
    }
}

/// Returns the bytes of the names asked of a codebase of `a.py` and
/// `plugins.py`: `a.py` asked `pkg.models` on the roots, and `plugins.py`
/// asked `pkg.plugins` as the start of a call listing modules.
fn asked() -> Vec<u8> {
    let asks = [
        ("a.py", "pkg.models", AskedBy::Roots),
        ("plugins.py", "pkg.plugins", AskedBy::Discovery),
    ];
    graph::Asks::written(asks, &["a.py", "plugins.py"]).unwrap()
}

/// A record reads back as it was written, and its table finds each of its paths.
///
/// Scenario: a record that holds a row with a stamp and one with none, the statements counted, a file not admitted, one capped and one that installs names, a project of each of the four readings, a missing import at an ignored path and some bytes as its snapshot is written as bytes and read back; its table is asked for each of its paths and for one that it does not hold.
///
/// Expected behavior:
/// - what is read back is the record written;
/// - the table gives the row of `a.py` and that of `b/pyproject.toml`, and none for `c.py`.
#[test]
fn a_record_reads_back_as_it_was_written() {
    let written = record();

    let read = Record::decode(written.encode());

    assert_eq!(read.as_ref(), Some(&written));
    assert_eq!(
        (
            written.row(b"a.py").map(|row| row.content),
            written.row(b"b/pyproject.toml").map(|row| row.content),
            written.row(b"c.py")
        ),
        (Some([1; 32]), Some([2; 32]), None)
    );
}

/// A record's layer gives the names asked as they were kept, and a layer that breaks its seal gives none while the rest of the record is read.
///
/// Scenario: a record whose layer keeps the names that two files asked, and `pkg/__init__.py` as extending its path, is written; it is read back and its layer asked of the files that asked a name under `pkg`; then each byte of the layer, which stands after the head, its seal and its length, is changed in turn, each record read and its layer asked again.
///
/// Expected behavior:
/// - the layer read back gives `a.py` and `plugins.py`, `plugins.py` alone as the one that lists the modules of `pkg.plugins`, and `pkg/__init__.py` as the one package that extends its path;
/// - with any byte of the layer changed, the record is read, with the snapshot written, and its layer gives no names.
#[test]
fn a_layer_that_breaks_its_seal_gives_no_names_and_the_rest_of_the_record_is_read() {
    let written = record();
    let bytes = written.encode();
    // The layer's bytes: the asks' length and bytes, then one path after its count and length.
    let layer = 8 + asked().len() + 8 + 8 + "pkg/__init__.py".len();
    let start = bytes.len() - written.snapshot.len() - layer;
    let paths = ["a.py", "plugins.py"];

    let read = Record::decode(bytes.clone()).unwrap();
    let damaged: Vec<(bool, bool)> = (start..bytes.len() - written.snapshot.len())
        .map(|at| {
            let mut damaged = bytes.clone();
            damaged[at] ^= 0x10;
            let record = Record::decode(damaged).unwrap();
            let snapshot = record.snapshot == written.snapshot;
            (snapshot, record.layer.read(&paths).is_none())
        })
        .collect();

    let (asks, extending) = read.layer.read(&paths).unwrap();
    let under: Vec<&str> = asks.strictly_under("pkg").collect();
    let listing: Vec<&str> = asks.open_at("pkg.plugins").collect();
    assert_eq!(under, ["a.py", "plugins.py"]);
    assert_eq!(listing, ["plugins.py"]);
    assert_eq!(extending, BTreeSet::from(["pkg/__init__.py"]));
    assert_eq!(damaged, vec![(true, true); layer]);
}

/// Bytes of another major, whose head does not hold its seal, cut inside the head or that say a head longer than they hold are no record.
///
/// Scenario: the bytes of a record are changed five ways: the major raised by one; one byte of the head changed; cut at the middle of the head; no bytes at all; and the head's length raised past the bytes. Each is read.
///
/// Expected behavior:
/// - none of the five is a record;
/// - the bytes as written are one, as a control.
#[test]
fn bytes_of_another_major_unsealed_or_cut_are_no_record() {
    let bytes = record().encode();
    let mut major = bytes.clone();
    major[0] += 1;
    let mut changed = bytes.clone();
    changed[30] ^= 1;
    let cut = bytes[..bytes.len() / 2].to_vec();
    let mut longer = bytes.clone();
    longer[12] = 0xff;

    let read: Vec<bool> = [major, changed, cut, Vec::new(), longer]
        .into_iter()
        .map(|bytes| Record::decode(bytes).is_some())
        .collect();

    assert_eq!(read, [false; 5]);
    assert!(Record::decode(bytes).is_some());
}

/// A head that holds a byte past what it reads is no record, though its seal holds.
///
/// Scenario: the head of a record's bytes is given one more byte, naught, at its end, its length raised by one and its seal made again over it, so that the seal holds; and, as a control, the head is sealed again as it is.
///
/// Expected behavior:
/// - the bytes whose head holds the byte more are no record;
/// - the head sealed again as it is reads back as the record written.
#[test]
fn a_head_that_holds_a_byte_past_what_it_reads_is_no_record() {
    let written = record();
    let bytes = written.encode();
    let length = usize::try_from(u64::from_le_bytes(bytes[12..20].try_into().unwrap())).unwrap();
    let (head, snapshot) = (&bytes[20..20 + length], &bytes[20 + length..]);
    let framed = |head: &[u8]| -> Vec<u8> {
        let mut framed = bytes[..4].to_vec();
        framed.extend(seal(&[head]));
        framed.extend(u64::try_from(head.len()).unwrap().to_le_bytes());
        framed.extend(head);
        framed.extend(snapshot);
        framed
    };
    let mut longer = head.to_vec();
    longer.push(0);

    let read = (
        Record::decode(framed(&longer)),
        Record::decode(framed(head)),
    );

    assert_eq!(read, (None, Some(written)));
}

/// A head whose flag of a row's stamp is neither 0 nor 1 is no record, though its seal holds.
///
/// Scenario: in the head of a record's bytes, the byte that says whether `a.py`'s row holds a stamp, after the key (32), the time (16), the count (8), the path's run (8 and 4) and the content id (32), is set to 2 and its seal made again over it; and, as a control, it is read as written.
///
/// Expected behavior:
/// - the byte as written is 1;
/// - the bytes whose flag is 2 are no record.
#[test]
fn a_head_whose_flag_of_a_stamp_is_neither_0_nor_1_is_no_record() {
    let bytes = record().encode();
    let length = usize::try_from(u64::from_le_bytes(bytes[12..20].try_into().unwrap())).unwrap();
    let (head, snapshot) = (&bytes[20..20 + length], &bytes[20 + length..]);
    let mut flagged = head.to_vec();
    flagged[100] = 2;
    let mut framed = bytes[..4].to_vec();
    framed.extend(seal(&[&flagged]));
    framed.extend(bytes[12..20].iter().copied());
    framed.extend(&flagged);
    framed.extend(snapshot);

    let read = Record::decode(framed);

    assert_eq!(head[100], 1);
    assert_eq!(read, None);
}

/// The key's context moves with each input of linking that is not the tree, and a run's context is this build's.
///
/// Scenario: the context of a run of this build, with extractor 5, reader 1 and the roots `a` and `b`, is computed again as it is, and with each input changed alone: the snapshot's layout's major and its minor, the facts' codec's major and its minor, linking's number, the extractor, the reader's number, the lazy mode, the roots in the other order, the root `a` alone, and no root.
///
/// Expected behavior:
/// - a run's inputs are the versions of `graph` and `facts`, `LINKER` and `LAZY`, the normal mode, with the extractor, the reader and the roots given; and `context` digests them;
/// - the same inputs give the same context, with the extractor 5;
/// - each of the eleven changes gives a context that differs from it, and from each other.
#[test]
fn the_context_moves_with_each_input_of_linking_that_is_not_the_tree() {
    let (ab, ba, a) = (
        ["a".to_owned(), "b".to_owned()],
        ["b".to_owned(), "a".to_owned()],
        ["a".to_owned()],
    );
    let run = Context::now(Extractor::new(5), 1, &ab);
    let changed = |change: fn(&mut Context<'_>)| {
        let mut changed = run;
        change(&mut changed);
        changed
    };

    let others = [
        changed(|context| context.layout.0 += 1),
        changed(|context| context.layout.1 += 1),
        changed(|context| context.codec.0 += 1),
        changed(|context| context.codec.1 += 1),
        changed(|context| context.linker += 1),
        changed(|context| context.extractor = Extractor::new(6)),
        changed(|context| context.reader = 2),
        changed(|context| context.lazy = LazyMode::All),
        Context { given: &ba, ..run },
        Context { given: &a, ..run },
        Context { given: &[], ..run },
    ];

    assert_eq!(
        (run.layout, run.codec, run.linker, run.lazy, LAZY),
        (
            (graph::VERSION.major, graph::VERSION.minor),
            (facts::VERSION.major, facts::VERSION.minor),
            LINKER,
            LazyMode::Normal,
            LazyMode::Normal
        )
    );
    assert_eq!(
        (run.extractor, run.reader, run.given),
        (Extractor::new(5), 1, &ab[..])
    );
    assert_eq!(context(Extractor::new(5), 1, &ab), run.key());
    assert_eq!(run.key().extractor, Extractor::new(5));
    let mut contexts: Vec<ContentId> = others.iter().map(|other| other.key().context).collect();
    contexts.push(run.key().context);
    contexts.sort();
    contexts.dedup();
    assert_eq!(contexts.len(), 12);
}

/// The key's context moves with the files that a build reads: one that reads every file keeps the context of a build before the reading of a part, under the whole's extent, and one that reads the files of root packages' folders has a context of its own for each list of folders, under a part's extent.
///
/// Scenario: the context of a run with extractor 5, reader 1 and no root is computed reading every file, and reading the files that the folders of the root packages `a`, of `a.b`, of `a` then `b`, and of `b` then `a` may hold; and with guards told by their names, those that the folder of `a` may hold.
///
/// Expected behavior:
/// - reading every file gives the context that `context` gives, and the one that `Context::now` gives;
/// - each of the five readings of root packages gives a context that differs from it, and from each other;
/// - reading every file gives the whole's extent, and each reading of root packages a part's.
#[test]
fn the_context_moves_with_the_files_that_the_build_reads() {
    let packages = |roots: &str| {
        let text = format!(
            "[importlinter]\nroot_packages =\n{roots}\n\n[importlinter:contract:any]\nname = any\n"
        );
        compat::Packages::of(&compat::options(&compat::Given::Ini(text)).unwrap().unwrap())
    };
    let read = [
        packages("    a"),
        packages("    a.b"),
        packages("    a\n    b"),
        packages("    b\n    a"),
    ];
    let every = context_reading(Extractor::new(5), 1, &[], Reads::Every);

    assert_eq!(every, context(Extractor::new(5), 1, &[]));
    assert_eq!(every, Context::now(Extractor::new(5), 1, &[]).key());
    let parts: Vec<GraphKey> = read
        .iter()
        .map(Reads::Packages)
        .chain(read.first().map(Reads::Named))
        .map(|reads| context_reading(Extractor::new(5), 1, &[], reads))
        .collect();
    let mut contexts: Vec<ContentId> = parts.iter().map(|part| part.context).collect();
    contexts.push(every.context);
    contexts.sort();
    contexts.dedup();
    assert_eq!(contexts.len(), 6);
    assert_eq!(every.extent, Extent::Whole);
    assert!(parts.iter().all(|part| part.extent == Extent::Part));
}

/// The key moves with each entry, with what stands there, with each content id, and with the ignore rules.
///
/// Scenario: the key of a context, the entries `a.py`, a file, and `l`, a link to `a.py`, the content ids of `a.py` and some ignore rules is computed again as it is, and with one change each: another context; an entry added; `l` a link to `b.py`; `l` a nested tree; another content id of `a.py`; and other ignore rules.
///
/// Expected behavior:
/// - the same inputs give the same key;
/// - each of the six changes gives a key that differs from it, and from each other.
#[test]
fn the_key_moves_with_each_entry_what_stands_there_each_content_id_and_the_ignore_rules() {
    let base = context(Extractor::new(5), 1, &[]);
    let other = context(Extractor::new(5), 2, &[]);
    let entry = |path: &str, stands: Stands| Entry {
        path: at(path),
        stands,
    };
    let entries = vec![
        entry("a.py", Stands::File),
        entry("l", Stands::Link(b"a.py".to_vec())),
    ];
    let a = at("a.py");
    let contents = [(&a, [1; 32])];
    let rules = b"the rules".as_slice();
    let first = key(&base, &entries, &contents, rules);
    let mut added = entries.clone();
    added.push(entry("z.txt", Stands::File));

    let others = [
        key(&other, &entries, &contents, rules),
        key(&base, &added, &contents, rules),
        key(
            &base,
            &[
                entries[0].clone(),
                entry("l", Stands::Link(b"b.py".to_vec())),
            ],
            &contents,
            rules,
        ),
        key(
            &base,
            &[entries[0].clone(), entry("l", Stands::Nested)],
            &contents,
            rules,
        ),
        key(&base, &entries, &[(&a, [2; 32])], rules),
        key(&base, &entries, &contents, b"other rules"),
    ];

    assert_eq!(key(&base, &entries, &contents, rules), first);
    let mut keys = others.to_vec();
    keys.push(first);
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 7);
}
