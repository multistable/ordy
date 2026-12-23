// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of the tests that a change owes only for files that may load any file: how many they are, how many files hold them and how few of them settled free the most, and how to settle one (3.8 of `docs/spec/impact.md`).

use formats::{OpenCall, Shown, WideningFile};

use super::impact::counted;
use crate::impact::{Widened, Widening};

/// How to settle a file by its calls.
const DECLARE: &str = "On a line of each call of `calls` write the comment `# ordy: loads(<module>)`, with the name of the module that the call loads in place of `<module>`, or several with a comma between, or `# ordy: loads()` where it loads none of the repository's modules.";

/// How to settle a file that is not read whole.
const MEND: &str = "Mend each file that has no `calls` so that the whole of it reads as Python: `ordy profile` lists it under `unread`.";

/// Returns how many tests `count` is, as the subject of what is owed.
fn tests(count: usize) -> String {
    match count {
        0 => "no test is".to_owned(),
        1 => "1 test is".to_owned(),
        many => format!("{many} tests are"),
    }
}

/// Returns what `widened` says in a sentence: how many tests are owed only for a file that may load any file, and how many are left once as many files, from the first, are settled as the count falls the furthest by; with how many are left one file before, where it takes several, since each test is held by every such file that it reaches.
fn says(widened: &Widened) -> String {
    let left = |settled: usize| {
        settled
            .checked_sub(1)
            .and_then(|last| widened.files.get(last))
            .map_or(widened.tests, |file| file.left)
    };
    let falls = widened.falls;
    let settled = match (falls, widened.files.len()) {
        (_, 1) => "it".to_owned(),
        (1, many) => format!("the first of the {many} files"),
        (all, many) if all == many => format!("all {many} files"),
        (some, many) => format!("the first {some} of the {many} files"),
    };
    let before = match falls {
        0 | 1 => String::new(),
        some => {
            let still = left(some - 1);
            let are = if still == 1 { "is" } else { "are" };
            format!("; with {} settled, {still} still {are}", some - 1)
        }
    };
    let reach = if widened.tests == 1 {
        "it reaches"
    } else {
        "they reach"
    };
    format!(
        "{} owed only since {reach} a file that may load any file. With {settled} settled, {} left owed so{before}.",
        tests(widened.tests),
        tests(left(falls))
    )
}

/// Returns how to settle the files of `widened`, by their calls, by their text, or by both.
fn fix(widened: &Widened) -> String {
    let read = |file: &&Widening| file.calls.is_some();
    let whole = widened.files.iter().filter(read).count();
    match (whole, widened.files.len() - whole) {
        (_, 0) => DECLARE.to_owned(),
        (0, _) => MEND.to_owned(),
        (_, _) => format!("{DECLARE} {MEND}"),
    }
}

/// Returns `widened` in the published language.
pub(super) fn widened(widened: &Widened) -> formats::Widened {
    let file = |file: &Widening| WideningFile {
        path: file.path.clone(),
        calls: file.calls.as_ref().map(|calls| {
            let calls = calls.iter().map(|(line, called)| OpenCall {
                line: u64::from(line.get()),
                called: called.clone(),
            });
            Shown::of(calls.collect())
        }),
        tests: counted(file.tests),
        left: counted(file.left),
    };
    formats::Widened {
        tests: counted(widened.tests),
        says: says(widened),
        fix: fix(widened),
        files: Shown::of(widened.files.iter().map(file).collect()),
    }
}
