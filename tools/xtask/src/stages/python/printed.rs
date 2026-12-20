// SPDX-License-Identifier: MIT OR Apache-2.0
//! What pytest prints of a run of the member's tests that its report does not
//! hold: the Python that it runs on, above the tests, and how many it
//! collected and left out, below them. pytest prints the first at its own
//! verbosity and above, so the stage gives it no `-q`.

/// Returns the version that pytest prints of the Python it runs on, above
/// its tests: `3.14.10` of `platform linux -- Python 3.14.10, pytest-9.2.0,
/// pluggy-1.6.0`; nothing when it printed no such line.
#[must_use]
pub fn ran_on(stdout: &str) -> Option<&str> {
    stdout.lines().find_map(|line| {
        let (_, named) = line.strip_prefix("platform ")?.split_once(" -- Python ")?;
        named.split_once(',').map(|(version, _)| version)
    })
}

/// What pytest's last line of counts says of a run: how many tests it
/// collected, and how many of them it left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Every test the run collected: what ran, and what it left out.
    pub held: u64,
    /// The tests it skipped.
    pub skipped: u64,
    /// The tests it deselected.
    pub deselected: u64,
    /// The tests it held as expected to fail, whether they failed or passed:
    /// neither result is one that a failure would change.
    pub expected: u64,
}

/// Returns the counts of pytest's last line of counts, such as `1 failed,
/// 451 passed, 1 skipped, 2 deselected in 3.21s`; `None` when it printed no
/// such line.
#[must_use]
pub fn counts(stdout: &str) -> Option<Counts> {
    stdout.lines().rev().find_map(|line| {
        let line = line.trim().trim_matches('=').trim();
        let (said, took) = line.rsplit_once(" in ")?;
        if !took.starts_with(|first: char| first.is_ascii_digit()) {
            return None;
        }
        let mut counted = Counts::default();
        if said == "no tests ran" {
            return Some(counted);
        }
        for part in said.split(", ") {
            let (number, word) = part.split_once(' ')?;
            let number: u64 = number.parse().ok()?;
            match word {
                "skipped" => counted.skipped += number,
                "deselected" => counted.deselected += number,
                "xfailed" | "xpassed" => counted.expected += number,
                "passed" | "failed" | "error" | "errors" => {}
                "warning" | "warnings" => continue,
                _ => return None,
            }
            counted.held += number;
        }
        Some(counted)
    })
}
