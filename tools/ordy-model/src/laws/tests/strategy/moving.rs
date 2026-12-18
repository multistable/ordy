// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategy that moves a head's files carries each file's missing imports and its module name with it (`strategy/moving.rs`), so that a law that compares across moves meets them at their new paths.

use std::collections::BTreeMap;

use crate::graph::{Files, Missing};
use crate::laws::{Mix, Random, graph, moved};

/// Each missing import and each module name of a graph is carried to the file's new path by a move of its files, and nothing else of either changes.
///
/// Scenario: over the seeds 0 to 2000, a graph is drawn with certain and possible edges, as the laws draw one, and its files are moved as the strategy moves them; each of the graph's files is read to its path in the head: its own where the head holds it, and otherwise the path of the one move from it.
///
/// Expected behavior:
/// - the head's missing imports are the graph's, each with its file read to its path in the head, and each with its name, hop word and line as they were;
/// - the head's files with a module name are the graph's, each read to its path in the head;
/// - some draws move a file that writes a missing import, and some a file with a module name.
#[test]
fn a_move_carries_each_file_s_missing_imports_and_its_module_name() {
    let (mut missing_moved, mut named_moved) = (0_u32, 0_u32);
    for seed in 0..2000 {
        let mut random = Random::new(seed);
        let base = graph(&mut random, Mix::Mixed);

        let (head, moves) = moved(&mut random, &base);

        let left: BTreeMap<&str, &str> = moves
            .each()
            .filter(|(from, _)| !head.files().iter().any(|file| file == from))
            .collect();
        let path = |file: &str| {
            left.get(file)
                .map_or_else(|| file.to_owned(), |to| (*to).to_owned())
        };
        let mut carried: Vec<Missing> = base
            .missing()
            .iter()
            .map(|import| Missing {
                file: path(&import.file),
                ..import.clone()
            })
            .collect();
        carried.sort();
        let mut stated = head.missing().to_vec();
        stated.sort();
        let named: Files = base.named_files().iter().map(|file| path(file)).collect();
        assert_eq!(stated, carried, "seed {seed}");
        assert_eq!(head.named_files(), &named, "seed {seed}");
        missing_moved += u32::from(
            base.missing()
                .iter()
                .any(|import| left.contains_key(import.file.as_str())),
        );
        named_moved += u32::from(
            base.named_files()
                .iter()
                .any(|file| left.contains_key(file.as_str())),
        );
    }

    assert!(
        missing_moved > 0 && named_moved > 0,
        "{missing_moved} {named_moved}"
    );
}
