// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lookups that pieces of a codebase linked apart read through, kept, held by counts to being read and asked again by no piece: the names that linking read before the pieces, and what a piece of an earlier wave read.

use std::num::NonZeroU32;

use facts::{Facts, Literal, Place};

use super::super::super::lookup::Lookup;
use super::super::super::order::{NOTHING, counted};
use super::super::super::walk::Lookups;
use super::super::super::{Codebase, Declaring, LazyMode, Written, link, link_spread};
use super::super::{defines, from, given, module, says};
use super::{beside_a_shared_root, over, stacked};
use crate::{Kind, Spread};

/// Runs each piece on the thread that asks, in their order, as wide as it says.
struct OnThisThread(usize);

impl Spread for OnThisThread {
    fn width(&self) -> usize {
        self.0
    }

    fn each<T: Sync, U: Send>(&self, items: &[T], one: &(dyn Fn(&T) -> U + Sync)) -> Vec<U> {
        items.iter().map(one).collect()
    }
}

/// Returns a codebase of 10 packages of 20 modules each, every module
/// importing three others, one of them by `from`, each picked by its place,
/// and `m1` from the next package, whose file imports `m1` from itself, so
/// that whether it loads that module is asked (2.24); the first module also imports
/// `outside.thing`, which no file gives, and the last holds the string
/// `"outside.thing"`, which is read as that import is; two modules far
/// apart hold the string `"elsewhere.thing"`, which no file gives; and of
/// 120 test modules in `tests`, a folder with no `__init__.py`, the first
/// and the last import `helpers` beside them, through the basedir that
/// pytest puts first for them.
fn packages() -> Vec<(String, Facts)> {
    let mut files = Vec::new();
    for package in 0..10_usize {
        let binds_m1 = says(vec![from(&format!("pkg{package}"), "m1")], vec![]);
        files.push((format!("pkg{package}/__init__.py"), binds_m1));
        for at in 0..20_usize {
            let picked = |salt: usize| (package * 31 + at * 17 + salt * 7) % 200;
            let named = |picked: usize| format!("pkg{}.m{}", picked / 20, picked % 20);
            let (one, two, three) = (picked(1), picked(2), picked(3));
            let mut imports = vec![
                module(&named(one)),
                module(&named(two)),
                from(&format!("pkg{}", three / 20), &format!("m{}", three % 20)),
                from(&format!("pkg{}", (package + 1) % 10), "m1"),
            ];
            if (package, at) == (0, 0) {
                imports.push(module("outside.thing"));
            }
            let mut facts = says(imports, vec![]);
            let string = match (package, at) {
                (9, 19) => Some("outside.thing"),
                (3, 5) | (8, 7) => Some("elsewhere.thing"),
                _ => None,
            };
            if let Some(text) = string {
                facts.strings.push(Literal {
                    text: text.to_owned(),
                    place: Place {
                        line: NonZeroU32::MIN,
                        column: NonZeroU32::MIN,
                    },
                    within: None,
                });
            }
            files.push((format!("pkg{package}/m{at}.py"), facts));
        }
    }
    for test in 0..120 {
        let imports = if test == 0 || test == 119 {
            vec![module("helpers")]
        } else {
            Vec::new()
        };
        files.push((format!("tests/test_{test:03}.py"), says(imports, vec![])));
    }
    files.push(("tests/helpers.py".to_owned(), says(vec![], vec![])));
    files
}

/// Returns how many prefixes `link` reads, and how many questions of the
/// order it puts, on this thread.
fn read_and_asked(link: impl FnOnce()) -> (usize, usize) {
    counted::prefixes();
    counted::taken();
    link();
    (counted::prefixes(), counted::taken())
}

/// Linking in pieces reads no prefix and asks no question of the order that the lookups which read the names kept.
///
/// Scenario: codebases of 8 and 16 projects of two shapes, the first with namespace packages `a` and `a.b` in every project and each module importing the next project's, the second with a package `company` in each project's own root and in a shared one that every project lists, are linked in turn, and then in pieces on spreads 2, 4 and 8 wide that run each piece on the thread that asks; the prefixes read and the questions of the order put on this thread are counted. Every name that their files import gives a file, so that reading the names reads every prefix that an import reads.
///
/// Expected behavior:
/// - in pieces, each codebase reads as many prefixes and puts as many questions as in turn, at each width: no piece reads again what the lookups of the names kept, and they read and asked something at all, 37 prefixes or more and 16 questions or more.
#[test]
fn linking_in_pieces_reads_nothing_again_that_the_names_kept() {
    for made in [
        stacked(8),
        stacked(16),
        beside_a_shared_root(8),
        beside_a_shared_root(16),
    ] {
        let counts = over(&made, |codebase| {
            let in_turn = read_and_asked(|| drop(link(codebase)));
            let nothing = Declaring::default();
            let widths = [2, 4, 8].map(|width| {
                let spread = OnThisThread(width);
                read_and_asked(|| drop(link_spread(codebase, (&|_| false, &nothing), &spread)))
            });
            (in_turn, widths)
        });

        let (in_turn, widths) = counts;
        assert_eq!(widths, [in_turn; 3], "as many as in turn");
        assert!(in_turn.0 >= 37 && in_turn.1 >= 16, "{in_turn:?}");
    }
}

/// Pieces read nothing again that a piece of an earlier wave read.
///
/// Scenario: a codebase of 10 packages of 20 modules, each importing three others and `m1` from the next package, whose `__init__.py` imports `m1` from itself, so that each piece asks whether that file loads the module on the orders that it was kept on, is linked in turn and then in pieces on spreads 2, 4 and 8 wide that run each piece on the thread that asks. Its first module also imports `outside.thing`, which no file gives and so no reading of the names reads, and its last module, in another piece, holds the string `"outside.thing"`; two modules in pieces of two waves hold the string `"elsewhere.thing"`; and of 120 test modules in `tests`, a folder with no `__init__.py`, the first and the last, in pieces of two waves, import `helpers` beside them, through the basedir that pytest puts first for them, which no reading of the names reads through. The prefixes read on this thread are counted.
///
/// Expected behavior:
/// - in pieces, the codebase reads as many prefixes as in turn, at each width, 213 or more: each piece asks on the orders that were kept, by their numbers; the piece of imports that reads `outside.thing`, and the first test module's, which starts reading through the basedir, keep what they read, from where the piece of strings and the last test module's read it; and the later piece of strings reads `elsewhere.thing` from what the earlier one kept.
#[test]
fn pieces_read_nothing_again_that_a_piece_of_an_earlier_wave_read() {
    let files = packages();
    let found = given(&["."]);
    let written = files.iter().map(|(path, facts)| Written {
        path,
        kind: Kind::Source,
        facts,
    });
    let codebase = Codebase {
        files: written.collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };

    let (in_turn, _) = read_and_asked(|| drop(link(&codebase)));
    let nothing = Declaring::default();
    let widths = [2, 4, 8].map(|width| {
        let spread = OnThisThread(width);
        read_and_asked(|| drop(link_spread(&codebase, (&|_| false, &nothing), &spread))).0
    });

    assert_eq!(widths, [in_turn; 3], "as many as in turn");
    assert!(in_turn >= 213, "{in_turn} prefixes read");
}

/// Returns the module name of the file at `path` under its project's
/// folder, the root of every project of these codebases but the shared one.
fn module_of(path: &str) -> String {
    let name = path.trim_end_matches(".py").trim_end_matches("/__init__");
    let name = name.split_once('/').map_or(name, |(_, name)| name);
    let name = name.strip_prefix("src/").unwrap_or(name);
    name.replace('/', ".")
}

/// One answer of the lookups or of the orders, as a test compares it.
type Answer = (usize, Vec<usize>);

/// Returns what `lookups` give of `codebase`'s names, each answer in turn:
/// for each file, its name read to its prefix as one and apart, with its
/// project first and in any order, what its first part is alone in the
/// roots, the groups of the ways of each name that it imports and of each
/// name after its package, and the orders that count for it; and for each
/// group met, its members, its union with every order, the group of each
/// member alone, and each choice of the first two roots on it.
fn asked_of(lookups: &mut Lookups<'_, '_>, codebase: &Codebase<'_>) -> Vec<Answer> {
    let mut gave = Vec::new();
    let mut groups = Vec::new();
    for (file, written) in codebase.files.iter().enumerate() {
        let first = lookups.index().stands_first(file);
        let name = module_of(written.path);
        let as_one = lookups.look_up(first, NOTHING, &name);
        let apart = lookups.each_way(None, NOTHING, &name);
        let top = lookups.top(first, NOTHING);
        let head = name.split('.').next().unwrap_or_default();
        let alone = lookups.alone(top, head, head).and_then(|alone| alone.file);
        gave.push((as_one, vec![apart, alone.unwrap_or(usize::MAX)]));
        for import in &written.facts.imports {
            let (imported, after) = match &import.imported {
                facts::Imported::Module { module, .. } => (module.clone(), None),
                facts::Imported::Name {
                    origin: facts::Origin::Absolute { module },
                    name,
                    ..
                } => (module.clone(), Some(name.as_str())),
                facts::Imported::Name { .. } | facts::Imported::Star { .. } => continue,
            };
            let outcomes = lookups.imported((first, NOTHING), None, &imported, after);
            groups.extend(outcomes.ways().map(|(_, way)| way.group));
        }
        gave.push((lookups.counted(first, file, Some(&name)), Vec::new()));
    }
    groups.sort_unstable();
    groups.dedup();
    for group in groups {
        let members = lookups.orders.members(group).to_vec();
        let union = lookups.orders.union(&[group, NOTHING]);
        let alone: Vec<usize> = members
            .iter()
            .map(|member| lookups.orders.only(*member))
            .collect();
        let chosen = [0, 1].map(|root| lookups.orders.choose(None, group, root, &[0, 1]));
        let chosen = chosen.map(|chosen| chosen.unwrap_or(usize::MAX));
        gave.push((group, members));
        gave.push((union, alone));
        gave.push((group, chosen.to_vec()));
    }
    gave
}

/// Returns what `lookups` give of questions that [`asked_of`] puts none of:
/// for each group of the ways of each file's name, each choice of each root
/// among the first two, and among the first three, on it with the first
/// project first.
fn asked_anew(lookups: &mut Lookups<'_, '_>, codebase: &Codebase<'_>) -> Vec<Option<usize>> {
    let mut groups = Vec::new();
    for written in &codebase.files {
        let state = lookups.each_way(None, NOTHING, &module_of(written.path));
        groups.extend(lookups.ways(state).iter().map(|way| way.group));
    }
    groups.sort_unstable();
    groups.dedup();
    let mut chosen = Vec::new();
    for group in groups {
        for root in 0..3 {
            chosen.push(lookups.orders.choose(Some(0), group, root, &[0, 1]));
            chosen.push(lookups.orders.choose(Some(0), group, root, &[0, 1, 2]));
        }
    }
    chosen
}

/// Lookups over kept ones, asked what the kept ones were asked, give the same and learn nothing of their own; asked anew, they answer as lookups that never kept.
///
/// Scenario: codebases of 8 projects of the two shapes above, with a package `solo` that one project alone holds and whose `__init__.py` binds `__path__`, whose names are read with projects first, in any order and through namespace packages that several roots hold, so that the lookups take choices and make groups of orders. Fresh lookups are asked, as `asked_of` says, each file's name and each name that it imports, and each group that they met; they are then kept, and lookups over them are asked the same, and then, as `asked_anew` says, choices that none asked before. Other fresh lookups, never kept, are asked the same in turn.
///
/// Expected behavior:
/// - the lookups over the kept ones give each prefix, each first part alone, each way's group, each file's orders, each group's members, unions, groups of one member and choices at the numbers that the kept ones gave them;
/// - they read no prefix, and what they read and assumed beyond the kept ones is nothing;
/// - asked anew, they choose as the lookups that never kept choose;
/// - the kept ones read something, 20 prefixes or more, and the new choices choose something.
#[test]
fn lookups_over_kept_ones_asked_the_same_give_the_same_and_learn_nothing() {
    for mut made in [stacked(8), beside_a_shared_root(8)] {
        let extending = says(vec![], vec![defines("__path__", &[])]);
        made.0.push(("p000/solo/__init__.py".to_owned(), extending));
        let (kept, again, read, learnt_nothing, anew) = over(&made, |codebase| {
            let (index, orders) = Lookup::of(codebase);
            let mut lookups = Lookups::new(&index, orders);
            counted::prefixes();
            let kept = asked_of(&mut lookups, codebase);
            let read = counted::prefixes();
            lookups.keep();
            let mut over_them = lookups.over();
            let (other, orders) = Lookup::of(codebase);
            let mut never_kept = Lookups::new(&other, orders);
            let _ = asked_of(&mut never_kept, codebase);
            counted::prefixes();

            let again = asked_of(&mut over_them, codebase);
            let read_again = counted::prefixes();
            let learnt_nothing = over_them.learnt().nothing();
            let anew = (
                asked_anew(&mut over_them, codebase),
                asked_anew(&mut never_kept, codebase),
            );

            (kept, again, (read, read_again), learnt_nothing, anew)
        });

        assert_eq!(again, kept, "the same numbers");
        assert_eq!(read.1, 0, "no prefix read again");
        assert!(learnt_nothing, "nothing learnt beyond");
        assert_eq!(anew.0, anew.1, "chosen as never kept");
        assert!(read.0 >= 20, "{} prefixes read", read.0);
        assert!(anew.0.iter().any(Option::is_some), "something chosen");
    }
}
