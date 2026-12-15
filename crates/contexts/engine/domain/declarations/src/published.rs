// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a `[[units]]`'s `publishes` writes: its paths published to every outsider, and those published to the units or folders of a `to` alone (13.5 of `docs/spec/rules.md`, section 3 of `docs/spec/documents.md`).

use graph::Selector;

use crate::document::Value;
use crate::fault::Reason;
use crate::keys::Keyed;
use crate::units::{read_from, read_lined, read_one, shallowest};
use crate::values::{At, Faults, Key};

/// A path of a unit published to the units or folders of a `to` alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedTo {
    /// The path, as written, read from the unit.
    pub path: String,
    /// The units and folders that may name it, as written, read from the
    /// unit.
    pub to: Vec<String>,
    /// The line of the entry.
    pub line: u32,
}

/// Returns what `key`, a `publishes`, writes: its paths published to every
/// outsider, and those published to the units or folders of a `to` alone,
/// each a table of `path` and `to`; each text a set read from a unit of
/// the match whose paths are `homes`, and each of a `to` a folder's path
/// or a set of units.
pub(crate) fn published(
    faults: &mut Faults,
    key: &Key<'_>,
    place: usize,
    homes: &[String],
) -> (Vec<(u32, String)>, Vec<PublishedTo>) {
    const WANTS: &str =
        "a string, or an array whose items are strings or tables with `path` and `to`";
    let Value::List(items) = &key.entry.value else {
        return (read_lined(faults, key, homes), Vec::new());
    };
    if items.is_empty() {
        faults.push(Reason::Empty { key: key.path() }.at(key.entry.line));
    }
    let (mut publishes, mut publishes_to) = (Vec::new(), Vec::new());
    for (line, item) in items {
        match item {
            Value::Text(text) => {
                if text.is_empty() {
                    faults.push(Reason::Empty { key: key.path() }.at(*line));
                } else if read_one(faults, (key.path(), *line, text), homes) {
                    publishes.push((*line, text.clone()));
                }
            }
            Value::Table(table) => {
                let at = At {
                    keyed: Keyed::Publishes,
                    place,
                    table,
                };
                crate::read::held(faults, at);
                let path = at.key("path").and_then(|path| {
                    let text = faults.words(&path)?;
                    read_one(faults, (path.path(), path.entry.line, &text), homes).then_some(text)
                });
                let to = at.key("to").map(|to| {
                    let texts = read_from(faults, &to, homes);
                    for text in &texts {
                        if !consumers(text, homes) {
                            let reason = Reason::Consumer { text: text.clone() };
                            faults.add(Some(to), reason);
                        }
                    }
                    texts
                });
                if let (Some(path), Some(to)) = (path, to) {
                    publishes_to.push(PublishedTo {
                        path,
                        to,
                        line: *line,
                    });
                }
            }
            Value::Whole(_) | Value::Boolean(_) | Value::List(_) | Value::Other(_) => {
                faults.shape_of(key, (*line, item), WANTS);
            }
        }
    }
    (publishes, publishes_to)
}

/// Returns whether `text`, read from each of `homes`, writes the units or
/// folders that a `to` may name: a path or a glob none of whose last parts
/// is a module's file, or a set of units.
fn consumers(text: &str, homes: &[String]) -> bool {
    homes.iter().all(|home| {
        Selector::read(text, &shallowest(home)).is_ok_and(|set| {
            let file = |path: &str| {
                let ending = std::path::Path::new(path).extension();
                ending.is_some_and(|ending| {
                    ending.eq_ignore_ascii_case("py") || ending.eq_ignore_ascii_case("pyi")
                })
            };
            set.names_units() || set.glob().is_some_and(|path| !file(path))
        })
    })
}
