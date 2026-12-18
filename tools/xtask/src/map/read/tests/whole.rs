// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault that only the map read whole shows, planted in the tree's own.

use super::planted::{assert_planted_faults, assert_planted_small, line_of};

/// Each fault of the lists and the rows planted in the tree's map: the text that it replaces, the text that it plants, and the text of the map on whose line the finding stands with the finding's message.
const WHOLE_FAULTS: [(&str, &str, (&str, &str)); 7] = [
    (
        "\"mechanisms\", \"utils\"]\ncontexts",
        "\"mechanisms\", \"utils\", \"utils\"]\ncontexts",
        ("rows = [", "`rows` names `utils` twice."),
    ),
    (
        "layers = [\"application\",",
        "layers = [\"api\", \"application\",",
        (
            "layers = [",
            "`layers` names `api`, and the map has no `[layer.api]`.",
        ),
    ),
    (
        "[context.engine]",
        "[row.extra]\nsays = \"x\"\nholds = \"crates\"\nmay_depend_on = []\n\n[context.engine]",
        ("[context.engine]", "`[row.extra]` is not named in `rows`."),
    ),
    (
        "may_depend_on = [\"contexts\", \"formats\", \"utils\"]",
        "may_depend_on = [\"contexts\", \"formats\", \"util\"]",
        ("[row.faces]", "`faces` names `util`, which is no row."),
    ),
    (
        "may_depend_on = []\n\n[row.mechanisms]",
        "may_depend_on = [\"faces\"]\n\n[row.mechanisms]",
        (
            "[row.formats]",
            "`formats` may depend on `faces`, a row above it, and dependencies run downward.",
        ),
    ),
    (
        "of_a_context = [\"application\"]",
        "of_a_context = [\"aplication\"]",
        (
            "[row.faces]",
            "`of_a_context` of `faces` names `aplication`, which is no layer.",
        ),
    ),
    (
        "may_depend_on = [\"contexts\", \"formats\", \"utils\"]",
        "may_depend_on = [\"formats\", \"utils\"]",
        (
            "[row.faces]",
            "`faces` states `of_a_context`, and may depend on no context.",
        ),
    ),
];

/// Each fault of the lists and the rows read whole is one finding, at the line of its section or its list.
///
/// Scenario: the tree's map is read once for each planted fault of `WHOLE_FAULTS`, each one that only the whole map shows: a list that names a row twice, a list that names a layer with no section, a section that no list names, a row that names no row, a row that may depend on a row above it, `of_a_context` that names no layer, and `of_a_context` on a row that reaches no context.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - each reading gives exactly one finding, with the line and the message that the fault earns.
#[test]
fn each_fault_of_the_lists_and_the_rows_read_whole_is_one_finding_at_its_section() {
    for (old, new, (at, message)) in WHOLE_FAULTS {
        assert_eq!(
            assert_planted_faults(old, new),
            [format!("{}: {message}", line_of(at))]
        );
    }
}

/// A second row that holds the contexts is a finding at the list of rows, beside those of the crate's section that stood in it.
///
/// Scenario: the tree's map is read once, the row `utils` planted as one that holds the contexts, which leaves the sections of `utils.encoded`, `utils.handles` and `utils.spelling` at no crate's place.
///
/// Expected behavior:
/// - the text that the scenario replaces stands in the tree's map;
/// - the reading gives a finding for the two rows, at the line of `rows`; one for each list, of `declarations` and of `graph`, that names `utils.spelling`, at its section; and one for each of the three crates' sections.
#[test]
fn a_second_row_that_holds_the_contexts_is_a_finding_at_the_list_of_rows() {
    let place = "`may_also_depend_on` names `utils.spelling`, which is no crate's place.";

    assert_eq!(
        assert_planted_faults(
            "two crates use.\"\nholds = \"crates\"",
            "two crates use.\"\nholds = \"contexts\"",
        ),
        [
            format!(
                "{}: 2 rows hold the contexts, and the contexts need one.",
                line_of("rows = [")
            ),
            format!(
                "{}: {place}",
                line_of("[crate.\"engine.domain.declarations\"]")
            ),
            format!("{}: {place}", line_of("[crate.\"engine.domain.graph\"]")),
            format!(
                "{}: `[crate.utils.encoded]` is at no crate's place.",
                line_of("[crate.\"utils.encoded\"]")
            ),
            format!(
                "{}: `[crate.utils.handles]` is at no crate's place.",
                line_of("[crate.\"utils.handles\"]")
            ),
            format!(
                "{}: `[crate.utils.spelling]` is at no crate's place.",
                line_of("[crate.\"utils.spelling\"]")
            ),
        ]
    );
}

/// Each fault of the contexts and the layers read whole is one finding, at the line of its section.
///
/// Scenario: the tree's map is read once for each planted fault: a context that names its own layer, one that names no context and one that names no layer, a layer that may depend on a row above the contexts and one on a layer above it, and a layer whose only dependents name no row.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - each reading gives exactly one finding, with the line and the message that the fault earns.
#[test]
fn each_fault_of_the_contexts_and_the_layers_is_one_finding_at_its_section() {
    let cases = [
        (
            "[\"engine.ports\", \"engine.domain\"]",
            "[\"engine.ports\", \"session.domain\"]",
            (
                "[context.session]",
                "`session` may depend on `session.domain`, which is no layer of another context.",
            ),
        ),
        (
            "[\"engine.ports\", \"engine.domain\"]",
            "[\"engin.ports\", \"engine.domain\"]",
            (
                "[context.session]",
                "`session` may depend on `engin.ports`, which is no layer of another context.",
            ),
        ),
        (
            "[\"engine.ports\", \"engine.domain\"]",
            "[\"engine.port\", \"engine.domain\"]",
            (
                "[context.session]",
                "`session` may depend on `engine.port`, which is no layer of another context.",
            ),
        ),
        (
            "may_depend_on = [\"ports\", \"domain\", \"utils\"]",
            "may_depend_on = [\"ports\", \"domain\", \"utils\", \"hosts\"]",
            (
                "[layer.infrastructure]",
                "`infrastructure` may depend on `hosts`, which is neither a layer below it nor a row that the contexts may depend on.",
            ),
        ),
        (
            "may_depend_on = [\"domain\", \"utils\"]",
            "may_depend_on = [\"domain\", \"utils\", \"application\"]",
            (
                "[layer.ports]",
                "`ports` may depend on `application`, which is neither a layer below it nor a row that the contexts may depend on.",
            ),
        ),
        (
            "depended_on_only_by = [\"hosts\"]",
            "depended_on_only_by = [\"host\"]",
            (
                "[layer.infrastructure]",
                "`depended_on_only_by` of `infrastructure` names `host`, which is no row.",
            ),
        ),
    ];
    for (old, new, (at, message)) in cases {
        assert_eq!(
            assert_planted_faults(old, new),
            [format!("{}: {message}", line_of(at))]
        );
    }
}

/// Each fault of a crate's section, of a tool's list and of an exception planted in the tree's map: the text that it replaces, the text that it plants, and the text of the map on whose line the finding stands with the finding's message.
const SECTION_FAULTS: [(&str, &str, (&str, &str)); 17] = [
    (
        "[\"engine.application.run\", \"faces\"]",
        "[\"engine.application.run\", \"facse\"]",
        (
            "[crate.\"engine.infrastructure.parse-ruff\"]",
            "`tests_of` of `engine.infrastructure.parse-ruff` names `facse`, which is no row, no context and no layer or crate of one.",
        ),
    ),
    (
        "[\"engine.application.run\", \"faces\"]",
        "[\"engine.aplication.run\", \"faces\"]",
        (
            "[crate.\"engine.infrastructure.parse-ruff\"]",
            "`tests_of` of `engine.infrastructure.parse-ruff` names `engine.aplication.run`, which is no row, no context and no layer or crate of one.",
        ),
    ),
    (
        "[crate.\"engine.domain.declarations\"]",
        "[crate.\"engine.domain\"]",
        (
            "[crate.\"engine.domain.declarations\"]",
            "`[crate.engine.domain]` is at no crate's place.",
        ),
    ),
    (
        "[crate.\"engine.domain.declarations\"]",
        "[crate.\"engin.domain.declarations\"]",
        (
            "[crate.\"engine.domain.declarations\"]",
            "`[crate.engin.domain.declarations]` is at no crate's place.",
        ),
    ),
    (
        "[crate.\"engine.domain.declarations\"]",
        "[crate.\"faces\"]",
        (
            "[crate.\"engine.domain.declarations\"]",
            "`[crate.faces]` is at no crate's place.",
        ),
    ),
    (
        "may_also_depend_on = [\"engine.domain.facts\", \"utils.spelling\"]",
        "may_also_depend_on = [\"facts\"]",
        (
            "[crate.\"engine.domain.graph\"]",
            "`may_also_depend_on` names `facts`, which is no crate's place.",
        ),
    ),
    (
        "depended_on_only_by = [\"engine.application.run\"]",
        "depended_on_only_by = [\"engine.aplication.run\"]",
        (
            "[crate.\"engine.application.compat\"]",
            "`depended_on_only_by` names `engine.aplication.run`, which is no crate's place.",
        ),
    ),
    (
        "may_depend_on = [\"formats\", \"tools.ordy-model\"]",
        "may_depend_on = [\"formats.output\", \"tools.ordy-model\"]",
        (
            "[tool.replay]",
            "`may_depend_on` names `formats.output`, which is no crate's place.",
        ),
    ),
    (
        "no thread, no environment.\"\nmay_depend_on = []",
        "no thread, no environment.\"\nmay_depend_on = [\"domain\"]",
        (
            "[layer.domain]",
            "`domain` may depend on `domain`, which is neither a layer below it nor a row that the contexts may depend on.",
        ),
    ),
    (
        "[\"engine.application.run\", \"faces\"]",
        "[\"engine.application.run\", \"faces.application\"]",
        (
            "[crate.\"engine.infrastructure.parse-ruff\"]",
            "`tests_of` of `engine.infrastructure.parse-ruff` names `faces.application`, which is no row, no context and no layer or crate of one.",
        ),
    ),
    (
        "\n[crate.\"mechanisms.fold\"]\nsays = \"The values that a string may take, as closed formal machinery.\"\n",
        "",
        (
            "[crate.\"engine.infrastructure.parse-ruff\"]",
            "`may_also_depend_on` names `mechanisms.fold`, and the map has no `[crate.\"mechanisms.fold\"]`, so nothing says what that crate holds.",
        ),
    ),
    (
        "depended_on_only_by = [\"engine.application.run\"]",
        "depended_on_only_by = [\"engine.application.walk\"]",
        (
            "[crate.\"engine.application.compat\"]",
            "`depended_on_only_by` names `engine.application.walk`, and the map has no `[crate.\"engine.application.walk\"]`, so nothing says what that crate holds.",
        ),
    ),
    (
        "[\"engine.application.run\", \"faces\"]",
        "[\"engine.application.walk\", \"faces\"]",
        (
            "[crate.\"engine.infrastructure.parse-ruff\"]",
            "`tests_of` names `engine.application.walk`, and the map has no `[crate.\"engine.application.walk\"]`, so nothing says what that crate holds.",
        ),
    ),
    (
        "may_depend_on = [\"formats\", \"tools.ordy-model\"]",
        "may_depend_on = [\"mechanisms.sum\", \"tools.ordy-model\"]",
        (
            "[tool.replay]",
            "`may_depend_on` names `mechanisms.sum`, and the map has no `[crate.\"mechanisms.sum\"]`, so nothing says what that crate holds.",
        ),
    ),
    (
        "may_depend_on = [\"formats\", \"tools.ordy-model\"]",
        "may_depend_on = [\"formats\", \"tools.nothing\"]",
        (
            "[tool.replay]",
            "`may_depend_on` names `tools.nothing`, which is no tool that states `depended_on = \"in tests alone\"`.",
        ),
    ),
    (
        "may_depend_on = [\"formats\", \"tools.ordy-model\"]",
        "may_depend_on = [\"formats\", \"tools.xtask\"]",
        (
            "[tool.replay]",
            "`may_depend_on` names `tools.xtask`, which is no tool that states `depended_on = \"in tests alone\"`.",
        ),
    ),
    (
        "may_also_depend_on = [\"engine.domain.facts\", \"utils.spelling\"]",
        "may_also_depend_on = [\"engine.domain.facts\", \"tools.ordy-model\"]",
        (
            "[crate.\"engine.domain.graph\"]",
            "`may_also_depend_on` names `tools.ordy-model`, which is no crate's place.",
        ),
    ),
];

/// Each fault of a crate's section, of a tool's list and of an exception is one finding, at the line of its section.
///
/// Scenario: the tree's map is read once for each planted fault of `SECTION_FAULTS`: an exception that names no row, a layer that is none, and a row with a layer; a section at a place of two parts in a context, in a context that is none, and in a row that holds crates; a list that names a crate by its word alone, and one that names a layer that is none; a tool's list that names a crate under the row that is one crate; a layer that may depend on itself; a crate that a list names with no section of its own, in each of the four lists that name crates: a crate's `may_also_depend_on`, once its section is taken out, its `depended_on_only_by`, its `tests_of`, and a tool's `may_depend_on`; a tool's list that names, by a tool's place, a tool that the map has not, and one that states no `depended_on`; and a crate's list that names a tool by its place.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - each reading gives exactly one finding, with the line and the message that the fault earns.
#[test]
fn each_fault_of_a_crate_s_section_a_tool_s_list_and_an_exception_is_one_finding() {
    for (old, new, (at, message)) in SECTION_FAULTS {
        assert_eq!(
            assert_planted_faults(old, new),
            [format!("{}: {message}", line_of(at))]
        );
    }
}

/// A row may name itself, where its crates may depend on one another.
///
/// Scenario: the row `hosts` of the tree's map lists `hosts` first among the rows it may depend on.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - the map reads with no fault: a row is refused a row above it, and never itself.
#[test]
fn a_row_may_name_itself() {
    assert_eq!(
        assert_planted_faults(
            "may_depend_on = [\"faces\", \"contexts\", \"formats\", \"mechanisms\", \"utils\"]",
            "may_depend_on = [\"hosts\", \"faces\", \"contexts\", \"formats\", \"mechanisms\", \"utils\"]",
        ),
        Vec::<String>::new()
    );
}

/// A map in which no row holds the contexts says so, among the faults that follow from it.
///
/// Scenario: the row `contexts` of the tree's map is said to hold crates.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the tree's map;
/// - one of the findings, on the line of `rows`, says that 0 rows hold the contexts.
#[test]
fn a_map_in_which_no_row_holds_the_contexts_says_so() {
    let found = assert_planted_faults("holds = \"contexts\"", "holds = \"crates\"");

    assert!(
        found.contains(&format!(
            "{}: 0 rows hold the contexts, and the contexts need one.",
            line_of("rows = [")
        )),
        "{found:?}"
    );
}

/// A crate that a list names has a section of its own, and a row that is one crate is said by its row.
///
/// Scenario: the small map is read with its tool's list naming a crate of the row that holds crates, which has no section; then naming that crate in another case of letters than its section spells; then naming the row that is one crate.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the small map;
/// - each of the first two gives one finding, on the line of the tool's section, line 31, which names the list, the crate and the section that the map lacks, and whose fix says first to spell the crate as its own section spells it, then to add the section, then to remove the name;
/// - the third reads with no fault: the row's own `says` is the crate's.
#[test]
fn a_crate_that_a_list_names_has_a_section_and_a_row_that_is_one_crate_needs_none() {
    let lacks = |named: &str| {
        vec![format!(
            "[map] crates/map.toml:31: `may_depend_on` names `{named}`, and the map has no `[crate.\"{named}\"]`, so nothing says what that crate holds. — fix: Spell `{named}` as its own section spells it; or, where the crate has no section, add `[crate.\"{named}\"]` with `says = \"...\"`, one sentence of what the crate holds; or remove `{named}` from `may_depend_on`."
        )]
    };

    for named in ["utils.other", "utils.Text"] {
        assert_eq!(
            assert_planted_small(
                "says = \"The comparers.\"\nmay_depend_on = []\n",
                &format!("says = \"The comparers.\"\nmay_depend_on = [\"{named}\"]\n")
            ),
            lacks(named),
            "{named}"
        );
    }
    assert_eq!(
        assert_planted_small(
            "says = \"The comparers.\"\nmay_depend_on = []\n",
            "says = \"The comparers.\"\nmay_depend_on = [\"formats\"]\n"
        ),
        Vec::<String>::new()
    );
}

/// A section of the row that is one crate states no `says`: its row says what it holds.
///
/// Scenario: the small map is read with a section added for the row that is one crate, in its place above the crate of `utils`: first one that holds nothing, then one that states that the crate depends on nothing of the workspace, then one that states `says`, on line 29.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the small map;
/// - the first two read with no fault: such a section owes no `says`;
/// - the third gives one finding at the line of that `says`, which says that the row says what the crate holds, and whose fix says to remove the line, since the row's is its one home.
#[test]
fn a_section_of_the_row_that_is_one_crate_states_no_says() {
    let with = |keys: &str| {
        assert_planted_small(
            "\n[crate.\"utils.text\"]",
            &format!("\n[crate.\"formats\"]\n{keys}\n[crate.\"utils.text\"]"),
        )
    };

    assert_eq!(with(""), Vec::<String>::new());
    assert_eq!(
        with("depends_on = \"nothing of the workspace\"\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        with("says = \"The published language, said again.\"\n"),
        [
            "[map] crates/map.toml:29: `[crate.\"formats\"]` states `says`, and `formats` is a row that is one crate, which its row says. — fix: Remove `says` from `[crate.\"formats\"]`: `says` of `[row.formats]` is the one home of what the crate holds."
        ]
    );
}
