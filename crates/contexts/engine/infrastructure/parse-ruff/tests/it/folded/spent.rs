// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an argument is once its file's fuel is spent: any string where its
//! form, or every binding of the name that it is, makes it a `str`, so
//! that a call that names modules only by a string is kept and read as
//! unresolved; and not kept where it may be no string.

use facts::{Callee, Facts, Values};

use crate::given::read;

/// The loops whose folding spends a small file's fuel before its calls'
/// arguments are folded: ten packages by ten modules, each way six parts.
const SPENT: &str = "from consts import M\nfrom unittest import mock\nA = (\"app.p0\", \"app.p1\", \"app.p2\", \"app.p3\", \"app.p4\", \"app.p5\", \"app.p6\", \"app.p7\", \"app.p8\", \"app.p9\")\nB = (\"m0\", \"m1\", \"m2\", \"m3\", \"m4\", \"m5\", \"m6\", \"m7\", \"m8\", \"m9\")\nfor a in A:\n    for b in B:\n        x = f\"{a}.{b}.{a}.{b}.{a}.{b}\"\n";

/// Returns the facts of a file of `SPENT`, then `bound` at the top, then a
/// function that calls `mock.patch.dict(<given>, {})`.
fn past_the_fuel(bound: &str, given: &str) -> Facts {
    read(&format!(
        "{SPENT}{bound}def run():\n    mock.patch.dict({given}, {{}})\n"
    ))
}

/// Returns each call of `facts` as its callee and its value.
fn calls(facts: &Facts) -> Vec<(Callee, &Values)> {
    facts
        .calls
        .iter()
        .map(|call| (call.callee, &call.value))
        .collect()
}

/// Past the fuel, `patch.dict` given `+`, `%`, `.format` or `.join` on a string, `str(…)`, a conditional of two strings, or a name that the file binds to a string alone is kept as `resolve_name` of any string; given a name bound to a number, or to a string and to a call, or an attribute, it is not kept.
///
/// Scenario: a file whose loops spend its fuel, which imports `M` from `consts`, calls `mock.patch.dict` in a function, given in turn `"app." + M`, `"app.%s" % M`, `"app.{}".format(M)`, `".".join(("app", M))`, `str(M)`, `"app.a" if M else "app.b"`, `CONF` where `CONF = "app.settings.CONF"` and `CONF = f"app.{M}.CONF"` stand at the top; then `NUMBER` where `NUMBER = 5` does, `MIXED` where `MIXED = "app.a"` and `MIXED = make()` do, and `os.environ`.
///
/// Expected behavior:
/// - each of the first eight is kept once, as `resolve_name` of any string;
/// - none of the last three is kept.
#[test]
fn past_the_fuel_each_form_that_makes_a_string_and_a_name_bound_to_one_is_any_string() {
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };
    let strings = [
        ("", "\"app.\" + M"),
        ("", "\"app.%s\" % M"),
        ("", "\"app.{}\".format(M)"),
        ("", "\".\".join((\"app\", M))"),
        ("", "str(M)"),
        ("", "\"app.a\" if M else \"app.b\""),
        ("CONF = \"app.settings.CONF\"\n", "CONF"),
        ("CONF = f\"app.{M}.CONF\"\n", "CONF"),
    ];
    let others = [
        ("NUMBER = 5\n", "NUMBER"),
        ("MIXED = \"app.a\"\nMIXED = make()\n", "MIXED"),
        ("", "os.environ"),
    ];

    let kept: Vec<Facts> = strings
        .iter()
        .map(|(bound, given)| past_the_fuel(bound, given))
        .collect();
    let refused: Vec<Facts> = others
        .iter()
        .map(|(bound, given)| past_the_fuel(bound, given))
        .collect();

    for (facts, (_, given)) in kept.iter().zip(strings) {
        assert_eq!(calls(facts), [(Callee::ResolveName, &any)], "{given}");
    }
    let none: [(Callee, &Values); 0] = [];
    for (facts, (_, given)) in refused.iter().zip(others) {
        assert_eq!(calls(facts), none, "{given}");
    }
}

/// Past the fuel, a loop's name is a `str` where every item that it reads is one, so that `patch.dict` given it is kept, as `resolve_name` of any string.
///
/// Scenario: a file whose loops spend its fuel calls, in a function, `mock.patch.dict(t, {})` in a loop over `(f"app.{M}.CONF",)` as `t`; another, over `(f"app.{M}.CONF", 5)`.
///
/// Expected behavior:
/// - the first is kept as `resolve_name` of any string;
/// - the second, one of whose items may be no string, is not kept.
#[test]
fn past_the_fuel_a_loop_s_name_whose_every_item_is_a_string_is_one() {
    let looped = |items: &str| {
        read(&format!(
            "{SPENT}def run():\n    for t in ({items},):\n        mock.patch.dict(t, {{}})\n"
        ))
    };
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };

    let strings = looped("f\"app.{M}.CONF\"");
    let mixed = looped("f\"app.{M}.CONF\", 5");

    let none: [(Callee, &Values); 0] = [];
    assert_eq!(calls(&strings), [(Callee::ResolveName, &any)]);
    assert_eq!(calls(&mixed), none);
}

/// Past the fuel, a name met again while its own bindings are read is no `str`, and each name is read once: a name bound to itself joined to itself ends at once.
///
/// Scenario: a file whose loops spend its fuel binds `S = "app"` and then `S = S + S`, and calls `mock.patch.dict(S, {})` in a function; the file is read on a thread of its own, given ten seconds.
///
/// Expected behavior:
/// - the reading ends within the ten seconds;
/// - the call is not kept, `S` being no `str` by what this reading follows.
#[test]
fn past_the_fuel_a_name_met_again_is_no_string_and_the_reading_ends_at_once() {
    let text = format!("{SPENT}S = \"app\"\nS = S + S\ndef run():\n    mock.patch.dict(S, {{}})\n");
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let facts = read(&text);
        let kept: Vec<Callee> = facts.calls.iter().map(|call| call.callee).collect();
        let _ = sender.send(kept);
    });

    let kept = receiver.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(kept, Ok(Vec::new()));
}

/// Past the fuel, which names are a `str` is solved for the names together, so that the answer does not depend on the order in which they are met: a name bound to another that is bound to it joined to a string is one, read first or second.
///
/// Scenario: four files whose loops spend their fuel each bind `mod = "app"`, `name = mod` and `mod = name + ".x"`, and in a function call `mock.patch.dict` given `mod if M else name`, `name if M else mod`, and in a loop over `(mod, name)` and over `(name, mod)` as `t`, given `t`.
///
/// Expected behavior:
/// - each of the four calls is kept as `resolve_name` of any string.
#[test]
fn past_the_fuel_names_bound_to_each_other_are_strings_whatever_the_order_of_reading() {
    let bound = "mod = \"app\"\nname = mod\nmod = name + \".x\"\n";
    let looped = |items: &str| {
        read(&format!(
            "{SPENT}{bound}def run():\n    for t in ({items}):\n        mock.patch.dict(t, {{}})\n"
        ))
    };
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };

    let read_first = past_the_fuel(bound, "mod if M else name");
    let read_second = past_the_fuel(bound, "name if M else mod");
    let looped_first = looped("mod, name");
    let looped_second = looped("name, mod");

    for facts in [&read_first, &read_second, &looped_first, &looped_second] {
        assert_eq!(calls(facts), [(Callee::ResolveName, &any)]);
    }
}

/// Past the fuel, a name is read as each scope that may bind it binds it: a class's body that binds `CONF` to what is no `str` makes its own read of `CONF` none, though the module binds it to one.
///
/// Scenario: a file whose loops spend its fuel binds `CONF = "app.settings"`, calls `mock.patch.dict(CONF, {})` in a function, and in a class's body binds `CONF = make()` and calls `mock.patch.dict(CONF, {})`.
///
/// Expected behavior:
/// - the function's call is kept as `resolve_name` of any string;
/// - the class's call, whose `CONF` is the body's or the module's, is not kept.
#[test]
fn past_the_fuel_a_name_is_read_as_each_scope_that_binds_it_binds_it() {
    let text = format!(
        "{SPENT}CONF = \"app.settings\"\ndef run():\n    mock.patch.dict(CONF, {{}})\nclass K:\n    CONF = make()\n    mock.patch.dict(CONF, {{}})\n"
    );
    let any = Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };

    let facts = read(&text);

    assert_eq!(calls(&facts), [(Callee::ResolveName, &any)]);
}
