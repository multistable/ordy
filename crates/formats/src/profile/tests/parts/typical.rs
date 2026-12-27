// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile says of a typical change, and of one without what a cut takes: as it is written, read back and refused (2.18, 2.19 and section 13 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use crate::profile::tests::example::{example, expected_at, meets, planted};
use crate::{Affect, Assumed, AtImport, Profile, Typical, Unknown};

/// What a profile says of a typical change is written last, the quartiles or a word in their place, and reads back as it was written, a word that this version does not know among them.
///
/// Scenario: the example's profile, of one test file, is given in turn the quartiles `0`, `1` and `1` of 12 changes and 1 test, which add up to `8`, and `0`, `0` and `1` as soon as they load, which add up to `4`; the same with no sums, as a profile written before them; `cut` after 4 changes; `few`, of 3; `no_tests`, of 12 changes and no test; and `later`, a word of no version yet. Each is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - `impact` is the last key, and the first is written exactly as below, each `sum` after its three quartiles and `at_import` after the first;
/// - each meets the committed schema, and reads back as the profile that was written;
/// - the example's line, which holds no `impact`, reads with none.
#[test]
fn a_typical_change_is_written_last_and_read_back_with_a_word_of_an_open_set() {
    let quartiles = |sums: [Option<u64>; 2]| Affect::Quartiles {
        lower_quartile: 0,
        median: 1,
        upper_quartile: 1,
        sum: sums[0],
        at_import: AtImport {
            lower_quartile: 0,
            median: 0,
            upper_quartile: 1,
            sum: sums[1],
        },
    };
    let unknown = |why| Affect::Unknown(why);
    let said = [
        (12, 1, quartiles([Some(8), Some(4)])),
        (12, 1, quartiles([None, None])),
        (4, 1, unknown(Unknown::Cut)),
        (3, 1, unknown(Unknown::Few)),
        (12, 0, unknown(Unknown::NoTests)),
        (60, 1, unknown(Unknown::Other("later".to_owned()))),
    ];

    for (at, (changes, tests, affect)) in said.into_iter().enumerate() {
        let mut profile = example();
        profile.impact = Some(Typical {
            changes,
            tests,
            affect,
        });
        let value = profile.value();

        assert_eq!(
            value.as_object().unwrap().keys().next_back().unwrap(),
            "impact"
        );
        if at == 0 {
            let written = r#"{"changes":12,"tests":1,"lower_quartile":0,"median":1,"upper_quartile":1,"sum":8,"at_import":{"lower_quartile":0,"median":0,"upper_quartile":1,"sum":4}}"#;
            assert_eq!(value["impact"].to_string(), written);
        }
        assert!(meets(&value), "{value}");
        assert_eq!(Profile::read(&value), Ok(profile));
    }
    assert_eq!(
        Profile::read(&planted(|_| {})).map(|read| read.impact),
        Ok(None)
    );
}

/// A reader refuses what a profile says of a typical change where it is not of its shape, or where no count could be its quartiles.
///
/// Scenario: the example's profile, of one test file, is read with an `impact` of each form below, in turn.
///
/// Expected behavior:
/// - a number in its place is refused at `impact`, and `changes` absent at its own path, each of which the committed schema refuses too, and `tests` written `1.0` there, which the schema takes (2.6);
/// - an empty `why` is refused at `impact.why`, and the committed schema refuses it too;
/// - a `why` beside a `median` or an `at_import` is refused at `impact`, and a `median` or `at_import` absent at its own path, each of which the committed schema refuses too;
/// - a `sum` that is no whole number, beside the three or in `at_import`, is refused at its own path, and the committed schema refuses it too;
/// - quartiles out of order, an upper quartile past the tests, those of `at_import` out of order, and its lower quartile, its median and its upper quartile each past its own of the first three, are refused at `impact`.
#[test]
fn a_reader_refuses_a_typical_change_of_another_shape_or_of_quartiles_that_no_count_could_be() {
    let at_import = |[low, middle, high]: [u64; 3]| json!({ "lower_quartile": low, "median": middle, "upper_quartile": high });
    let figures = |[lower, median, upper]: [u64; 3], at| json!({ "changes": 12, "tests": 1, "lower_quartile": lower, "median": median, "upper_quartile": upper, "at_import": at_import(at) });
    let mut summed = figures([0, 1, 1], [0, 0, 1]);
    summed["sum"] = json!(-1);
    let mut summed_at = figures([0, 1, 1], [0, 0, 1]);
    summed_at["at_import"]["sum"] = json!("4");
    let refused: [(&str, Value, bool); 16] = [
        ("impact", json!(7), true),
        ("impact.changes", json!({ "tests": 1, "why": "few" }), true),
        (
            "impact.tests",
            json!({ "changes": 3, "tests": 1.0, "why": "few" }),
            false,
        ),
        (
            "impact.why",
            json!({ "changes": 3, "tests": 1, "why": "" }),
            true,
        ),
        (
            "impact",
            json!({ "changes": 3, "tests": 1, "why": "few", "median": 1 }),
            true,
        ),
        (
            "impact.median",
            json!({ "changes": 12, "tests": 1, "lower_quartile": 0, "upper_quartile": 1 }),
            true,
        ),
        (
            "impact",
            json!({ "changes": 3, "tests": 1, "why": "cut", "at_import": at_import([0, 0, 1]) }),
            true,
        ),
        (
            "impact.at_import",
            json!({ "changes": 12, "tests": 1, "lower_quartile": 0, "median": 1, "upper_quartile": 1 }),
            true,
        ),
        ("impact", figures([1, 0, 1], [0, 0, 1]), false),
        ("impact", figures([0, 1, 2], [0, 0, 1]), false),
        ("impact", figures([0, 1, 1], [0, 1, 0]), false),
        ("impact", figures([0, 1, 1], [1, 1, 1]), false),
        ("impact", figures([0, 0, 1], [0, 1, 1]), false),
        ("impact", figures([0, 0, 0], [0, 0, 1]), false),
        ("impact.sum", summed, true),
        ("impact.at_import.sum", summed_at, true),
    ];

    for (field, impact, schema) in refused {
        let plant = |profile: &mut Value| profile["impact"] = impact.clone();
        assert!(expected_at(field, plant).is_some(), "{impact}");
        assert_eq!(meets(&planted(plant)), !schema, "{impact}");
    }
}

/// What a profile says of a typical change without what a cut takes is written after the real one and read back by its shape alone, whatever its figures are beside the real ones; one of another shape is refused.
///
/// Scenario: the example's profile, of one test file, is given the real quartiles `0`, `1` and `1` of 12 changes, and an `assumed` from `tests` to `//src`, of 2 imports, whose `impact` says of 30 changes and 4 tests the quartiles `2`, `3` and `4`, more than the real ones; it is written, held to the committed schema and read. Then `assumed` is planted in each form below, in turn.
///
/// Expected behavior:
/// - `assumed` is the last key, written exactly as below, and the profile reads back as it was written;
/// - a number in its place is refused at `assumed`, an empty `from` at `assumed.from`, `imports` absent at `assumed.imports`, and `impact` absent, or with no `changes`, at `assumed.impact`, each of which the committed schema refuses too.
#[test]
fn a_typical_change_without_a_cut_is_written_after_the_real_one_and_read_by_its_shape() {
    let quartiles = |[lower, median, upper]: [u64; 3]| Affect::Quartiles {
        lower_quartile: lower,
        median,
        upper_quartile: upper,
        sum: Some(lower + median + upper),
        at_import: AtImport {
            lower_quartile: lower,
            median,
            upper_quartile: upper,
            sum: None,
        },
    };
    let mut profile = example();
    profile.impact = Some(Typical {
        changes: 12,
        tests: 1,
        affect: quartiles([0, 1, 1]),
    });
    profile.assumed = Some(Assumed {
        from: "tests".to_owned(),
        to: "//src".to_owned(),
        imports: 2,
        impact: Typical {
            changes: 30,
            tests: 4,
            affect: quartiles([2, 3, 4]),
        },
    });
    let value = profile.value();
    let written = r#"{"from":"tests","to":"//src","imports":2,"impact":{"changes":30,"tests":4,"lower_quartile":2,"median":3,"upper_quartile":4,"sum":9,"at_import":{"lower_quartile":2,"median":3,"upper_quartile":4}}}"#;
    let impact = json!({ "changes": 3, "tests": 1, "why": "few" });
    let refused = [
        ("assumed", json!(7)),
        (
            "assumed.from",
            json!({ "from": "", "to": ".", "imports": 0, "impact": impact }),
        ),
        (
            "assumed.imports",
            json!({ "from": "a", "to": ".", "impact": impact }),
        ),
        (
            "assumed.impact",
            json!({ "from": "a", "to": ".", "imports": 0 }),
        ),
        (
            "assumed.impact",
            json!({ "from": "a", "to": ".", "imports": 0, "impact": { "tests": 1, "why": "few" } }),
        ),
    ];

    assert_eq!(
        value.as_object().unwrap().keys().next_back().unwrap(),
        "assumed"
    );
    assert_eq!(value["assumed"].to_string(), written);
    assert!(meets(&value), "{value}");
    assert_eq!(Profile::read(&value), Ok(profile));
    for (field, assumed) in refused {
        let plant = |profile: &mut Value| profile["assumed"] = assumed.clone();
        assert!(expected_at(field, plant).is_some(), "{assumed}");
        assert!(!meets(&planted(plant)), "{assumed}");
    }
}
