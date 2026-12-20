// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each test's time allowance (`TEST-027`), for a test of Rust and for one of
//! Python: a test that runs past 4 seconds is a finding, once it has been
//! timed again alone and is still past them, or did not pass there.
//!
//! What runs the tests lists a slow one at 2 seconds and ends one that hangs
//! at a minute: nextest by the `verify` profile of `tools/xtask/nextest.toml`,
//! and pytest by the settings of `python/pyproject.toml`, unless the test has
//! failed already. Neither ends anything at 4 seconds. The stage of each reads
//! every case's time from the report, runs each case past the allowance alone,
//! and gives this file both times to judge ([`allowance`]). A time taken alone clears a test only where
//! the test passed alone: one that leans on another ends there before it does
//! what is slow. A run in which no test is past the allowance starts no second
//! program, and a test that was ended at the bound is not timed again: it is
//! found as ended ([`ended`]).

use std::time::Duration;

use crate::context::Context;
use crate::finding::Finding;
use crate::junit::{self, End, Failed, Timed};
use crate::system::System;

/// The id of a test past its allowance.
pub const LINT: &str = "TEST-027";

/// What a finding says to do of a test that is slow alone too.
const FASTER: &str = "Make the test faster: pass the clock in as a parameter, wait on no real time, and do the work it repeats once.";

/// What a finding says to do of a test that does not pass alone.
const ALONE: &str = "Make the test pass alone: one that passes only beside others leans on what they leave, so set up in it what it needs. Then make it faster, where it is still slow.";

/// What a finding says to do of a test that gives no time alone.
const UNTIMED: &str = "Run the test alone to read why it gives no time there, as one that ends its runner's process gives none. Make it pass alone, and then faster, where it is still slow.";

/// How long a test may run.
pub const ALLOWED: Duration = Duration::from_secs(4);

/// Returns the cases that ran past the allowance.
#[must_use]
pub fn over(cases: &[Timed]) -> Vec<&Timed> {
    cases.iter().filter(|case| case.took > ALLOWED).collect()
}

/// Returns a finding for each case past the allowance that, when `alone` runs
/// it again, is still past it, does not pass, however soon it ended, or gives
/// no time, as a case that ends its runner's process does. `place` gives each
/// case's file and line.
pub fn judge(
    cases: &[Timed],
    mut alone: impl FnMut(&Timed) -> Option<Timed>,
    place: impl Fn(&Timed) -> (String, u32),
) -> Vec<Finding> {
    over(cases)
        .into_iter()
        .filter_map(|case| {
            let first = format!("The test `{}` took {} s", case.name, seconds(case.took));
            let bound = format!("past the {} s a test may take", ALLOWED.as_secs());
            let unpassed =
                |ended: &str| format!("{first}, {bound}, and {ended} when it was run again alone.");
            let (message, fix) = match alone(case).map(|again| (again.took, again.end)) {
                Some((again, End::Passed)) if again <= ALLOWED => return None,
                Some((again, End::Passed)) => (
                    format!(
                        "{first}, and {} s timed again alone, {bound}.",
                        seconds(again)
                    ),
                    FASTER,
                ),
                Some((_, End::Failed)) => (unpassed("failed"), ALONE),
                Some((_, End::Skipped)) => (unpassed("was skipped"), ALONE),
                None => (
                    format!("{first}, {bound}, and no time of it alone could be taken."),
                    UNTIMED,
                ),
            };
            let (path, line) = place(case);
            Some(Finding::new(LINT, &path, line, &message, fix))
        })
        .collect()
}

/// Returns the findings of [`judge`] on the report `xml`: on each of its
/// cases, save one that `bound` says was ended at its runner's bound. A
/// report that cannot be read gives no time; the run's own outcome says why.
pub fn allowance(
    xml: &str,
    bound: impl Fn(&Failed) -> bool,
    alone: impl FnMut(&Timed) -> Option<Timed>,
    place: impl Fn(&Timed) -> (String, u32),
) -> Vec<Finding> {
    let mut ended = junit::failed(xml).unwrap_or_default();
    ended.retain(bound);
    let mut cases = junit::timed(xml).unwrap_or_default();
    cases.retain(|case| {
        !ended
            .iter()
            .any(|gone| gone.class == case.class && gone.name == case.name)
    });
    judge(&cases, alone, place)
}

/// Returns how long `case` ran, and how it ended, by the report `xml` of a run
/// of it alone; `None` when the report does not time it.
#[must_use]
pub fn again(xml: &str, case: &Timed) -> Option<Timed> {
    junit::timed(xml)
        .ok()?
        .into_iter()
        .find(|timed| timed.class == case.class && timed.name == case.name)
}

/// Returns the finding of the stage `stage`, at `place`, for the test `name`
/// that its runner ended at its bound, which `setting` gives a test: `by`
/// says which runner did, as `nextest ended it`. `report` is the file that
/// holds what the run kept of it.
#[must_use]
pub fn ended(
    stage: &str,
    name: &str,
    place: &(String, u32),
    setting: &str,
    by: &str,
    report: &str,
) -> Finding {
    Finding::new(
        stage,
        &place.0,
        place.1,
        &format!("The test `{name}` ran past the time that {setting} gives a test, and {by}."),
        &format!(
            "Read what `{report}` holds of it, and make it end: bound each wait on a program, a file or a lock, and wait on no real time."
        ),
    )
}

/// A duration in seconds, to two places.
fn seconds(duration: Duration) -> String {
    format!("{:.2}", duration.as_secs_f64())
}

/// Returns the file and line of the test function of the case `name` of
/// the binary `class`: the file that the `mod`s of its name give, in its
/// crate's `src/` or in its binary's folder under `tests/`, at the first
/// line that declares a function of its name. Where no file holds it, the
/// crate's manifest, at line 1.
#[must_use]
pub fn place(class: &str, name: &str, context: &Context, system: &dyn System) -> (String, u32) {
    let (package, binary) = class
        .split_once("::")
        .map_or((class, None), |(package, binary)| (package, Some(binary)));
    let manifest = context
        .packages
        .iter()
        .find(|found| found.name == package)
        .map_or("Cargo.toml", |found| found.manifest.as_str());
    let folder = manifest.trim_end_matches("Cargo.toml");
    let (function, mods) = name
        .rsplit_once("::")
        .map_or((name, ""), |(mods, function)| (function, mods));
    let files = candidates(folder, binary, mods);
    declared(files, &format!("fn {function}("), context, system)
        .unwrap_or_else(|| (manifest.to_owned(), 1))
}

/// Returns the first of `files`, each from the root, that holds a line with
/// `declaration`, with the first such line; `None` when none holds one.
pub fn declared(
    files: impl IntoIterator<Item = String>,
    declaration: &str,
    context: &Context,
    system: &dyn System,
) -> Option<(String, u32)> {
    files.into_iter().find_map(|path| {
        let text = system.read(&context.root.join(&path)).ok()?;
        let index = text.lines().position(|line| line.contains(declaration))?;
        Some((path, u32::try_from(index + 1).unwrap_or(u32::MAX)))
    })
}

/// The files that may hold a test of `mods`, deepest first: a test's own
/// `mod`, such as `tests`, may sit inline in the file of the `mod` above.
fn candidates(folder: &str, binary: Option<&str>, mods: &str) -> Vec<String> {
    let segments: Vec<&str> = mods.split("::").filter(|s| !s.is_empty()).collect();
    let mut found = Vec::new();
    for depth in (0..=segments.len()).rev() {
        let path = segments.get(..depth).unwrap_or_default().join("/");
        match (binary, path.is_empty()) {
            (None, false) => {
                found.push(format!("{folder}src/{path}.rs"));
                found.push(format!("{folder}src/{path}/mod.rs"));
            }
            (None, true) => {
                found.push(format!("{folder}src/lib.rs"));
                found.push(format!("{folder}src/main.rs"));
            }
            (Some(binary), false) => {
                found.push(format!("{folder}tests/{binary}/{path}.rs"));
                found.push(format!("{folder}tests/{binary}/{path}/mod.rs"));
            }
            (Some(binary), true) => {
                found.push(format!("{folder}tests/{binary}.rs"));
                found.push(format!("{folder}tests/{binary}/main.rs"));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::{candidates, judge, over};
    use crate::junit::{End, Timed};
    use std::time::Duration;

    fn case(name: &str, millis: u64) -> Timed {
        Timed {
            class: "xtask".to_owned(),
            name: name.to_owned(),
            took: Duration::from_millis(millis),
            end: End::Passed,
        }
    }

    /// Four seconds fit, and a millisecond more does not.
    ///
    /// Scenario: one case took 4.000 seconds, and one 4.001.
    ///
    /// Expected behavior:
    /// - the second alone is past the allowance.
    #[test]
    fn four_seconds_fit_and_a_millisecond_more_does_not() {
        let cases = [case("fits", 4000), case("past", 4001)];

        let names: Vec<&str> = over(&cases).iter().map(|c| c.name.as_str()).collect();

        assert_eq!(names, ["past"]);
    }

    /// A test still past its allowance alone is found, and one that fits
    /// alone is not.
    ///
    /// Scenario: `slow` took 5.00 seconds and 5.02 alone; `busy` took 4.50
    /// and exactly 4.00 alone; `quick` took 0.01, and is never timed again.
    ///
    /// Expected behavior:
    /// - `slow` gives the one `TEST-027` finding, with both times;
    /// - `busy`, which fits alone, gives none;
    /// - only the two cases past the allowance are timed again.
    #[test]
    fn a_test_still_past_its_allowance_alone_is_found_and_one_that_fits_alone_is_not() {
        let cases = [case("slow", 5000), case("busy", 4500), case("quick", 10)];
        let again = std::cell::RefCell::new(Vec::new());
        let alone = |timed: &Timed| {
            again.borrow_mut().push(timed.name.clone());
            match timed.name.as_str() {
                "slow" => Some(case("slow", 5020)),
                _ => Some(case("busy", 4000)),
            }
        };

        let found: Vec<String> = judge(&cases, alone, |_| ("a/src/lib.rs".to_owned(), 7))
            .iter()
            .map(ToString::to_string)
            .collect();

        assert_eq!(
            found,
            [
                "[TEST-027] a/src/lib.rs:7: The test `slow` took 5.00 s, and 5.02 s timed again alone, past the 4 s a test may take. — fix: Make the test faster: pass the clock in as a parameter, wait on no real time, and do the work it repeats once."
            ]
        );
        assert_eq!(*again.borrow(), ["slow", "busy"]);
    }

    /// A test that cannot be timed again keeps its first time, and is said to have no other.
    ///
    /// Scenario: one case took 4.20 seconds, and the run alone gives no time.
    ///
    /// Expected behavior:
    /// - it is found, and its message gives 4.20 seconds once, and says that
    ///   there is no time of it alone;
    /// - its fix is to run it alone and read why.
    #[test]
    fn a_test_that_cannot_be_timed_again_keeps_its_first_time() {
        let found = judge(&[case("slow", 4200)], |_| None, |_| (String::new(), 1));

        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].message,
            "The test `slow` took 4.20 s, past the 4 s a test may take, and no time of it alone could be taken."
        );
        assert!(
            found[0].fix.starts_with("Run the test alone to read why"),
            "{}",
            found[0].fix
        );
    }

    /// A test's file is looked for in the file of its own `mod`, then in the
    /// files above.
    ///
    /// Scenario: a unit test of `stages::format::tests` in the crate of
    /// `tools/xtask/`, a test of `known::all` in the binary `verify` of the
    /// crate of `a/`, and a test at the top of that binary.
    ///
    /// Expected behavior:
    /// - the unit test is looked for under `src/`, deepest first, each `mod`
    ///   as its own file and then as the `mod.rs` of its folder, down to the
    ///   crate's root;
    /// - the binary's tests are looked for under `tests/verify/` the same
    ///   way, down to `tests/verify.rs` and `tests/verify/main.rs`.
    #[test]
    fn a_test_s_file_is_looked_for_in_its_own_file_then_in_the_files_above() {
        assert_eq!(
            candidates("tools/xtask/", None, "stages::format::tests"),
            [
                "tools/xtask/src/stages/format/tests.rs",
                "tools/xtask/src/stages/format/tests/mod.rs",
                "tools/xtask/src/stages/format.rs",
                "tools/xtask/src/stages/format/mod.rs",
                "tools/xtask/src/stages.rs",
                "tools/xtask/src/stages/mod.rs",
                "tools/xtask/src/lib.rs",
                "tools/xtask/src/main.rs",
            ]
        );
        assert_eq!(
            candidates("a/", Some("verify"), "known::all"),
            [
                "a/tests/verify/known/all.rs",
                "a/tests/verify/known/all/mod.rs",
                "a/tests/verify/known.rs",
                "a/tests/verify/known/mod.rs",
                "a/tests/verify.rs",
                "a/tests/verify/main.rs",
            ]
        );
        assert_eq!(
            candidates("a/", Some("verify"), ""),
            ["a/tests/verify.rs", "a/tests/verify/main.rs"]
        );
    }
}
