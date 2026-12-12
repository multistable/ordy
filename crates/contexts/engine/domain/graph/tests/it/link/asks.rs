// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names asked, kept as bytes: on codebases drawn from seeds, with strings, declarations, calls and test modules, the bytes kept give the files that asked each name, the names under it and each open start as the asks recorded do; and bytes that are not as written are no asks, in each way that a reader checks.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{AskedBy, Asks, Codebase, link};

use super::relink::fuller;
use crate::written::{Written, in_projects, written};

/// Returns the asks that linking records of the codebase drawn from
/// `seed`, fuller as `relink.rs` makes it, each its file's path, the name
/// and how, with the codebase's paths in order.
fn recorded(seed: u64) -> (Vec<(String, String, AskedBy)>, Vec<String>) {
    let mut rng = Rng::with_seed(seed);
    let drawn = if seed.is_multiple_of(2) {
        written(&mut rng)
    } else {
        in_projects(&mut rng)
    };
    let files = fuller(&drawn, &mut rng);
    let found = drawn.found_to_link();
    let codebase = Codebase {
        files: files
            .iter()
            .map(|(path, facts)| ordy_graph::Written {
                path,
                kind: Written::kind(path),
                facts,
            })
            .collect(),
        found: &found,
        lazy: drawn.lazy,
    };
    let asks = link(&codebase).map_or_default(|built| built.asks());
    let mut paths: Vec<String> = files.into_iter().map(|(path, _)| path).collect();
    paths.sort_unstable();
    (asks, paths)
}

/// Returns `files`, each once.
fn once<'path>(files: &[&'path str]) -> BTreeSet<&'path str> {
    files.iter().copied().collect()
}

/// Returns the bytes that keep `asks`, of a codebase whose paths are `paths`.
fn kept(asks: &[(String, String, AskedBy)], paths: &[&str]) -> Option<Vec<u8>> {
    let asked = asks
        .iter()
        .map(|(path, name, by)| (path.as_str(), name.as_str(), *by));
    Asks::written(asked, paths)
}

/// The names asked, kept as bytes and read in place, give the files that asked each name, the names under it and each open start as the asks recorded do.
///
/// Scenario: 300 codebases are drawn from the seeds 0 to 299, the even seeds under given roots and the odd ones under several projects, each with conftests, test modules, strings, declarations and calls drawn, and linked whole; the names that each file's lookups asked are kept as bytes, given twice, and read with the codebase's paths. Each name asked, each of its starts and a name that none asked are asked of what was read.
///
/// Expected behavior:
/// - the files that asked each name or a name under it, a name under it alone, and it as an open start or a call's, are those that the asks recorded say, each once;
/// - the draws ask at least 3,000 names, at least 100 of them by a basedir and at least 100 as an open start or a call's.
#[test]
fn the_names_asked_kept_as_bytes_give_the_files_that_asked_each_name_as_recorded() {
    let (mut names, mut through_basedirs, mut open) = (0_usize, 0_usize, 0_usize);
    for seed in 0..300 {
        let (asks, paths) = recorded(seed);
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let twice: Vec<_> = asks.iter().chain(&asks).cloned().collect();
        let bytes = kept(&twice, &paths).unwrap();

        let read = Asks::read(&bytes, &paths).unwrap();

        let asked: BTreeSet<&str> = asks.iter().map(|(_, name, _)| name.as_str()).collect();
        let mut starts: BTreeSet<String> = BTreeSet::from(["none.asked".to_owned()]);
        for name in &asked {
            let parts: Vec<&str> = name.split('.').collect();
            starts.extend((1..=parts.len()).map(|count| parts[..count].join(".")));
        }
        for name in &starts {
            let whose = |keep: &dyn Fn(&str, AskedBy) -> bool| {
                let files = asks.iter().filter(|(_, asked, by)| keep(asked, *by));
                files
                    .map(|(path, ..)| path.as_str())
                    .collect::<BTreeSet<&str>>()
            };
            let under = |asked: &str| asked.starts_with(&format!("{name}."));
            let opening = |by| matches!(by, AskedBy::Open | AskedBy::Discovery);
            let at_or_under: Vec<&str> = read.at_or_under(name).collect();
            let strictly_under: Vec<&str> = read.strictly_under(name).collect();
            let open_at: Vec<&str> = read.open_at(name).collect();
            assert_eq!(
                once(&at_or_under),
                whose(&|asked, _| asked == name || under(asked)),
                "seed {seed}: at or under `{name}`"
            );
            assert_eq!(
                once(&strictly_under),
                whose(&|asked, _| under(asked)),
                "seed {seed}: under `{name}`"
            );
            assert_eq!(
                once(&open_at),
                whose(&|asked, by| asked == name && opening(by)),
                "seed {seed}: open at `{name}`"
            );
            assert_eq!(
                open_at.len(),
                once(&open_at).len(),
                "seed {seed}: each file once"
            );
        }
        names += asked.len();
        through_basedirs += asks.iter().filter(|ask| ask.2 == AskedBy::Basedir).count();
        open += asks
            .iter()
            .filter(|ask| matches!(ask.2, AskedBy::Open | AskedBy::Discovery))
            .count();
    }
    assert!(names >= 3_000, "names asked: {names}");
    assert!(
        through_basedirs >= 100,
        "asked by a basedir: {through_basedirs}"
    );
    assert!(open >= 100, "asked as an open start or a call's: {open}");
}

/// Bytes cut short, with an offset that falls back, or with a place that is no path's are no asks.
///
/// Scenario: the names asked of the codebase drawn from the seed 1 are kept as bytes; then each shorter start of the bytes is read, the bytes with the end of the second name set below that of the first, those with the end of the second name's askers set below that of the first's, and the bytes with the last asker's place set to the number of paths.
///
/// Expected behavior:
/// - the bytes as written are read;
/// - no shorter start of them is read, nor the bytes with either offset that falls back, nor those with a place past the paths.
#[test]
fn bytes_cut_short_with_an_offset_that_falls_back_or_a_place_past_the_paths_are_no_asks() {
    let (asks, paths) = recorded(1);
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let bytes = kept(&asks, &paths).unwrap();
    let count = usize::try_from(u32::from_le_bytes(bytes[..4].try_into().unwrap())).unwrap();
    let asked = usize::try_from(u32::from_le_bytes(
        bytes[4 * (2 * count + 2)..4 * (2 * count + 3)]
            .try_into()
            .unwrap(),
    ))
    .unwrap();
    let falling = |at: usize| {
        let mut falling = bytes.clone();
        falling[at + 4..at + 8].copy_from_slice(&0_u32.to_le_bytes());
        falling[at..at + 4].copy_from_slice(&1_u32.to_le_bytes());
        Asks::read(&falling, &paths).is_none()
    };
    let mut past = bytes.clone();
    let last = 4 * (2 * count + 3 + asked) - 4;
    let place = u32::try_from(paths.len() * 4).unwrap();
    past[last..last + 4].copy_from_slice(&place.to_le_bytes());

    let read = Asks::read(&bytes, &paths).is_some();
    let shorter: Vec<usize> = (0..bytes.len())
        .filter(|end| Asks::read(&bytes[..*end], &paths).is_some())
        .collect();

    assert!(read, "the bytes as written are read");
    assert_eq!(shorter, Vec::<usize>::new(), "no shorter start is read");
    assert!(
        count >= 2 && falling(8) && falling(4 * (count + 3)),
        "an offset of a name or of its askers that falls back is no asks"
    );
    assert!(
        asked >= 1 && Asks::read(&past, &paths).is_none(),
        "a place past the paths is no asks"
    );
}

/// Bytes whose names' or askers' offsets do not start at 0, or that run past the names' text, are no asks.
///
/// Scenario: the names asked of the codebase drawn from the seed 1 are kept as bytes; then the first offset of the names is set to 1; apart, the first offset of the askers is set to 1; and, apart, a byte is added after the names' text.
///
/// Expected behavior:
/// - none of the three is read;
/// - the bytes as written are read, as a control.
#[test]
fn bytes_whose_offsets_start_past_0_or_that_run_past_the_names_are_no_asks() {
    let (asks, paths) = recorded(1);
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let bytes = kept(&asks, &paths).unwrap();
    let count = usize::try_from(u32::from_le_bytes(bytes[..4].try_into().unwrap())).unwrap();
    let mut late = bytes.clone();
    late[4..8].copy_from_slice(&1_u32.to_le_bytes());
    let askers = 4 * (count + 2);
    let mut askers_late = bytes.clone();
    askers_late[askers..askers + 4].copy_from_slice(&1_u32.to_le_bytes());
    let mut longer = bytes.clone();
    longer.push(b'x');

    let read =
        [&late, &askers_late, &longer, &bytes].map(|bytes| Asks::read(bytes, &paths).is_some());

    assert_eq!(read, [false, false, false, true]);
}
