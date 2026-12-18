// SPDX-License-Identifier: MIT OR Apache-2.0
//! The first minute of the case `docs/spec/cases/u01-first-hour.md`: its second layer run by the program over the history that it states, each line's exit held, and the line's new and owed breaches held to the first layer's judgment of the head; and the configuration that its last line drafts, checked.

use toml::de::DeTable;

use super::{asked, fingerprints, recorded};
use crate::profile::fresh;
use crate::stated::{answered, at, block, made, tables, text};

use super::drafted::drafted;

/// The case, as the tree holds it.
const CASE: &str = include_str!("../../../../../../docs/spec/cases/u01-first-hour.md");

/// The rule whose breaches the first layer judges on the head.
const CYCLE: &str = "ordy/no-cycle-at-import";

/// The pairs of files of a rule's breaches, each by its two files.
type Pairs = Vec<Vec<String>>;

/// Returns the pairs that the first layer judges new on the head, and those it judges owed, each by its two files.
fn judged(layer: &DeTable<'_>) -> Result<(Pairs, Pairs), String> {
    let (mut new, mut owed) = (Vec::new(), Vec::new());
    for judgment in tables(at(layer, "judged")?)? {
        if text(at(judgment, "rule")?)? != CYCLE || text(at(judgment, "on")?)? != "head" {
            continue;
        }
        for breach in tables(at(judgment, "breaches")?)? {
            let pair = vec![
                text(at(breach, "first")?)?.to_owned(),
                text(at(breach, "second")?)?.to_owned(),
            ];
            match text(at(breach, "state")?)? {
                "new" => new.push(pair),
                _ => owed.push(pair),
            }
        }
    }
    Ok((new, owed))
}

/// Each line of the case's first minute exits as the case states, over the history that it states, and the program's new and owed breaches are the first layer's.
///
/// Scenario: the case's second layer is read: its history, one commit that `HEAD` and `origin/main` name, `refs/remotes/origin/HEAD` pointing at `origin/main`, made with `git`, and its tree written over it as the working tree; each of its command lines is run by the program, by the words that the case states, in that repository.
///
/// Expected behavior:
/// - the second layer waits for no section of a page;
/// - each line exits as the case states, `4` of the checks and `0` of the draft;
/// - the line of `ordy check` is a result whose new breaches of `ordy/no-cycle-at-import` are the pairs that the first layer judges new on the head, and whose owed breaches are those it judges owed, and the rendering of `--human` names each file of each new pair;
/// - the new breach's cause is the one import that `wallet.py` adds, of `vouchers.py`;
/// - `ordy/no-missing-import` is kept, with nothing new or owed, and no missing import left undecided;
/// - the draft holds the seven units that the case names, whose `reads` hold nine entries and whose `publishes` hold seven, in `ordy.toml`;
/// - a check after it holds fourteen rules more, each kept, and finds the breaches that the first one found.
#[test]
fn each_line_of_the_first_minute_exits_as_the_case_states_and_its_breaches_are_the_first_layer_s() {
    let (first, second) = (block(CASE, "toml layer-1"), block(CASE, "toml layer-2"));
    let first = DeTable::parse(&first).unwrap();
    let second = DeTable::parse(&second).unwrap();
    let layer = second.get_ref();
    let history = at(layer, "history").unwrap().as_table().unwrap();
    let (folder, home) = fresh("first-hour").unwrap();
    let made = made((&folder, &home), history, at(layer, "tree").unwrap()).unwrap();
    let (new, owed) = judged(first.get_ref()).unwrap();

    let (wrong, answered) = answered((&folder, &home), layer).unwrap();
    let after = asked(&folder, &home, &["check"]).unwrap();

    assert!(made.iter().all(|made| *made), "{made:?}");
    let waits = at(layer, "waits_for").unwrap().as_array();
    assert!(waits.is_some_and(|waits| waits.is_empty()));
    assert_eq!(wrong, Vec::<String>::new());
    let printed = |asked: &[&str]| {
        let (_, printed) = answered.iter().find(|(words, _)| *words == asked).unwrap();
        printed
    };
    let record = recorded(printed(&["check"])).unwrap();
    assert_eq!(fingerprints(&record), (new.clone(), owed.clone()));
    let units = "cart invoice ledger report totals vouchers wallet";
    let file = Some("ordy.toml".to_owned());
    assert_eq!(
        drafted(printed(&["init"])),
        (file, units.to_owned(), [9, 7])
    );
    let after = recorded(&after).unwrap();
    assert_eq!(fingerprints(&after), (new.clone(), owed));
    let kept = after.rules.items().iter().filter(|rule| {
        let drafted = !rule.id.starts_with("ordy/");
        drafted && rule.verdict == formats::Verdict::Kept
    });
    assert_eq!((kept.count(), after.rules.items().len()), (14, 16));
    let missing = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "ordy/no-missing-import")
        .unwrap();
    assert_eq!(missing.verdict, formats::Verdict::Kept);
    let counts = missing.counts.as_ref().unwrap();
    let new_and_owed = (
        counts.new.certain + counts.new.possible,
        counts.owed.certain + counts.owed.possible,
    );
    assert_eq!(new_and_owed, (0, 0));
    assert_eq!(
        missing.undecided.as_ref().map(|undecided| undecided.total),
        Some(0)
    );
    let caused: Vec<Vec<(&str, &str)>> = record
        .findings
        .items()
        .iter()
        .map(|found| {
            let places = found.cause.iter().flatten();
            let hops = places.filter_map(|place| found.chain.get(usize::try_from(*place).ok()?));
            hops.map(|hop| (hop.file.as_str(), hop.imports.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(caused, [[("shop/wallet.py", "shop/vouchers.py")]]);
    let rendered = String::from_utf8_lossy(&printed(&["check", "--human"]).stdout).into_owned();
    let named = new
        .iter()
        .flatten()
        .all(|file| rendered.contains(file.as_str()));
    assert!(named, "{rendered}");
}
