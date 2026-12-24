// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a migration declares a forbid that names an external package, which lies in no unit: a rule of a local file speaks only of pairs with an end in its unit (15.5 of `docs/spec/rules.md`), so one with no such end is found `outside`, judged on no graph, and refuses the check. And where it declares none, since a basedir gives the package's name (2.79 of `docs/spec/graph.md`).

use graph::{Builder, Certainty, Graph, Kind, Loads, Snapshot};
use ordy_compat::{Cause, State};

use super::{File, Import, differing, judged, tree, written};

/// Returns a tree of two root packages, `app` and `tests`, where `app.client` imports the external package `fastapi`, `tests.web` imports `httpx`, and no other module imports anything.
fn two_roots() -> Snapshot {
    let files: [File; 8] = [
        ("app/__init__.py", Some("app")),
        ("app/client.py", Some("app.client")),
        ("app/store.py", Some("app.store")),
        ("app/web.py", Some("app.web")),
        ("app/a/__init__.py", Some("app.a")),
        ("app/a/b.py", Some("app.a.b")),
        ("tests/__init__.py", Some("tests")),
        ("tests/web.py", Some("tests.web")),
    ];
    let imports: [Import; 2] = [
        ("app/client.py", "fastapi", Loads::AtImport),
        ("tests/web.py", "httpx", Loads::AtImport),
    ];
    tree(&files, &imports)
}

/// Returns the contract file whose one contract is of the type `kind`, each of `keys` a list of modules.
fn file(kind: &str, keys: &[(&str, &[&str])]) -> String {
    let mut text = format!(
        "[importlinter]\nroot_packages =\n    app\n    tests\ninclude_external_packages = True\n\n[importlinter:contract:library]\nname = Library\ntype = {kind}\n"
    );
    for (key, modules) in keys {
        text.push_str(key);
        text.push_str(" =\n");
        for module in *modules {
            text.push_str("    ");
            text.push_str(module);
            text.push('\n');
        }
    }
    text
}

/// Returns the contract file that forbids `forbidden` to `sources`.
fn forbids(sources: &[&str], forbidden: &[&str]) -> String {
    let keys = [
        ("source_modules", sources),
        ("forbidden_modules", forbidden),
    ];
    file("forbidden", &keys)
}

/// Returns each choice of one or more of `modules`.
fn choices<'m>(modules: &[&'m str]) -> Vec<Vec<&'m str>> {
    let mut chosen: Vec<Vec<&str>> = vec![Vec::new()];
    for module in modules {
        let with: Vec<Vec<&str>> = chosen
            .iter()
            .map(|held| held.iter().copied().chain([*module]).collect())
            .collect();
        chosen.extend(with);
    }
    chosen.retain(|held| !held.is_empty());
    chosen
}

/// A forbid whose sources stand in two root packages is declared at the top where it forbids an external package too, and in the local file of the folder that holds its second set where it forbids that folder's modules alone.
///
/// Scenario: `app.web` and `tests.web` are forbidden three sets in turn: `fastapi` and `app.store`; `app.store` alone; and `fastapi` alone.
///
/// Expected behavior:
/// - each contract is kept, as compat keeps it;
/// - the first and the third are declared in `ordy.toml`, the second in `app/ordy.toml`, each as one rule.
#[test]
fn a_forbid_of_an_external_package_from_two_roots_is_declared_at_the_top() {
    let snapshot = two_roots();
    let members: [(&[&str], &str); 3] = [
        (&["fastapi", "app.store"], "ordy.toml"),
        (&["app.store"], "app/ordy.toml"),
        (&["fastapi"], "ordy.toml"),
    ];

    for (forbidden, at) in members {
        let given = forbids(&["app.web", "tests.web"], forbidden);

        let (compat, native, migration) = judged(&snapshot, &["."], &given);

        assert_eq!(compat, [Some(false)], "{forbidden:?}");
        assert_eq!(native, compat, "{forbidden:?}");
        let rules: Vec<usize> = migration
            .contracts
            .iter()
            .map(|contract| contract.rules.len())
            .collect();
        assert_eq!(rules, [1], "{forbidden:?}");
        assert!(written(&migration, at).contains("forbid"), "{forbidden:?}");
    }
}

/// An external package that only a type-checking import names is one of the session's modules where it follows such imports, and none of them where it leaves them out, in a migration as in a check.
///
/// Scenario: `app.client` imports `fastapi` under `if TYPE_CHECKING:` alone, and `httpx` when it is called; a contract keeps `app.client` independent of `fastapi`, and then one of `httpx`; each is judged and migrated with the type-checking imports followed, and then left out.
///
/// Expected behavior:
/// - followed, both contracts are broken, and each is migrated to one rule that is broken too;
/// - left out, the first is not judged and has no rule, and the second is as it was;
/// - a graph whose files are grimp's modules already is answered and migrated alike.
#[test]
fn an_external_package_that_only_a_type_checking_import_names_is_held_where_it_is_followed() {
    let files: [File; 3] = [
        ("app/__init__.py", Some("app")),
        ("app/client.py", Some("app.client")),
        ("tests/__init__.py", Some("tests")),
    ];
    let imports: [Import; 2] = [
        ("app/client.py", "fastapi", Loads::ForTypes),
        ("app/client.py", "httpx", Loads::Later),
    ];
    let snapshot = tree(&files, &imports);
    let included = "include_external_packages = True\n";
    let excluded = format!("{included}exclude_type_checking_imports = True\n");
    let mut answers = Vec::new();

    for session in [included, excluded.as_str()] {
        for package in ["fastapi", "httpx"] {
            let modules: &[&str] = &["app.client", package];
            let given = file("independence", &[("modules", modules)]).replace(included, session);
            let (compat, native, migration) = judged(&snapshot, &["."], &given);
            let rules: usize = migration.contracts.iter().map(|it| it.rules.len()).sum();
            let (apart, _) = differing(&Graph::of(&snapshot), &given, package);
            assert!(apart.is_empty(), "{apart:?}");
            answers.push((compat, native, rules));
        }
    }

    let broken = (vec![Some(true)], vec![Some(true)], 1);
    let unjudged = (vec![None], vec![None], 0);
    assert_eq!(answers, [broken.clone(), broken.clone(), unjudged, broken]);
}

/// A forbid keeps its verdict wherever its ends stand, so that no rule that a migration writes is declared where it has no end.
///
/// Scenario: each choice of one source or more of `app.web`, `app.a.b` and `tests.web`, forbidden each choice of one or more of the external `fastapi`, `app.store`, `app.client` and `tests`; `app.client` alone imports `fastapi`, and none of them another that is forbidden.
///
/// Expected behavior:
/// - each of the 105 contracts keeps its verdict once migrated, a rule found outside its unit being folded as a breach, that of `tests.web` to `tests` among them, which import-linter 2.18 judges less `tests.web`.
#[test]
fn a_forbid_keeps_its_verdict_wherever_its_ends_stand() {
    let snapshot = two_roots();
    let mut differing = Vec::new();
    let mut held = 0;
    for sources in choices(&["app.web", "app.a.b", "tests.web"]) {
        for forbidden in choices(&["fastapi", "app.store", "app.client", "tests"]) {
            let (compat, native, _) = judged(&snapshot, &["."], &forbids(&sources, &forbidden));
            held += 1;
            if native != compat {
                differing.push(format!(
                    "{sources:?} to {forbidden:?}: {compat:?}, {native:?}"
                ));
            }
        }
    }

    assert_eq!((differing, held), (Vec::<String>::new(), 105));
}

/// A protected contract keeps its verdict wherever its modules stand: it becomes a forbid for each of them, or one forbid for them all where the allowed importers cover each, from every other file of both root packages.
///
/// Scenario: each choice of one or more of the external `fastapi`, `app.store` and `tests.web` protected; `app.client` or `app.web` allowed to import them, alone and beside the protected modules, each read as itself and not as a package, which an allowed external package cannot be; `app.client` alone imports `fastapi`, and no module another that is protected.
///
/// Expected behavior:
/// - each of the 28 contracts keeps its verdict once migrated, a rule found outside its unit being folded as a breach;
/// - those that protect `fastapi` and do not allow `app.client` are broken, and no other is.
#[test]
fn a_protected_contract_keeps_its_verdict_wherever_its_modules_stand() {
    let snapshot = two_roots();
    let mut differing = Vec::new();
    let mut held = 0;
    for protected in choices(&["fastapi", "app.store", "tests.web"]) {
        for (importer, beside) in [
            ("app.client", false),
            ("app.client", true),
            ("app.web", false),
            ("app.web", true),
        ] {
            let covering = protected.iter().copied().filter(|_| beside);
            let allowed: Vec<&str> = covering.chain([importer]).collect();
            let keys = [
                ("protected_modules", &protected[..]),
                ("allowed_importers", &allowed[..]),
            ];
            let given = file("protected", &keys) + "as_packages = False\n";
            let (compat, native, _) = judged(&snapshot, &["."], &given);
            let breaks = protected.contains(&"fastapi") && importer == "app.web";
            held += 1;
            if native != compat || compat != [Some(breaks)] {
                differing.push(format!(
                    "{protected:?} to {allowed:?}: {compat:?}, {native:?}"
                ));
            }
        }
    }

    assert_eq!((differing, held), (Vec::<String>::new(), 28));
}

/// Returns whether `name` is a module of the codebase, and no external package of [`two_roots`].
fn codebase(name: &str) -> bool {
    !["fastapi", "httpx"].contains(&name)
}

/// Returns each order of `modules`.
fn orders<'m>(modules: &[&'m str]) -> Vec<Vec<&'m str>> {
    let Some((first, rest)) = modules.split_first() else {
        return vec![Vec::new()];
    };
    orders(rest)
        .into_iter()
        .flat_map(|order| {
            (0..=order.len()).map(move |at| {
                let mut with = order.clone();
                with.insert(at, *first);
                with
            })
        })
        .collect()
}

/// An `independence` contract keeps its verdict wherever its modules stand, an external package among them, and leaves none of them out.
///
/// Scenario: each choice of one or more of the external `fastapi` and `httpx`, which `tests.web` imports, `app.a`, `app.client` and `tests.web`, and the pattern `*`, independent of each other; `app.client` imports `fastapi` and `tests.web` imports `httpx`.
///
/// Expected behavior:
/// - each of the 32 contracts that holds a module of the codebase and another beside it keeps its verdict once migrated, a rule found outside its unit being folded as a breach; each other is kept and makes no rule, so it is not migrated;
/// - those that hold a module and the package that it imports are broken, as the pattern is, and no other is;
/// - no module is listed as one that names nothing.
#[test]
fn an_independence_contract_keeps_its_verdict_wherever_its_modules_stand() {
    let snapshot = two_roots();
    let mut differing = Vec::new();
    let mut chosen = choices(&["fastapi", "httpx", "app.a", "app.client", "tests.web"]);
    chosen.push(vec!["*"]);
    for modules in &chosen {
        let (compat, native, migration) = judged(
            &snapshot,
            &["."],
            &file("independence", &[("modules", modules)]),
        );
        let both = |one: &str, other: &str| modules.contains(&one) && modules.contains(&other);
        let breaks =
            both("app.client", "fastapi") || both("tests.web", "httpx") || modules == &["*"];
        let lost = migration
            .left
            .iter()
            .any(|left| left.cause == Cause::MatchesNoModule);
        let pattern = modules == &["*"];
        let ruled = pattern || (modules.len() > 1 && modules.iter().any(|name| codebase(name)));
        if compat != [Some(breaks)] || native != [ruled.then_some(breaks)] || lost {
            differing.push(format!("{modules:?}: {compat:?}, {native:?}, {lost}"));
        }
    }

    assert_eq!((differing, chosen.len()), (Vec::<String>::new(), 32));
}

/// A `layers` contract with no container keeps its verdict wherever its layers stand, an external package among them.
///
/// Scenario: each order of each choice of one or more of the external `fastapi` and `httpx`, `app.client` and `tests.web`, each a layer of its own, and the same with each external package optional; `app.client` imports `fastapi` and `tests.web` imports `httpx`.
///
/// Expected behavior:
/// - each of the 128 contracts that holds a module of the codebase below another layer keeps its verdict once migrated, a rule found outside its unit being folded as a breach; each other is kept and makes no rule, so it is not migrated;
/// - those that hold a package above the module that imports it are broken, and no other is.
#[test]
fn a_layers_contract_keeps_its_verdict_wherever_its_layers_stand() {
    let snapshot = two_roots();
    let mut differing = Vec::new();
    let mut held = 0;
    let stacks = choices(&["fastapi", "httpx", "app.client", "tests.web"]);
    for stack in stacks.iter().flat_map(|choice| orders(choice)) {
        for optional in [false, true] {
            let layers: Vec<String> = stack
                .iter()
                .map(|layer| match *layer {
                    "fastapi" | "httpx" if optional => format!("({layer})"),
                    layer => layer.to_owned(),
                })
                .collect();
            let layers: Vec<&str> = layers.iter().map(String::as_str).collect();
            let (compat, native, _) =
                judged(&snapshot, &["."], &file("layers", &[("layers", &layers)]));
            let at = |name: &str| stack.iter().position(|layer| *layer == name);
            let above = |one: &str, other: &str| {
                at(one)
                    .zip(at(other))
                    .is_some_and(|(one, other)| one < other)
            };
            let breaks = above("fastapi", "app.client") || above("httpx", "tests.web");
            held += 1;
            let ruled = stack.iter().skip(1).any(|name| codebase(name));
            if compat != [Some(breaks)] || native != [ruled.then_some(breaks)] {
                differing.push(format!("{layers:?}: {compat:?}, {native:?}"));
            }
        }
    }

    assert_eq!((differing, held), (Vec::<String>::new(), 128));
}

/// A pattern that names external packages among the codebase's modules keeps its contract's verdict, and an ignored import of one is set aside.
///
/// Scenario: `*`, forbidden to `app.client`, and again with `app.client -> *` ignored; `*` protected, with `app.client` alone allowed, and again with `tests.web` beside it; and `app.client` forbidden to `*`. `app.client` imports `fastapi` and `tests.web` imports `httpx`.
///
/// Expected behavior:
/// - each contract keeps its verdict once migrated, a rule found outside its unit being folded as a breach;
/// - the first and the third are broken, and no other is.
#[test]
fn a_pattern_that_names_external_packages_keeps_its_contract_s_verdict() {
    let snapshot = two_roots();
    let all: &[&str] = &["*"];
    let ignored = format!(
        "{}ignore_imports =\n    app.client -> *\n",
        forbids(&["app.client"], all)
    );
    let protected = |allowed: &[&str]| {
        let keys = [("protected_modules", all), ("allowed_importers", allowed)];
        file("protected", &keys)
    };
    let contracts = [
        (forbids(&["app.client"], all), true),
        (ignored, false),
        (protected(&["app.client"]), true),
        (protected(&["app.client", "tests.web"]), false),
        (forbids(all, &["app.client"]), false),
    ];

    for (given, breaks) in contracts {
        let (compat, native, _) = judged(&snapshot, &["."], &given);

        assert_eq!(
            (compat, native),
            (vec![Some(breaks)], vec![Some(breaks)]),
            "{given}"
        );
    }
}

/// Returns a tree whose root package `app.alpha` imports `beta`, which loads so and which a basedir gives as the package `app/beta`, and the external package `fastapi`.
#[expect(
    clippy::unwrap_used,
    reason = "a tree that a test draws and that does not build fails the test, as an assertion does"
)]
fn below_a_conftest(loads: Loads) -> Snapshot {
    let mut builder = Builder::default();
    builder.package("app");
    for (path, module) in [
        ("app/conftest.py", "app.conftest"),
        ("app/alpha/__init__.py", "app.alpha"),
        ("app/alpha/a.py", "app.alpha.a"),
        ("app/alpha/b.py", "app.alpha.b"),
        ("app/beta/__init__.py", "app.beta"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, module);
    }
    let (from, to) = ("app/alpha/a.py", "app/beta/__init__.py");
    let line = std::num::NonZeroU32::new(3);
    builder.edge(from, to, Certainty::Certain, loads, "basedir", line);
    builder.external("app/alpha/b.py", "fastapi", Loads::AtImport, None);
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// A contract that forbids a package which a statement names through a basedir is not migrated, and its why names the statement: a rule would see an import of the package's file, and be kept where the contract is broken.
///
/// Scenario: `app.alpha.a` imports `beta`, which the folder `app` gives, and `app.alpha.b` the external package `fastapi`; each of six contracts is judged and migrated alone, `app.alpha` forbidden `beta`, `fastapi`, and both, `beta` a layer above `app.alpha`, the two independent, and `beta` protected from all but `app.alpha.b`; then the first again where that import is for type checking and the session leaves such imports out.
///
/// Expected behavior:
/// - each of the six is broken;
/// - the five that name `beta` are not migrated and nothing is written, each with the import's file and line, the package and its file in its why, and listed as left;
/// - the one that names `fastapi` alone is migrated to a rule that is broken too;
/// - the last is kept, and migrated.
#[test]
fn a_contract_on_a_package_that_a_basedir_gives_is_not_migrated() {
    let file = |body: &str| {
        format!(
            "[importlinter]\nroot_package = app.alpha\ninclude_external_packages = True\n\n[importlinter:contract:one]\nname = One\n{body}"
        )
    };
    let forbids = |to: &str| {
        file(&format!(
            "type = forbidden\nsource_modules = app.alpha\nforbidden_modules =\n{to}"
        ))
    };
    let layers = file("type = layers\nlayers =\n    beta\n    app.alpha\n");
    let independence = file("type = independence\nmodules =\n    app.alpha\n    beta\n");
    let protected =
        file("type = protected\nprotected_modules = beta\nallowed_importers = app.alpha.b\n");
    let snapshot = below_a_conftest(Loads::AtImport);

    for given in [
        forbids("    beta\n"),
        forbids("    fastapi\n    beta\n"),
        layers,
        independence,
        protected,
    ] {
        let (compat, native, migration) = judged(&snapshot, &["."], &given);

        assert_eq!((compat, native), (vec![Some(true)], vec![None]), "{given}");
        assert!(migration.files.is_empty(), "{given}");
        let causes: Vec<Cause> = migration.left.iter().map(|left| left.cause).collect();
        assert_eq!(causes, [Cause::NotMigrated], "{given}");
        let states = migration.contracts.iter().map(|contract| &contract.state);
        let why = "No rule says it: `app/alpha/a.py:3` imports `beta` through a folder that pytest puts on Python's path, and a rule sees an import of `app/beta/__init__.py` there.";
        assert!(
            states.eq([&State::NotMigrated(why.to_owned())]),
            "{:?}",
            migration.contracts
        );
    }
    let (compat, native, _) = judged(&snapshot, &["."], &forbids("    fastapi\n"));
    assert_eq!((compat, native), (vec![Some(true)], vec![Some(true)]));
    let typed = forbids("    beta\n").replace(
        "include_external_packages = True\n",
        "include_external_packages = True\nexclude_type_checking_imports = True\n",
    );
    let (compat, native, _) = judged(&below_a_conftest(Loads::ForTypes), &["."], &typed);
    assert_eq!((compat, native), (vec![Some(false)], vec![Some(false)]));
}

/// The tree of a root package that imports `fastapi`, and of a folder `app`, a basedir, that holds another package of its name.
///
/// `app.alpha.a` imports `beta.part`, which loads at `loads`: a module of
/// `app/beta`, which import-linter reads as the root package `beta`. It
/// imports `httpx` too.
#[expect(
    clippy::unwrap_used,
    reason = "a tree that a test writes and that does not freeze fails the test, as an assertion does"
)]
fn beside_a_root_package(loads: Loads) -> Snapshot {
    let mut builder = Builder::default();
    builder.package("app");
    for (path, module) in [
        ("app/conftest.py", "app.conftest"),
        ("app/alpha/__init__.py", "app.alpha"),
        ("app/alpha/a.py", "app.alpha.a"),
        ("app/beta/__init__.py", "app.beta"),
        ("app/beta/part.py", "app.beta.part"),
        ("beta/__init__.py", "beta"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, module);
    }
    let from = "app/alpha/a.py";
    for to in ["app/beta/__init__.py", "app/beta/part.py"] {
        builder.edge(from, to, Certainty::Certain, loads, "basedir", None);
    }
    builder.external("beta/__init__.py", "fastapi", Loads::AtImport, None);
    builder.external(from, "httpx", Loads::AtImport, None);
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// A contract that forbids a module, or what it reaches, is not migrated where a statement names that module through a basedir, since the rule would find no route that opens with that import.
///
/// Scenario: `app.alpha` imports the root package `beta`, as import-linter reads it, by a name that a basedir gives, and `beta` imports `fastapi`; `app.alpha` is forbidden `beta`, `fastapi`, and `httpx`, which it imports itself; then `fastapi` again where the import of `beta` is for type checking and the session leaves such imports out.
///
/// Expected behavior:
/// - the first three are broken, the second through `beta`;
/// - the first two are not migrated;
/// - the third is migrated to a rule that is broken too;
/// - the last is kept, and migrated to a rule that is kept.
#[test]
fn a_contract_on_a_module_that_a_basedir_names_or_on_what_it_reaches_is_not_migrated() {
    let answer = |loads: Loads, option: &str, forbidden: &str| {
        let given = format!(
            "[importlinter]\nroot_packages =\n    app.alpha\n    beta\ninclude_external_packages = True\n{option}\n[importlinter:contract:one]\nname = One\ntype = forbidden\nsource_modules = app.alpha\nforbidden_modules = {forbidden}\n"
        );
        let (compat, native, _) = judged(&beside_a_root_package(loads), &["."], &given);
        (compat, native)
    };

    let named = answer(Loads::AtImport, "", "beta");
    let reached = answer(Loads::AtImport, "", "fastapi");
    let beside = answer(Loads::AtImport, "", "httpx");
    let typed = "exclude_type_checking_imports = True\n";
    let left_out = answer(Loads::ForTypes, typed, "fastapi");

    assert_eq!(named, (vec![Some(true)], vec![None]));
    assert_eq!(reached, (vec![Some(true)], vec![None]));
    assert_eq!(beside, (vec![Some(true)], vec![Some(true)]));
    assert_eq!(left_out, (vec![Some(false)], vec![Some(false)]));
}
