// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a check refuses the change: each rule as its mode says, and what of a declared rule matches nothing, whatever its mode (5.1 of `docs/spec/check.md`).

use graph::Certainty;
use rules::{Declaration, Mode, Place, Unmatched};

use super::named::{changed, forbid};
use crate::check::Wrong;

/// The three modes that a rule may state.
const MODES: [Mode; 3] = [Mode::Report, Mode::Hold, Mode::HoldPossible];

/// Returns a forbid in `mode`, declared by no file, of `a.py` naming `to`, or, where `to` is none, one whose subject holds missing names, which is judged on no graph.
fn in_mode(mode: Mode, to: Option<&str>) -> Declaration {
    Declaration {
        mode,
        ..forbid("shop/rule".to_owned(), "a.py", to)
    }
}

/// Whether a rule refuses the change follows its mode: in `report` never; in `hold` by a new certain breach or by not being judged; and, where it holds its possible breaches too, by a new possible one as well, which the check counts among its new breaches in each mode.
///
/// Scenario: a forbid of `a.py` naming `c.py`, judged alone, in each of the three modes, on a change that adds to `a.py` an import of `c.py`, certain and then possible; and the same rule in each mode with its subject holding missing names, judged on no graph.
///
/// Expected behavior:
/// - on the certain import, `hold` and `hold` with its possible breaches refuse the change, and `report` does not;
/// - on the possible import, only the rule that holds its possible breaches refuses it, and in each mode the rule counts one new breach, possible and not certain, and so do the totals;
/// - judged on no graph, each refuses it but `report`.
#[test]
fn a_rule_refuses_the_change_as_its_mode_says() {
    let ruled = |added, to| MODES.map(|mode| changed(&[in_mode(mode, to)], added));
    let refused = |added, to| ruled(added, to).map(|said| said.refuses);
    let possible = ruled(Certainty::Possible, Some("c.py"));

    assert_eq!(
        refused(Certainty::Certain, Some("c.py")),
        [false, true, true]
    );
    assert_eq!(
        possible.each_ref().map(|said| said.refuses),
        [false, false, true]
    );
    for said in &possible {
        let [rule] = &said.rules[..] else {
            panic!("one rule: {:?}", said.rules);
        };
        let counted = (rule.new.certain, rule.new.possible, said.totals.new);
        assert_eq!(counted, (0, 1, 1));
    }
    assert_eq!(refused(Certainty::Certain, None), [false, true, true]);
}

/// What of a declared rule matches nothing refuses the change whatever the rule's mode, and a rule that no file declares has nothing of it found.
///
/// Scenario: a forbid in `report` of `a.py` naming `z.py`, which no file is, judged on a change that adds to `a.py` an import of `c.py`: declared at line 3 of `ordy.toml`, and then declared by no file.
///
/// Expected behavior:
/// - declared, its path `z.py` matches nothing, said at its rule's place, and the check refuses the change;
/// - declared by no file, nothing is found, and the check refuses nothing.
#[test]
fn what_of_a_declared_rule_matches_nothing_refuses_the_change_in_any_mode() {
    let place = Place {
        file: "ordy.toml".to_owned(),
        line: 3,
    };
    let rule = |place: Option<Place>| Declaration {
        place,
        ..in_mode(Mode::Report, Some("z.py"))
    };

    let declared = changed(&[rule(Some(place.clone()))], Certainty::Certain);
    let undeclared = changed(&[rule(None)], Certainty::Certain);

    let found: Vec<(&Wrong, &Place)> = declared
        .declarations
        .iter()
        .map(|found| (&found.what, &found.place))
        .collect();
    let unmatched = Wrong::Unmatched(Unmatched::Path("z.py".to_owned()));
    assert_eq!(found, [(&unmatched, &place)]);
    assert!(declared.refuses);
    assert_eq!(
        (undeclared.declarations.len(), undeclared.refuses),
        (0, false)
    );
}
