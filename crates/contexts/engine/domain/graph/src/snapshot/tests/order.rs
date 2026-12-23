// SPDX-License-Identifier: MIT OR Apache-2.0
//! The order in which the sections of a snapshot are held, through its last step.

use super::planted::Change::{self, Byte, Pop, Set};
use super::planted::opened;
use crate::Section::{
    ExternalLoads, ExternalNameOffsets, ExternalNameText, ExternalTargets, FileModules, FileUnits,
    Kinds, LabelOffsets, MissingLoads, MissingNameText, ModuleFiles, ModuleNameText, RowManners,
    RowTargets, TargetFiles, TargetOffsets, UnitNameOffsets, UnitNameText,
};
use crate::{Fault, OpenError, Section};

/// The steps of the order, in turn: what plants a step's fault in the
/// small graph, and the section and the fault that it is refused with.
const STEPS: [(&[Change], Section, Fault); 20] = [
    (&[Pop(FileUnits)], FileUnits, Fault::Miscounted),
    (
        &[Set(UnitNameOffsets, 2, 5)],
        UnitNameOffsets,
        Fault::Offsets,
    ),
    (
        &[Byte(UnitNameText, 0, b'p')],
        UnitNameText,
        Fault::Unsorted,
    ),
    (&[Byte(Kinds, 0, 2)], Kinds, Fault::Unknown),
    (&[Set(TargetFiles, 0, 3)], TargetFiles, Fault::OutOfRange),
    (&[Set(RowTargets, 0, 2)], RowTargets, Fault::OutOfRange),
    (
        &[Set(RowTargets, 3, 0x8000_0000)],
        TargetOffsets,
        Fault::Unused,
    ),
    (&[Set(RowManners, 0, 0x0000_0100)], RowTargets, Fault::Twice),
    (
        &[Set(RowManners, 1, 0x0000_0101)],
        LabelOffsets,
        Fault::Unused,
    ),
    (&[Set(FileUnits, 0, 1)], FileUnits, Fault::Unpaired),
    (
        &[Byte(ModuleNameText, 8, b'.')],
        ModuleNameText,
        Fault::EmptyPart,
    ),
    (
        &[Byte(ModuleNameText, 6, b'h')],
        ModuleNameText,
        Fault::Unparented,
    ),
    (&[Set(ModuleFiles, 0, 3)], ModuleFiles, Fault::OutOfRange),
    (&[Set(FileModules, 2, 0)], FileModules, Fault::Unpaired),
    (
        &[Byte(ExternalNameText, 7, b'.')],
        ExternalNameText,
        Fault::Rootless,
    ),
    (
        &[
            Byte(ExternalNameText, 0, b'a'),
            Set(ExternalNameOffsets, 1, 1),
        ],
        ExternalNameText,
        Fault::Given,
    ),
    (
        &[Set(ExternalTargets, 2, 0), Byte(ExternalLoads, 2, 8)],
        ExternalNameOffsets,
        Fault::Unused,
    ),
    (
        &[Byte(MissingNameText, 4, b'.')],
        MissingNameText,
        Fault::EmptyPart,
    ),
    (
        &[Byte(MissingNameText, 9, b'x')],
        MissingNameText,
        Fault::Rootless,
    ),
    (&[Byte(MissingLoads, 0, 3)], MissingLoads, Fault::Unknown),
];

/// The sections are held in one order, through its last step.
///
/// Scenario: the members are 20 snapshots of the small graph, each sealed again. The first holds one fault for each of the 20 steps of the order: a count, offsets, a text out of its order, a kind, a set's file, a row's target set, a set of no row, an edge in two rows, a label of no row, a file's unit, a dotted name with an empty part, a dotted name whose parent is not held, what a dotted name gives, a file's module name, an external package's name of two parts whose first gives nothing, an import root that gives something, an external package of no edge, a missing import's name with an empty part, one whose first part gives nothing, and a missing import's hop word. Each next one holds one fault fewer, the fault that the one before it was refused for.
///
/// Expected behavior:
/// - the 20 snapshots are refused, in turn, as `Miscounted` at the files' units, `Offsets` at the units' names' offsets, `Unsorted` at the units' names, `Unknown` at the kinds, `OutOfRange` at the sets' files, `OutOfRange` at the rows' targets, `Unused` at the sets' offsets, `Twice` at the rows' targets, `Unused` at the labels' offsets, `Unpaired` at the files' units, `EmptyPart` and then `Unparented` at the dotted names, `OutOfRange` at what the dotted names give, `Unpaired` at the files' module names, `Rootless` and then `Given` at the external packages' names, `Unused` at the import roots' offsets, `EmptyPart` and then `Rootless` at the missing imports' names, and `Unknown` at the missing imports' hop words.
#[test]
fn the_sections_are_held_in_one_order_through_its_last_step() {
    for (first, (_, section, fault)) in STEPS.iter().enumerate() {
        let changes: Vec<Change> = STEPS[first..]
            .iter()
            .flat_map(|(changes, _, _)| changes.iter().copied())
            .collect();
        let refused = OpenError::Malformed {
            section: *section,
            fault: *fault,
        };
        assert_eq!(opened(&changes), Err(refused), "from step {first}");
    }
}
