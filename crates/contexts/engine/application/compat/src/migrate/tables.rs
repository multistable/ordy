// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tables of units that a migration writes at the top: a unit of its own at a folder or a module, or a match of units, each open, with the layers and the exhaustive set that a contract gives it, and their words.

use declarations::Value;
use graph::Selector;

use super::drafts::{Match, Unit};
use super::sets::{keyed, texts};
use super::written::{STATEMENT, Writer};

impl Writer<'_> {
    /// Writes the match of units `held` at the top, whose units' names open
    /// with `prefix`.
    pub(super) fn matched(&mut self, held: &Match, prefix: &str) {
        let matched = Selector::written_path(&held.path());
        let mut entries = vec![
            ("match", Value::Text(matched)),
            ("name", Value::Text(held.named(prefix))),
        ];
        entries.extend(self.held(&held.unit));
        self.file(None).0.add("units", entries);
    }

    /// Writes the unit at `path` at the top: its match, from the top, so
    /// that no path reads as a word of a selector, and its name where the
    /// path's last part is not.
    pub(super) fn unit(&mut self, path: &str, unit: &Unit) {
        let name = self.settings.names.of((None, path), &[]);
        let matched = Selector::written_path(path);
        let mut entries = vec![("match", Value::Text(matched))];
        if path.rsplit('/').next() != Some(name.as_str()) {
            entries.push(("name", Value::Text(name)));
        }
        entries.extend(self.held(unit));
        self.file(None).0.add("units", entries);
    }

    /// Returns what a table of units says of `unit`: that it is open, its
    /// layers and its exhaustive set, with their words.
    fn held(&self, unit: &Unit) -> Vec<(&'static str, Value)> {
        let mut entries = vec![("open", Value::Boolean(true))];
        let layered = !unit.layers.is_empty();
        if layered {
            let levels = unit.layers.iter().map(|(paths, independent)| {
                let level = match (paths.as_slice(), independent) {
                    ([one], _) => Value::Text(one.clone()),
                    (_, true) => texts(paths),
                    (_, false) => keyed(vec![("open", texts(paths))]),
                };
                (0, level)
            });
            entries.push(("layers", Value::List(levels.collect())));
            let when = Value::Text(self.settings.when.clone());
            entries.push(("when", keyed(vec![("layers", when)])));
            let mechanisms = texts(&[STATEMENT.to_owned()]);
            entries.push(("mechanisms", keyed(vec![("layers", mechanisms)])));
            entries.push(("possible", Value::Text("hold".to_owned())));
        }
        if let Some(except) = &unit.exhaustive {
            let exhaustive = if except.is_empty() {
                Value::Boolean(true)
            } else {
                keyed(vec![("except", texts(except))])
            };
            entries.push(("exhaustive", exhaustive));
        }
        let kinds = [
            layered.then_some("layers"),
            unit.exhaustive.as_ref().map(|_| "exhaustive"),
        ];
        let (why, fix) = &unit.words;
        for (key, words) in [("why", why), ("fix", fix)] {
            let Some(words) = words else {
                continue;
            };
            let each = kinds.iter().flatten();
            let each: Vec<_> = each
                .map(|kind| (*kind, Value::Text(words.clone())))
                .collect();
            if !each.is_empty() {
                entries.push((key, keyed(each)));
            }
        }
        entries
    }
}
