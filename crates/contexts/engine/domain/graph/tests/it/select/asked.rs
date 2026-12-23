// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names, on the whole graph and within a universe of its files, held equal to the reference model's on drawn trees: nested folders, units, external packages of dotted names, missing names, edges of every hop word, certainty and mechanism, read at each sign, up to each point, with and without a member in hand.

use std::collections::BTreeSet;

use model::graph::{
    Certainty as Sure, Declared as Declares, External, Followed as Follows, Kind as Of,
};
use model::laws::{Hand, Mix, Random, followed, set, spelled, tree};
use ordy_graph::{
    Atoms, Binding, Builder, Certainty, Declared, Fails, FileId, Followed, Graph, Head, Kind,
    Loads, Point, Selector, Set, Signs,
};

use crate::drawn::by;

/// The folders that a selector is spelled from.
const HOMES: [&str; 3] = ["", "app", "lib"];

/// What a set holds, each by its name: whether it is a set of units, then
/// its files or its units, then its external packages; or that it names
/// none, with no member in hand.
type Named = Option<(bool, Vec<String>, Vec<String>)>;

/// Returns `graph`, a drawn tree, with what makes it one that a builder
/// freezes: where it names an external package of a dotted name, the first
/// part of that name is a package of the codebase with no file, a namespace
/// package that the external one stands under, and so no edge goes into an
/// external package of that one part; the model's refusal where it makes
/// no graph.
fn freezable(graph: model::Graph) -> Result<model::Graph, model::Malformed> {
    let dotted: BTreeSet<String> = graph
        .externals()
        .iter()
        .filter_map(|edge| edge.package.split_once('.'))
        .map(|(first, _)| first.to_owned())
        .collect();
    let kept: Vec<External> = graph
        .externals()
        .iter()
        .filter(|edge| !dotted.contains(&edge.package))
        .cloned()
        .collect();
    graph.with_externals(kept)
}

/// Returns `loads` in the engine's words.
const fn loads(loads: model::graph::Loads) -> Loads {
    match loads {
        model::graph::Loads::AtImport => Loads::AtImport,
        model::graph::Loads::Later => Loads::Later,
        model::graph::Loads::ForTypes => Loads::ForTypes,
    }
}

/// Returns `certainty` in the engine's words.
const fn certainty(certainty: Sure) -> Certainty {
    match certainty {
        Sure::Certain => Certainty::Certain,
        Sure::Possible => Certainty::Possible,
    }
}

/// Returns `point` in the engine's words.
const fn point(point: model::graph::Point) -> Point {
    match point {
        model::graph::Point::AtImport => Point::AtImport,
        model::graph::Point::Loaded => Point::Loaded,
        model::graph::Point::Mentioned => Point::Mentioned,
    }
}

/// Returns `graph` given to a builder and frozen; the freeze's refusal where
/// it makes no graph.
fn frozen(graph: &model::Graph) -> Result<ordy_graph::Snapshot, ordy_graph::BuildError> {
    let mut builder = Builder::default();
    for file in graph.files() {
        let kind = match graph.kind(file) {
            Of::Source => Kind::Source,
            Of::Test => Kind::Test,
        };
        builder.file(file, kind);
    }
    for edge in graph.edges() {
        let (sure, when) = (certainty(edge.certainty), loads(edge.loads));
        builder.edge(&edge.from, &edge.to, sure, when, &edge.mechanism, None);
    }
    for unit in graph.units() {
        let files: Vec<&str> = unit.files.iter().map(String::as_str).collect();
        builder.unit(&unit.name, &files);
    }
    let mut namespaces = BTreeSet::new();
    for edge in graph.externals() {
        if let Some((first, _)) = edge.package.split_once('.')
            && namespaces.insert(first)
        {
            builder.package(first);
        }
        let entry = (loads(edge.loads), by(edge.means));
        builder.external_by(&edge.file, &edge.package, entry, None);
    }
    for import in graph.missing() {
        if let Some((first, _)) = import.name.split_once('.')
            && !first.is_empty()
            && namespaces.insert(first)
        {
            builder.package(first);
        }
        let fails = Fails {
            caught: import.caught,
            in_a_module: import.in_a_module,
            installed: import.installed,
            declared: match import.declared {
                Declares::Nothing => Declared::Nothing,
                Declares::ExtensionModule => Declared::Stub,
            },
            certainty: match import.certainty {
                Sure::Certain => Certainty::Certain,
                Sure::Possible => Certainty::Possible,
            },
            ..Fails::default()
        };
        builder.missing(&import.file, &import.name, loads(import.loads), None, fails);
    }
    for (at, file) in graph.files().iter().enumerate() {
        if graph.named_files().contains(file) {
            builder.module(file, &format!("m{at}"));
        }
    }
    builder.freeze()
}

/// Returns `drawn` as it is but once in four, and otherwise joined to
/// missing names, all of them or those under `pkg.gone`, outside any walk:
/// by a union, an intersection, or a difference from them.
fn with_missing(random: &mut Random, drawn: model::Selector) -> model::Selector {
    if !random.one_in(4) {
        return drawn;
    }
    let names = model::Selector::missing(if random.one_in(2) {
        None
    } else {
        Some("pkg.gone")
    });
    match random.below(3) {
        0 => model::Selector::union(drawn, names),
        1 => model::Selector::intersection(names, drawn),
        _ => model::Selector::difference(names, drawn),
    }
}

/// Returns some of the files of `graph`, each once in three.
fn some(random: &mut Random, graph: &model::Graph) -> model::graph::Files {
    let files = graph.files().iter().filter(|_| random.one_in(3));
    files.cloned().collect()
}

/// Returns what the model's set holds.
fn by_the_model(named: Result<model::Set, model::Unbound>) -> Named {
    let nodes = match named.ok()? {
        model::Set::Units(units) => return Some((true, units.into_iter().collect(), Vec::new())),
        model::Set::Files(nodes) => nodes,
    };
    let mut paths = Vec::new();
    let mut packages = Vec::new();
    for node in nodes {
        match node {
            model::Node::File(path) => paths.push(path),
            model::Node::External(name) => packages.push(name),
            model::Node::Missing(name) => packages.push(format!("missing:{name}")),
        }
    }
    Some((false, paths, packages))
}

/// Returns what the engine's set holds on `graph`.
fn by_the_engine(graph: &Graph<'_, Head>, named: Result<Set<Head>, ordy_graph::Unbound>) -> Named {
    let set = named.ok()?;
    let owned = |name: Option<&str>| name.map(str::to_owned);
    if set.is_of_units() {
        let units = set
            .units(graph)
            .filter_map(|unit| owned(graph.unit_name(unit)));
        return Some((true, units.collect(), Vec::new()));
    }
    let paths = set.files(graph).filter_map(|file| owned(graph.path(file)));
    let packages = set
        .externals()
        .filter_map(|package| owned(graph.external_name(package)))
        .chain(set.missing().map(|name| format!("missing:{name}")));
    Some((false, paths.collect(), packages.collect()))
}

/// Returns the engine's ids of the files at `paths` of `graph`.
fn files(graph: &Graph<'_, Head>, paths: &model::graph::Files) -> Vec<FileId<Head>> {
    paths.iter().filter_map(|path| graph.file(path)).collect()
}

/// A drawn selector names on a drawn tree the set that the model's names, at each sign, up to each point, of each set of mechanisms, with a member in hand and without.
///
/// Scenario: over the seeds 0 to 5,999, a tree is drawn, its edges of both certainties, and frozen; a selector of it is drawn, joined to missing names once in four, with `self` and `siblings(self)` where a member is in hand, once in two, and spelled from a drawn folder; signs are drawn, each sign's graph certain or possible and what is followed drawn as the model draws it; and the files of the member and of its siblings are drawn at each sign. The engine and the model each read the text and ask it of the tree.
///
/// Expected behavior:
/// - the engine's set is the model's: of the same sort, with the same files, units and external packages; or neither names one, with no member in hand;
/// - one set in four at least holds a file, one in fifty at least an external package, one in thirty at least a missing name, and one in twenty at least is a set of units.
#[test]
fn a_drawn_selector_names_the_set_that_the_model_names() {
    let mut held = [0_usize; 4];
    for seed in 0..6000 {
        let mut random = Random::new(seed);
        let modelled = freezable(tree(&mut random, Mix::Mixed)).unwrap();
        let snapshot = frozen(&modelled).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let hand = if random.one_in(2) {
            Hand::Member
        } else {
            Hand::Nothing
        };
        let drawn = set(&mut random, &modelled, 4, hand);
        let drawn = with_missing(&mut random, drawn);
        let home = random.pick(&HOMES).copied().unwrap_or_default();
        let Some(text) = spelled(&mut random, &drawn, home) else {
            continue;
        };
        let mut sure = || {
            if random.one_in(2) {
                Sure::Certain
            } else {
                Sure::Possible
            }
        };
        let (positive, negative) = (sure(), sure());
        let follows: Follows = followed(&mut random);
        let hands = [0; 4].map(|_| some(&mut random, &modelled));
        let labels: Vec<&str> = follows
            .mechanisms
            .iter()
            .flatten()
            .map(String::as_str)
            .collect();
        let following = Followed::naming(point(follows.up_to), &labels);
        let engine_hands = hands.each_ref().map(|paths| files(&graph, paths));

        let by_model = by_the_model(model::selector::set(
            &model::selector::read(&text, home).unwrap(),
            &modelled,
            model::Reading {
                positive,
                negative,
                followed: &follows,
            },
            (hand == Hand::Member).then_some(model::Binding {
                member: &hands[0],
                siblings: &hands[1],
                member_flipped: &hands[2],
                siblings_flipped: &hands[3],
            }),
        ));
        let by_engine = by_the_engine(
            &graph,
            Selector::read(&text, home).unwrap().set(
                &graph,
                Signs {
                    positive: certainty(positive),
                    negative: certainty(negative),
                    followed: &following,
                },
                (hand == Hand::Member).then_some(Binding {
                    member: &engine_hands[0],
                    siblings: &engine_hands[1],
                    member_flipped: &engine_hands[2],
                    siblings_flipped: &engine_hands[3],
                }),
            ),
        );

        assert_eq!(by_engine, by_model, "{seed}: {text:?} from {home:?}");
        if let Some((units, paths, packages)) = by_engine {
            held[0] += usize::from(!units && !paths.is_empty());
            held[1] += usize::from(!packages.is_empty());
            held[2] += usize::from(units);
            held[3] += usize::from(packages.iter().any(|name| name.starts_with("missing:")));
        }
    }

    assert!(
        held[0] >= 1500 && held[1] >= 120 && held[2] >= 300 && held[3] >= 200,
        "{held:?}"
    );
}

/// Returns what the model's set holds on `graph`, a set of units given as
/// its files.
fn by_the_model_as_files(named: Result<model::Set, model::Unbound>, graph: &model::Graph) -> Named {
    let set = named.ok()?;
    let nodes = model::Set::Files(set.nodes(graph));
    by_the_model(Ok(nodes))
}

/// Returns what `selector` names within the files of `universe` on
/// `graph`, read at the signs of `positive` and `negative`
/// following `followed`, with the member and the siblings of `hands` in
/// hand where `hand` says: asked alone, and twice through the graph's
/// atoms, the second time with what each of its globs and kinds
/// names kept from the first.
fn asked_within(
    graph: &Graph<'_, Head>,
    selector: &Selector,
    (positive, negative, followed): (Sure, Sure, &Followed),
    (hand, hands): (Hand, &[Vec<FileId<Head>>; 4]),
    universe: &model::graph::Files,
) -> [Named; 3] {
    let signs = Signs {
        positive: certainty(positive),
        negative: certainty(negative),
        followed,
    };
    let binding = (hand == Hand::Member).then_some(Binding {
        member: &hands[0],
        siblings: &hands[1],
        member_flipped: &hands[2],
        siblings_flipped: &hands[3],
    });
    let within = Set::of_files(files(graph, universe), []);
    let atoms = Atoms::of(graph);
    let through = || by_the_engine(graph, atoms.set_within(selector, signs, binding, &within));
    let alone = by_the_engine(graph, selector.set_within(graph, signs, binding, &within));
    [alone, through(), through()]
}

/// A drawn selector names within a drawn universe the set that the model's names on the graph of the universe's files alone, a set of units given as its files.
///
/// Scenario: over the seeds 0 to 2,999, a tree is drawn and frozen; a universe is drawn, each file in it twice in three, and the model's graph of those files alone taken; a selector of that graph is drawn, joined to missing names once in four, with `self` and `siblings(self)` where a member is in hand, once in two, and spelled from a drawn folder; signs are drawn as the model draws them, and the files of the member and of its siblings drawn among the universe's. The model asks the text of the universe's graph, and the engine asks it of the whole tree within the universe: alone, and twice through the tree's atoms, the second time with what each of its globs and kinds names kept from the first.
///
/// Expected behavior:
/// - the engine's set is the model's, a set of files with the same files and external packages; or neither names one, with no member in hand; and so is the set that it names through its atoms;
/// - one set in four at least holds a file, one in fifty at least an external package, and one in forty at least a missing name.
#[test]
fn a_drawn_selector_names_within_a_universe_the_set_that_the_model_names_on_its_graph() {
    let mut held = [0_usize; 3];
    for seed in 0..3000 {
        let mut random = Random::new(seed);
        let whole = freezable(tree(&mut random, Mix::Mixed)).unwrap();
        let snapshot = frozen(&whole).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let universe: model::graph::Files = whole
            .files()
            .iter()
            .filter(|_| !random.one_in(3))
            .cloned()
            .collect();
        let modelled = whole.within(&universe);
        let hand = if random.one_in(2) {
            Hand::Member
        } else {
            Hand::Nothing
        };
        let drawn = set(&mut random, &modelled, 4, hand);
        let drawn = with_missing(&mut random, drawn);
        let home = random.pick(&HOMES).copied().unwrap_or_default();
        let Some(text) = spelled(&mut random, &drawn, home) else {
            continue;
        };
        let (positive, negative) = (sure(&mut random), sure(&mut random));
        let follows: Follows = followed(&mut random);
        let hands = [0; 4].map(|_| some(&mut random, &modelled));
        let labels: Vec<&str> = follows
            .mechanisms
            .iter()
            .flatten()
            .map(String::as_str)
            .collect();
        let following = Followed::naming(point(follows.up_to), &labels);
        let engine_hands = hands.each_ref().map(|paths| files(&graph, paths));

        let by_model = by_the_model_as_files(
            model::selector::set(
                &model::selector::read(&text, home).unwrap(),
                &modelled,
                model::Reading {
                    positive,
                    negative,
                    followed: &follows,
                },
                (hand == Hand::Member).then_some(model::Binding {
                    member: &hands[0],
                    siblings: &hands[1],
                    member_flipped: &hands[2],
                    siblings_flipped: &hands[3],
                }),
            ),
            &modelled,
        );
        let [by_engine, first, kept] = asked_within(
            &graph,
            &Selector::read(&text, home).unwrap(),
            (positive, negative, &following),
            (hand, &engine_hands),
            &universe,
        );

        assert_eq!(by_engine, by_model, "{seed}: {text:?} from {home:?}");
        assert_eq!(
            [&first, &kept],
            [&by_model; 2],
            "{seed}: {text:?} from {home:?}"
        );
        if let Some((_, paths, packages)) = by_engine {
            held[0] += usize::from(!paths.is_empty());
            held[1] += usize::from(!packages.is_empty());
            held[2] += usize::from(packages.iter().any(|name| name.starts_with("missing:")));
        }
    }

    assert!(held[0] >= 750 && held[1] >= 60 && held[2] >= 75, "{held:?}");
}

/// Returns a certainty drawn, each once in two.
fn sure(random: &mut Random) -> Sure {
    if random.one_in(2) {
        Sure::Certain
    } else {
        Sure::Possible
    }
}
