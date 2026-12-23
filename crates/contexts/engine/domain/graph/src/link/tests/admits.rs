// SPDX-License-Identifier: MIT OR Apache-2.0
//! The test of whether an allowed order stands as a set of pairs of roots asks (2.36 of `docs/spec/graph.md`), held equal on drawn projects and pairs to a judge that tries every choice of the project that brings each root, and held by a count of its steps on projects that each state the same folders; and the holder that the project that stands first decides, held to the same judge.

use std::collections::{BTreeMap, BTreeSet};

use fastrand::Rng;

use super::super::order::{Before, Givers, NOTHING, Orders, admits, counted};
use super::super::{Codebase, LazyMode, Written, link};
use super::{defines, from, module, says, stated};
use crate::Kind;

/// Returns each project that gives the root at the place `root` among
/// `givers`, with the root's place among the roots that the project
/// gives.
fn of(givers: &Givers, root: u32) -> &[(u32, u32)] {
    let given = givers.get(usize::try_from(root).unwrap());
    given.map_or(&[], Vec::as_slice)
}

/// Returns whether some order of the projects puts the first of each pair
/// of `before` before its second: whether the pairs hold no cycle.
fn ordered(before: &BTreeSet<(u32, u32)>) -> bool {
    let mut waits: BTreeMap<u32, usize> = BTreeMap::new();
    for (earlier, later) in before {
        waits.entry(*earlier).or_default();
        *waits.entry(*later).or_default() += 1;
    }
    let free = waits.iter().filter(|(_, count)| **count == 0);
    let mut free: Vec<u32> = free.map(|(project, _)| *project).collect();
    let mut placed = 0;
    while let Some(project) = free.pop() {
        placed += 1;
        for (_, later) in before.range((project, 0)..=(project, u32::MAX)) {
            if let Some(count) = waits.get_mut(later) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    free.push(*later);
                }
            }
        }
    }
    placed == waits.len()
}

/// Returns whether an allowed order puts the first root of each pair
/// of `pairs` before its second, by trying each project that gives a
/// root that several give as the one that brings it: the judge of the
/// test that linking uses, which goes over no such choice.
fn exhaustive(givers: &Givers, first: Option<u32>, pairs: &[Before]) -> bool {
    let several = |root: &u32| of(givers, *root).len() > 1;
    let named = pairs.iter().flat_map(|(earlier, later)| [*earlier, *later]);
    let shared: BTreeSet<u32> = named.filter(several).collect();
    let shared: Vec<u32> = shared.into_iter().collect();
    let mut brought = vec![0_usize; shared.len()];
    loop {
        let brings = |(root, at): (&u32, &usize)| {
            let (project, _) = of(givers, *root).get(*at)?;
            Some((*root, *project))
        };
        let brings = shared.iter().zip(&brought).filter_map(brings).collect();
        if stands(givers, first, pairs, &brings) {
            return true;
        }
        let mut next = shared.iter().zip(brought.iter_mut());
        let turned = next.find_map(|(root, at)| {
            *at += 1;
            if *at < of(givers, *root).len() {
                return Some(());
            }
            *at = 0;
            None
        });
        if turned.is_none() {
            return false;
        }
    }
}

/// Returns whether an allowed order stands as `pairs`, each root of
/// `brings` brought by its project and every other root by the one
/// project that gives it. A project brings the roots that no earlier
/// project gives, together and in its own order: so two roots that
/// one project brings stand in that project's order, and two that
/// two projects bring stand as those projects do. The projects can
/// stand so where no cycle is asked of them: the one that brings a
/// root before each other that gives it, each pair that `pairs` ask,
/// and the project `first` before every other, which holds where no
/// pair asks a project before it.
fn stands(
    givers: &Givers,
    first: Option<u32>,
    pairs: &[Before],
    brings: &BTreeMap<u32, u32>,
) -> bool {
    let sole = |root: u32| of(givers, root).first().map(|(project, _)| *project);
    let bringer = |root: u32| brings.get(&root).copied().or_else(|| sole(root));
    let place = |root: u32, project: u32| {
        let mut givers = of(givers, root).iter();
        let given = givers.find(|(giver, _)| *giver == project);
        given.map(|(_, at)| *at)
    };
    let mut before: BTreeSet<(u32, u32)> = BTreeSet::new();
    for (root, project) in brings {
        let givers = of(givers, *root).iter();
        let others = givers.filter(|(other, _)| other != project);
        before.extend(others.map(|(other, _)| (*project, *other)));
    }
    for (earlier, later) in pairs {
        let (Some(one), Some(other)) = (bringer(*earlier), bringer(*later)) else {
            return false;
        };
        if one != other {
            before.insert((one, other));
            continue;
        }
        match (place(*earlier, one), place(*later, one)) {
            (Some(earlier), Some(later)) if earlier <= later => {}
            _ => return false,
        }
    }
    let before_the_first = |(_, later): &(u32, u32)| Some(*later) == first;
    !before.iter().any(before_the_first) && ordered(&before)
}

/// One drawn question: who gives each root, the project that stands
/// first, and the pairs asked.
struct Drawn {
    /// Who gives each root.
    givers: Givers,
    /// The project that stands first, where one does.
    first: Option<u32>,
    /// The pairs of roots, the first of each before its second.
    pairs: Vec<Before>,
}

/// Returns one question drawn from `rng`: two to five projects, each
/// giving one to four of two to six roots in an order of its own, each
/// root given by one project at least; one to five pairs of two roots;
/// and, one time in two, a project that stands first.
fn drawn(rng: &mut Rng) -> Drawn {
    let (projects, roots) = (rng.u32(2..=5), rng.u32(2..=6));
    let mut givers: Givers = vec![Vec::new(); usize::try_from(roots).unwrap()];
    for project in 0..projects {
        let mut own: Vec<u32> = (0..roots).collect();
        rng.shuffle(&mut own);
        own.truncate(rng.usize(1..=4));
        for (place, root) in own.into_iter().enumerate() {
            let place = u32::try_from(place).unwrap();
            givers[usize::try_from(root).unwrap()].push((project, place));
        }
    }
    for given in &mut givers {
        if given.is_empty() {
            given.push((rng.u32(0..projects), 9));
        }
    }
    let pair = |rng: &mut Rng| {
        let earlier = rng.u32(0..roots);
        let later = (earlier + rng.u32(1..roots)) % roots;
        (earlier, later)
    };
    let mut pairs: Vec<Before> = (0..rng.usize(1..=5)).map(|_| pair(rng)).collect();
    pairs.sort_unstable();
    pairs.dedup();
    Drawn {
        first: rng.bool().then(|| rng.u32(0..projects)),
        givers,
        pairs,
    }
}

/// On drawn projects and pairs, the test of whether an allowed order stands as the pairs ask answers as the judge that tries every choice of the project that brings each root.
///
/// Scenario: 12,000 questions are drawn from the seeds 0 to 11,999: two to five projects, each giving one to four of two to six roots in an order of its own; one to five pairs of roots, the first of each before its second; and, one time in two, a project that stands first. Each is put to the test that linking uses, which places the projects one after another and goes over no choice, and to the judge, which tries each project that gives a root as the one that brings it and looks for a ring among the projects.
///
/// Expected behavior:
/// - the two answer alike on each question;
/// - the draws hold at least 2,700 questions that an order satisfies and 6,200 that none does, 4,500 with a project first, 6,400 in which two roots or more of the pairs are each given by several projects, and 800 that an order satisfies though the judge's first choice of bringers does not.
#[test]
fn the_test_of_an_order_answers_as_the_judge_that_tries_every_choice_of_bringers() {
    let mut census = [0_usize; 5];
    for seed in 0..12_000 {
        let question = drawn(&mut Rng::with_seed(seed));
        let (givers, first, pairs) = (&question.givers, question.first, &question.pairs);

        let answer = admits(givers, first, pairs);

        let judged = exhaustive(givers, first, pairs);
        assert_eq!(
            answer, judged,
            "seed {seed}: {givers:?} {first:?} {pairs:?}"
        );
        let named: BTreeSet<u32> = pairs.iter().flat_map(|(a, b)| [*a, *b]).collect();
        let shared = named.iter().filter(|root| of(givers, **root).len() > 1);
        let at_once = stands(givers, first, pairs, &BTreeMap::new());
        let met = [
            judged,
            !judged,
            first.is_some(),
            shared.count() > 1,
            judged && !at_once,
        ];
        for (count, met) in census.iter_mut().zip(met) {
            *count += usize::from(met);
        }
    }
    let floors = [2_700, 6_200, 4_500, 6_400, 800];
    for (count, floor) in census.iter().zip(floors) {
        assert!(*count >= floor, "{census:?}");
    }
}

/// How a part that several roots hold is taken, with a project first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// By the holder that the project first decides, with the orders kept as they are, where it decides one; and else by asking the orders of each.
    TheFirst,
    /// By asking the orders of each holder.
    Asking,
}

/// Returns the ways in which the orders that have the project `first` first take the parts held by `lists`, one after the other, each part as `by` says: for each way the roots that it took, one of each list.
fn taken(givers: &Givers, first: u32, lists: &[Vec<u32>], by: By) -> Vec<Vec<u32>> {
    let mut orders = Orders::of(givers.clone());
    let mut ways = vec![(Vec::new(), NOTHING)];
    for holders in lists {
        let forced = match by {
            By::TheFirst => orders.forced(first, holders),
            By::Asking => None,
        };
        let mut next = Vec::new();
        for (roots, group) in ways {
            for root in holders {
                let chosen = match forced {
                    Some(forced) => (forced == *root).then_some(group),
                    None => orders.choose(Some(first), group, *root, holders),
                };
                if let Some(group) = chosen {
                    let mut roots: Vec<u32> = roots.clone();
                    roots.push(*root);
                    next.push((roots, group));
                }
            }
        }
        ways = next;
    }
    ways.into_iter().map(|(roots, _)| roots).collect()
}

/// Returns each way of taking one root of each of `lists` that an allowed order with the project `first` first takes, in the lists' order, by the judge: each root before the others of its list.
fn judged(givers: &Givers, first: u32, lists: &[Vec<u32>]) -> Vec<Vec<u32>> {
    let mut ways: Vec<Vec<u32>> = vec![Vec::new()];
    for holders in lists {
        let longer = |roots: &Vec<u32>| {
            let roots = roots.clone();
            let with = move |root: &u32| [roots.as_slice(), &[*root]].concat();
            holders.iter().map(with).collect::<Vec<_>>()
        };
        ways = ways.iter().flat_map(longer).collect();
    }
    let stands = |roots: &Vec<u32>| {
        let mut pairs: Vec<Before> = Vec::new();
        for (root, holders) in roots.iter().zip(lists) {
            let others = holders.iter().filter(|other| *other != root);
            pairs.extend(others.map(|other| (*root, *other)));
        }
        exhaustive(givers, Some(first), &pairs)
    };
    ways.retain(stands);
    ways
}

/// Where the project that stands first gives a holder of a part, the holder that it decides is taken with nothing asked and nothing more assumed, and no way is lost or gained, at that part or after it.
///
/// Scenario: 1,000 readings are drawn from the seeds 0 to 999: two to five projects, each giving one to four of two to six roots in an order of its own; one of them to stand first; and two or three parts, each held by two or three of the roots. The parts are taken one after the other: with the holder that the project first decides where it gives one, and the orders kept as they are, which record no pair of roots for it; with each holder of each part asked of the orders; and by the judge, which goes over every choice of one holder for each part and tries each project that gives a root as the one that brings it. The pairs that the first way does not record are those that the project first implies: it stands first, so each root that it gives stands at its own place, before every root that it does not give.
///
/// Expected behavior:
/// - the three give the same ways for each reading, each way the holders taken;
/// - the draws hold at least 950 readings in which the project first decides a part, 80 in which it decides one and leaves to the orders one that is taken after it, and 40 of these that are taken in several ways.
#[test]
fn a_holder_that_the_project_first_decides_is_taken_with_nothing_asked_and_no_way_is_lost() {
    let mut census = [0_usize; 3];
    for seed in 0..1_000 {
        let mut rng = Rng::with_seed(seed);
        let mut givers = drawn(&mut rng).givers;
        // The roots that no project drew stand last in the one that gives
        // them, at one place: each at its own here, as a project has them.
        for (root, given) in (0_u32..).zip(&mut givers) {
            let last = given.iter_mut().filter(|(_, place)| *place == 9);
            last.for_each(|(_, place)| *place += root);
        }
        let giving: BTreeSet<u32> = givers.iter().flatten().map(|given| given.0).collect();
        let first = rng.choice(giving.iter().copied()).unwrap();
        let roots = u32::try_from(givers.len()).unwrap();
        let list = |rng: &mut Rng| {
            let mut held: Vec<u32> = (0..roots).collect();
            rng.shuffle(&mut held);
            held.truncate(rng.usize(2..=3));
            held.sort_unstable();
            held
        };
        let lists: Vec<Vec<u32>> = (0..rng.usize(2..=3)).map(|_| list(&mut rng)).collect();

        let kept = taken(&givers, first, &lists, By::TheFirst);
        let asked = taken(&givers, first, &lists, By::Asking);

        let by_the_judge = judged(&givers, first, &lists);
        assert_eq!(kept, asked, "seed {seed}: {givers:?} {first} {lists:?}");
        assert_eq!(
            asked, by_the_judge,
            "seed {seed}: {givers:?} {first} {lists:?}"
        );
        let orders = Orders::of(givers);
        let decides = lists
            .iter()
            .map(|held| orders.forced(first, held).is_some());
        let decides: Vec<bool> = decides.collect();
        let then = decides.iter().skip_while(|decided| !**decided);
        let mixed = then.clone().any(|decided| !*decided);
        let met = [decides.contains(&true), mixed, mixed && kept.len() > 1];
        for (count, met) in census.iter_mut().zip(met) {
            *count += usize::from(met);
        }
    }
    for (count, floor) in census.iter().zip([950, 80, 40]) {
        assert!(*count >= floor, "{census:?}");
    }
}

/// Returns how many questions linking puts of the order, and how many steps it takes to answer them, on a codebase of `projects` projects that each state their own folder `src` and then the same `shared` folders, in one order: each shared folder holds a package `company`, the first one's `__init__.py` binding `__path__`, with a module `common` and a module of its own; and each project holds a package of its own whose files import `company`, its modules and a module that it lacks, by each form of statement, and the next project's package.
fn asked_of_shared_folders(projects: usize, shared: usize) -> (usize, usize) {
    let empty = || says(vec![], vec![]);
    let mut files: Vec<(String, facts::Facts)> = Vec::new();
    for at in 0..shared {
        let folder = format!("shared/s{at}/company");
        let binds = if at == 0 {
            vec![defines("__path__", &[])]
        } else {
            vec![]
        };
        files.push((format!("{folder}/__init__.py"), says(vec![], binds)));
        files.push((format!("{folder}/lib{at}.py"), empty()));
        files.push((format!("{folder}/common.py"), empty()));
    }
    let mut stating: Vec<(String, Vec<String>)> = Vec::new();
    for at in 0..projects {
        let package = format!("proj/p{at}/src/app{at}");
        let mut imports = vec![
            module("company"),
            from("company", "common"),
            module("company.common"),
            module(&format!("app{at}.util")),
            module(&format!("app{}", (at + 1) % projects)),
            from(".", "util"),
            module("company.nothere"),
        ];
        for own in 0..shared {
            imports.push(module(&format!("company.lib{own}")));
            imports.push(from("company", &format!("lib{own}")));
        }
        files.push((format!("{package}/__init__.py"), empty()));
        files.push((format!("{package}/main.py"), says(imports, vec![])));
        let util = says(vec![from("company.common", "val")], vec![]);
        files.push((format!("{package}/util.py"), util));
        let mut roots = vec![format!("proj/p{at}/src")];
        roots.extend((0..shared).map(|own| format!("shared/s{own}")));
        stating.push((format!("proj/p{at}"), roots));
    }
    let roots: Vec<Vec<&str>> = stating
        .iter()
        .map(|(_, roots)| roots.iter().map(String::as_str).collect())
        .collect();
    let stating: Vec<(&str, &[&str])> = stating
        .iter()
        .zip(&roots)
        .map(|((folder, _), roots)| (folder.as_str(), roots.as_slice()))
        .collect();
    let found = stated(&stating);
    let mut written = Vec::new();
    for (path, facts) in &files {
        written.push(Written {
            path,
            kind: Kind::Source,
            facts,
        });
    }
    let codebase = Codebase {
        files: written,
        found: &found,
        lazy: LazyMode::Normal,
    };
    counted::taken();
    counted::steps();
    link(&codebase).unwrap();
    (counted::taken(), counted::steps())
}

/// Linking a codebase whose projects each state the same folders asks of the order a number of questions and steps that grows as the square of the roots stated, whatever the number of folders shared.
///
/// Scenario: the members are two codebases of 50 projects that each state their own `src` and then the same 4 folders, and the same 6, in one order: 250 and 350 roots stated. Each shared folder holds a package `company` with a module `common`, and each project's files import that package and its modules by each form of statement. A test that tried each of the 50 projects as the one that brings each shared folder would try 50 to the power of 4, and of 6, choices for one question. The questions that linking puts of the order, and the steps that it takes to answer them, are counted.
///
/// Expected behavior:
/// - for each codebase, the questions and the steps together are fewer than the square of the roots stated: fewer than 62,500 for the 250, and than 122,500 for the 350.
#[test]
fn linking_projects_that_state_the_same_folders_asks_of_the_order_as_the_square_of_the_roots() {
    let (questions_of_4, steps_of_4) = asked_of_shared_folders(50, 4);
    let (questions_of_6, steps_of_6) = asked_of_shared_folders(50, 6);

    let of_4 = questions_of_4 + steps_of_4;
    let of_6 = questions_of_6 + steps_of_6;
    assert!(of_4 < 250 * 250, "{questions_of_4} {steps_of_4}");
    assert!(of_6 < 350 * 350, "{questions_of_6} {steps_of_6}");
}
