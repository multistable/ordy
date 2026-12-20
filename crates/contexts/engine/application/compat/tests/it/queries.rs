// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp 3.20's read-only queries of the module graph: its modules and what stands below each, the imports between them, what each reaches, its chains, and the imports nominated to break its cycles (section 7 of `docs/spec/compat.md`); the dependencies that layers forbid are in `queries/layers.rs`.

use std::num::NonZeroU32;

use graph::{Builder, Certainty, Kind, Loads, Point, Snapshot};
use ordy_compat::{ModuleGraph, Scope, Unqueried};

mod agreed;
mod layers;
mod table;

/// An import of a drawn module graph: the importing module, the imported
/// one, how surely, where it loads, and its line.
pub(crate) type Drawn<'a> = (&'a str, &'a str, Certainty, Loads, Option<u32>);

/// Returns the path of the module `name` among `modules`: a package's
/// `__init__.py` where a module stands below it, and its own file
/// otherwise.
fn path(name: &str, modules: &[&str]) -> String {
    let below = format!("{name}.");
    let folder = name.replace('.', "/");
    if modules.iter().any(|held| held.starts_with(&below)) {
        format!("{folder}/__init__.py")
    } else {
        format!("{folder}.py")
    }
}

/// Returns the graph whose files are `modules`, with `imports`, each into
/// a module of them or else into the external package of the imported
/// name's top, frozen.
#[expect(
    clippy::unwrap_used,
    reason = "a graph that a test draws and that does not build fails the test, as an assertion does: only the tests draw one"
)]
pub(crate) fn snapshot(modules: &[&str], imports: &[Drawn<'_>]) -> Snapshot {
    let mut builder = Builder::default();
    for name in modules {
        let at = path(name, modules);
        builder.file(&at, Kind::Source);
        builder.module(&at, name);
    }
    for (from, to, certainty, loads, line) in imports {
        let line = line.and_then(NonZeroU32::new);
        let at = path(from, modules);
        if modules.contains(to) {
            let into = path(to, modules);
            builder.edge(&at, &into, *certainty, *loads, "import statement", line);
        } else {
            let top = to.split('.').next().unwrap_or(to);
            builder.external(&at, top, *loads, line);
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the import of `to` by `from`, certain, at import, with no line.
pub(crate) const fn import<'a>(from: &'a str, to: &'a str) -> Drawn<'a> {
    (from, to, Certainty::Certain, Loads::AtImport, None)
}

/// Returns the module graph of `modules` and `imports`, every import
/// followed.
pub(crate) fn drawn(modules: &[&str], imports: &[Drawn<'_>]) -> ModuleGraph {
    ModuleGraph::read(snapshot(modules, imports), Point::Mentioned)
}

/// The modules of a shop: a package of two subpackages, each of two
/// modules, and a module beside them.
pub(crate) const SHOP: [&str; 8] = [
    "shop",
    "shop.cart",
    "shop.cart.lines",
    "shop.cart.totals",
    "shop.pay",
    "shop.pay.cards",
    "shop.pay.refunds",
    "shop.util",
];

/// The modules are those of the files and a squashed one for each external package that an import reaches; children and descendants are the modules below one, and a squashed module has none.
///
/// Scenario: the shop, `shop.cart.lines` importing the external package `attrs` by a module of it, and `shop.util`.
///
/// Expected behavior:
/// - the modules are the shop's eight and `attrs`, squashed, the others not; a name that the graph does not hold is neither;
/// - two pairs of modules are joined by an import;
/// - `shop`'s children are its three, and its descendants seven, in the order of their names;
/// - asking below `attrs` is refused as squashed, and below `shop.nothing` as absent.
#[test]
fn the_modules_are_the_files_and_the_squashed_packages_and_each_holds_what_stands_below_it() {
    let graph = drawn(
        &SHOP,
        &[
            import("shop.cart.lines", "attrs.validators"),
            import("shop.cart.lines", "shop.util"),
        ],
    );

    let mut modules = SHOP.to_vec();
    modules.insert(0, "attrs");
    assert_eq!(graph.modules(), modules);
    assert_eq!(
        (
            graph.squashed("attrs"),
            graph.squashed("shop.cart"),
            graph.squashed("x")
        ),
        (Some(true), Some(false), None)
    );
    assert_eq!(graph.count_imports(), 2);
    assert_eq!(
        graph.children("shop"),
        Ok(vec!["shop.cart", "shop.pay", "shop.util"])
    );
    assert_eq!(graph.descendants("shop").map(|below| below.len()), Ok(7));
    assert_eq!(
        graph.children("attrs"),
        Err(Unqueried::Squashed("attrs".to_owned()))
    );
    assert_eq!(
        graph.descendants("shop.nothing"),
        Err(Unqueried::Absent("shop.nothing".to_owned()))
    );
}

/// The modules that one imports directly, or that import it, leave a package's own modules out where it is taken as a package.
///
/// Scenario: `shop.cart.lines` imports `shop.cart.totals` and `shop.util`; `shop.pay.cards` imports `shop.cart`; `shop.util` imports `shop.cart.totals`.
///
/// Expected behavior:
/// - `shop.cart.lines` imports the two, and `shop.cart` as a package imports `shop.util` alone;
/// - `shop.cart` is imported by `shop.pay.cards`, and as a package by it and `shop.util`;
/// - a direct import from `shop.pay` to `shop.cart` exists as packages and not as modules;
/// - asking it of `shop` and `shop.cart` as packages is refused, the two sharing modules.
#[test]
fn a_package_s_direct_imports_leave_its_own_modules_out() {
    let graph = drawn(
        &SHOP,
        &[
            import("shop.cart.lines", "shop.cart.totals"),
            import("shop.cart.lines", "shop.util"),
            import("shop.pay.cards", "shop.cart"),
            import("shop.util", "shop.cart.totals"),
        ],
    );

    assert_eq!(
        graph.imported_by("shop.cart.lines", Scope::Module),
        Ok(vec!["shop.cart.totals", "shop.util"])
    );
    assert_eq!(
        graph.imported_by("shop.cart", Scope::Package),
        Ok(vec!["shop.util"])
    );
    assert_eq!(
        graph.importing("shop.cart", Scope::Module),
        Ok(vec!["shop.pay.cards"])
    );
    assert_eq!(
        graph.importing("shop.cart", Scope::Package),
        Ok(vec!["shop.pay.cards", "shop.util"])
    );
    let exists = |scope| graph.direct_import_exists(("shop.pay", "shop.cart"), scope);
    assert_eq!(
        (exists(Scope::Package), exists(Scope::Module)),
        (Ok(true), Ok(false))
    );
    assert_eq!(
        graph.direct_import_exists(("shop", "shop.cart"), Scope::Package),
        Err(Unqueried::Shared)
    );
}

/// What a module reaches upstream, and what reaches it downstream, is every module of a walk but those it starts from.
///
/// Scenario: `shop.pay.cards` imports `shop.cart.lines`, which imports `shop.util`; `shop.pay.refunds` imports `shop.pay.cards`.
///
/// Expected behavior:
/// - upstream of `shop.pay.cards` are the two it reaches; of `shop.pay` as a package, the same;
/// - downstream of `shop.util` are the three that reach it, and of `shop.cart` as a package, the two of `shop.pay`.
#[test]
fn upstream_and_downstream_are_what_a_walk_reaches_but_where_it_starts() {
    let graph = drawn(
        &SHOP,
        &[
            import("shop.pay.cards", "shop.cart.lines"),
            import("shop.cart.lines", "shop.util"),
            import("shop.pay.refunds", "shop.pay.cards"),
        ],
    );

    let upstream = vec!["shop.cart.lines", "shop.util"];
    assert_eq!(
        graph.upstream("shop.pay.cards", Scope::Module),
        Ok(upstream.clone())
    );
    assert_eq!(graph.upstream("shop.pay", Scope::Package), Ok(upstream));
    assert_eq!(
        graph.downstream("shop.util", Scope::Module),
        Ok(vec![
            "shop.cart.lines",
            "shop.pay.cards",
            "shop.pay.refunds"
        ])
    );
    assert_eq!(
        graph.downstream("shop.cart", Scope::Package),
        Ok(vec!["shop.pay.cards", "shop.pay.refunds"])
    );
}

/// The shortest chain is the first of the shortest routes by the paths of its modules' files, whichever was drawn first; the chains share no import; a chain exists where a route does.
///
/// Scenario: `shop.util` reaches `shop.pay.refunds` through `shop.pay.cards` and through `shop.cart.totals`, the first drawn first; and directly through `shop.cart`, a package, by a longer route.
///
/// Expected behavior:
/// - the chain goes through `shop.cart.totals`, whose path comes first;
/// - the chains are that one and then the one through `shop.pay.cards`, which shares none of its imports;
/// - a chain exists from `shop.util` to `shop.pay.refunds`, and none back;
/// - asking from `shop.util` to itself is refused, the two ends sharing it.
#[test]
fn the_shortest_chain_is_the_first_by_path_and_the_chains_share_no_import() {
    let graph = drawn(
        &SHOP,
        &[
            import("shop.util", "shop.pay.cards"),
            import("shop.pay.cards", "shop.pay.refunds"),
            import("shop.util", "shop.cart.totals"),
            import("shop.cart.totals", "shop.pay.refunds"),
            import("shop.util", "shop.cart"),
            import("shop.cart", "shop.cart.lines"),
            import("shop.cart.lines", "shop.pay.refunds"),
        ],
    );
    let ends = ("shop.util", "shop.pay.refunds");

    let through_totals = vec!["shop.util", "shop.cart.totals", "shop.pay.refunds"];
    let through_cards = vec!["shop.util", "shop.pay.cards", "shop.pay.refunds"];
    assert_eq!(
        graph.shortest_chain(ends, Scope::Module),
        Ok(Some(through_totals.clone()))
    );
    assert_eq!(
        graph
            .shortest_chains(ends, Scope::Module)
            .map(|chains| chains.get(..2).map(<[_]>::to_vec)),
        Ok(Some(vec![through_totals, through_cards]))
    );
    assert_eq!(graph.chain_exists(ends, Scope::Module), Ok(true));
    assert_eq!(
        graph.chain_exists(("shop.pay.refunds", "shop.util"), Scope::Module),
        Ok(false)
    );
    assert_eq!(
        graph.shortest_chain(("shop.util", "shop.util"), Scope::Module),
        Err(Unqueried::Shared)
    );
}

/// A possible import is followed as certain, and an import for types only is followed up to `mentioned` and not at `loaded`; each import keeps its least line.
///
/// Scenario: `shop.cart` imports `shop.util` possibly, at lines 9 and 4 by two hop words; `shop.pay` imports `shop.util` for types only.
///
/// Expected behavior:
/// - at `mentioned`, `shop.util` is imported by both, and the import from `shop.cart` is kept at line 4;
/// - at `loaded`, by `shop.cart` alone;
/// - there is no import from `shop.util` to `shop.cart`.
#[test]
fn a_possible_import_is_followed_and_one_for_types_only_up_to_its_point() {
    let modules = ["shop", "shop.cart", "shop.pay", "shop.util"];
    let imports = [
        (
            "shop.cart",
            "shop.util",
            Certainty::Possible,
            Loads::AtImport,
            Some(9),
        ),
        (
            "shop.cart",
            "shop.util",
            Certainty::Possible,
            Loads::Later,
            Some(4),
        ),
        (
            "shop.pay",
            "shop.util",
            Certainty::Certain,
            Loads::ForTypes,
            Some(2),
        ),
    ];
    let mentioned = ModuleGraph::read(snapshot(&modules, &imports), Point::Mentioned);
    let loaded = ModuleGraph::read(snapshot(&modules, &imports), Point::Loaded);

    assert_eq!(
        mentioned.importing("shop.util", Scope::Module),
        Ok(vec!["shop.cart", "shop.pay"])
    );
    assert_eq!(
        mentioned.line("shop.cart", "shop.util"),
        Some(NonZeroU32::new(4))
    );
    assert_eq!(
        loaded.importing("shop.util", Scope::Module),
        Ok(vec!["shop.cart"])
    );
    assert_eq!(mentioned.line("shop.util", "shop.cart"), None);
}

/// The imports nominated to break cycles are those against grimp's order of a package's children, or of the packages named, each with what stands below it.
///
/// Scenario: `shop.cart.lines` imports `shop.pay.cards` twice over, by two modules, and `shop.pay.refunds` imports `shop.cart.totals` once; `shop.util` imports nothing.
///
/// Expected behavior:
/// - among the children of `shop`, the one import from `shop.pay` is nominated, its importer and imported modules;
/// - among `shop.cart` and `shop.pay` named, the same;
/// - naming `shop` with `shop.cart` is refused, the one below the other; naming `shop.nothing` as absent.
#[test]
fn the_imports_nominated_are_those_against_grimp_s_order_of_the_packages() {
    let graph = drawn(
        &SHOP,
        &[
            import("shop.cart.lines", "shop.pay.cards"),
            import("shop.cart.totals", "shop.pay.cards"),
            import("shop.pay.refunds", "shop.cart.totals"),
        ],
    );
    let breaking = vec![("shop.pay.refunds".to_owned(), "shop.cart.totals".to_owned())];

    assert_eq!(graph.cycle_breakers("shop", &[]), Ok(breaking.clone()));
    assert_eq!(
        graph.cycle_breakers("shop.cart", &["shop.pay".to_owned()]),
        Ok(breaking)
    );
    assert_eq!(
        graph.cycle_breakers("shop", &["shop.cart".to_owned()]),
        Err(Unqueried::Shared)
    );
    assert_eq!(
        graph.cycle_breakers("shop.nothing", &[]),
        Err(Unqueried::Absent("shop.nothing".to_owned()))
    );
}

/// One module at both ends of a direct import is answered as modules, its import of itself among the imports, and refused as packages; the chain queries refuse it either way.
///
/// Scenario: `shop.util` imports itself and `shop.cart`; `shop.pay` imports nothing.
///
/// Expected behavior:
/// - as modules, `shop.util` imports itself directly, and `shop.pay` does not; `shop.util` is among the modules that it imports and that import it;
/// - as packages, `shop.util` with itself is refused as sharing a module;
/// - a chain from `shop.util` to itself is refused as modules too.
#[test]
fn one_module_at_both_ends_is_answered_as_modules_and_refused_as_packages() {
    let graph = drawn(
        &SHOP,
        &[
            import("shop.util", "shop.util"),
            import("shop.util", "shop.cart"),
        ],
    );
    let exists = |module, scope| graph.direct_import_exists((module, module), scope);

    assert_eq!(
        (
            exists("shop.util", Scope::Module),
            exists("shop.pay", Scope::Module)
        ),
        (Ok(true), Ok(false))
    );
    assert_eq!(
        graph.imported_by("shop.util", Scope::Module),
        Ok(vec!["shop.cart", "shop.util"])
    );
    assert_eq!(
        graph.importing("shop.util", Scope::Module),
        Ok(vec!["shop.util"])
    );
    assert_eq!(graph.count_imports(), 2);
    assert_eq!(exists("shop.util", Scope::Package), Err(Unqueried::Shared));
    assert_eq!(
        graph.chain_exists(("shop.util", "shop.util"), Scope::Module),
        Err(Unqueried::Shared)
    );
}

/// A package named for the nomination holds its own modules and not those of a package whose name its name opens, as `r.a` does `r.ab`'s.
///
/// Scenario: `r.a.one` and `r.a.three` import `r.ab.two`, which imports `r.a.one`; asked among the children of `r`, and among `r.a` with `r.ab` named.
///
/// Expected behavior:
/// - each way, the one import from `r.ab` back to `r.a` is nominated: `r.ab.two` importing `r.a.one`.
#[test]
fn a_package_named_holds_its_own_modules_and_not_those_of_a_name_that_it_opens() {
    let graph = drawn(
        &["r", "r.a", "r.a.one", "r.a.three", "r.ab", "r.ab.two"],
        &[
            import("r.a.one", "r.ab.two"),
            import("r.a.three", "r.ab.two"),
            import("r.ab.two", "r.a.one"),
        ],
    );
    let breaking = vec![("r.ab.two".to_owned(), "r.a.one".to_owned())];

    assert_eq!(graph.cycle_breakers("r", &[]), Ok(breaking.clone()));
    assert_eq!(
        graph.cycle_breakers("r.a", &["r.ab".to_owned()]),
        Ok(breaking)
    );
}

/// A module expression matches the modules whose names it matches part for part, `*` standing for one part and `**` for one or more.
///
/// Scenario: the shop, `shop.cart.lines` importing the external package `attrs`; expressions of whole names, of `*` and of `**`.
///
/// Expected behavior:
/// - a whole name matches that module, and a name that the graph does not hold none;
/// - `shop.*` matches the shop's three children, and `*.*.lines` the one module two parts below a top name;
/// - `shop.**` matches every module below the shop, and `**.cards` each module named `cards` below a top name;
/// - each in the order of their names.
#[test]
fn a_module_expression_matches_part_for_part_one_part_for_a_star_and_more_for_two() {
    let graph = drawn(&SHOP, &[import("shop.cart.lines", "attrs")]);

    let matched = |expression: &str| graph.matching(expression).unwrap();

    assert_eq!(matched("shop.util"), ["shop.util"]);
    assert_eq!(matched("shop.nothing"), Vec::<String>::new());
    assert_eq!(matched("shop.*"), ["shop.cart", "shop.pay", "shop.util"]);
    assert_eq!(matched("*.*.lines"), ["shop.cart.lines"]);
    assert_eq!(matched("shop.**"), SHOP[1..].to_vec());
    assert_eq!(matched("**.cards"), ["shop.pay.cards"]);
}

/// An expression is read as grimp 3.20 reads one: each part a name of word characters as Unicode classes them, `*` or `**`, and no `**` beside another wildcard.
///
/// Scenario: a package `pkg` whose modules are named in Devanagari, with a connector punctuation (`a‿b`), and with a letter and its combining mark (`é` written as two characters); expressions of those names, and of others that grimp does not read.
///
/// Expected behavior:
/// - each name of word characters matches its module, or none where the graph holds none, as `pkg.é` written as one character;
/// - a part holding `²`, a digit that is no decimal digit, an empty part, a wildcard inside a part, and `**` beside `*` or `**` are refused, each with the expression.
#[test]
fn an_expression_is_read_with_grimp_s_own_word_characters() {
    let decomposed = "pkg.e\u{301}";
    let graph = drawn(&["pkg", "pkg.नमस्ते", "pkg.a‿b", decomposed], &[]);

    let matched = |expression: &str| graph.matching(expression);

    assert_eq!(matched("pkg.नमस्ते"), Ok(vec!["pkg.नमस्ते".to_owned()]));
    assert_eq!(matched("pkg.a‿b"), Ok(vec!["pkg.a‿b".to_owned()]));
    assert_eq!(matched(decomposed), Ok(vec![decomposed.to_owned()]));
    assert_eq!(matched("pkg.\u{e9}"), Ok(Vec::new()));
    for refused in ["pkg.x²", "pkg..", "pkg.*a", "pkg.*.**", "pkg.**.*", "**.**"] {
        assert_eq!(
            matched(refused),
            Err(Unqueried::InvalidExpression(refused.to_owned())),
            "{refused}"
        );
    }
}
