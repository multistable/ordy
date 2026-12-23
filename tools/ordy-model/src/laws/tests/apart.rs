// SPDX-License-Identifier: MIT OR Apache-2.0
//! The brute-force reading stands apart from the model: it is red on every fault that the model is made to carry, and its source reaches nothing that the model decides with: no path of the model but its types, read by `apart/reach.rs`, and no method of a graph but its plain accessors, in `apart/methods.rs`.

use std::collections::BTreeSet;

use crate::laws::{Case, Implementation, Model, Outcome, Random, check};
use crate::rules::fault::{Fault, carrying};

use super::brute::lists_the_breaches_that_the_pages_define;
use super::plants::listed_by_the_model_itself;

mod methods;
mod reach;

use reach::{MODEL, expand, from_the_root, reaches_into_the_model, statements};

/// A property that holds an implementation's lists to a second reading.
type Reading = fn(&dyn Implementation, &mut Random) -> Result<Case, String>;

/// The text of the brute-force reading, as the crate is built from it.
const BRUTE: &str = include_str!("brute.rs");

/// The text of the brute-force reading of the edges and the routes.
const HOPS: &str = include_str!("hops.rs");

/// The text of the brute-force reading of the sets.
const SETS: &str = include_str!("sets.rs");

/// The text of the brute-force reading of what paths stand for.
const SPELLED: &str = include_str!("brute/spelled.rs");

/// The text of the brute-force reading of two graphs compared.
const COMPARED: &str = include_str!("brute/compared.rs");

/// The five files of the brute-force reading, each with its module as a
/// path from the crate's root.
const READING: [(&str, &[&str]); 5] = [
    (BRUTE, &["laws", "tests", "brute"]),
    (HOPS, &["laws", "tests", "hops"]),
    (SETS, &["laws", "tests", "sets"]),
    (SPELLED, &["laws", "tests", "brute", "spelled"]),
    (COMPARED, &["laws", "tests", "brute", "compared"]),
];

/// The two readings that each fault's test runs: the brute-force reading,
/// then the planted reading that takes its lists from the model's own code.
const BOTH: [Reading; 2] = [
    lists_the_breaches_that_the_pages_define,
    listed_by_the_model_itself,
];

/// Returns the outcome of each of `readings` on the model over the seeds 0
/// to 999 while it carries `fault`.
fn read_under<const N: usize>(fault: Fault, readings: [Reading; N]) -> [Outcome; N] {
    readings.map(|reading| carrying(fault, || check(0..1000, |random| reading(&Model, random))))
}

/// Writes, from one list of a test's name and the fault that it carries,
/// the test of each fault, `FAULTS`, the list itself, and `named`, a match
/// on every fault, so that a fault of the model with no test here does not
/// compile.
macro_rules! a_test_for_each_fault {
    ($($(#[$doc:meta])* $name:ident => $fault:ident;)+) => {
        /// The test of each fault by its name, beside the fault that it
        /// carries, in the order of the tests.
        const FAULTS: &[(&str, Fault)] = &[$((stringify!($name), Fault::$fault)),+];

        /// Returns the name of the test that carries `fault`.
        const fn named(fault: Fault) -> &'static str {
            match fault {
                $(Fault::$fault => stringify!($name),)+
            }
        }

        $(
            $(#[$doc])*
            #[test]
            fn $name() {
                let [brute, planted] = read_under(Fault::$fault, BOTH);

                assert!(!brute.passes(), "{brute:?}");
                assert!(
                    matches!(planted, Outcome::Held { cases: 1000, .. }),
                    "{planted:?}"
                );
            }
        )+
    };
}

a_test_for_each_fault! {
    /// The brute-force reading is red where the model names an acyclic pair in the wrong order, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` that names an acyclic breach's later member first, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_names_an_acyclic_pair_in_the_wrong_order => SwapsAcyclicMembers;

    /// The brute-force reading is red where the model drops a broken rule's possible breaches, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` that lists a broken rule's certain breaches alone, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_drops_a_broken_rule_s_possible_breaches => DropsPossibleBreaches;

    /// The brute-force reading is red where the model proves a certain breach on the strict reading, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` that gives a certain breach the strict reading's proof, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_proves_a_certain_breach_on_the_strict_reading => ProvesOnTheStrictReading;

    /// The brute-force reading is red where the model owes an upper side's count that has risen, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` that owes an upper side's breach whose count has risen above the base's, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_owes_a_risen_count => OwesARisenCount;

    /// The brute-force reading is red where the model follows the edges that load later at `at-import`, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` whose routes followed up to `at-import` follow the edges that load later too, what a file names up to `at-import` left as it is, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_follows_later_loads_at_import => FollowsLaterAtImport;

    /// The brute-force reading is red where the model reads a point as a set of hop words, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` whose points each include the one hop word of their name alone, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_reads_a_point_as_a_set => PointIsASet;

    /// The brute-force reading is red where the model judges the tests of a rule that says nothing of them, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` that judges every rule on the graph of its files of both kinds, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_judges_tests_by_default => JudgesTestsByDefault;

    /// The brute-force reading is red where the model takes a parent package for a name, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` whose files name the parent packages loaded on the way, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_names_a_parent_package => NamesAParentPackage;

    /// The brute-force reading is red where what the model's files name ignores a rule's point, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` whose files name by every edge by an import statement, whatever hop word the point of a rule or of an imports includes, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_s_names_ignore_the_point => NamesIgnoreThePoint;

    /// The brute-force reading is red where the model ignores a universe that a rule names, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` that judges a rule that names its universe on the source files alone, as one that says nothing of tests, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_ignores_a_named_universe => IgnoresANamedUniverse;

    /// The brute-force reading is red where the model holds a pattern to the rule's universe, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a path or a unit matches nothing where it names no file of the rule's universe, though it names one of the graph, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_holds_a_pattern_to_the_universe => HoldsAPatternToTheUniverse;

    /// The brute-force reading is red where the model reads what matches nothing from the graph's edges, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a rule that has a subject matches nothing wherever the strict reading finds no breach of it, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_reads_what_matches_nothing_from_the_edges => MatchesNothingByItsOperators;

    /// The brute-force reading is red where the model's forbids judge no external package, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a forbid judges the files of its second set alone, never an external package that it names, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_s_forbids_judge_no_package => ForbidsNoPackage;

    /// The brute-force reading is red where the model pays a certain breach only where the head has none of its identity at all, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a certain breach of the base is paid against the head's strict reading, as a possible one is, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_pays_on_the_strict_reading => PaysOnTheStrictReading;

    /// The brute-force reading is red where the model's cause of a new breach is every hop of its proof, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which the cause of a new breach holds every hop of its proof, those that the base holds among them, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_causes_with_every_hop => CausesWithEveryHop;

    /// The brute-force reading is red where the model owes a forbid's breach though the head has a straight hop of it that the base does not hold, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a forbid's breach whose identity the base holds is owed whatever straight hops the head adds, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_owes_a_straight_hop => OwesAStraightHop;

    /// The brute-force reading is red where the model owes a forbid's breach though its rule by imports calls it new, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a forbid's breach whose identity the base holds is owed whatever the same rule, following its mechanisms but `parent package`, calls new, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_owes_an_import_route => OwesAnImportRoute;

    /// The brute-force reading is red where the model pairs external packages by the same name alone, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` by which a package of the base is paired with one of the head by the same name alone, never by a name that one graph extends, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_pairs_no_package => PairsNoPackage;

    /// The brute-force reading is red where the model's acyclic routes pass no member, and one that takes its lists from the model passes.
    ///
    /// Scenario: the model carries the fault of `crate::rules::fault` under which a route that comes to a file of a member goes on from that file alone, while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
    ///
    /// Expected behavior:
    /// - the brute-force reading does not pass: the fault is seen;
    /// - the planted reading holds on all 1000 cases, so that a reading that reaches the model is told from one that stands apart.
    the_brute_force_reading_is_red_where_the_model_s_acyclic_routes_pass_no_member => JoinsNoMember;
}

/// The nineteen pairs of a test's name and the fault that it carries,
/// written out.
const WRITTEN: [(&str, Fault); 19] = [
    (
        "the_brute_force_reading_is_red_where_the_model_names_an_acyclic_pair_in_the_wrong_order",
        Fault::SwapsAcyclicMembers,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_drops_a_broken_rule_s_possible_breaches",
        Fault::DropsPossibleBreaches,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_proves_a_certain_breach_on_the_strict_reading",
        Fault::ProvesOnTheStrictReading,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_owes_a_risen_count",
        Fault::OwesARisenCount,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_follows_later_loads_at_import",
        Fault::FollowsLaterAtImport,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_reads_a_point_as_a_set",
        Fault::PointIsASet,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_judges_tests_by_default",
        Fault::JudgesTestsByDefault,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_names_a_parent_package",
        Fault::NamesAParentPackage,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_s_names_ignore_the_point",
        Fault::NamesIgnoreThePoint,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_ignores_a_named_universe",
        Fault::IgnoresANamedUniverse,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_holds_a_pattern_to_the_universe",
        Fault::HoldsAPatternToTheUniverse,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_reads_what_matches_nothing_from_the_edges",
        Fault::MatchesNothingByItsOperators,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_s_forbids_judge_no_package",
        Fault::ForbidsNoPackage,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_pays_on_the_strict_reading",
        Fault::PaysOnTheStrictReading,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_causes_with_every_hop",
        Fault::CausesWithEveryHop,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_owes_a_straight_hop",
        Fault::OwesAStraightHop,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_owes_an_import_route",
        Fault::OwesAnImportRoute,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_pairs_no_package",
        Fault::PairsNoPackage,
    ),
    (
        "the_brute_force_reading_is_red_where_the_model_s_acyclic_routes_pass_no_member",
        Fault::JoinsNoMember,
    ),
];

/// Each test of a fault carries the fault that it names, through the helper alone: the list that the tests are written from pairs each test with its own fault, and through the helper each fault gives the brute-force reading its own outcome.
///
/// Scenario: the members are the pairs of `FAULTS`, the list that the nineteen tests above are written from, each a test's name and the fault that it carries; they are compared with the nineteen pairs of `WRITTEN`, written out, and each fault is given to `named`, the match on every fault. For each fault, on a thread of its own, since a thread carries its own fault, the first reading of `BOTH` runs through `read_under`, as the tests above run it, and the brute-force reading runs again over the seeds 0 to 999 with no helper, while `carrying` makes the model carry that fault. The planted reading does not run here: each test above holds it on its 1000 cases.
///
/// Expected behavior:
/// - the list holds exactly the nineteen pairs of `WRITTEN`, each test with the fault that its name says;
/// - the match gives each fault of the list its own test, so that no two tests carry one fault;
/// - through the helper, each fault gives the brute-force reading the outcome that it gives with no helper;
/// - the nineteen outcomes are each a broken law, and no two are equal, so that a helper that carried one fault for another is seen.
#[test]
fn each_fault_s_test_carries_the_fault_that_it_names() {
    let alone = |fault| {
        carrying(fault, || {
            check(0..1000, |random| {
                lists_the_breaches_that_the_pages_define(&Model, random)
            })
        })
    };
    let [first, _] = BOTH;
    let (outcomes, helped): (Vec<Outcome>, Vec<[Outcome; 1]>) = std::thread::scope(|scope| {
        let runs: Vec<_> = FAULTS
            .iter()
            .map(|(_, fault)| scope.spawn(move || (alone(*fault), read_under(*fault, [first]))))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).unzip()
    });

    assert_eq!(FAULTS, WRITTEN);
    assert!(FAULTS.iter().all(|(name, fault)| named(*fault) == *name));
    assert_eq!(helped.concat(), outcomes);
    let broken: BTreeSet<(u64, &str)> = outcomes
        .iter()
        .filter_map(|outcome| match outcome {
            Outcome::Broken { seed, found } => Some((*seed, found.as_str())),
            Outcome::Held { .. }
            | Outcome::Thin { .. }
            | Outcome::Miscounted { .. }
            | Outcome::Vacuous { .. }
            | Outcome::NoSeed { .. }
            | Outcome::Crashed { .. } => None,
        })
        .collect();
    assert_eq!(broken.len(), 19, "{outcomes:?}");
}

/// The brute-force reading's source reaches nothing of the model but types: every `use` into `rules`, `selector` or `graph`, in any spelling, takes one type by its name, and no other path into them stands in any of its five files.
///
/// Scenario: the texts of `brute.rs`, `hops.rs`, `sets.rs`, `brute/spelled.rs` and `brute/compared.rs`, as the crate is built from them, are read: each `use` is written out into its paths, its groups expanded, its aliases kept, and `crate`, `super` and `self` resolved from each file's own module; then the reading of `brute.rs` is given four lines planted one at a time: the module `rules` taken under another name, a function of it taken inside a group at the crate's root, one taken by a path through `super`, and one called by its whole path.
///
/// Expected behavior:
/// - the five files take types from each of the three modules, and none has a fault: no alias of a module, no function and no path into them outside a `use`;
/// - each of the four planted lines is a fault.
#[test]
fn the_brute_force_reading_reaches_nothing_of_the_model_but_types() {
    let taken: Vec<String> = READING
        .iter()
        .flat_map(|(text, here)| {
            statements(text)
                .0
                .into_iter()
                .map(move |statement| (statement, *here))
        })
        .flat_map(|(statement, here)| {
            let mut paths = Vec::new();
            expand(&statement, &[], &mut paths);
            paths
                .into_iter()
                .map(move |(path, _)| from_the_root(&path, here))
                .filter_map(|path| {
                    MODEL
                        .contains(&path.first()?.as_str())
                        .then(|| path.join("::"))
                })
        })
        .collect();
    let planted = [
        "use crate::rules as model;\n",
        "use crate::{laws::Case, rules::judge};\n",
        "use super::super::super::rules::judge;\n",
        "fn read() { let _ = crate::rules::judge; }\n",
    ];

    let faults: Vec<String> = READING
        .iter()
        .flat_map(|(text, here)| reaches_into_the_model(text, here))
        .collect();
    let planted_faults = planted.map(|line| {
        reaches_into_the_model(&format!("{line}{BRUTE}"), &["laws", "tests", "brute"]).len()
    });

    assert!(
        MODEL.iter().all(|module| taken
            .iter()
            .any(|path| path.starts_with(&format!("{module}::")))),
        "{taken:?}"
    );
    assert_eq!(faults, Vec::<String>::new());
    assert_eq!(planted_faults, [1, 1, 1, 1]);
}
