// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `check` returns in the compatible reading, as a reader sees it: the counts of each verdict, `why` only where a contract is not judged, the children that an exhaustive contract leaves undeclared, import-linter's exit, and every result valid against its committed schema.

use serde_json::{Value, json};

use crate::{COMPATIBLE_SCHEMA, Compatible, Cycle, Judged, Judgment, Pair, Revision, Unseen};

/// Returns whether `value` meets the committed schema of the result.
fn valid(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(COMPATIBLE_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns a contract `id` of the type `kind`, with the verdict `verdict` and nothing else.
fn judged(id: &str, kind: &str, verdict: Judgment) -> Judged {
    Judged {
        id: id.to_owned(),
        name: format!("The {id} contract"),
        kind: kind.to_owned(),
        verdict,
        pairs: Vec::new(),
        cycles: Vec::new(),
        undeclared: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    }
}

/// Returns the result of a check of `.importlinter` that judged `judged`, with `twice` given twice.
fn checked(judged: Vec<Judged>, twice: &[&str]) -> Compatible {
    Compatible {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        file: ".importlinter".to_owned(),
        files: 12,
        dependencies: 30,
        judged,
        twice: twice.iter().map(|id| (*id).to_owned()).collect(),
        unseen: Unseen::default(),
    }
}

/// A result counts each verdict, carries `why` only for a contract that is not judged, and meets its schema.
///
/// Scenario: a result of three contracts: `layers` kept, having left out one import; `forbidden` broken by one pair with one chain of three modules; and a custom one not judged; then one of an `acyclic_siblings` contract broken by a nominated import between two children and an exhaustive `layers` contract broken by two children that no layer declares.
///
/// Expected behavior:
/// - the first counts one kept, one broken and one not judged, under `kept`, `broken` and `not_judged`;
/// - only the contract not judged carries `why`, and the broken one carries its pair and its chain;
/// - each contract of the first carries `undeclared`, empty;
/// - the second's first contract carries its package, its two children and its one import, and its second its two undeclared children in order;
/// - each meets the committed schema.
#[test]
fn a_result_counts_each_verdict_and_says_why_only_where_a_contract_is_not_judged() {
    let mut kept = judged("layers", "layers", Judgment::Kept);
    kept.ignored = 1;
    let mut broken = judged("forbidden", "forbidden", Judgment::Broken);
    broken.pairs.push(Pair {
        importer: "shop.web".to_owned(),
        imported: "shop.db".to_owned(),
        chains: vec![vec![
            "shop.web".to_owned(),
            "shop.core".to_owned(),
            "shop.db".to_owned(),
        ]],
    });
    let custom = Judgment::NotJudged("its type is no type of import-linter's own".to_owned());
    let three = checked(
        vec![kept, broken, judged("mine", "shop.Custom", custom)],
        &[],
    )
    .value();
    let mut cycle = judged("siblings", "acyclic_siblings", Judgment::Broken);
    cycle.cycles.push(Cycle {
        package: "shop".to_owned(),
        importer: "shop.db".to_owned(),
        imported: "shop.web".to_owned(),
        imports: vec![("shop.db.rows".to_owned(), "shop.web.views".to_owned())],
    });
    let mut exhaustive = judged("exhaustive", "layers", Judgment::Broken);
    exhaustive.undeclared = vec!["shop.extra".to_owned(), "shop.misc".to_owned()];
    let one = checked(vec![cycle, exhaustive], &[]).value();

    let counts = [&three["kept"], &three["broken"], &three["not_judged"]];
    assert_eq!(counts, [&json!(1), &json!(1), &json!(1)]);
    let whys: Vec<bool> = three["contracts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|contract| contract.get("why").is_some())
        .collect();
    assert_eq!(whys, [false, false, true]);
    let undeclared: Vec<&Value> = three["contracts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|contract| &contract["undeclared"])
        .collect();
    assert_eq!(undeclared, [&json!([]), &json!([]), &json!([])]);
    assert_eq!(
        three["contracts"][1]["pairs"][0]["chains"][0],
        json!(["shop.web", "shop.core", "shop.db"])
    );
    assert_eq!(
        one["contracts"][0]["cycles"][0],
        json!({
            "package": "shop",
            "importer": "shop.db",
            "imported": "shop.web",
            "imports": [["shop.db.rows", "shop.web.views"]],
        })
    );
    assert_eq!(
        one["contracts"][1]["undeclared"],
        json!(["shop.extra", "shop.misc"])
    );
    assert!(valid(&three));
    assert!(valid(&one));
}

/// A check is kept, as import-linter exits 0, only where every contract is kept and no id is given twice.
///
/// Scenario: a result whose one contract is kept; one with a contract not judged; one with a contract broken; and one whose contracts are kept, but one id given twice.
///
/// Expected behavior:
/// - the first is kept;
/// - the other three are not.
#[test]
fn a_check_is_kept_only_where_every_contract_is_kept_and_no_id_is_given_twice() {
    let kept = || judged("one", "forbidden", Judgment::Kept);
    let not_judged = judged(
        "one",
        "layers",
        Judgment::NotJudged("its type is no type of import-linter's own".to_owned()),
    );
    let broken = judged("one", "forbidden", Judgment::Broken);

    let kept_ = [
        checked(vec![kept()], &[]).kept(),
        checked(vec![not_judged], &[]).kept(),
        checked(vec![broken], &[]).kept(),
        checked(vec![kept(), kept()], &["one"]).kept(),
    ];

    assert_eq!(kept_, [true, false, false, false]);
}

/// A result carries how many files import-linter does not see and the folders that lack an `__init__.py`, where it sees them all too, and neither changes whether the check is kept.
///
/// Scenario: the result of one contract kept, with nothing that import-linter does not see; and the same with three files in two folders.
///
/// Expected behavior:
/// - the first carries no file and an empty list, and the second the three and its two folders, in their order;
/// - both are kept, and each meets the committed schema.
#[test]
fn a_result_carries_what_import_linter_does_not_see_and_is_kept_all_the_same() {
    let whole = checked(vec![judged("one", "forbidden", Judgment::Kept)], &[]);
    let mut parted = whole.clone();
    parted.unseen = Unseen {
        files: 3,
        folders: vec!["shop/api".to_owned(), "shop/api/v1".to_owned()],
    };

    let nothing = json!({ "files": 0, "folders": [] });
    let three = json!({ "files": 3, "folders": ["shop/api", "shop/api/v1"] });
    for (result, unseen) in [(whole, nothing), (parted, three)] {
        assert_eq!(result.value()["unseen"], unseen);
        assert!(result.kept());
        assert!(valid(&result.value()));
    }
}
