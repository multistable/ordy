// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a Mac's kernel holds `O_NOFOLLOW_ANY`, by its release: Darwin 20,
//! the kernel of macOS 11, and every later one. An older kernel ignores an
//! open flag that it does not know, and so would follow a link that the
//! flag refuses.

/// The first major release of Darwin that holds `O_NOFOLLOW_ANY`.
const FIRST: u32 = 20;

/// Returns whether a Darwin kernel whose release `uname` gives as `release`
/// holds `O_NOFOLLOW_ANY`: where its first part, before a `.`, is a number,
/// [`FIRST`] or more; and not where the release reads otherwise.
#[cfg_attr(
    all(not(target_vendor = "apple"), not(test)),
    expect(
        dead_code,
        reason = "only a Mac's kernel is judged by its release, and the tests judge the reading on every system"
    )
)]
pub(crate) fn holds(release: &[u8]) -> bool {
    let major = release
        .split(|byte| *byte == b'.')
        .next()
        .unwrap_or_default();
    !major.is_empty()
        && major.iter().all(u8::is_ascii_digit)
        && std::str::from_utf8(major)
            .ok()
            .and_then(|digits| digits.parse::<u32>().ok())
            .is_some_and(|number| number >= FIRST)
}

/// Returns whether this process's kernel holds `O_NOFOLLOW_ANY`, as
/// [`holds`] says of its release, read once.
#[cfg(target_vendor = "apple")]
pub(crate) fn holds_no_follow_any() -> bool {
    static HELD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *HELD.get_or_init(|| holds(rustix::system::uname().release().to_bytes()))
}
