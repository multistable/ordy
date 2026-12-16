// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each `[[exceptions]]` and `[[accept]]` of a file read, its keys closed and its two ends read from the file's folder by sets that follow no edge (section 9 of `docs/spec/documents.md`).

use graph::{Position, Selector};
use rules::Place;

use crate::fault::Reason;
use crate::keys::Keyed;
use crate::read::held;
use crate::values::{At, Faults, Key};

/// The two marks of an exception.
const MARKS: &[&str] = &["design", "debt"];

/// What an exception says of the imports that it masks (16.2 of
/// `docs/spec/rules.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    /// `design`: a route that is the architecture.
    Design,
    /// `debt`: a reach that has to move.
    Debt,
}

impl Aside {
    /// Returns whether `other` sets aside what this one does: both
    /// exceptions or both accepts, in the same file, of the same rule as
    /// written, with the same two ends; their marks, owners, whys and lines
    /// aside.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        let accept = |taken: &Taken| matches!(taken, Taken::Accept { .. });
        accept(&self.taken) == accept(&other.taken)
            && self.place.file == other.place.file
            && self.rule == other.rule
            && self.from == other.from
            && self.to == other.to
    }
}

impl Mark {
    /// Returns the mark's word, as a file writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Design => "design",
            Self::Debt => "debt",
        }
    }
}

/// What a file sets aside of a rule: the imports that an exception masks,
/// or the breaches that an accept takes on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    /// An `[[exceptions]]`, with its mark.
    Exception(Mark),
    /// An `[[accept]]`, with its owner.
    Accept {
        /// Who owes what it takes on.
        owner: String,
    },
}

/// One `[[exceptions]]` or `[[accept]]` of a file: what it sets aside, the
/// rule that it names, the two ends that it names, each set read from the
/// file's folder, why, and where it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aside {
    /// What it sets aside.
    pub taken: Taken,
    /// The rule that it names, as written: its id in the root, and in a
    /// local file the id after its unit's name and `/`.
    pub rule: String,
    /// The set of the first end: the files that an import or a breach
    /// starts from.
    pub from: Selector,
    /// The set of the second end: the files, the external packages and the
    /// missing names that an import or a breach ends at.
    pub to: Selector,
    /// Why, as its author says it.
    pub why: String,
    /// Where it stands: its file, and the line of its table.
    pub place: Place,
}

/// Which end of an import or a breach a set names.
#[derive(Clone, Copy)]
enum End {
    /// The first, which holds files alone.
    From,
    /// The second, which may hold external packages and missing names too.
    To,
}

/// Returns each `[[exceptions]]` and each `[[accept]]` of `top`, the top of
/// the file at `file`, whose folder is `folder`, in the order of their lines,
/// every set read from that folder.
pub(crate) fn asides(faults: &mut Faults, top: At<'_>, (file, folder): (&str, &str)) -> Vec<Aside> {
    let mut asides = Vec::new();
    for (keyed, name) in [(Keyed::Exception, "exceptions"), (Keyed::Accept, "accept")] {
        let tables = top
            .key(name)
            .map_or_else(Vec::new, |key| faults.tables(&key));
        for (table, place) in tables.into_iter().zip(1..) {
            let at = At {
                keyed,
                template: None,
                place,
                table,
            };
            asides.extend(aside(faults, at, (file, folder)));
        }
    }
    asides.sort_by_key(|aside| aside.place.line);
    asides
}

/// Reads the `[[exceptions]]` or `[[accept]]` `at`; none where a key that it
/// needs is lacking or at fault.
fn aside(faults: &mut Faults, at: At<'_>, (file, folder): (&str, &str)) -> Option<Aside> {
    held(faults, at);
    let key = |key| at.key(key);
    let rule = key("rule").and_then(|key| faults.words(&key));
    let from = key("from").and_then(|key| ends(faults, &key, folder, End::From));
    let to = key("to").and_then(|key| ends(faults, &key, folder, End::To));
    let why = key("why").and_then(|key| faults.words(&key));
    let taken = match at.keyed {
        Keyed::Accept => Taken::Accept {
            owner: key("owner").and_then(|key| faults.words(&key))?,
        },
        Keyed::Top
        | Keyed::Forbid
        | Keyed::Acyclic
        | Keyed::Units
        | Keyed::When
        | Keyed::Mechanisms
        | Keyed::Why
        | Keyed::Fix
        | Keyed::Exhaustive
        | Keyed::Layers
        | Keyed::Levels
        | Keyed::Publishes
        | Keyed::Template
        | Keyed::Exceptions
        | Keyed::TemplateForbid
        | Keyed::TemplateAcyclic
        | Keyed::Local
        | Keyed::Exception => {
            let mark = key("mark").and_then(|key| faults.word(&key, MARKS))?;
            Taken::Exception(if mark == "debt" {
                Mark::Debt
            } else {
                Mark::Design
            })
        }
    };
    Some(Aside {
        taken,
        rule: rule?,
        from: from?,
        to: to?,
        why: why?,
        place: Place {
            file: file.to_owned(),
            line: at.table.line,
        },
    })
}

/// Returns the set of `key`, read from `folder`, where it names the end
/// `end` of an import or a breach by what follows no edge: paths, units
/// and kinds, and, of the second end, external packages and missing names
/// too; a set that follows edges, or names the member in hand, is a fault.
fn ends(faults: &mut Faults, key: &Key<'_>, folder: &str, end: End) -> Option<Selector> {
    let set = faults.selector_from(key, folder)?;
    let plain = set.positions().iter().all(|(position, _)| match position {
        Position::Path(_) | Position::Unit(_) | Position::Kind(_) => true,
        Position::External(_) | Position::Missing(_) => matches!(end, End::To),
        Position::Member | Position::Siblings | Position::Walk => false,
    });
    if plain {
        return Some(set);
    }
    let reason = Reason::Ends {
        key: key.path(),
        to: matches!(end, End::To),
    };
    faults.push(reason.at(key.entry.line));
    None
}
