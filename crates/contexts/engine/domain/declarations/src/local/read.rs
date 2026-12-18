// SPDX-License-Identifier: MIT OR Apache-2.0
//! A local file's document read into what it declares: its grants and its rules, each text read from its folder, its keys closed and those that stand in the root alone refused (section 8 of `docs/spec/documents.md`).

use rules::Place;

use crate::aside::{Aside, asides};
use crate::document::Table;
use crate::fault::{Fault, Reason};
use crate::keys::Keyed;
use crate::published::{PublishedTo, published};
use crate::read::{VERSION, held};
use crate::templates::{Given, given};
use crate::units::read_lined;
use crate::values::{At, Faults};

/// What a local file declares: its path and its folder, the texts of its
/// grants with their lines, and its rules, each read from its folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    /// The file's path from the codebase's top.
    pub file: String,
    /// Its folder's path from the top.
    pub folder: String,
    /// The texts of its `reads`, each with its line.
    pub reads: Vec<(u32, String)>,
    /// The texts of its `publishes`, each with its line.
    pub publishes: Vec<(u32, String)>,
    /// Its entries of `publishes` with a `to`.
    pub publishes_to: Vec<PublishedTo>,
    /// Its rules, `[[forbid]]` and `[[acyclic]]`, in the order of their
    /// lines, each made for its unit as a template's rule is.
    pub given: Vec<Given>,
    /// Its exceptions and accepts, in the order of their lines, each set
    /// read from its folder (section 16 of `docs/spec/rules.md`).
    pub asides: Vec<Aside>,
}

impl Local {
    /// Returns where the file stands: its path, at its first line.
    #[must_use]
    pub fn place(&self) -> Place {
        Place {
            file: self.file.clone(),
            line: 1,
        }
    }

    /// Returns how many grants it states: each text of its `reads` and of
    /// its `publishes`, and each entry with a `to`.
    #[must_use]
    pub fn grants(&self) -> usize {
        self.reads.len() + self.publishes.len() + self.publishes_to.len()
    }
}

/// Returns the folder of `file`, a path from the codebase's top: all but
/// its last part, the empty path at the top.
#[must_use]
pub fn folder_of(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Returns what `document`, the top of the local file at `file`, a path
/// from the codebase's top beneath it, declares: its keys closed, those
/// that stand in the root alone refused, and every text read from its
/// folder (section 8 of `docs/spec/documents.md`).
///
/// # Errors
///
/// The [`Fault`] that refuses it: its first unknown key, else the fault on
/// its first line that holds one.
pub fn read_local(document: &Table, file: &str) -> Result<Local, Fault> {
    let folder = folder_of(file).to_owned();
    let homes = vec![folder.clone()];
    let mut faults = Faults::default();
    let at = At {
        keyed: Keyed::Local,
        template: None,
        place: 0,
        table: document,
    };
    held(&mut faults, at);
    let key = |key| at.key(key);
    if let Some(stated) = key("format_version").and_then(|key| faults.whole(&key))
        && stated != VERSION
    {
        faults.add(key("format_version"), Reason::Version { stated });
    }
    let reads = key("reads").map_or_else(Vec::new, |key| read_lined(&mut faults, &key, &homes));
    let (publishes, publishes_to) = key("publishes").map_or_else(Default::default, |key| {
        published(&mut faults, &key, at, &homes)
    });
    let given = given(&mut faults, at, file, &homes);
    let asides = asides(&mut faults, at, (file, &folder));
    match faults.first() {
        Some(fault) => Err(fault),
        None => Ok(Local {
            file: file.to_owned(),
            folder,
            reads,
            publishes,
            publishes_to,
            given,
            asides,
        }),
    }
}
