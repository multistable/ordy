// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the rest of a snapshot to what a reader will trust: what each dotted name gives and each file's module name among them, the edges into external packages, and the missing imports.
//!
//! The checks run in that order, after those of `check.rs`, and none
//! allocates: the one list that is kept, the external packages in use, is
//! a fixed array of bits on the stack.

use super::check::{bounded, ordered, refused, rising};
use super::error::{Fault, OpenError};
use super::layout::EXTERNALS;
use super::layout::{NONE, Section};
use super::read::Texts;
use super::read::{Sections, between, place};
use crate::edge::{Loads, entry_of};
use crate::graph::Fails;
use crate::name::{after_dots, first_part, is_dotted, is_missing_name, is_one_part, parent};

/// Holds the sections of `sections` that `check.rs` leaves, for a snapshot
/// of `files` files.
///
/// # Errors
///
/// Returns [`OpenError::Malformed`] with the first section, in the order
/// of the checks, that holds what the layout does not admit.
pub(super) fn checked(sections: &Sections<'_>, files: usize) -> Result<(), OpenError> {
    named(sections, files)?;
    entering(sections, files)?;
    missing(sections)
}

/// Holds the names: the dotted names stand in order, each one or more
/// parts joined by dots, and each once for each file that it gives, by
/// the files' order, or once with none, for a package with no file; each
/// file is one of the snapshot; and each file's module name is one of the
/// names that give it.
fn named(sections: &Sections<'_>, files: usize) -> Result<(), OpenError> {
    let text = Section::ModuleNameText;
    let count = bounded(sections, Section::ModuleNameOffsets)?;
    let gives = sections.numbers(Section::ModuleFiles);
    if gives.len() != count {
        return Err(refused(Section::ModuleFiles, Fault::Miscounted));
    }
    let offsets = sections.numbers(Section::ModuleNameOffsets);
    rising(
        Section::ModuleNameOffsets,
        offsets,
        sections.bytes(text).len(),
    )?;
    let names = sections.texts(Section::ModuleNameOffsets, text);
    paired(names, gives)?;
    if (0..names.len()).any(|at| !names.text(at).is_some_and(is_dotted)) {
        return Err(refused(text, Fault::EmptyPart));
    }
    let orphan = |name: &str| parent(name).is_some_and(|parent| names.find(parent).is_none());
    if (0..names.len()).any(|at| names.text(at).is_some_and(orphan)) {
        return Err(refused(text, Fault::Unparented));
    }
    if gives
        .iter()
        .map(|file| file.get())
        .any(|file| file != NONE && place(file) >= files)
    {
        return Err(refused(Section::ModuleFiles, Fault::OutOfRange));
    }
    for (file, module) in sections.numbers(Section::FileModules).iter().enumerate() {
        let module = module.get();
        let holder = gives.get(place(module)).map(|file| place(file.get()));
        if module != NONE && holder != Some(file) {
            return Err(refused(Section::FileModules, Fault::Unpaired));
        }
    }
    Ok(())
}

/// Returns `Ok` where the dotted `names` stand in order, each UTF-8, and a
/// name that stands twice gives a file each time, the files of one name
/// in their order, none twice: so a name gives its files, or a package
/// with no file, and never both.
fn paired(
    names: Texts<'_>,
    gives: &[zerocopy::byteorder::little_endian::U32],
) -> Result<(), OpenError> {
    let text = Section::ModuleNameText;
    let mut before: Option<(&[u8], u32)> = None;
    for (at, file) in gives.iter().enumerate() {
        let name = names.bytes(at).ok_or(refused(text, Fault::Offsets))?;
        if std::str::from_utf8(name).is_err() {
            return Err(refused(text, Fault::NotUtf8));
        }
        let here = (name, file.get());
        if before.is_some_and(|before| before.0 > name) {
            return Err(refused(text, Fault::Unsorted));
        }
        if before.is_some_and(|before| before.0 == name && (before.1 >= here.1 || here.1 == NONE)) {
            return Err(refused(Section::ModuleFiles, Fault::Unsorted));
        }
        before = Some(here);
    }
    Ok(())
}

/// Holds the external packages and the edges into them: the packages'
/// names stand in order, none twice, each no dotted name of the snapshot,
/// of one part, or of several parts of which the first is one; each
/// file's edges go into packages of the snapshot, by
/// their package, then their hop word and then their means, none twice,
/// with a line or none for each; and each package has an edge into it.
fn entering(sections: &Sections<'_>, files: usize) -> Result<(), OpenError> {
    let text = Section::ExternalNameText;
    let packages = bounded(sections, Section::ExternalNameOffsets)?;
    if packages > EXTERNALS {
        return Err(refused(Section::ExternalNameOffsets, Fault::Miscounted));
    }
    let targets = sections.numbers(Section::ExternalTargets);
    let loads = sections.bytes(Section::ExternalLoads);
    if loads.len() != targets.len() {
        return Err(refused(Section::ExternalLoads, Fault::Miscounted));
    }
    if sections.numbers(Section::ExternalLines).len() != targets.len() {
        return Err(refused(Section::ExternalLines, Fault::Miscounted));
    }
    let names = sections.numbers(Section::ExternalNameOffsets);
    rising(
        Section::ExternalNameOffsets,
        names,
        sections.bytes(text).len(),
    )?;
    let roots = sections.texts(Section::ExternalNameOffsets, text);
    ordered(text, roots)?;
    let given = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
    let any =
        |holds: &dyn Fn(&str) -> bool| (0..packages).any(|at| roots.text(at).is_some_and(holds));
    if any(&|name| !is_dotted(name)) {
        return Err(refused(text, Fault::EmptyPart));
    }
    if any(&|name| !is_one_part(name) && given.find(first_part(name)).is_none()) {
        return Err(refused(text, Fault::Rootless));
    }
    if any(&|name| given.find(name).is_some()) {
        return Err(refused(text, Fault::Given));
    }
    let offsets = sections.numbers(Section::ExternalOffsets);
    rising(Section::ExternalOffsets, offsets, targets.len())?;
    let mut entered = [0_u64; EXTERNALS / 64];
    for file in 0..files {
        let range = between(offsets, file).unwrap_or_default();
        let of_file = targets.get(range.clone()).unwrap_or_default();
        let their_loads = loads.get(range).unwrap_or_default();
        let mut before = None;
        for (package, byte) in of_file.iter().zip(their_loads) {
            let package = place(package.get());
            if package >= packages {
                return Err(refused(Section::ExternalTargets, Fault::OutOfRange));
            }
            if entry_of(*byte).is_none() {
                return Err(refused(Section::ExternalLoads, Fault::Unknown));
            }
            if before.is_some_and(|before| before >= (package, *byte)) {
                return Err(refused(Section::ExternalTargets, Fault::Unsorted));
            }
            before = Some((package, *byte));
            if let Some(bits) = entered.get_mut(package / 64) {
                *bits |= 1 << (package % 64);
            }
        }
    }
    let unused = (0..packages).any(|package| {
        entered
            .get(package / 64)
            .is_none_or(|bits| bits & (1 << (package % 64)) == 0)
    });
    if unused {
        return Err(refused(Section::ExternalNameOffsets, Fault::Unused));
    }
    Ok(())
}

/// Holds the missing imports: each name is UTF-8 and well made, dots
/// alone or a dotted name, with dots before it or none; the first part
/// of a name from the top is a dotted name of the snapshot;
/// each hop word is one, and each has a line or none; each byte of how
/// it fails is one that [`Fails::byte`] gives; and each file's
/// stand by their name and then their hop word, none twice.
fn missing(sections: &Sections<'_>) -> Result<(), OpenError> {
    let text = Section::MissingNameText;
    let count = bounded(sections, Section::MissingNameOffsets)?;
    let loads = sections.bytes(Section::MissingLoads);
    if loads.len() != count {
        return Err(refused(Section::MissingLoads, Fault::Miscounted));
    }
    if sections.numbers(Section::MissingLines).len() != count {
        return Err(refused(Section::MissingLines, Fault::Miscounted));
    }
    let fails = sections.bytes(Section::MissingFails);
    if fails.len() != count {
        return Err(refused(Section::MissingFails, Fault::Miscounted));
    }
    let name_offsets = sections.numbers(Section::MissingNameOffsets);
    rising(
        Section::MissingNameOffsets,
        name_offsets,
        sections.bytes(text).len(),
    )?;
    let offsets = sections.numbers(Section::MissingOffsets);
    rising(Section::MissingOffsets, offsets, count)?;
    let names = sections.texts(Section::MissingNameOffsets, text);
    if (0..count).any(|at| names.text(at).is_none()) {
        return Err(refused(text, Fault::NotUtf8));
    }
    let given = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
    let any = |holds: &dyn Fn(&str) -> bool| (0..count).any(|at| names.text(at).is_some_and(holds));
    let from_the_top = |name: &str| !after_dots(name).1;
    if any(&|name| !is_missing_name(name)) {
        return Err(refused(text, Fault::EmptyPart));
    }
    if any(&|name| from_the_top(name) && given.find(first_part(name)).is_none()) {
        return Err(refused(text, Fault::Rootless));
    }
    if loads.iter().any(|byte| Loads::of(*byte).is_none()) {
        return Err(refused(Section::MissingLoads, Fault::Unknown));
    }
    if fails.iter().any(|byte| Fails::of(*byte).is_none()) {
        return Err(refused(Section::MissingFails, Fault::Unknown));
    }
    for file in 0..offsets.len().saturating_sub(1) {
        let mut before = None;
        for at in between(offsets, file).unwrap_or_default() {
            let here = (names.bytes(at), loads.get(at));
            if before.is_some_and(|before| before >= here) {
                return Err(refused(Section::MissingNameOffsets, Fault::Unsorted));
            }
            before = Some(here);
        }
    }
    Ok(())
}
