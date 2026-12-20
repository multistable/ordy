// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording whose file states a deprecated version: read at each run, never taken from where a run keeps one, and named beside the run's outcome, an answer or a refusal; and one that a reader of another number kept, read again (section 6.4 of `docs/spec/impact.md`).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ports::{Deprecated, RecordingFile};

use super::recorded::{answering, opened};
use crate::impact::answer::RecordingRead;
use crate::impact::{Deprecation, Unimpacted};

/// A recording whose file states a deprecated version is read at each run, never taken from where a run keeps one, and the run names it beside its outcome, an answer or a refusal met after the read.
///
/// Scenario: caches in memory, begun a day after the epoch, and a tree that stands at a place; the shop beside `shop/rates.yaml`, which the change edits; a fresh recording `r7` whose test `tests/test_alone.py` opened it, its file written at the epoch with one stamp, and stating version 0, deprecated, which 0.2.0 removes. The change is answered twice, and asked once more about `tests/test_none.py`, which names no test.
///
/// Expected behavior:
/// - the file is read at each run, three times;
/// - each answer is narrowed and names `r7` of `c1` with no unmodelled load, and the two are the same;
/// - the third is refused as naming no test;
/// - each of the three names `r7`, of version 0, which 0.2.0 removes, as the deprecation.
#[test]
fn a_recording_of_a_deprecated_version_is_read_at_each_run_and_named_whatever_the_outcome() {
    let read = Arc::new(AtomicUsize::new(0));
    let file = RecordingFile {
        recording: opened(),
        deprecated: Some(version_0()),
    };
    let answer = answering(&read);

    let (first, second) = (answer(&file, (1, 2), None), answer(&file, (1, 2), None));
    let refused = answer(&file, (1, 2), Some("tests/test_none.py"));

    assert_eq!(read.load(Ordering::SeqCst), 3);
    let read_as = RecordingRead {
        name: "r7".to_owned(),
        commit: "c1".to_owned(),
        unmodelled: Some(0),
    };
    let answered = first.outcome.as_ref().unwrap();
    assert_eq!(
        (answered.grounds.as_slice(), answered.recording.as_ref()),
        (&[][..], Some(&read_as))
    );
    assert_eq!(first, second);
    assert!(
        matches!(refused.outcome, Err(Unimpacted::NoTest { .. })),
        "{refused:?}"
    );
    let named = Some(Deprecation {
        recording: "r7".to_owned(),
        version: version_0(),
    });
    assert_eq!(
        [first.deprecation, refused.deprecation],
        [named.clone(), named]
    );
}

/// A recording that a reader of another number kept is not taken: the file is read again, so that a deprecation that the earlier reader did not give is named.
///
/// Scenario: caches in memory, begun a day after the epoch, and a tree that stands at a place; the shop beside `shop/rates.yaml`, which the change edits; a fresh recording `r7`, its file of version 0 written at the epoch with one stamp. Reader 1 reads it first and gives no deprecation, as the reader of `v0.1.0-alpha.8` did, and the run keeps its recording under the file's stamp; then the same file, of the same stamp, is asked of reader 2, which gives the deprecation; and again of reader 1.
///
/// Expected behavior:
/// - reader 1's first run reads the file and names no deprecation;
/// - reader 2 reads the file again, and names `r7`, of version 0, which 0.2.0 removes;
/// - reader 1 again takes what it kept, reads nothing, and names none.
#[test]
fn a_recording_kept_by_an_earlier_reader_is_read_again_and_its_deprecation_named() {
    let read = Arc::new(AtomicUsize::new(0));
    let earlier = RecordingFile::from(opened());
    let now = RecordingFile {
        recording: opened(),
        deprecated: Some(version_0()),
    };
    let answer = answering(&read);

    let first = answer(&earlier, (1, 1), None);
    let after_first = read.load(Ordering::SeqCst);
    let second = answer(&now, (1, 2), None);
    let after_second = read.load(Ordering::SeqCst);
    let again = answer(&now, (1, 1), None);

    assert_eq!(
        (after_first, after_second, read.load(Ordering::SeqCst)),
        (1, 2, 2)
    );
    let named = Deprecation {
        recording: "r7".to_owned(),
        version: version_0(),
    };
    assert_eq!(
        [first.deprecation, second.deprecation, again.deprecation],
        [None, Some(named), None]
    );
}

/// Returns version 0 of a recording's format, deprecated, which 0.2.0 removes.
fn version_0() -> Deprecated {
    Deprecated {
        version: 0,
        removed_in: "0.2.0".to_owned(),
    }
}
