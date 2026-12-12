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
