// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bytes that are cut short, damaged or made up: each is refused with an error of this crate, and whatever opens reads as the bytes that its own content freezes to. Damaged bytes are sealed again where a test says so, so that the checks behind the seal are reached.

use std::num::NonZeroU32;

use fastrand::Rng;

use super::sample::{frozen, frozen_again, parts, resealed};
use crate::Fails;
use crate::{
    Builder, Certainty, Fault, Graph, Head, Kind, Loads, Means, OpenError, Section, Snapshot,
};

/// Returns what opening `bytes` says: nothing, or why they are no snapshot.
fn opened(bytes: &[u8]) -> Result<(), OpenError> {
    Snapshot::open(bytes.to_vec()).map(|_| ())
}

/// Returns the first section, in the table's order, that ends past `length` bytes of the small graph's snapshot.
fn first_past(length: usize) -> Section {
    let mut end = 540;
    for (section, part) in Section::ALL.into_iter().zip(parts().0) {
        end += part.len();
        if end > length {
            return section;
        }
    }
    panic!("no section of the small graph ends past {length} bytes")
}

/// Every prefix of a snapshot is refused, by the first part of it that the prefix cuts.
///
/// Scenario: the members are the 914 prefixes of the small graph's snapshot, of 0 to 913 bytes, each opened as it is.
///
/// Expected behavior:
/// - the whole snapshot opens;
/// - a prefix of fewer than 12 bytes, which cuts the signature, is refused as `Unrecognised`;
/// - a prefix of 12 to 19 bytes, which cuts the major or the minor, is refused as `Unversioned`;
/// - a longer prefix is refused as `Corrupt`: it cuts the seal, or its seal is that of the whole.
#[test]
fn every_prefix_of_a_snapshot_is_refused_by_the_first_part_that_it_cuts() {
    let whole = frozen().into_bytes();

    assert_eq!(opened(&whole), Ok(()));
    for length in 0..whole.len() {
        let refused = match length {
            0..12 => OpenError::Unrecognised,
            12..20 => OpenError::Unversioned,
            _ => OpenError::Corrupt,
        };
        assert_eq!(opened(&whole[..length]), Err(refused), "{length} bytes");
    }
}

/// Every prefix of a snapshot that is sealed again is refused, by the first section that it cuts.
///
/// Scenario: the members are the prefixes of the small graph's snapshot of 28 to 913 bytes, each sealed again as a whole snapshot is, so that the seal holds and the table is read. A prefix that cuts the table cuts the first section too, which lies after it.
///
/// Expected behavior:
/// - each prefix is refused as `OutOfBounds`, at the first section in the table's order that ends past the prefix: the first section for each prefix of fewer than 556 bytes.
#[test]
fn every_prefix_that_is_sealed_again_is_refused_by_the_first_section_that_it_cuts() {
    let whole = frozen().into_bytes();

    for length in 28..whole.len() {
        let section = if length < 556 {
            Section::PathOffsets
        } else {
            first_past(length)
        };
        let refused = OpenError::Malformed {
            section,
            fault: Fault::OutOfBounds,
        };
        let cut = resealed(whole[..length].to_vec());
        assert_eq!(opened(&cut), Err(refused), "{length} bytes");
    }
}

/// A snapshot with one byte changed is refused: by its signature, by its major, or as corrupt.
///
/// Scenario: the members are the 914 bytes of the small graph's snapshot, each changed in turn in its lowest bit, in its highest bit and in every bit, and the bytes opened with their seal left as it was.
///
/// Expected behavior:
/// - a change in the first 12 bytes, the signature, is refused as `Unrecognised`;
/// - a change in bytes 12 to 15, the major, is refused as `UnknownMajor`, with the major that the changed bytes state, before the seal is read;
/// - a change in any later byte, the minor, the seal or what follows it, is refused as `Corrupt`.
#[test]
fn a_snapshot_with_one_byte_changed_is_refused_by_its_signature_its_major_or_its_seal() {
    let whole = frozen().into_bytes();

    for at in 0..whole.len() {
        for change in [0x01, 0x80, 0xFF] {
            let mut changed = whole.clone();
            changed[at] ^= change;
            let major = u32::from_le_bytes(changed[12..16].try_into().unwrap());
            let refused = match at {
                0..12 => OpenError::Unrecognised,
                12..16 => OpenError::UnknownMajor { major },
                _ => OpenError::Corrupt,
            };
            assert_eq!(
                opened(&changed),
                Err(refused),
                "byte {at} changed by {change:#04x}"
            );
        }
    }
}

/// A major other than 1 is refused as soon as it is read, whatever follows it.
///
/// Scenario: the major of the small graph's snapshot, bytes 12 to 15, is set to 0, to 2 and to the largest number of 4 bytes, once with the seal left as it was and once sealed again; and a snapshot is cut after a major of 2, before any minor.
///
/// Expected behavior:
/// - each is refused as `UnknownMajor`, with the major that was set, sealed again or not;
/// - the 16 bytes that end at a major of 2 are refused as `UnknownMajor` too, and not as unversioned.
#[test]
fn a_major_other_than_1_is_refused_as_soon_as_it_is_read_whatever_follows_it() {
    let whole = frozen().into_bytes();

    for major in [0, 2, u32::MAX] {
        let mut changed = whole.clone();
        changed[12..16].copy_from_slice(&major.to_le_bytes());
        let refused = Err(OpenError::UnknownMajor { major });
        assert_eq!(opened(&changed), refused, "major {major}");
        assert_eq!(
            opened(&resealed(changed)),
            refused,
            "major {major}, sealed again"
        );
    }
    let mut cut = whole[..16].to_vec();
    cut[12] = 2;
    assert_eq!(opened(&cut), Err(OpenError::UnknownMajor { major: 2 }));
}

/// What a later minor appends is ignored, and bytes after the last section of this reader's minor are refused.
///
/// Scenario: three bytes are appended to the small graph's snapshot, and it is sealed again under the minor 0, which this reader writes, then under the minors 1 and 7; and the snapshot as it is, with nothing appended, is sealed again under the minor 1.
///
/// Expected behavior:
/// - under the minor 0, the appended bytes are refused as `Trailing`, with the minor 0 and 3 bytes;
/// - under the minors 1 and 7, the snapshot opens, and its content freezes to the small graph's own bytes;
/// - under the minor 1 with nothing appended, the snapshot opens as the small graph too.
#[test]
fn what_a_later_minor_appends_is_ignored_and_bytes_after_this_minor_s_sections_are_refused() {
    let whole = frozen().into_bytes();
    let under = |minor: u32, appended: &[u8]| {
        let mut bytes = whole.clone();
        bytes[16..20].copy_from_slice(&minor.to_le_bytes());
        bytes.extend_from_slice(appended);
        resealed(bytes)
    };

    let own = opened(&under(0, &[1, 2, 3]));

    assert_eq!(own, Err(OpenError::Trailing { minor: 0, bytes: 3 }));
    for (minor, appended) in [(1, &[1, 2, 3][..]), (7, &[1, 2, 3][..]), (1, &[][..])] {
        let later = under(minor, appended);
        let snapshot = Snapshot::open(later).unwrap();
        assert_eq!(frozen_again(&Graph::of(&snapshot)), whole, "minor {minor}");
    }
}

/// Bytes laid out with a table of 29 entries, as a layout with no section of lines states them, hold their seal and do not open.
///
/// Scenario: the sections of the small graph less its three sections of lines, the rows', the external edges' and the missing imports', are put together as the layout states a snapshot, under the version 1.0 and behind a table of their 29 entries, so that the first section starts at byte 492, and sealed.
///
/// Expected behavior:
/// - the bytes are refused as `Misplaced`, at the first section, which this layout's table of 32 entries places at byte 540.
#[test]
fn bytes_laid_out_with_a_table_of_29_entries_hold_their_seal_and_do_not_open() {
    let mut sections = parts();
    for lines in [21, 18, 4] {
        sections.0.remove(lines);
    }
    let without_lines = sections.assembled();

    let refused = opened(&without_lines);

    let misplaced = OpenError::Malformed {
        section: Section::PathOffsets,
        fault: Fault::Misplaced,
    };
    assert_eq!(without_lines[28..36], 492_u64.to_le_bytes());
    assert_eq!(refused, Err(misplaced));
}

/// A change of one byte after the header, sealed again, is refused or opens as the bytes that its own content freezes to.
///
/// Scenario: the members are the 886 bytes after the header of the small graph's snapshot, each changed in turn in its lowest bit, in its highest bit and in every bit, and the snapshot sealed again each time. Whatever opens is read whole, its content given to a fresh builder and frozen.
///
/// Expected behavior:
/// - every change of the table, bytes 28 to 539, is refused;
/// - every changed snapshot that opens is, byte for byte, what a freeze of its own content writes;
/// - the lowest bit changed in each of the 3 bytes of the kinds, bytes 820 to 822, opens as the same graph with that one file of the other kind.
#[test]
fn a_changed_byte_that_is_sealed_again_is_refused_or_opens_as_what_its_content_freezes_to() {
    let whole = frozen().into_bytes();

    for at in 28..whole.len() {
        for change in [0x01, 0x80, 0xFF] {
            let mut changed = whole.clone();
            changed[at] ^= change;
            let changed = resealed(changed);
            let opened = Snapshot::open(changed.clone());
            if at < 540 {
                assert!(
                    opened.is_err(),
                    "byte {at} of the table changed by {change:#04x}"
                );
            }
            if let Ok(snapshot) = &opened {
                assert_eq!(
                    frozen_again(&Graph::of(snapshot)),
                    changed,
                    "byte {at} changed by {change:#04x}"
                );
            }
        }
    }
    let kinds = [Kind::Source, Kind::Source, Kind::Test];
    for (file, at) in (820..823).enumerate() {
        let mut changed = whole.clone();
        changed[at] ^= 0x01;
        let snapshot = Snapshot::open(resealed(changed)).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let read: Vec<Kind> = graph.files().map(|id| graph.kind(id).unwrap()).collect();
        let mut expected = kinds;
        expected[file] = match kinds[file] {
            Kind::Source => Kind::Test,
            Kind::Test => Kind::Source,
        };
        assert_eq!(read, expected, "the kind of file {file}");
    }
}

/// Returns a graph drawn from `rng`, frozen: up to 8 files of both kinds, up to 16 edges of every certainty and hop word and of up to 3 labels, up to 3 units that share no file, and for some files a module name, a dotted name that gives the file, a package with no file, an edge into one of two external packages and a missing import; each edge, each edge into an external package and each missing import on one of the lines 1 to 3, or with no line.
fn drawn(rng: &mut Rng) -> Vec<u8> {
    let paths = [
        "a.py", "b/c.py", "b/d.py", "e.py", "f/g/h.py", "i.py", "é.py", "z.py",
    ];
    let labels = ["import statement", "parent package", "folded"];
    let hop_words = [Loads::AtImport, Loads::Later, Loads::ForTypes];
    let files = &paths[..rng.usize(1..=paths.len())];
    let mut builder = Builder::default();
    builder.package("g");
    for (at, path) in files.iter().enumerate() {
        builder.file(path, if rng.bool() { Kind::Source } else { Kind::Test });
        if rng.bool() {
            builder.module(path, &format!("m{at}.n"));
            builder.package(&format!("m{at}"));
        }
        if rng.bool() {
            builder.gives(&format!("g{at}.n"), path);
            builder.package(&format!("g{at}"));
        }
        if rng.bool() {
            builder.unit(&format!("u{at}"), &[path]);
        }
        if rng.bool() {
            let entry = rng.usize(0..9);
            builder.external_by(
                path,
                ["httpx", "pytest"][rng.usize(0..2)],
                (hop_words[entry / 3], Means::ALL[entry % 3]),
                NonZeroU32::new(rng.u32(0..4)),
            );
        }
        if rng.bool() {
            builder.missing(
                path,
                ["g.gone", "g.lost.x", ".rel", ".."][rng.usize(0..4)],
                hop_words[rng.usize(0..3)],
                NonZeroU32::new(rng.u32(0..4)),
                Fails::default(),
            );
        }
    }
    for _ in 0..rng.usize(0..=16) {
        let certainty = if rng.bool() {
            Certainty::Certain
        } else {
            Certainty::Possible
        };
        let loads = hop_words[rng.usize(0..3)];
        let (from, to) = (
            files[rng.usize(0..files.len())],
            files[rng.usize(0..files.len())],
        );
        builder.edge(
            from,
            to,
            certainty,
            loads,
            labels[rng.usize(0..labels.len())],
            NonZeroU32::new(rng.u32(0..4)),
        );
    }
    builder.freeze().unwrap().into_bytes()
}

/// Bytes of drawn graphs, damaged anywhere and sealed again, are refused or open as what their content freezes to.
///
/// Scenario: 200 graphs are drawn from the seeds 0 to 199 and frozen; each snapshot is damaged 40 times, in one to three bytes anywhere after its header of 28 bytes, each set to a drawn byte, and sealed again. Whatever opens is read whole, its content given to a fresh builder and frozen.
///
/// Expected behavior:
/// - each drawn snapshot opens as it is, and is what a freeze of its own content writes;
/// - every damaged snapshot that opens is, byte for byte, what a freeze of its own content writes;
/// - of the 8,000 damaged snapshots, some are refused and some open.
#[test]
fn damaged_bytes_of_drawn_graphs_are_refused_or_open_as_what_their_content_freezes_to() {
    let (mut refused, mut read) = (0, 0);

    for seed in 0..200 {
        let mut rng = Rng::with_seed(seed);
        let whole = drawn(&mut rng);
        let snapshot = Snapshot::open(whole.clone()).unwrap();
        assert_eq!(frozen_again(&Graph::of(&snapshot)), whole, "seed {seed}");
        for _ in 0..40 {
            let mut damaged = whole.clone();
            for _ in 0..rng.usize(1..=3) {
                let at = rng.usize(28..damaged.len());
                damaged[at] = rng.u8(..);
            }
            let damaged = resealed(damaged);
            match Snapshot::open(damaged.clone()) {
                Ok(snapshot) => {
                    let graph = Graph::of(&snapshot);
                    assert_eq!(frozen_again(&graph), damaged, "seed {seed}");
                    read += 1;
                }
                Err(_) => refused += 1,
            }
        }
    }

    assert!(refused > 0 && read > 0, "{refused} refused, {read} read");
}

/// Bytes that are made up are refused, sealed or not.
///
/// Scenario: 2,000 byte strings of 0 to 700 drawn bytes are made from the seeds 0 to 1,999, each opened as it is; then each given the signature, the major 1 and the minor 0 in its first 20 bytes where it is that long, and sealed where it is as long as a header, 28 bytes.
///
/// Expected behavior:
/// - each byte string as drawn is refused as `Unrecognised`: none of the 2,000 opens with the signature;
/// - each one given the signature and the version is refused: as `Corrupt` where it is shorter than a header and so holds no seal, and as `Malformed` where it is sealed.
#[test]
fn bytes_that_are_made_up_are_refused_sealed_or_not() {
    for seed in 0..2_000 {
        let mut rng = Rng::with_seed(seed);
        let mut bytes: Vec<u8> = (0..rng.usize(0..=700)).map(|_| rng.u8(..)).collect();

        assert_eq!(opened(&bytes), Err(OpenError::Unrecognised), "seed {seed}");
        if bytes.len() < 20 {
            continue;
        }
        bytes[..20].copy_from_slice(b"frozen graph\x01\x00\x00\x00\x00\x00\x00\x00");
        let sealed = opened(&resealed(bytes.clone()));
        if bytes.len() < 28 {
            assert_eq!(sealed, Err(OpenError::Corrupt), "seed {seed}");
        } else {
            assert!(
                matches!(sealed, Err(OpenError::Malformed { .. })),
                "seed {seed}: {sealed:?}"
            );
        }
    }
}

/// An error of opening holds no memory of its own.
///
/// Scenario: the type of the error that opening returns is asked whether it is copied bit by bit, which a type that owns memory is not.
///
/// Expected behavior:
/// - an `OpenError` made here is used twice by value, which builds only while the type is `Copy`.
#[test]
fn an_error_of_opening_holds_no_memory_of_its_own() {
    let refused = OpenError::Corrupt;

    let (first, second) = (refused, refused);

    assert_eq!(first, second);
}

/// A dotted name that stands twice in the table of names gives a file each time, the files in their order.
///
/// Scenario: a graph of the files `one.py` and `two.py`, each given the module name `ns`, is frozen: its table of names holds `ns` twice, with the first file and then the second. The members are its bytes as they are; with the two files of the name exchanged; with the second of them replaced by the number that stands for none, as for a package with no file; and with the first file standing both times; each of the three sealed again.
///
/// Expected behavior:
/// - the bytes as they are open;
/// - each of the three others is refused as `Unsorted` at what the dotted names give, the name that stands twice with one file among them.
#[test]
fn a_name_that_stands_twice_gives_a_file_each_time_and_its_files_in_their_order() {
    let mut builder = Builder::default();
    for path in ["one.py", "two.py"] {
        builder.file(path, Kind::Source);
        builder.module(path, "ns");
    }
    let frozen = builder.freeze().unwrap().into_bytes();
    let entry = 28 + 16 * (Section::ModuleFiles as usize);
    let start = u64::from_le_bytes(frozen[entry..entry + 8].try_into().unwrap());
    let start = usize::try_from(start).unwrap();
    let planted = |numbers: [u32; 2]| {
        let mut bytes = frozen.clone();
        for (at, number) in numbers.into_iter().enumerate() {
            let place = start + 4 * at;
            bytes[place..place + 4].copy_from_slice(&number.to_le_bytes());
        }
        opened(&resealed(bytes))
    };
    let refused = Err(OpenError::Malformed {
        section: Section::ModuleFiles,
        fault: Fault::Unsorted,
    });

    assert_eq!(planted([0, 1]), Ok(()));
    assert_eq!(planted([1, 0]), refused);
    assert_eq!(planted([0, u32::MAX]), refused);
    assert_eq!(planted([0, 0]), refused);
}

/// An external package whose dotted name of several parts gives something is refused on opening.
///
/// Scenario: a graph of the file `b.py`, whose module name is `ns.b` under the package with no file `ns`, with one edge from the file into the external package `ns.c`, is frozen. The members are its bytes as they are, and with the last character of the package's name changed to `b`, so that the package is named `ns.b`, which gives the file, sealed again.
///
/// Expected behavior:
/// - the bytes as they are open;
/// - the changed bytes are refused as `Given` at the external packages' names.
#[test]
fn an_external_package_whose_dotted_name_gives_a_file_is_refused_on_opening() {
    let mut builder = Builder::default();
    builder.file("b.py", Kind::Source);
    builder.package("ns");
    builder.module("b.py", "ns.b");
    builder.external("b.py", "ns.c", crate::Loads::AtImport, None);
    let frozen = builder.freeze().unwrap().into_bytes();
    let entry = 28 + 16 * (Section::ExternalNameText as usize);
    let start = u64::from_le_bytes(frozen[entry..entry + 8].try_into().unwrap());
    let last = usize::try_from(start).unwrap() + "ns.".len();
    let mut changed = frozen.clone();
    changed[last] = b'b';

    assert_eq!(frozen[last], b'c');
    assert_eq!(opened(&frozen), Ok(()));
    assert_eq!(
        opened(&resealed(changed)),
        Err(OpenError::Malformed {
            section: Section::ExternalNameText,
            fault: Fault::Given,
        })
    );
}
