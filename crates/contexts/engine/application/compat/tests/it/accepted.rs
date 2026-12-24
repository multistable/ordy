// SPDX-License-Identifier: MIT OR Apache-2.0
//! What import-linter 2.18 accepts and 2.15 reads otherwise or not at all, read as 2.18 reads it, and what 2.18 refuses of a file that 2.15 reads, refused or not judged: an option that a contract's type does not read, a type that the reading does not read, a session's boolean, a file that holds no contract, an ignored import of two arrows, and a `forbidden` contract's pair of which one module holds the other (1.1 of `docs/spec/compat.md`).

use std::collections::BTreeMap;

use graph::{Graph, Head, InTurn};
use ordy_compat::{Given, Report, Verdict, check_modules, options};
use ports::{Tool, Value};

use super::cases::{Listed, built};

/// The modules of the shop: a web package of views and forms, a core, a
/// database, and a library that is no part of it.
const MODULES: [&str; 6] = [
    "shop",
    "shop.web",
    "shop.web.views",
    "shop.web.forms",
    "shop.db",
    "shop.core",
];

/// Its imports: the web package imports its forms, the forms the views and
/// the database, the views the core, the core the database, and the
/// database the external package `requests`.
const IMPORTS: [(&str, &str); 6] = [
    ("shop.web", "shop.web.forms"),
    ("shop.web.forms", "shop.web.views"),
    ("shop.web.forms", "shop.db"),
    ("shop.web.views", "shop.core"),
    ("shop.core", "shop.db"),
    ("shop.db", "requests"),
];

/// The session of every file of these tests, but its booleans.
const SESSION: &str = "[importlinter]\nroot_package = shop\n";

/// Returns the report of `file` on the shop.
///
/// # Errors
///
/// Why `file` is refused.
#[expect(
    clippy::unwrap_used,
    reason = "a file that holds no section of import-linter's, or a check that refuses it, fails the test, as an assertion does: only the tests write them"
)]
fn checked(file: &str) -> Result<Report, String> {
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
    let read = options(&Given::Ini(file.to_owned()))?.unwrap();
    Ok(check_modules(&graph, &read, &InTurn).unwrap())
}

/// Returns the verdict of each contract of `file` on the shop.
#[expect(
    clippy::unwrap_used,
    reason = "a file that the test writes and that is refused fails the test, as an assertion does"
)]
fn verdicts(file: &str) -> Vec<Verdict> {
    let report = checked(file).unwrap();
    report.contracts.into_iter().map(|it| it.verdict).collect()
}

/// Returns a contract of the id `id` and the type `kind`, its options the
/// lines `options`.
fn contract(id: &str, kind: &str, options: &str) -> String {
    format!("\n[importlinter:contract:{id}]\nname = {id}\ntype = {kind}\n{options}")
}

/// Returns why a contract is not judged where it gives `options`, options
/// that its type does not read, each in backticks.
fn unread(options: &str) -> Verdict {
    Verdict::NotJudged(format!(
        "it gives {options}, an option that the reading does not read"
    ))
}

/// An option that a contract's type does not read leaves the contract not judged, the option named, of each type, as 2.18 refuses the whole file for it; and one that every type reads, though the reading does not, leaves it judged.
///
/// Scenario: a contract of each of the five types that gives a misspelled option; a `forbidden` contract that gives two; one that gives `broken_contract_guidance`; and the same file with a `[DEFAULT]` key, which each section takes.
///
/// Expected behavior:
/// - each of the first five is not judged, its option named, and the sixth with both of its options named;
/// - the seventh is broken, as its pair is;
/// - with the key of `[DEFAULT]`, each contract is not judged, that key named among its own.
#[test]
fn an_option_that_its_type_does_not_read_leaves_the_contract_not_judged() {
    let contracts = [
        contract(
            "f",
            "forbidden",
            "source_modules = shop.core\nforbidden_modules = shop.db\nallowed_imports = shop.web\n",
        ),
        contract(
            "l",
            "layers",
            "layers =\n    shop.web\n    shop.db\nexhaustive_ignore = shop.core\n",
        ),
        contract(
            "i",
            "independence",
            "modules =\n    shop.web\n    shop.db\nignore_import = shop.web -> shop.db\n",
        ),
        contract(
            "p",
            "protected",
            "protected_modules = shop.db\nallowed_importer = shop.core\n",
        ),
        contract("s", "acyclic_siblings", "ancestors = shop\ndepths = 1\n"),
        contract(
            "two",
            "forbidden",
            "source_modules = shop.core\nforbidden_modules = shop.db\nas_package = False\nallowed_imports = shop.web\n",
        ),
        contract(
            "guided",
            "forbidden",
            "source_modules = shop.core\nforbidden_modules = shop.db\nbroken_contract_guidance = Ask the team.\n",
        ),
    ];
    let file = format!("{SESSION}{}", contracts.concat());
    let defaulted = format!("[DEFAULT]\nowner = web\n\n{file}");

    let read = verdicts(&file);
    let all = verdicts(&defaulted);

    let two = Verdict::NotJudged(
        "it gives `allowed_imports` and `as_package`, options that the reading does not read"
            .to_owned(),
    );
    let expected = [
        unread("`allowed_imports`"),
        unread("`exhaustive_ignore`"),
        unread("`ignore_import`"),
        unread("`allowed_importer`"),
        unread("`depths`"),
        two,
        Verdict::Broken,
    ];
    assert_eq!(read, expected);
    let owned =
        |verdict: &Verdict| matches!(verdict, Verdict::NotJudged(why) if why.contains("`owner`"));
    assert!(all.len() == 7 && all.iter().all(owned), "{all:?}");
}

/// A type that the reading does not read leaves its contract not judged, the type named, whether import-linter has such a type or not.
///
/// Scenario: a contract of the type `private_modules`, which import-linter has from 2.17 on, one of a misspelled type, and a `forbidden` contract whose pair breaks it.
///
/// Expected behavior:
/// - each of the first two is not judged, its type named as one that the reading does not read;
/// - the third is broken.
#[test]
fn a_type_that_the_reading_does_not_read_leaves_the_contract_not_judged() {
    let contracts = [
        contract(
            "p",
            "private_modules",
            "packages_with_private_modules = shop\n",
        ),
        contract("m", "forbiden", "source_modules = shop.core\n"),
        contract(
            "f",
            "forbidden",
            "source_modules = shop.core\nforbidden_modules = shop.db\n",
        ),
    ];

    let read = verdicts(&format!("{SESSION}{}", contracts.concat()));

    let unread = |kind: &str| {
        Verdict::NotJudged(format!(
            "its type `{kind}` is one that the reading does not read"
        ))
    };
    let expected = [
        unread("private_modules"),
        unread("forbiden"),
        Verdict::Broken,
    ];
    assert_eq!(read, expected);
}

/// A session's boolean is read as 2.18 reads it, `true` or `false` in any case, and what 2.18 cannot read refuses the file in its words.
///
/// Scenario: a contract that the core never reaches `requests`, which it does through the database, in a session whose `include_external_packages` is `True`, `true` and `TRUE`; then `yes` and two lines; and `exclude_type_checking_imports` as `maybe`.
///
/// Expected behavior:
/// - the first three are broken;
/// - the others are refused, each with 2.18's error.
#[test]
fn a_session_s_boolean_is_read_in_any_case_and_else_refused() {
    let never = contract(
        "never",
        "forbidden",
        "source_modules = shop.core\nforbidden_modules = requests\n",
    );
    let file = |line: &str| format!("{SESSION}{line}\n{never}");

    let read: Vec<Vec<Verdict>> = ["True", "true", "TRUE"]
        .iter()
        .map(|value| verdicts(&file(&format!("include_external_packages = {value}"))))
        .collect();
    let refused: Vec<Option<String>> = [
        "include_external_packages = yes",
        "include_external_packages =\n    True\n    False",
        "include_external_packages = True\nexclude_type_checking_imports = maybe",
    ]
    .iter()
    .map(|line| checked(&file(line)).err())
    .collect();

    assert_eq!(read, vec![vec![Verdict::Broken]; 3]);
    let invalid = |option: &str, why: &str| Some(format!("Invalid '{option}': {why}"));
    assert_eq!(
        refused,
        [
            invalid(
                "include_external_packages",
                "Could not parse a boolean from 'yes'."
            ),
            invalid(
                "include_external_packages",
                "Expected a single value, got multiple values."
            ),
            invalid(
                "exclude_type_checking_imports",
                "Could not parse a boolean from 'maybe'."
            ),
        ]
    );
}

/// Returns a TOML file's table of import-linter's options, its root
/// package the shop's, with `contracts` where it is given and the session's
/// option `include_external_packages` as `external`.
fn table(contracts: Option<Value>, external: &str) -> Given {
    let text = |text: &str| Value::Text(text.to_owned());
    let mut tool: Tool = BTreeMap::from([
        ("root_package".to_owned(), text("shop")),
        ("include_external_packages".to_owned(), text(external)),
    ]);
    if let Some(contracts) = contracts {
        tool.insert("contracts".to_owned(), contracts);
    }
    Given::Toml(Some(tool))
}

/// A file that holds no contract is refused, as 2.18 refuses it, and so is a TOML file whose `contracts` is no array of tables, before its session's options are read, as 2.18 reads it; a file with no section of import-linter's is none.
///
/// Scenario: an INI file of a session alone; TOML files with no `contracts`, an empty array, a text and an array of a text, the last two with a boolean that does not read; and an INI file of another tool's section.
///
/// Expected behavior:
/// - the first three are refused as holding no contract;
/// - the next two as holding no array of tables;
/// - the last reads as no file of contracts.
#[test]
fn a_file_that_holds_no_contract_is_refused() {
    let none = "the file holds no contract";
    let tables = "the file holds no contract: its `contracts` is no array of tables";

    let read = [
        Given::Ini(SESSION.to_owned()),
        table(None, "True"),
        table(Some(Value::List(Vec::new())), "True"),
        table(Some(Value::Text("forbidden".to_owned())), "yes"),
        table(Some(Value::List(vec![Value::Text("f".to_owned())])), "yes"),
    ]
    .iter()
    .map(|given| options(given).err())
    .collect::<Vec<_>>();
    let other = options(&Given::Ini("[tool]\nname = shop\n".to_owned()));

    let refused = |why: &str| Some(why.to_owned());
    assert_eq!(
        read,
        [
            refused(none),
            refused(none),
            refused(none),
            refused(tables),
            refused(tables)
        ]
    );
    assert_eq!(other, Ok(None));
}

/// An ignored import of two arrows leaves its contract not judged, in the words with which both versions refuse it.
///
/// Scenario: a contract that the core never reaches the database, which ignores `shop.core -> shop.db -> requests`.
///
/// Expected behavior:
/// - it is not judged, for that import, in 2.18's words.
#[test]
fn an_ignored_import_of_two_arrows_is_refused() {
    let file = format!(
        "{SESSION}{}",
        contract(
            "arrows",
            "forbidden",
            "source_modules = shop.core\nforbidden_modules = shop.db\nignore_imports = shop.core -> shop.db -> requests\n",
        )
    );

    let read = verdicts(&file);

    let form = "Must be in the form \"package.importer -> package.imported\".";
    let named =
        |verdict: &Verdict| matches!(verdict, Verdict::NotJudged(why) if why.contains(form));
    assert!(read.len() == 1 && read.iter().all(named), "{read:?}");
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

/// Returns the pairs of the `forbidden` contract from `sources` to
/// `forbidden`, with `more` options, on the shop.
#[expect(
    clippy::unwrap_used,
    reason = "a file that the test writes and that is refused fails the test, as an assertion does"
)]
fn forbidden(sources: &str, forbidden: &str, more: &str) -> Vec<(String, String, Vec<String>)> {
    let file = format!(
        "{SESSION}include_external_packages = True\n{}",
        contract(
            "it",
            "forbidden",
            &format!("source_modules =\n{sources}\nforbidden_modules =\n{forbidden}\n{more}"),
        )
    );
    pairs(&checked(&file).unwrap())
}

/// A `forbidden` contract's pair of which one module holds the other, read as packages, is judged as 2.18 judges it, less the inner module, whichever side holds the other, on reaching and on naming; the same module twice is skipped, and as modules the pair is whole, as in both versions.
///
/// Scenario: on the shop, whose web package imports its forms and its forms import its views, contracts from the web package to its views, from the forms to the web package, from the web package to itself, from the web package and the core to the views and the database, each on reaching and on naming; and from the web package to its views as modules.
///
/// Expected behavior:
/// - the web package to its views by the forms, alone, since what starts in the package's own module goes on through the forms;
/// - the forms to the web package by the views, and not by the database, which stands outside it;
/// - the web package to itself, nothing;
/// - the four together, the core and the web package to the database and the web package to its views, on naming each by its one import;
/// - as modules, the web package's own module to its views, through its forms.
#[test]
fn a_pair_of_which_one_module_holds_the_other_is_judged_less_the_inner_one() {
    let by_forms = ["shop.web.forms -> shop.web.views"];
    let holds = pair("shop.web", "shop.web.views", &by_forms);
    let within = pair("shop.web.forms", "shop.web", &by_forms);
    let both_reaching = [
        pair("shop.core", "shop.db", &["shop.core -> shop.db"]),
        pair(
            "shop.web",
            "shop.db",
            &[
                "shop.web.forms -> shop.db",
                "shop.web.views -> shop.core -> shop.db",
            ],
        ),
        holds.clone(),
    ];
    let both_naming = [
        pair("shop.core", "shop.db", &["shop.core -> shop.db"]),
        pair("shop.web", "shop.db", &["shop.web.forms -> shop.db"]),
        holds.clone(),
    ];
    let two = "    shop.web\n    shop.core";
    let to = "    shop.web.views\n    shop.db";

    for naming in ["", "allow_indirect_imports = True\n"] {
        let both = if naming.is_empty() {
            &both_reaching
        } else {
            &both_naming
        };
        assert_eq!(
            forbidden("    shop.web", "    shop.web.views", naming),
            std::slice::from_ref(&holds)
        );
        assert_eq!(
            forbidden("    shop.web.forms", "    shop.web", naming),
            std::slice::from_ref(&within)
        );
        assert_eq!(forbidden("    shop.web", "    shop.web", naming), []);
        assert_eq!(forbidden(two, to, naming), both.to_vec(), "{naming}");
    }
    assert_eq!(
        forbidden(
            "    shop.web",
            "    shop.web.views",
            "as_packages = False\n"
        ),
        [pair(
            "shop.web",
            "shop.web.views",
            &["shop.web -> shop.web.forms -> shop.web.views"]
        )]
    );
}
