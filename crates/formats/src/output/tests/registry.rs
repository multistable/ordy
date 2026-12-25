// SPDX-License-Identifier: MIT OR Apache-2.0
//! The registry: the exit classes, the codes and the reasons, each against the table that `docs/spec/output.md` gives.

use crate::{Code, ExitClass, Reason, Refusal, Shown};

/// The words that a message never says.
const NEVER_SAID: [&str; 7] = [
    "please",
    "sorry",
    "illegal",
    "bad",
    "soon",
    "new",
    "currently",
];

/// The seven exit classes have the page's numbers, names and meanings.
///
/// Scenario: every exit class is asked for its number, its name and its meaning.
///
/// Expected behavior:
/// - the classes are `0`, `1`, `2`, `3`, `4`, `6` and `7`, in that order, and none is `5`;
/// - each has the name and the meaning of the page's table.
#[test]
fn the_seven_exit_classes_have_the_page_s_numbers_names_and_meanings() {
    let table: Vec<(u8, &str, &str)> = ExitClass::ALL
        .iter()
        .map(|class| (class.number(), class.name(), class.meaning()))
        .collect();

    assert_eq!(
        table,
        [
            (0, "success", "The command ran."),
            (1, "generic", "A failure that no other class describes."),
            (
                2,
                "usage",
                "The command was called in a form that it does not take."
            ),
            (
                3,
                "not found",
                "What the command was asked about does not exist."
            ),
            (
                4,
                "refused",
                "What was asked is not allowed as things stand."
            ),
            (
                6,
                "invalid input",
                "A file or a value that the command was given does not have the form that it reads."
            ),
            (
                7,
                "transient",
                "The command could not finish, and the same call may succeed later."
            ),
        ]
    );
}

/// The six codes are spelt as the page spells them, and each sets its own exit class.
///
/// Scenario: every code is asked for its name, the exit class it sets and its meaning.
///
/// Expected behavior:
/// - the names are `generic`, `usage`, `not_found`, `refused`, `invalid_input` and `transient`;
/// - they set `1`, `2`, `3`, `4`, `6` and `7`, and none sets success;
/// - a name read back gives its code, and a name that no code has gives none.
#[test]
fn the_six_codes_are_spelt_as_the_page_spells_them_and_each_sets_its_own_exit_class() {
    let table: Vec<(&str, u8, &str)> = Code::ALL
        .iter()
        .map(|code| (code.name(), code.exit_class().number(), code.meaning()))
        .collect();

    assert_eq!(
        table,
        [
            ("generic", 1, "A failure that no other code describes."),
            (
                "usage",
                2,
                "The command was called in a form that it does not take."
            ),
            (
                "not_found",
                3,
                "What the command was asked about does not exist."
            ),
            (
                "refused",
                4,
                "What was asked is not allowed as things stand."
            ),
            (
                "invalid_input",
                6,
                "A file or a value that the command was given does not have the form that it reads."
            ),
            (
                "transient",
                7,
                "The command could not finish, and the same call may succeed later."
            ),
        ]
    );
    for code in Code::ALL {
        assert_eq!(Code::named(code.name()), Some(code));
    }
    assert_eq!(Code::named("unauthenticated"), None);
}

/// The page's table of reasons: each reason's name, its code and the keys of its details, in the registry's order.
const TABLE: [(&str, Code, &[&str]); 38] = [
    ("unknown_command", Code::Usage, &["command"]),
    ("unknown_option", Code::Usage, &["option"]),
    ("unknown_name", Code::NotFound, &["name"]),
    (
        "invalid_setting",
        Code::Usage,
        &["setting", "value", "expected"],
    ),
    ("invalid_word", Code::Usage, &["place"]),
    ("unknown_folder", Code::NotFound, &["folder"]),
    ("no_repository", Code::NotFound, &["folder"]),
    ("inside_repository", Code::InvalidInput, &["folder", "top"]),
    ("bare_repository", Code::InvalidInput, &["folder"]),
    ("unreadable_folder", Code::Generic, &["folder", "why"]),
    ("not_a_tree", Code::Generic, &["folder", "path", "why"]),
    ("unbuilt_graph", Code::Generic, &["folder", "why"]),
    ("invalid_option_use", Code::Usage, &["option", "why"]),
    ("missing_option", Code::Usage, &["option"]),
    ("invalid_point", Code::InvalidInput, &["option", "value"]),
    (
        "invalid_selector",
        Code::InvalidInput,
        &["option", "at", "why"],
    ),
    (
        "names_nothing",
        Code::InvalidInput,
        &["option", "selector", "name"],
    ),
    ("holds_units", Code::InvalidInput, &["option", "selector"]),
    ("holds_missing", Code::InvalidInput, &["option", "selector"]),
    (
        "no_such_revision",
        Code::NotFound,
        &["folder", "revision", "option"],
    ),
    (
        "shallow_history",
        Code::NotFound,
        &["folder", "revision", "option"],
    ),
    (
        "missing_objects",
        Code::Generic,
        &["folder", "revision", "path", "option"],
    ),
    (
        "invalid_path",
        Code::InvalidInput,
        &["folder", "revision", "path", "why", "option"],
    ),
    ("no_default_base", Code::NotFound, &["folder", "remote"]),
    (
        "no_merge_base",
        Code::NotFound,
        &["folder", "revision", "option"],
    ),
    ("no_contract_file", Code::NotFound, &["folder", "file"]),
    (
        "invalid_contract_file",
        Code::InvalidInput,
        &["file", "why"],
    ),
    ("two_configurations", Code::InvalidInput, &["folder"]),
    (
        "invalid_configuration",
        Code::InvalidInput,
        &["file", "why", "line"],
    ),
    (
        "unknown_key",
        Code::InvalidInput,
        &["file", "key", "nearest", "line"],
    ),
    (
        "unread_change",
        Code::InvalidInput,
        &["folder", "files", "count", "truncated"],
    ),
    ("unread_file", Code::InvalidInput, &["file", "why"]),
    ("unwritable_output", Code::Generic, &["folder", "why"]),
    (
        "outside_suite",
        Code::InvalidInput,
        &["option", "selector", "suite"],
    ),
    ("already_declared", Code::Refused, &["file", "line", "key"]),
    ("output_exists", Code::Refused, &["file"]),
    ("no_configuration", Code::NotFound, &["folder"]),
    ("nothing_to_freeze", Code::NotFound, &["folder", "left_out"]),
];

/// Every reason has the page's code and declared keys.
///
/// Scenario: every reason of the registry is asked for its name, its code and the keys of its details.
///
/// Expected behavior:
/// - the reasons are `unknown_command`, `unknown_option`, `unknown_name`, `invalid_setting`, `invalid_word`, `unknown_folder`, `no_repository`, `inside_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree`, `unbuilt_graph`, `invalid_option_use`, `missing_option`, `invalid_point`, `invalid_selector`, `names_nothing`, `holds_units`, `holds_missing`, `no_such_revision`, `shallow_history`, `missing_objects`, `invalid_path`, `no_default_base`, `no_merge_base`, `no_contract_file`, `invalid_contract_file`, `two_configurations`, `invalid_configuration`, `unknown_key`, `unread_change`, `unread_file`, `unwritable_output`, `outside_suite`, `already_declared`, `output_exists`, `no_configuration` and `nothing_to_freeze`, in that order;
/// - `unknown_command`, `unknown_option`, `invalid_setting`, `invalid_word`, `invalid_option_use` and `missing_option` have the code `usage`; `unknown_name`, `unknown_folder`, `no_repository`, `no_such_revision`, `shallow_history`, `no_default_base`, `no_merge_base`, `no_contract_file`, `no_configuration` and `nothing_to_freeze` the code `not_found`; `inside_repository`, `bare_repository`, `invalid_point`, `invalid_selector`, `names_nothing`, `holds_units`, `holds_missing`, `invalid_path`, `invalid_contract_file`, `two_configurations`, `invalid_configuration`, `unknown_key`, `unread_change`, `unread_file` and `outside_suite` the code `invalid_input`; and `unreadable_folder`, `not_a_tree`, `unbuilt_graph`, `missing_objects` and `unwritable_output` the code `generic`; and `already_declared` and `output_exists` the code `refused`;
/// - each declares the keys that the page's table gives it.
#[test]
fn every_reason_has_the_page_s_code_and_declared_keys() {
    let table: Vec<(&str, Code, Vec<&str>)> = Reason::ALL
        .iter()
        .map(|reason| {
            let keys = reason.details().iter().map(|(key, _)| *key).collect();
            (reason.name(), reason.code(), keys)
        })
        .collect();

    let expected: Vec<(&str, Code, Vec<&str>)> = TABLE
        .iter()
        .map(|(name, code, keys)| (*name, *code, keys.to_vec()))
        .collect();
    assert_eq!(table, expected);
    for reason in Reason::ALL {
        assert_eq!(Reason::named(reason.name()), Some(reason));
    }
    assert_eq!(Reason::named("timed_out"), None);
}

/// Each constructor gives its reason's code, texts and declared keys.
///
/// Scenario: a refusal is made by the constructor of each reason, by a match that the compiler holds whole.
///
/// Expected behavior:
/// - its code, its message and its fix are the registry's for that reason;
/// - its details hold exactly the keys that the reason declares, in order, each with the value that was given.
#[test]
fn each_constructor_gives_its_reason_s_code_texts_and_declared_keys() {
    for reason in Reason::ALL {
        let refusal = match reason {
            Reason::UnknownCommand => Refusal::unknown_command("a"),
            Reason::UnknownOption => Refusal::unknown_option("a"),
            Reason::UnknownName => Refusal::unknown_name("a"),
            Reason::InvalidSetting => Refusal::invalid_setting("a", "b", "c"),
            Reason::InvalidWord => Refusal::invalid_word("a"),
            Reason::UnknownFolder => Refusal::unknown_folder("a"),
            Reason::NoRepository => Refusal::no_repository("a"),
            Reason::InsideRepository => Refusal::inside_repository("a", "b"),
            Reason::BareRepository => Refusal::bare_repository("a"),
            Reason::UnreadableFolder => Refusal::unreadable_folder("a", "b"),
            Reason::NotATree => Refusal::not_a_tree("a", "b", "c"),
            Reason::UnbuiltGraph => Refusal::unbuilt_graph("a", "b"),
            Reason::InvalidOptionUse => Refusal::invalid_option_use("a", "b"),
            Reason::MissingOption => Refusal::missing_option("a"),
            Reason::InvalidPoint => Refusal::invalid_point("a", "b"),
            Reason::InvalidSelector => Refusal::invalid_selector("a", "b", "c"),
            Reason::NamesNothing => Refusal::names_nothing("a", "b", "c"),
            Reason::HoldsUnits => Refusal::holds_units("a", "b"),
            Reason::HoldsMissing => Refusal::holds_missing("a", "b"),
            Reason::NoSuchRevision => Refusal::no_such_revision("a", "b", "c"),
            Reason::ShallowHistory => Refusal::shallow_history("a", "b", "c"),
            Reason::MissingObjects => Refusal::missing_objects("a", "b", "c", "d"),
            Reason::InvalidPath => Refusal::invalid_path("a", "b", "c", "d", "e"),
            Reason::NoDefaultBase => Refusal::no_default_base("a", "b"),
            Reason::NoMergeBase => Refusal::no_merge_base("a", "b", "c"),
            Reason::NoContractFile => Refusal::no_contract_file("a", "b"),
            Reason::InvalidContractFile => Refusal::invalid_contract_file("a", "b"),
            Reason::TwoConfigurations => Refusal::two_configurations("a"),
            Reason::InvalidConfiguration => Refusal::invalid_configuration("a", "b", Some(3)),
            Reason::UnknownKey => Refusal::unknown_key("a", "b", "c", 3),
            Reason::UnreadChange => Refusal::unread_change("a", &["b".to_owned()], 3),
            Reason::UnwritableOutput => Refusal::unwritable_output("a", "b"),
            Reason::OutsideSuite => Refusal::outside_suite("a", "b", "c"),
            Reason::UnreadFile => Refusal::unread_file("a", "b"),
            Reason::AlreadyDeclared => Refusal::already_declared("a", 3, "c"),
            Reason::OutputExists => Refusal::output_exists("a"),
            Reason::NoConfiguration => Refusal::no_configuration("a"),
            Reason::NothingToFreeze => Refusal::nothing_to_freeze("a", Shown::of(Vec::new())),
        };

        let keys: Vec<&str> = refusal.details().keys().map(String::as_str).collect();
        let declared: Vec<&str> = reason.details().iter().map(|(key, _)| *key).collect();
        assert_eq!(keys, declared, "{reason:?}");
        assert_eq!(refusal.details().values().next().unwrap(), "a");
        assert_eq!(refusal.known(), Some(reason));
        assert_eq!(
            (refusal.code(), refusal.message(), refusal.fix()),
            (reason.code(), reason.message(), reason.fix())
        );
    }
}

/// A refusal's fix names the roots that find every root package as the whole line to write, in place of the one that the configuration states where it states one, and asks for them, quoting none, where they are none, hold a character that a shell or a sentence could read, or are too long.
///
/// Scenario: the refusal of a file of contracts is given the roots `.` and `backend`; one of 126 characters, whose text with its quotes is 128; none; `my app`; `a"b`; and one of 127; each where the configuration states no `roots` and where it states them.
///
/// Expected behavior:
/// - the first fix says to write `roots = [".", "backend"]` at the head of the configuration, or in place of the `roots` that it holds, and that of 126 characters holds its own;
/// - each other fix is one and the same, which says that one folder may not be enough and quotes no root: it says to write first the roots that `ordy profile` lists, or to keep those that the configuration holds.
#[test]
fn a_fix_names_the_roots_that_find_every_root_package_where_they_are_safe_to_quote() {
    let fix = |roots: &[&str], stated: bool| {
        let roots: Vec<String> = roots.iter().map(|root| (*root).to_owned()).collect();
        let refusal = Refusal::invalid_contract_file("a", "b");
        let refusal = if stated {
            refusal.replacing_roots(&roots)
        } else {
            refusal.naming_roots(&roots)
        };
        refusal.fix().to_owned()
    };
    let (most, more) = ("a".repeat(126), "a".repeat(127));

    let named = "Write `roots = [\".\", \"backend\"]` at the head of the configuration at the repository's top, an `ordy.toml` where none stands, and ask again: every root package is found so.";
    let replaced = "Write `roots = [\".\", \"backend\"]` in place of the `roots` of the configuration at the repository's top, and ask again: every root package is found so.";
    let asked = "Write in `roots`, at the head of the configuration at the repository's top, an `ordy.toml` where none stands, the roots that `ordy profile` lists under `roots.used`, then each folder that the root packages are imported from, and ask again: one folder may not be enough.";
    let kept = "Write in the `roots` of the configuration at the repository's top, after those that it holds, each folder that the root packages are imported from, and ask again: one folder may not be enough.";
    for (stated, named, asked) in [(false, named, asked), (true, replaced, kept)] {
        assert_eq!(fix(&[".", "backend"], stated), named);
        assert!(fix(&[&most], stated).contains(&most));
        for unnamed in [&[][..], &["my app"], &["a\"b"], &[&more]] {
            assert_eq!(fix(unnamed, stated), asked, "{unnamed:?}");
        }
    }
}

/// Every text of the registry is a full sentence that says none of the words a message never says, and no fix repeats its message.
///
/// Scenario: the message, the fix and the meaning of each key of every reason, and the meaning of every code and every exit class, are read.
///
/// Expected behavior:
/// - each begins with a capital letter and ends with a full stop;
/// - none holds "please", "sorry", "illegal", "bad", "soon", "new" or "currently" as a word;
/// - no reason's fix holds its message, and no message its fix.
#[test]
fn every_text_of_the_registry_is_a_full_sentence_and_no_fix_repeats_its_message() {
    let mut texts: Vec<&str> = Vec::new();
    for reason in Reason::ALL {
        texts.extend([reason.message(), reason.fix()]);
        texts.extend(reason.details().iter().map(|(_, meaning)| *meaning));
        assert!(!reason.fix().contains(reason.message()), "{reason:?}");
        assert!(!reason.message().contains(reason.fix()), "{reason:?}");
    }
    texts.extend(Code::ALL.iter().map(|code| code.meaning()));
    texts.extend(ExitClass::ALL.iter().map(|class| class.meaning()));

    for text in texts {
        assert!(text.starts_with(char::is_uppercase), "{text}");
        assert!(text.ends_with('.'), "{text}");
        let lower = text.to_lowercase();
        let said: Vec<&str> = lower
            .split(|character: char| !character.is_alphabetic())
            .filter(|word| NEVER_SAID.contains(word))
            .collect();
        assert_eq!(said, Vec::<&str>::new(), "{text}");
    }
}

/// No fix names a branch by its own name, which the history may not hold.
///
/// Scenario: the fix of every reason is read, and each name after a `/` taken up to its first character that is no letter.
///
/// Expected behavior:
/// - none of those names is `main`, `master` or `dev`, the names of the branches that a next action offers where the history holds them.
#[test]
fn no_fix_names_a_branch_by_its_own_name() {
    for reason in Reason::ALL {
        let named: Vec<&str> = reason
            .fix()
            .split('/')
            .skip(1)
            .map(|after| {
                let end = after.find(|character: char| !character.is_alphabetic());
                after.get(..end.unwrap_or(after.len())).unwrap_or_default()
            })
            .filter(|name| ["main", "master", "dev"].contains(name))
            .collect();
        assert_eq!(named, Vec::<&str>::new(), "{reason:?}");
    }
}
