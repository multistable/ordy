// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking reads no part of a file's header: a codebase whose files' headers say other bytes, another parse and caps links to the same bytes, and `read_alike` holds of a file's facts and those with another header, and of no two facts that differ in a part that linking reads.

use std::num::NonZeroU32;

use facts::{Cap, ContentId, Defined, Definition, Facts, Literal, ParseStatus, Place, Unparsed};
use fastrand::Rng;
use ordy_graph::{Codebase, link, read_alike};

use super::relink::fuller;
use crate::written::{Written, in_projects, written};

/// Returns `facts` with a header that says other bytes, a parse refused
/// at one place and a cap hit: every part of the header but the
/// extractor, which a run's key holds.
fn headed_otherwise(facts: &Facts) -> Facts {
    let mut other = facts.clone();
    other.header.content = ContentId::of(b"other bytes");
    other.header.parse = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "drawn".to_owned(),
    }]);
    other.header.caps = vec![Cap::Depth {
        bound: 1,
        line: NonZeroU32::MIN,
    }];
    other
}

/// Returns `facts` changed in one part that linking reads, as `which`
/// says: an import moved a line down, a definition more, whether it
/// installs names, or a string more.
fn changed(facts: &Facts, which: usize) -> Facts {
    let mut other = facts.clone();
    let line = NonZeroU32::new(905).unwrap_or(NonZeroU32::MIN);
    let place = Place {
        line,
        column: NonZeroU32::MIN,
    };
    match which % 4 {
        0 if !other.imports.is_empty() => {
            for import in &mut other.imports {
                import.place.line = import.place.line.saturating_add(1);
            }
        }
        1 => other.definitions.push(Definition {
            name: "drawn".to_owned(),
            defined: Defined::Function,
            place,
            within: None,
        }),
        2 => other.installs = !other.installs,
        _ => other.strings.push(Literal {
            text: "a.b".to_owned(),
            place,
            within: None,
        }),
    }
    other
}

/// Returns the bytes that `files` freeze to, linked under the roots of
/// `drawn`; none where they make no graph.
fn frozen(drawn: &Written, files: &[(String, Facts)]) -> Option<Vec<u8>> {
    let found = drawn.found_to_link();
    let written = files.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: Written::kind(path),
        facts,
    });
    let codebase = Codebase {
        files: written.collect(),
        found: &found,
        lazy: drawn.lazy,
    };
    let snapshot = link(&codebase).ok()?.freeze().ok()?;
    Some(snapshot.as_bytes().to_vec())
}

/// Linking reads no part of a file's header, and `read_alike` says which facts link alike.
///
/// Scenario: 200 codebases are drawn from the seeds 0 to 199, the even seeds by `written`, under given roots, and the odd ones by `in_projects`, each with conftests, test modules, strings, declarations and calls drawn from the seed, and linked and frozen. Then every file's header is made to say other bytes, a parse refused at one place and a cap hit, and the codebase is linked and frozen again. Each file's facts are then changed, each in one part that linking reads, drawn in turn: its imports moved a line down, a definition more, whether it installs names, a string more.
///
/// Expected behavior:
/// - the codebase with every header changed freezes to the bytes that it froze to before;
/// - `read_alike` holds of each file's facts and those with the other header;
/// - it does not hold of a file's facts and those changed in a part that linking reads;
/// - the draws link at least 1,500 files.
#[test]
fn linking_reads_no_part_of_a_file_s_header() {
    let mut files_linked = 0_usize;
    for seed in 0..200 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let files = fuller(&drawn, &mut rng);
        let headed: Vec<(String, Facts)> = files
            .iter()
            .map(|(path, facts)| (path.clone(), headed_otherwise(facts)))
            .collect();

        assert_eq!(
            frozen(&drawn, &headed),
            frozen(&drawn, &files),
            "seed {seed}: the same bytes with every header changed"
        );
        for (which, ((path, facts), (_, other))) in files.iter().zip(&headed).enumerate() {
            assert!(read_alike(facts, other), "seed {seed}, {path}: alike");
            let moved = changed(facts, which);
            if moved != *facts {
                assert!(
                    !read_alike(facts, &moved),
                    "seed {seed}, {path}: not alike, changed in part {}",
                    which % 4
                );
            }
        }
        files_linked += files.len();
    }

    assert!(files_linked >= 1_500, "{files_linked} files linked");
}
