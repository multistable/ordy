// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head whose files a change moved, with the moves that pair them with the base's (7.11 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{File, Graph, Missing};
use crate::rules::Moves;

use super::super::random::Random;

/// Returns `graph` with each of its files moved once in four, its edges,
/// units, kind, edges into external packages, missing imports and module
/// name going with it, and the moves that take each from its old path to
/// its new one. A file moves to
/// its path under `moved/`, which a rule's path names no more, or, once in
/// two, under the path of the last file by path that stays, which a rule's
/// path that names that file names too: there the file comes after every
/// file that stays, so that an acyclic pair of a file that moves and one
/// that stays may turn its order across the move (7.12). Once in eight, the
/// moves also hold one from a file that stays to the new path of a file
/// that moved: both graphs hold its first path, and two moves name its
/// second, so that neither of the two pairs. The moves are given in a
/// random order.
#[must_use]
pub fn moved(random: &mut Random, graph: &Graph) -> (Graph, Moves) {
    let moving: Vec<&File> = graph.files().iter().filter(|_| random.one_in(4)).collect();
    let last = graph
        .files()
        .iter()
        .filter(|file| !moving.contains(file))
        .max();
    let root = match last {
        Some(last) if random.one_in(2) => last.clone(),
        Some(_) | None => "moved".to_owned(),
    };
    let to: BTreeMap<File, File> = moving
        .into_iter()
        .map(|file| (file.clone(), format!("{root}/{file}")))
        .collect();
    let path = |file: &File| to.get(file).cloned().unwrap_or_else(|| file.clone());
    let mut given: Vec<(&str, &str)> = to
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .collect();
    let stays = graph.files().iter().find(|file| !to.contains_key(*file));
    if let (Some(stays), Some((_, moved))) = (stays, to.iter().next())
        && random.one_in(8)
    {
        given.push((stays.as_str(), moved.as_str()));
    }
    random.shuffle(&mut given);
    let head = at(graph, &path);
    (head, Moves::of(&given))
}

/// Returns `graph` with each of its files at the path that `path` gives it,
/// no two at one: its edges, units, kind, edges into external packages,
/// missing imports and module name go with it.
pub(super) fn at(graph: &Graph, path: &dyn Fn(&File) -> File) -> Graph {
    let files = graph.files().iter().map(path).collect();
    let edges = graph
        .edges()
        .iter()
        .map(|edge| {
            let mut edge = edge.clone();
            edge.from = path(&edge.from);
            edge.to = path(&edge.to);
            edge
        })
        .collect();
    let units = graph
        .units()
        .iter()
        .map(|unit| {
            let mut unit = unit.clone();
            unit.files = unit.files.iter().map(path).collect();
            unit
        })
        .collect();
    let tests = graph.tests().iter().map(path).collect();
    let externals = graph
        .externals()
        .iter()
        .map(|edge| {
            let mut edge = edge.clone();
            edge.file = path(&edge.file);
            edge
        })
        .collect();
    let missing = graph
        .missing()
        .iter()
        .map(|import| Missing {
            file: path(&import.file),
            ..import.clone()
        })
        .collect();
    let named = graph.named_files().iter().map(path).collect();
    Graph::unchecked(files, edges, units)
        .tested(tests)
        .leading_out(externals)
        .writing(missing, named)
}
