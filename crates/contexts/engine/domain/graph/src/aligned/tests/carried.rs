// SPDX-License-Identifier: MIT OR Apache-2.0
//! The base's files that an alignment's moves carry to the head's paths, read by a path or a glob that names no file of the base (7.1 of `docs/spec/rules.md`), by hand and on drawn graphs.

use fastrand::Rng;

use super::frozen;
use crate::{Alignment, Base, Certainty, Followed, Graph, Head, Point, Role, Selector, Signs};

/// Returns the paths of the files that `text`, a selector, names on `graph`.
fn named<R: Role>(graph: &Graph<'_, R>, text: &str) -> Vec<String> {
    let followed = Followed::up_to(Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Certain,
        negative: Certainty::Possible,
        followed: &followed,
    };
    let selector = Selector::read(text, "").unwrap();
    let set = selector.set(graph, signs, None).unwrap();
    set.files(graph)
        .filter_map(|file| graph.path(file))
        .map(str::to_owned)
        .collect()
}

/// Returns what each of `texts` names on the base of `paths`, given the moves `moves` to the head of `heads`.
fn carried(
    paths: &[&str],
    heads: &[&str],
    moves: &[(&str, &str)],
    texts: &[&str],
) -> Vec<Vec<String>> {
    let (old, new) = (frozen(paths, &[], &[]), frozen(heads, &[], &[]));
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
    let carried = Alignment::of(base, head)
        .moved(moves.iter().copied())
        .carried();
    let through = base.with_moves(&carried);
    texts.iter().map(|text| named(&through, text)).collect()
}

/// A path or a glob that names no file of a base names the base's files that the moves carry to the head's paths that it names, and a path that names a file of the base names that alone.
///
/// Scenario: a base of `p/__init__.py`, `p/a.py`, `p/sub/b.py` and `db/api.py`; the head holds `q/__init__.py`, `q/a.py`, `q/sub/b.py`, `db/api.py`, and `db/x.py` that the base held as `r/x.py`, each moved there. `//q`, `//q/sub`, the glob `//q/*.py`, `//db` and `//p` are asked of the base given the moves, and `//q` of the base given none.
///
/// Expected behavior:
/// - `//q` names `p/__init__.py`, `p/a.py` and `p/sub/b.py`, and `//q/sub` names `p/sub/b.py`;
/// - `//q/*.py` names `p/__init__.py` and `p/a.py`;
/// - `//db`, which names `db/api.py` on the base, names it alone, not `r/x.py`, which a move carries under it;
/// - `//p` names its three files;
/// - with no move, `//q` names nothing.
#[test]
fn a_path_that_names_no_file_of_the_base_names_what_the_moves_carry_to_it() {
    let paths = [
        "db/api.py",
        "p/__init__.py",
        "p/a.py",
        "p/sub/b.py",
        "r/x.py",
    ];
    let heads = [
        "db/api.py",
        "db/x.py",
        "q/__init__.py",
        "q/a.py",
        "q/sub/b.py",
    ];
    let moves = [
        ("p/__init__.py", "q/__init__.py"),
        ("p/a.py", "q/a.py"),
        ("p/sub/b.py", "q/sub/b.py"),
        ("r/x.py", "db/x.py"),
    ];
    let texts = ["//q", "//q/sub", "//q/*.py", "//db", "//p"];

    let named = carried(&paths, &heads, &moves, &texts);
    let unmoved = carried(&paths, &heads, &[], &["//q"]);

    assert_eq!(
        named,
        [
            vec!["p/__init__.py", "p/a.py", "p/sub/b.py"],
            vec!["p/sub/b.py"],
            vec!["p/__init__.py", "p/a.py"],
            vec!["db/api.py"],
            vec!["p/__init__.py", "p/a.py", "p/sub/b.py"],
        ]
    );
    assert_eq!(unmoved, [Vec::<String>::new()]);
}

/// A move that pairs nothing carries nothing: a path names on the base only the files that the alignment pairs across a move.
///
/// Scenario: a base of `p/a.py`, `p/b.py` and `p/c.py`; the head holds `q/a.py`, `q/b.py`, `q/c.py` and `p/a.py`, as a head that keeps the old path through a link does. The moves: `p/a.py` to `q/a.py`, though the head still holds `p/a.py`; `p/b.py` to both `q/b.py` and `q/c.py`; `p/c.py` to `q/c.py`. `//q` is asked of the base given the moves.
///
/// Expected behavior:
/// - `//q` names nothing: no move pairs, since the head holds the first move's old path, and the others name a path twice.
#[test]
fn a_move_that_pairs_nothing_carries_nothing() {
    let paths = ["p/a.py", "p/b.py", "p/c.py"];
    let heads = ["p/a.py", "q/a.py", "q/b.py", "q/c.py"];
    let moves = [
        ("p/a.py", "q/a.py"),
        ("p/b.py", "q/b.py"),
        ("p/b.py", "q/c.py"),
        ("p/c.py", "q/c.py"),
    ];

    let named = carried(&paths, &heads, &moves, &["//q"]);

    assert_eq!(named, [Vec::<String>::new()]);
}

/// The folders and the names of the files that the drawn graphs hold.
const FOLDERS: [&str; 5] = ["p", "q", "r", "p/s", "q/s"];
/// The names of the files of each folder.
const NAMES: [&str; 3] = ["__init__.py", "a.py", "b.py"];
/// What is asked of each drawn base: paths, globs, a file and a missing folder.
const ASKED: [&str; 9] = [
    "//p", "//q", "//r", "//p/s", "//q/s", "//*/s", "//q/*.py", "//q/a.py", "//t",
];

/// Returns a drawn base, a head made from it, and the moves given: each file of the base kept, removed or moved to another folder, a few files added, and now and then a move that pairs nothing.
fn drawn(rng: &mut Rng) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {
    let every: Vec<String> = FOLDERS
        .iter()
        .flat_map(|folder| NAMES.iter().map(move |name| format!("{folder}/{name}")))
        .collect();
    let base: Vec<String> = every.iter().filter(|_| rng.bool()).cloned().collect();
    let mut head: Vec<String> = Vec::new();
    let mut moves: Vec<(String, String)> = Vec::new();
    for path in &base {
        match rng.u8(0..4) {
            0 => {}
            1 => head.push(path.clone()),
            _ => {
                let name = path.rsplit('/').next().unwrap_or_default();
                let to = format!("{}/{name}", FOLDERS[rng.usize(0..FOLDERS.len())]);
                moves.push((path.clone(), to.clone()));
                head.push(to);
            }
        }
    }
    head.extend(every.iter().filter(|_| rng.u8(0..6) == 0).cloned());
    if rng.bool() {
        moves.push((
            every[rng.usize(0..every.len())].clone(),
            every[rng.usize(0..every.len())].clone(),
        ));
    }
    head.sort();
    head.dedup();
    (base, head, moves)
}

/// Returns `paths` as the texts that a snapshot is given.
fn as_paths(paths: &[String]) -> Vec<&str> {
    paths.iter().map(String::as_str).collect()
}

/// On drawn graphs, a path or a glob names on a base given moves what it names on the base where that is any file, and else exactly the base's files that the alignment pairs with the head's files that it names.
///
/// Scenario: 400 drawn bases, each with a head made by keeping, removing and moving its files to other folders, adding a few, and now and then a move that pairs nothing (one whose old path the head holds, whose new path the base holds, or that names a path twice); each of nine paths and globs is asked of the base given the moves, of the base given none, and of the head.
///
/// Expected behavior:
/// - where it names a file of the base given no move, it names the same files given the moves;
/// - where it names none, it names, given the moves, the base's files whose pair the head's files that it names are;
/// - both cases are met, and a path that the moves carry files to is met too.
#[test]
fn a_base_given_moves_names_its_own_files_or_else_those_that_the_alignment_pairs_with_the_head_s() {
    let (mut own, mut followed) = (0, 0);
    for seed in 0..400 {
        let mut rng = Rng::with_seed(seed);
        let (base, head, moves) = drawn(&mut rng);
        let (old, new) = (
            frozen(&as_paths(&base), &[], &[]),
            frozen(&as_paths(&head), &[], &[]),
        );
        let (plain, ahead): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
        let pairs = moves.iter().map(|(from, to)| (from.as_str(), to.as_str()));
        let aligned = Alignment::of(plain, ahead).moved(pairs);
        let carried = aligned.carried();
        let through = plain.with_moves(&carried);
        for text in ASKED {
            let (unmoved, given) = (named(&plain, text), named(&through, text));
            if !unmoved.is_empty() {
                own += 1;
                assert_eq!(given, unmoved, "seed {seed}, {text}");
                continue;
            }
            let on_head = named(&ahead, text);
            let mut paired: Vec<String> = plain
                .files()
                .filter(|file| {
                    aligned
                        .head_file(*file)
                        .and_then(|file| ahead.path(file))
                        .is_some_and(|path| on_head.iter().any(|named| named == path))
                })
                .filter_map(|file| plain.path(file).map(str::to_owned))
                .collect();
            paired.sort();
            followed += usize::from(!given.is_empty());
            assert_eq!(given, paired, "seed {seed}, {text}");
        }
    }
    assert!(own > 0 && followed > 0, "{own} {followed}");
}
