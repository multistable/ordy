// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exceptions and accepts drawn beside a root of [`units_document`](super::units_document) and the local files of [`locals`](super::locals), from a stream of their own, so that what those draw stays as it was: each naming a rule that its file may set aside, one that it may not, or none, with ends of every shape that a file may write, and now and then a fault.

use crate::declarations::{Table, Value};

use super::super::random::Random;
use super::documents::lined;
use super::matched::{one, some, table, text};

/// The rules that a local file's exceptions and accepts name: those that a
/// template gives and a local file declares, by their ids, a unit's
/// structural rules, one of a layer, and one that no rule has.
const LOCAL_RULES: [&str; 12] = [
    "out-of-domain",
    "out-of-domain",
    "no-infra",
    "no-infra",
    "apart",
    "apart",
    "reads",
    "publishes",
    "layers/domain",
    "levels",
    "ghost",
    "shop/reads",
];

/// The rules that the root's name: units' rules by their ids, of drawn
/// units' names, and one that no rule has.
const ROOT_RULES: [&str; 8] = [
    "shop/reads",
    "shop/publishes",
    "sales/levels",
    "shop/levels",
    "sales/out-of-domain",
    "shop/domain/reads",
    "b/reads",
    "ghost",
];

/// The ends that the root's draw, read from the top.
const ROOT_ENDS: [&str; 7] = [
    "src/shop",
    "src/sales/domain",
    "//lib",
    "src/kernel",
    "src/shop/api union src/shop/domain",
    "kind:source",
    "ghost",
];

/// The ends that a local file's draw, read from its folder.
const ENDS: [&str; 8] = [
    ".",
    "domain",
    "..",
    "//lib",
    "//src/kernel",
    "api union domain",
    "kind:source",
    "ghost",
];

/// Which file exceptions and accepts are drawn for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Beside {
    /// The root, whose texts are read from the top.
    Root,
    /// A local file, whose texts are read from its folder.
    Local,
}

/// Which table is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// An `[[exceptions]]`.
    Exception,
    /// An `[[accept]]`.
    Accept,
}

/// Returns `table`, a root or a local file's top as `of` says, lined, with
/// one to four exceptions and accepts after its entries, under `exceptions`
/// and under `accept`, each a list of tables: each naming a rule that its
/// file may set aside, one that it may not, or none, with ends of every
/// shape.
#[must_use]
pub fn beside(random: &mut Random, table: &Table, of: Beside) -> Table {
    let mut beside = table.clone();
    beside
        .entries
        .extend(
            asides(random, of)
                .into_iter()
                .map(|(key, value)| crate::declarations::Entry {
                    key: key.to_owned(),
                    line: 0,
                    value,
                }),
        );
    lined(&beside)
}

/// Returns the entries of one to four exceptions and accepts, each drawn
/// as [`aside`] draws it, for the file that `of` says: under
/// `exceptions` and under `accept`, each a list of tables.
fn asides(random: &mut Random, of: Beside) -> Vec<(&'static str, Value)> {
    let mut exceptions = Vec::new();
    let mut accepts = Vec::new();
    for _ in 0..=random.below(4) {
        if random.one_in(3) {
            accepts.push((0, Value::Table(aside(random, of, Kind::Accept))));
        } else {
            exceptions.push((0, Value::Table(aside(random, of, Kind::Exception))));
        }
    }
    let mut entries = Vec::new();
    if !exceptions.is_empty() {
        entries.push(("exceptions", Value::List(exceptions)));
    }
    if !accepts.is_empty() {
        entries.push(("accept", Value::List(accepts)));
    }
    entries
}

/// Returns one `[[exceptions]]` or one `[[accept]]`, as `kind` says: a rule of the root's or of a local file's, ends of every
/// shape, an external package or a missing name as the second now and then,
/// and, in a local file, once in a while an end that follows edges, a text
/// that writes no selector, a mark that is none, or a key that is lacking
/// or unknown.
fn aside(random: &mut Random, of: Beside, kind: Kind) -> crate::declarations::Table {
    let root = of == Beside::Root;
    let exception = kind == Kind::Exception;
    let rules: &[&str] = if root { &ROOT_RULES } else { &LOCAL_RULES };
    let drawn: &[&str] = if root { &ROOT_ENDS } else { &ENDS };
    let ends: Vec<Value> = drawn.iter().map(|end| text(end)).collect();
    let mut to = some(random, &ends);
    if random.one_in(5) {
        to = one(
            random,
            &["ext:httpx", "missing:gone", "ext:httpx union domain"],
        );
    }
    let mut from = some(random, &ends);
    // A fault of the root refuses the whole configuration, so that faults
    // are drawn in local files alone, where they refuse one file.
    let faults = if root { 0 } else { 100 };
    if random.one_in(faults) {
        from = one(random, &["reach(.)", "self", "ext:httpx", "("]);
    }
    if random.one_in(faults) {
        to = one(random, &["importers(.)", "siblings(self)", "(", ""]);
    }
    let mut entries = vec![("rule", one(random, rules)), ("from", from), ("to", to)];
    if exception {
        let marks = if random.one_in(faults) {
            &["design", "debt", "maybe"][..]
        } else {
            &["design", "debt"][..]
        };
        entries.push(("mark", one(random, marks)));
    }
    entries.push(("why", text("It is the architecture.")));
    if !exception {
        entries.push(("owner", one(random, &["team-a", "team-b"])));
    }
    if random.one_in(faults) {
        let at = random.below(entries.len());
        entries.remove(at);
    }
    if random.one_in(faults) {
        entries.push(("ruel", text("x")));
    }
    table(entries)
}
