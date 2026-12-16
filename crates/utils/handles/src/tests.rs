// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a kernel's release, which decides where a Mac is asked
//! for `O_NOFOLLOW_ANY`: no system is asked.

use super::release::holds;

/// A Darwin kernel holds `O_NOFOLLOW_ANY` from its 20th major release, and a release that does not read as a number holds nothing.
///
/// Scenario: the releases `19.6.0`, the last of macOS 10.15, `20.0.0`, `20.6.0`, `25.0.0` and `100.1`, and then the empty release, `.20`, `x20.1`, `20x.1`, `-20.1`, `+20.1`, which a number's parse alone takes, ` 20.1` and `99999999999999999999.0` are each read.
///
/// Expected behavior:
/// - `19.6.0` does not hold it;
/// - `20.0.0`, `20.6.0`, `25.0.0` and `100.1` do;
/// - none of the others does.
#[test]
fn a_darwin_kernel_holds_no_follow_any_from_its_20th_release_and_garbage_holds_nothing() {
    let read = |releases: &[&str]| -> Vec<bool> {
        releases
            .iter()
            .map(|release| holds(release.as_bytes()))
            .collect()
    };

    assert_eq!(read(&["19.6.0"]), [false]);
    assert_eq!(read(&["20.0.0", "20.6.0", "25.0.0", "100.1"]), [true; 4]);
    assert_eq!(
        read(&[
            "",
            ".20",
            "x20.1",
            "20x.1",
            "-20.1",
            "+20.1",
            " 20.1",
            "99999999999999999999.0"
        ]),
        [false; 8]
    );
}
