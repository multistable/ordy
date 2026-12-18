// SPDX-License-Identifier: MIT OR Apache-2.0
//! One import statement as the recorded text spells it, which is as Python writes it: `import a.b`, `from a.b import c`, `from ..a import c` and `from a import *`.

use std::num::NonZeroU32;

use crate::written::{Imported, Origin};

/// Returns whether `name` is a dotted name of parts that hold no space
/// and no dot.
fn dotted(name: &str) -> bool {
    name.split('.')
        .all(|part| !part.is_empty() && !part.contains(char::is_whitespace))
}

/// Returns the origin that `written` spells after `from`: a dotted name,
/// or dots with a dotted name after them or none.
fn origin(written: &str) -> Option<Origin> {
    let module = written.trim_start_matches('.');
    let dots = written.len().checked_sub(module.len())?;
    if !module.is_empty() && !dotted(module) {
        return None;
    }
    let Some(level) = u32::try_from(dots).ok().and_then(NonZeroU32::new) else {
        return (!module.is_empty()).then(|| Origin::Absolute {
            module: module.to_owned(),
        });
    };
    Some(Origin::Relative {
        level,
        module: (!module.is_empty()).then(|| module.to_owned()),
    })
}

/// Returns the import that `written` spells, or none where it spells no
/// statement of the three forms.
pub(super) fn read(written: &str) -> Option<Imported> {
    let words: Vec<&str> = written.split(' ').collect();
    match words.as_slice() {
        ["import", module] if dotted(module) => Some(Imported::Module {
            module: (*module).to_owned(),
        }),
        ["from", from, "import", "*"] => Some(Imported::Star {
            origin: origin(from)?,
        }),
        ["from", from, "import", name] if dotted(name) && !name.contains('.') => {
            Some(Imported::Name {
                origin: origin(from)?,
                name: (*name).to_owned(),
            })
        }
        _ => None,
    }
}

/// Returns `origin` as it is written after `from`.
fn after_from(origin: &Origin) -> String {
    match origin {
        Origin::Absolute { module } => module.clone(),
        Origin::Relative { level, module } => {
            let dots = usize::try_from(level.get()).unwrap_or(usize::MAX);
            format!("{}{}", ".".repeat(dots), module.as_deref().unwrap_or(""))
        }
    }
}

/// Returns `imported` as the text spells it, and as Python writes it.
pub(super) fn written(imported: &Imported) -> String {
    match imported {
        Imported::Module { module } => format!("import {module}"),
        Imported::Name { origin, name } => format!("from {} import {name}", after_from(origin)),
        Imported::Star { origin } => format!("from {} import *", after_from(origin)),
    }
}

/// Returns the missing import's name that 2.27 keeps for `imported` where
/// its level names nothing: the dots, the module written after them, and
/// the name imported; none for a statement with no level.
pub(super) fn by_its_dots(imported: &Imported) -> Option<String> {
    let (origin, name) = match imported {
        Imported::Module { .. } => return None,
        Imported::Name { origin, name } => (origin, Some(name)),
        Imported::Star { origin } => (origin, None),
    };
    let Origin::Relative { module, .. } = origin else {
        return None;
    };
    let from = after_from(origin);
    Some(match (module, name) {
        (_, None) => from,
        (None, Some(name)) => format!("{from}{name}"),
        (Some(_), Some(name)) => format!("{from}.{name}"),
    })
}
