// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that a contract becomes, held by what they answer: a `forbidden` contract's pairs, each what that pair alone gives (4.2 of `docs/spec/compat.md`); and the layers, or the modules of an `independence` contract, two of which stand one inside the other, refused as grimp 3.20 refuses them, and so a container that the graph does not hold (4.3 and 4.4 there).

use graph::{Graph, Head, InTurn};
use ordy_compat::{Given, Report, Verdict, check_modules, options};

use super::cases::{Listed, built};

/// The modules of the graph that each test checks its contracts on.
const MODULES: [&str; 6] = [
    "shop",
    "shop.web",
    "shop.web.views",
    "shop.web.forms",
    "shop.db",
    "shop.core",
];

/// Its imports: the views reach the store through the core, the forms
/// import it, and the store imports the external package `requests`.
const IMPORTS: [(&str, &str); 4] = [
    ("shop.web.views", "shop.core"),
    ("shop.core", "shop.db"),
    ("shop.web.forms", "shop.db"),
    ("shop.db", "requests"),
];

/// Returns the report of `contracts`, written in the INI form below a
/// session whose root package is `shop` and which reads external packages,
/// on the graph of [`MODULES`] and [`IMPORTS`].
#[expect(
    clippy::unwrap_used,
    reason = "contracts that do not read, or a check that refuses them, fail the test, as an assertion does: only the tests write them"
)]
fn checked(contracts: &str) -> Report {
    let listed = Listed {
        modules: MODULES.iter().map(|name| (*name).to_owned()).collect(),
        externals: vec!["requests".to_owned()],
        imports: IMPORTS
            .iter()
            .map(|(from, to)| ((*from).to_owned(), (*to).to_owned()))
            .collect(),
    };
    let snapshot = built(&listed);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let text = format!(
        "[importlinter]\nroot_package = shop\ninclude_external_packages = True\n{contracts}"
    );
    let read = options(&Given::Ini(text)).unwrap().unwrap();
    check_modules(&graph, &read, &InTurn).unwrap()
}

/// Returns `names` as the lines of a list in the INI form, each indented.
fn lines(names: &[&str]) -> String {
    names.iter().fold(String::new(), |mut text, name| {
        text.push_str("    ");
        text.push_str(name);
        text.push('\n');
        text
    })
}

/// Returns a `forbidden` contract of the id `id`, from `sources` to
/// `forbidden`, of direct imports alone where `direct` says so.
fn forbidden(id: &str, (sources, forbidden): (&[&str], &[&str]), direct: &str) -> String {
    format!(
        "\n[importlinter:contract:{id}]\nname = {id}\ntype = forbidden\nsource_modules =\n{}forbidden_modules =\n{}allow_indirect_imports = {direct}\n",
        lines(sources),
        lines(forbidden)
    )
}

/// Returns every pair of every contract of `report`, its importer, its
/// imported and its chains, each chain's modules joined by ` -> `, in the
/// order of the pairs.
fn pairs(report: &Report) -> Vec<(String, String, Vec<String>)> {
    let mut pairs: Vec<(String, String, Vec<String>)> = report
        .contracts
        .iter()
        .flat_map(|contract| {
            contract.pairs.iter().map(|pair| {
                (
                    pair.importer.clone(),
                    pair.imported.clone(),
                    pair.chains.iter().map(|chain| chain.join(" -> ")).collect(),
                )
            })
        })
        .collect();
    pairs.sort();
    pairs
}

/// Returns the pair from `from` to `to` with `chains`, as [`pairs`] gives
/// it.
fn pair(from: &str, to: &str, chains: &[&str]) -> (String, String, Vec<String>) {
    (
        from.to_owned(),
        to.to_owned(),
        chains.iter().map(|chain| (*chain).to_owned()).collect(),
    )
}

/// The sources and the forbidden modules of the contract that the tests
/// of a `forbidden` contract check: a source inside another, a forbidden
/// module that is also a source and inside another, and an external one.
const SIDES: (&[&str], &[&str]) = (
    &["shop.web", "shop.web.views", "shop.core"],
    &["shop.db", "shop.web.views", "requests"],
);

/// A `forbidden` contract's pairs are each what a contract of that pair alone gives, a pair of one module twice skipped, on reaching and on naming alike.
///
/// Scenario: a contract from `shop.web`, `shop.web.views` and `shop.core` to `shop.db`, `shop.web.views` and `requests`, on reaching; then on direct imports alone; and, of each, a contract of its own for each source module and forbidden module that do not overlap.
///
/// Expected behavior:
/// - on reaching, the pairs are `shop.core` to `requests` and to `shop.db`, `shop.web` to `requests` and to `shop.db`, by the forms and then by the views through the core, and `shop.web.views` to `requests` and to `shop.db`, each with the chains that 5.1 lists;
/// - no pair joins `shop.web.views` to itself, and none `shop.web` to `shop.web.views`, which it holds, since nothing else of `shop.web` reaches them;
/// - on direct imports alone, the pairs are `shop.core` to `shop.db` and `shop.web` to `shop.db`, each by its one import;
/// - each reading's pairs are those of the contracts of one pair each, all together.
#[test]
fn a_forbidden_contract_gives_each_pair_what_that_pair_alone_gives() {
    let reaching = pairs(&checked(&forbidden("whole", SIDES, "False")));
    let naming = pairs(&checked(&forbidden("whole", SIDES, "True")));
    let alone = |direct: &str| {
        let mut contracts = String::new();
        for source in SIDES.0 {
            for target in SIDES.1 {
                let apart = !(source == target
                    || source.starts_with(&format!("{target}."))
                    || target.starts_with(&format!("{source}.")));
                if apart {
                    let id = format!("{source}-{target}");
                    contracts.push_str(&forbidden(&id, (&[source], &[target]), direct));
                }
            }
        }
        pairs(&checked(&contracts))
    };

    assert_eq!(
        reaching,
        [
            pair(
                "shop.core",
                "requests",
                &["shop.core -> shop.db -> requests"]
            ),
            pair("shop.core", "shop.db", &["shop.core -> shop.db"]),
            pair(
                "shop.web",
                "requests",
                &["shop.web.forms -> shop.db -> requests"]
            ),
            pair(
                "shop.web",
                "shop.db",
                &[
                    "shop.web.forms -> shop.db",
                    "shop.web.views -> shop.core -> shop.db"
                ]
            ),
            pair(
                "shop.web.views",
                "requests",
                &["shop.web.views -> shop.core -> shop.db -> requests"]
            ),
            pair(
                "shop.web.views",
                "shop.db",
                &["shop.web.views -> shop.core -> shop.db"]
            ),
        ]
    );
    assert!(
        reaching
            .iter()
            .chain(&naming)
            .all(|(_, imported, _)| imported != "shop.web.views")
    );
    assert_eq!(
        naming,
        [
            pair("shop.core", "shop.db", &["shop.core -> shop.db"]),
            pair("shop.web", "shop.db", &["shop.web.forms -> shop.db"]),
        ]
    );
    assert_eq!((reaching, naming), (alone("False"), alone("True")));
}

/// Returns the verdict of the one contract of `contract` on the graph of
/// [`MODULES`] and [`IMPORTS`].
fn verdict(contract: &str) -> Verdict {
    let mut report = checked(contract);
    report.contracts.remove(0).verdict
}

/// A container that the graph does not hold is refused in grimp's words, whichever of its layers must be there, and after what import-linter refuses before it.
///
/// Scenario: on the graph of the shop, `layers` contracts in the container `shop.gone`, of the optional `(x)` above `(y)`; of them in `shop` and `shop.gone`; of `x`, which is not optional, above `(y)`; of `(x)` twice; and, in `shop` and `shop.gone`, of `(web)` above `(web.views)`; and one of `(x)` above `(y)` in the containers `shop.gone.*`, which name none.
///
/// Expected behavior:
/// - the first, the second and the fifth are not judged, each since the container is not there, as import-linter 2.15 and 2.18 refuse them, the fifth before its layers that stand one inside the other;
/// - the third is not judged for its missing layer, and the fourth for the layer named twice;
/// - the last is kept, since it has no container.
#[test]
fn a_container_that_the_graph_does_not_hold_is_refused_as_grimp_refuses_it() {
    let layered = |containers: &[&str], layers: &[&str]| {
        verdict(&format!(
            "\n[importlinter:contract:layered]\nname = Layered\ntype = layers\ncontainers =\n{}layers =\n{}",
            lines(containers),
            lines(layers)
        ))
    };
    let refused = |why: &str| Verdict::NotJudged(why.to_owned());
    let gone = refused("Container shop.gone does not exist.");

    assert_eq!(layered(&["shop.gone"], &["(x)", "(y)"]), gone);
    assert_eq!(layered(&["shop", "shop.gone"], &["(x)", "(y)"]), gone);
    assert_eq!(
        layered(&["shop.gone"], &["x", "(y)"]),
        refused("Missing layer in container 'shop.gone': module shop.gone.x does not exist.")
    );
    assert_eq!(
        layered(&["shop.gone"], &["(x)", "(x)"]),
        refused(
            "Modules can only belong to one layer, but the following appear in more than one: 'x'."
        )
    );
    assert_eq!(
        layered(&["shop", "shop.gone"], &["(web)", "(web.views)"]),
        gone
    );
    assert_eq!(layered(&["shop.gone.*"], &["(x)", "(y)"]), Verdict::Kept);
}

/// Grimp's words for a layer set two of whose modules stand one inside the
/// other.
const NESTED: &str = "Modules have shared descendants.";

/// The modules of an `independence` contract, or the layers of a container, two of which stand one inside the other are refused in grimp's words, whatever their imports, after a module that the graph does not hold; a layer that the graph does not hold nests nothing.
///
/// Scenario: on the graph of the shop, `independence` contracts of `shop.web`, `shop.web.views` and `shop.db`; of `shop.**`; of `shop.web.forms` beside `shop.web.views`; of `shop.web`, `shop.gone` and `shop.web.views`; and `layers` contracts in the container `shop` of `web` above `web.views`, of `web` above `db`, and of `web` above the optional `(web.gone)`.
///
/// Expected behavior:
/// - the contracts of `shop.web` beside `shop.web.views`, of `shop.**`, and of the layers `web` above `web.views` are not judged, in grimp's words;
/// - that of `shop.gone` is not judged for that module, which the graph does not hold;
/// - those of `shop.web.forms` beside `shop.web.views`, of `web` above `db`, and of `web` above `(web.gone)` are judged.
#[test]
fn modules_one_inside_the_other_are_refused_as_grimp_refuses_them() {
    let independent = |modules: &[&str]| {
        verdict(&format!(
            "\n[importlinter:contract:apart]\nname = Apart\ntype = independence\nmodules =\n{}",
            lines(modules)
        ))
    };
    let layered = |layers: &[&str]| {
        verdict(&format!(
            "\n[importlinter:contract:layered]\nname = Layered\ntype = layers\ncontainers =\n    shop\nlayers =\n{}",
            lines(layers)
        ))
    };
    let nested = Verdict::NotJudged(NESTED.to_owned());

    assert_eq!(
        independent(&["shop.web", "shop.web.views", "shop.db"]),
        nested
    );
    assert_eq!(independent(&["shop.**"]), nested);
    assert_eq!(layered(&["web", "web.views"]), nested);
    assert_eq!(
        independent(&["shop.web", "shop.gone", "shop.web.views"]),
        Verdict::NotJudged("Module 'shop.gone' does not exist.".to_owned())
    );
    assert!(!matches!(
        independent(&["shop.web.forms", "shop.web.views"]),
        Verdict::NotJudged(_)
    ));
    assert!(!matches!(layered(&["web", "db"]), Verdict::NotJudged(_)));
    assert!(!matches!(
        layered(&["web", "(web.gone)"]),
        Verdict::NotJudged(_)
    ));
}
