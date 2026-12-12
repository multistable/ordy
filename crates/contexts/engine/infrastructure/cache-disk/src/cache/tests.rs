// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pack's codec: what is written is read back, and is what the layout
//! spells; a pack that an earlier build sealed whole, and bytes that are no
//! pack, are read as none, whatever is wrong with them; facts that do not
//! hold their own seal are none, however often they are asked, and the
//! rest of the pack is read; and a
//! file of the cache read with care: a pipe or a device gives no bytes,
//! however many it holds.

use std::collections::BTreeMap;

use ports::Stamp;

use super::opened::{Found, Opened};
use super::pack::{Content, Pack, sealed, written};

/// The stamp of the checks' one stamped path.
const STAMP: Stamp = Stamp {
    size: 6,
    modified: 1_000_000_000_000_000_000,
    changed: 1_000_000_000_000_000_001,
    device: 7,
    record: 8,
    mode: 0o100_644,
};

/// Returns the bytes of a pack of two facts, `a.py` kept with a stamp and
/// `b.py` with none, written by a run that began at the second
/// `2_000_000_000`.
fn two() -> Vec<u8> {
    let facts: BTreeMap<Content, &[u8]> =
        BTreeMap::from([([1; 32], &b"one"[..]), ([2; 32], &b"two!"[..])]);
    let paths = BTreeMap::from([
        (b"a.py".to_vec(), ([1; 32], Some(STAMP))),
        (b"b.py".to_vec(), ([2; 32], None)),
    ]);
    written(2_000_000_000_000_000_000, &facts, &paths).expect("two facts are counted")
}

/// A pack written is read back as written.
///
/// Scenario: a pack of two facts, one path kept with a stamp and one with none, is written and read.
///
/// Expected behavior:
/// - it is read, with the time at which its run began;
/// - each content id gives its facts, and another gives none;
/// - each path gives its content id and its stamp, or none, and another path gives nothing;
/// - with its paths dropped, it gives the facts and no path.
#[test]
fn a_pack_written_is_read_back_as_written() {
    let pack = Pack::read(two()).expect("the pack is read");

    assert_eq!(
        pack.begun, 2_000_000_000_000_000_000,
        "the time at which its run began"
    );
    assert_eq!(
        (
            pack.facts(&[1; 32]),
            pack.facts(&[2; 32]),
            pack.facts(&[3; 32])
        ),
        (Some(&b"one"[..]), Some(&b"two!"[..]), None),
        "each content id gives its facts, and another gives none"
    );
    assert_eq!(
        (pack.path(b"a.py"), pack.path(b"b.py"), pack.path(b"c.py")),
        (Some(([1; 32], Some(STAMP))), Some(([2; 32], None)), None),
        "each path gives its content id and its stamp"
    );
    let seeded = pack.without_paths();
    assert_eq!(
        (seeded.facts(&[1; 32]), seeded.path(b"a.py"), seeded.sizes()),
        (Some(&b"one"[..]), None, (2, 0)),
        "with its paths dropped, it gives the facts and no path"
    );
}

/// The bytes of the pack of `two`, as the writer of the codec's major 1
/// wrote them, in hexadecimal: what a run of an earlier build left on
/// disk, sealed whole, which this build reads as no pack.
const WRITTEN_BEFORE: [&str; 9] = [
    "010000004cfcee4f771685870000c84e676dc11b000000000000000002000000",
    "0101010101010101010101010101010101010101010101010101010101010101",
    "0300000002020202020202020202020202020202020202020202020202020202",
    "02020202040000000200000004000000612e7079010101010101010101010101",
    "0101010101010101010101010101010101010101010600000000000000000064",
    "a7b3b6e00d0000000000000000010064a7b3b6e00d0000000000000000070000",
    "00000000000800000000000000a481000004000000622e707902020202020202",
    "02020202020202020202020202020202020202020202020202006f6e6574776f",
    "21",
];

/// The bytes of the pack of `two` as the codec's major 2 lays them out,
/// in hexadecimal, worked out from the layout that `pack.rs` states and
/// written out by hand: the major, the head's seal, the head's length
/// (254), the head with each file's facts' own seal, and the facts.
const WRITTEN: [&str; 9] = [
    "02000000a1891deae04cebedfe000000000000000000c84e676dc11b00000000",
    "0000000002000000010101010101010101010101010101010101010101010101",
    "0101010101010101030000007b5e07b840bef2a6020202020202020202020202",
    "020202020202020202020202020202020202020204000000d0632639ae325e8e",
    "0200000004000000612e70790101010101010101010101010101010101010101",
    "010101010101010101010101010600000000000000000064a7b3b6e00d000000",
    "0000000000010064a7b3b6e00d00000000000000000700000000000000080000",
    "0000000000a481000004000000622e7079020202020202020202020202020202",
    "0202020202020202020202020202020202006f6e6574776f21",
];

/// Where the head of the pack of `two` starts: after the major (4), the
/// seal (8) and the head's length (8).
const HEAD: usize = 20;

/// Where the facts of the pack of `two` start: after its head of 254 bytes.
const FACTS: usize = HEAD + 254;

/// Returns the bytes that `hexadecimal`'s lines spell, two digits a byte.
fn spelled(hexadecimal: &[&str]) -> Vec<u8> {
    let digits: Vec<u8> = hexadecimal.concat().into_bytes();
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// A pack is written as the layout of its major says, and what that layout spells is read to the paths, content ids and stamps written.
///
/// Scenario: the pack of two facts, `a.py` kept with a stamp whose six fields differ and `b.py` with none, is written; and the 281 bytes that the layout of major 2 spells for it, written out by hand, are read.
///
/// Expected behavior:
/// - the writer gives those 281 bytes;
/// - they are read, with the time at which their run began;
/// - each content id gives its facts;
/// - `a.py` gives its content id and its stamp, each field as written, and `b.py` its content id and no stamp.
#[test]
fn a_pack_is_written_as_its_layout_says_and_read_back_from_it() {
    let bytes = spelled(&WRITTEN);
    assert_eq!(bytes.len(), 281, "the pack's bytes");

    let made = two();
    let pack = Pack::read(bytes.clone()).expect("the pack is read");

    assert_eq!(made, bytes, "the writer gives those 281 bytes");
    assert_eq!(
        pack.begun, 2_000_000_000_000_000_000,
        "the time at which its run began"
    );
    assert_eq!(
        (pack.facts(&[1; 32]), pack.facts(&[2; 32])),
        (Some(&b"one"[..]), Some(&b"two!"[..])),
        "each content id gives its facts"
    );
    assert_eq!(
        (pack.path(b"a.py"), pack.path(b"b.py")),
        (Some(([1; 32], Some(STAMP))), Some(([2; 32], None))),
        "each path gives its content id and its stamp"
    );
}

/// A pack that an earlier build sealed whole, of major 1, is no pack.
///
/// Scenario: the 257 bytes of a pack of two facts as the writer of major 1 wrote them, its one seal over every byte, are read.
///
/// Expected behavior:
/// - it is read as none, so that the run reads each file's facts afresh.
#[test]
fn a_pack_that_an_earlier_build_sealed_whole_is_no_pack() {
    let bytes = spelled(&WRITTEN_BEFORE);

    assert!(Pack::read(bytes).is_none(), "it is read as none");
}

/// A pack with a byte of its head changed, or cut short anywhere, is no pack; a byte of one file's facts changed leaves those facts unread and the rest of the pack read.
///
/// Scenario: each byte of a pack of two facts is changed in turn, and the pack is cut short at each length below its own, and each is read; where it is read, each content id is asked.
///
/// Expected behavior:
/// - every pack with a byte changed before its facts is read as none;
/// - every pack with a byte of `one` changed is read, gives no facts for that content id and gives `two!` for the other;
/// - every pack with a byte of `two!` changed is read, gives `one` for the first content id and no facts for the other;
/// - every pack cut short is read as none.
#[test]
fn a_pack_with_a_byte_of_its_head_changed_or_cut_short_is_no_pack_and_one_of_its_facts_changed_is_none()
 {
    let bytes = two();
    let damaged = |at: usize| {
        let mut damaged = bytes.clone();
        damaged
            .get_mut(at)
            .into_iter()
            .for_each(|byte| *byte ^= 0x40);
        Pack::read(damaged)
    };
    let asked = |at: usize| {
        damaged(at).map(|pack| {
            (
                pack.facts(&[1; 32]).map(<[u8]>::to_vec),
                pack.facts(&[2; 32]).map(<[u8]>::to_vec),
            )
        })
    };

    let read: Vec<usize> = (0..FACTS).filter(|at| damaged(*at).is_some()).collect();
    let one: Vec<_> = (FACTS..FACTS + 3).map(asked).collect();
    let other: Vec<_> = (FACTS + 3..bytes.len()).map(asked).collect();
    let cut: Vec<usize> = (0..bytes.len())
        .filter(|length| Pack::read(bytes.get(..*length).unwrap_or_default().to_vec()).is_some())
        .collect();

    assert_eq!(
        read,
        Vec::<usize>::new(),
        "every pack with a byte changed before its facts is read as none"
    );
    assert_eq!(
        one,
        vec![Some((None, Some(b"two!".to_vec()))); 3],
        "every pack with a byte of `one` changed gives no facts for it, and the other's"
    );
    assert_eq!(
        other,
        vec![Some((Some(b"one".to_vec()), None)); 4],
        "every pack with a byte of `two!` changed gives the first's facts, and none for it"
    );
    assert_eq!(
        cut,
        Vec::<usize>::new(),
        "every pack cut short is read as none"
    );
}

/// Facts that do not hold their own seal are none however often they are asked, and the other facts are given each time.
///
/// Scenario: in a pack of two facts, each byte of `one` is changed in turn, and the facts are asked `two!`, `one`, `one`, `two!`; then each byte of `two!` is changed in turn, and they are asked `one`, `two!`, `two!`, `one`.
///
/// Expected behavior:
/// - every pack with a byte of `one` changed gives `two!`, none, none and `two!`;
/// - every pack with a byte of `two!` changed gives `one`, none, none and `one`.
#[test]
fn facts_that_do_not_hold_their_seal_are_none_however_often_they_are_asked() {
    let bytes = two();
    let asked = |at: usize, order: [Content; 4]| {
        let mut damaged = bytes.clone();
        damaged
            .get_mut(at)
            .into_iter()
            .for_each(|byte| *byte ^= 0x40);
        Pack::read(damaged)
            .map(|pack| order.map(|content| pack.facts(&content).map(<[u8]>::to_vec)))
    };
    let (one, two) = ([1; 32], [2; 32]);

    let first: Vec<_> = (FACTS..FACTS + 3)
        .map(|at| asked(at, [two, one, one, two]))
        .collect();
    let other: Vec<_> = (FACTS + 3..bytes.len())
        .map(|at| asked(at, [one, two, two, one]))
        .collect();

    let given = |facts: &[u8]| Some(facts.to_vec());
    assert_eq!(
        first,
        vec![Some([given(b"two!"), None, None, given(b"two!")]); 3],
        "every pack with a byte of `one` changed gives no facts for it, each time"
    );
    assert_eq!(
        other,
        vec![Some([given(b"one"), None, None, given(b"one")]); 4],
        "every pack with a byte of `two!` changed gives no facts for it, each time"
    );
}

/// Returns `head` sealed as the head of a pack of `major`, its length and `facts` after it.
fn resealed(major: u32, head: &[u8], facts: &[u8]) -> Vec<u8> {
    let mut bytes = major.to_le_bytes().to_vec();
    bytes.extend(sealed(&[&major.to_le_bytes(), head]));
    bytes.extend(u64::try_from(head.len()).unwrap_or(u64::MAX).to_le_bytes());
    bytes.extend(head);
    bytes.extend(facts);
    bytes
}

/// A sealed pack of another major, out of order, with a head longer than its tables or with bytes past its end is no pack.
///
/// Scenario: a pack of two facts is sealed anew as major 3 and as major 1; its two facts' table entries are swapped and it is sealed anew; its two paths' entries are swapped and it is sealed anew; a byte is added at the end of its head and it is sealed anew; and a byte is added at its end.
///
/// Expected behavior:
/// - the packs of another major are read as none;
/// - the pack whose facts are out of order is read as none;
/// - the pack whose paths are out of order is read as none;
/// - the pack whose head holds a byte past its tables is read as none;
/// - the pack with a byte past its facts is read as none;
/// - the pack sealed anew as it was is read.
#[test]
fn a_sealed_pack_of_another_major_out_of_order_or_too_long_is_no_pack() {
    let bytes = two();
    let head = bytes.get(HEAD..FACTS).unwrap_or_default().to_vec();
    let facts = bytes.get(FACTS..).unwrap_or_default().to_vec();
    let swapped = |first: std::ops::Range<usize>, second: std::ops::Range<usize>| {
        let mut swapped = head.clone();
        let (one, other) = (
            head.get(first.clone()).unwrap_or_default(),
            head.get(second.clone()).unwrap_or_default(),
        );
        swapped.splice(second, one.iter().copied());
        swapped.splice(first, other.iter().copied());
        swapped
    };
    // The facts' table: the time (16), the count (4), then two entries of 44.
    let facts_swapped = swapped(20..64, 64..108);
    // The paths' table: the count (4), then `a.py` (4 + 4 + 32 + 1 + 60) and `b.py` (4 + 4 + 32 + 1).
    let paths_swapped = {
        let mut moved = head.get(..112).unwrap_or_default().to_vec();
        moved.extend(head.get(213..254).unwrap_or_default());
        moved.extend(head.get(112..213).unwrap_or_default());
        moved
    };
    let mut head_longer = head.clone();
    head_longer.push(0);
    let mut longer = facts.clone();
    longer.push(0);

    assert!(
        Pack::read(resealed(3, &head, &facts)).is_none()
            && Pack::read(resealed(1, &head, &facts)).is_none(),
        "the packs of another major are read as none"
    );
    assert!(
        Pack::read(resealed(2, &facts_swapped, &facts)).is_none(),
        "the pack whose facts are out of order is read as none"
    );
    assert!(
        Pack::read(resealed(2, &paths_swapped, &facts)).is_none(),
        "the pack whose paths are out of order is read as none"
    );
    assert!(
        Pack::read(resealed(2, &head_longer, &facts)).is_none(),
        "the pack whose head holds a byte past its tables is read as none"
    );
    assert!(
        Pack::read(resealed(2, &head, &longer)).is_none(),
        "the pack with a byte past its facts is read as none"
    );
    assert!(
        Pack::read(resealed(2, &head, &facts)).is_some(),
        "the pack sealed anew as it was is read"
    );
}

/// A sealed pack whose flag of a stamp is neither 0 nor 1 is no pack.
///
/// Scenario: in a pack of two facts, the byte that says whether `a.py` is kept with a stamp is set to 2, and, apart, the one that says it for `b.py` is set to 255, and each pack is sealed anew and read.
///
/// Expected behavior:
/// - the pack whose `a.py` flag is 2 is read as none;
/// - the pack whose `b.py` flag is 255 is read as none;
/// - the flags as written are 1 and 0.
#[test]
fn a_sealed_pack_whose_flag_of_a_stamp_is_neither_0_nor_1_is_no_pack() {
    let bytes = two();
    let head = bytes.get(HEAD..FACTS).unwrap_or_default().to_vec();
    let facts = bytes.get(FACTS..).unwrap_or_default().to_vec();
    // The paths' table starts at 108 of the head: its count (4), then `a.py`'s length (4), its path (4) and its content id (32) before its flag; `b.py` starts at 213.
    let flagged = |at: usize, byte: u8| {
        let mut flagged = head.clone();
        if let Some(flag) = flagged.get_mut(at) {
            *flag = byte;
        }
        flagged
    };

    assert!(
        Pack::read(resealed(2, &flagged(152, 2), &facts)).is_none(),
        "the pack whose `a.py` flag is 2 is read as none"
    );
    assert!(
        Pack::read(resealed(2, &flagged(253, 255), &facts)).is_none(),
        "the pack whose `b.py` flag is 255 is read as none"
    );
    assert_eq!(
        (head.get(152), head.get(253)),
        (Some(&1), Some(&0)),
        "the flags as written are 1 and 0"
    );
}

/// A pipe or a device where a file of the cache should be gives no bytes, even where it holds as many as are read.
///
/// Scenario: in a fresh folder of the system's for temporary files, opened, a regular file of 16 bytes, a pipe that holds 16 bytes, written through a handle that the test keeps open, and a link to the device of zeros are each read bounded to 16 bytes; and the regular file bounded to 15. Either guard alone, the kind of file asked of its handle or the read bounded by the file's length, keeps the pipe's bytes out, and a link is not followed; this test fails where both guards are gone.
///
/// Expected behavior:
/// - the regular file gives its 16 bytes;
/// - bounded to 15, it gives none;
/// - the pipe gives none;
/// - the link to the device of zeros gives none.
#[test]
fn a_pipe_or_a_device_gives_no_bytes_even_where_it_holds_as_many_as_are_read() {
    use std::io::Write as _;
    use std::os::unix::fs::symlink;
    let folder =
        std::env::temp_dir().join(format!("ordy-cache-disk-opened-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::set_permissions(&folder, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let (regular, pipe, zeros) = (
        folder.join("regular"),
        folder.join("pipe"),
        folder.join("zeros"),
    );
    std::fs::write(&regular, [b'a'; 16]).unwrap();
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(made.success(), "the pipe is made");
    let mut held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&pipe)
        .unwrap();
    held.write_all(&[b'a'; 16]).unwrap();
    symlink("/dev/zero", &zeros).unwrap();
    let Found::Opened(opened) = Opened::root(&folder) else {
        panic!("the folder is opened");
    };

    let read = [
        opened.bounded("regular", 16),
        opened.bounded("regular", 15),
        opened.bounded("pipe", 16),
        opened.bounded("zeros", 16),
    ];

    drop(held);
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(
        read[0],
        Some(vec![b'a'; 16]),
        "the regular file gives its bytes"
    );
    assert_eq!(read[1], None, "bounded below its length, none");
    assert_eq!(read[2], None, "the pipe gives none");
    assert_eq!(read[3], None, "the link to the device of zeros gives none");
}
