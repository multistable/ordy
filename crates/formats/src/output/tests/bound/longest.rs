// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each reason's refusal at its longest, and the keys of its details that hold the program's own words, as the registry's page states them.

use super::quoting;
use crate::output::bound::{ECHO, cut};
use crate::{ListedRule, Quoting, Reason, Refusal, Shown};

/// Returns the first ten of `total` rules left out, as many as `ordy rules freeze` names at most, each of whose texts is `text`.
fn left_out(total: u64, text: &str) -> Shown<ListedRule> {
    let rule = ListedRule {
        id: text.to_owned(),
        file: text.to_owned(),
        line: u32::MAX,
        why: text.to_owned(),
    };
    Shown::naming(total, vec![rule; 10])
}

/// Returns the refusal of `reason` with each text that it carries `text`, uncut, each text that its words quote `text`, and each word of the program at its longest.
pub(super) fn longest(reason: Reason, text: &str) -> Refusal {
    let t = text;
    let digits = &u32::MAX.to_string();
    let hash = &"f".repeat(64);
    match reason {
        Reason::UnknownCommand => Refusal::unknown_command(t),
        Reason::UnknownOption => Refusal::unknown_option(t),
        Reason::UnknownName => Refusal::unknown_name(t),
        Reason::InvalidSetting => Refusal::invalid_setting("ORDY_OUTPUT", t, "`json` or `human`"),
        Reason::InvalidWord => Refusal::invalid_word(digits),
        Reason::UnknownFolder => Refusal::unknown_folder(t),
        Reason::NoRepository => Refusal::no_repository(t),
        Reason::InsideRepository => Refusal::inside_repository(t, t),
        Reason::BareRepository => Refusal::bare_repository(t),
        Reason::UnreadableFolder => Refusal::unreadable_folder(t, t),
        Reason::NotATree => Refusal::not_a_tree(t, t, "beneath"),
        Reason::UnbuiltGraph => Refusal::unbuilt_graph(t, t),
        Reason::InvalidOptionUse => Refusal::invalid_option_use("--avoiding", "no_value"),
        Reason::MissingOption => Refusal::missing_option("--to"),
        Reason::InvalidPoint => Refusal::invalid_point("--when", t),
        Reason::InvalidSelector => {
            let why = Quoting::new(|most| {
                let quoted = cut(t, most);
                format!(
                    "two different operators stand side by side. Write `({quoted}` or `{quoted}`."
                )
            });
            Refusal::invalid_selector("--avoiding", digits, why)
        }
        Reason::NamesNothing => Refusal::names_nothing("--avoiding", t, t),
        Reason::HoldsUnits => Refusal::holds_units("<selector>", t),
        Reason::HoldsMissing => Refusal::holds_missing("<selector>", t),
        Reason::NoSuchRevision => Refusal::no_such_revision(t, t, "--base"),
        Reason::ShallowHistory => Refusal::shallow_history(t, t, "--base"),
        Reason::MissingObjects => Refusal::missing_objects(t, hash, t, "--base"),
        Reason::InvalidPath => Refusal::invalid_path(t, hash, t, t, "--base"),
        Reason::NoDefaultBase => Refusal::no_default_base(t, t),
        Reason::NoMergeBase => Refusal::no_merge_base(t, t, "--base"),
        Reason::NoContractFile => Refusal::no_contract_file(t, t),
        Reason::InvalidContractFile => {
            Refusal::invalid_contract_file(t, t).naming_roots(&["a".repeat(ECHO - 2)])
        }
        Reason::TwoConfigurations => Refusal::two_configurations(t),
        Reason::InvalidConfiguration => {
            let why = Quoting::new(|most| quoting(t, most));
            Refusal::invalid_configuration(t, why, Some(u32::MAX))
        }
        Reason::UnknownKey => Refusal::unknown_key(t, t, "impact.stands_for", u32::MAX),
        Reason::UnreadChange => {
            // Ten files of a hundred, as many as the program names at most.
            let files: Vec<String> = std::iter::repeat_n(t.to_owned(), 10).collect();
            Refusal::unread_change(t, &files, 100)
        }
        Reason::UnreadFile => Refusal::unread_file(t, t),
        Reason::UnwritableOutput => Refusal::unwritable_output(t, t),
        Reason::OutsideSuite => Refusal::outside_suite("--test", t, t),
        Reason::AlreadyDeclared => Refusal::already_declared(t, u32::MAX, t),
        Reason::OutputExists => Refusal::output_exists(t),
        Reason::NoConfiguration => Refusal::no_configuration(t),
        Reason::NothingToFreeze => Refusal::nothing_to_freeze(t, left_out(100, t)),
    }
}

/// Returns the keys of the details of `reason` that hold the program's own words or a number, as the registry of `docs/spec/output.md` states them: none of them gives way.
pub(super) const fn own(reason: Reason) -> &'static [&'static str] {
    match reason {
        Reason::InvalidSetting => &["setting", "expected"],
        Reason::InvalidWord => &["place"],
        Reason::NotATree => &["why"],
        Reason::InvalidOptionUse => &["option", "why"],
        Reason::InvalidSelector => &["option", "at"],
        Reason::InvalidConfiguration | Reason::AlreadyDeclared => &["line"],
        Reason::UnknownKey => &["nearest", "line"],
        Reason::UnreadChange => &["count"],
        Reason::MissingOption
        | Reason::InvalidPoint
        | Reason::NamesNothing
        | Reason::HoldsUnits
        | Reason::HoldsMissing
        | Reason::NoSuchRevision
        | Reason::ShallowHistory
        | Reason::MissingObjects
        | Reason::InvalidPath
        | Reason::NoMergeBase
        | Reason::OutsideSuite => &["option"],
        Reason::UnknownCommand
        | Reason::UnknownOption
        | Reason::UnknownName
        | Reason::UnknownFolder
        | Reason::NoRepository
        | Reason::InsideRepository
        | Reason::BareRepository
        | Reason::UnreadableFolder
        | Reason::UnbuiltGraph
        | Reason::NoDefaultBase
        | Reason::NoContractFile
        | Reason::InvalidContractFile
        | Reason::UnreadFile
        | Reason::TwoConfigurations
        | Reason::UnwritableOutput
        | Reason::OutputExists
        | Reason::NoConfiguration
        | Reason::NothingToFreeze => &[],
    }
}
