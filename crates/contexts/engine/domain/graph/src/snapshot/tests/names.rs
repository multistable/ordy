// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sections of the names and of the outside held to what a reader trusts: what dotted names give and each file's module name, the external packages with the edges into them, and the missing imports, each fault planted in the small graph's snapshot and sealed again.

use super::planted::Change::{Byte, Clear, Cut, Pop, Push, Set};
use super::planted::{Planted, assert_each_is_refused, opened};
use super::sample::{NONE, Parts};
use crate::Section::{
    ExternalLines, ExternalLoads, ExternalNameOffsets, ExternalNameText, ExternalOffsets,
    ExternalTargets, FileModules, MissingLines, MissingLoads, MissingNameOffsets, MissingNameText,
    MissingOffsets, ModuleFiles, ModuleNameOffsets, ModuleNameText,
};
use crate::{Builder, Fault, Graph, Head, Kind, Loads, OpenError, Snapshot};

/// A count of the names or of the outside that does not agree with those beside it is refused as miscounted.
///
/// Scenario: the members are 13 changes of the small graph's sections, each sealed again: one number removed from the files' module names, from what the dotted names give, from the files' edges into external packages and from the files' missing imports; the offsets of the dotted names, of the import roots and of the missing imports' names left empty; one hop word removed from the edges into external packages, and from the missing imports; and one line removed from the edges into external packages and from the missing imports, and one added to each.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Miscounted`, at the section that it shortened or lengthened.
#[test]
fn a_count_of_the_names_or_of_the_outside_that_does_not_agree_is_refused_as_miscounted() {
    let planted: [Planted; 13] = [
        (
            "one file's module name fewer",
            &[Pop(FileModules)],
            FileModules,
        ),
        (
            "no dotted name's offset",
            &[Clear(ModuleNameOffsets)],
            ModuleNameOffsets,
        ),
        ("one thing given fewer", &[Pop(ModuleFiles)], ModuleFiles),
        (
            "one file's external edges fewer",
            &[Pop(ExternalOffsets)],
            ExternalOffsets,
        ),
        (
            "one file's missing imports fewer",
            &[Pop(MissingOffsets)],
            MissingOffsets,
        ),
        (
            "no import root's offset",
            &[Clear(ExternalNameOffsets)],
            ExternalNameOffsets,
        ),
        (
            "one external hop word fewer",
            &[Cut(ExternalLoads, 2)],
            ExternalLoads,
        ),
        (
            "no missing name's offset",
            &[Clear(MissingNameOffsets)],
            MissingNameOffsets,
        ),
        (
            "one missing hop word fewer",
            &[Cut(MissingLoads, 1)],
            MissingLoads,
        ),
        (
            "one external line fewer",
            &[Pop(ExternalLines)],
            ExternalLines,
        ),
        ("one missing line fewer", &[Pop(MissingLines)], MissingLines),
        (
            "one external line more",
            &[Push(ExternalLines, 8)],
            ExternalLines,
        ),
        (
            "one missing line more",
            &[Push(MissingLines, 8)],
            MissingLines,
        ),
    ];

    assert_each_is_refused(Fault::Miscounted, &planted);
}

/// Offsets of the names or of the outside that end elsewhere than their items are refused.
///
/// Scenario: the members are 5 changes of the small graph, each sealed again: the last number of each of five sections of offsets made one less than where its items end: the dotted names, the import roots, the files' edges into external packages, the missing imports' names, and the files' missing imports.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Offsets`, at the section that it changed.
#[test]
fn offsets_of_the_names_or_of_the_outside_that_end_elsewhere_are_refused() {
    let planted: [Planted; 5] = [
        (
            "the dotted names'",
            &[Set(ModuleNameOffsets, 3, 8)],
            ModuleNameOffsets,
        ),
        (
            "the import roots'",
            &[Set(ExternalNameOffsets, 2, 10)],
            ExternalNameOffsets,
        ),
        (
            "the files' external edges'",
            &[Set(ExternalOffsets, 3, 2)],
            ExternalOffsets,
        ),
        (
            "the missing names'",
            &[Set(MissingNameOffsets, 2, 15)],
            MissingNameOffsets,
        ),
        (
            "the files' missing imports'",
            &[Set(MissingOffsets, 3, 1)],
            MissingOffsets,
        ),
    ];

    assert_each_is_refused(Fault::Offsets, &planted);
}

/// An import root or a missing import's name that is not UTF-8 is refused.
///
/// Scenario: the members are 2 changes of the small graph, each sealed again: the first byte of the import roots and of the missing imports' names made `ff`, a byte that no UTF-8 text holds.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `NotUtf8`, at the section of the texts that it changed.
#[test]
fn an_import_root_or_a_missing_name_that_is_not_utf_8_is_refused() {
    let planted: [Planted; 2] = [
        (
            "an import root",
            &[Byte(ExternalNameText, 0, 0xFF)],
            ExternalNameText,
        ),
        (
            "a missing name",
            &[Byte(MissingNameText, 0, 0xFF)],
            MissingNameText,
        ),
    ];

    assert_each_is_refused(Fault::NotUtf8, &planted);
}

/// What stands in an order among the names and the outside, out of it or there twice, is refused.
///
/// Scenario: the members are 8 changes of the small graph, each sealed again: the first dotted name, `a`, made `q`, after the second; the first import root, `httpx`, made `zttpx`, after the second; the two edges of `t.py` into external packages swapped, and the second made the first again; the two missing imports of `a.py`, of one name at import and later, swapped, and the second made the first again; and the same two changes once the two missing imports are those of `t.py`, the last file.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - the snapshot whose two missing imports are the last file's, in their order, opens;
/// - each change is refused as `Unsorted`: at the dotted names, at the import roots, at the packages of the edges, or at the missing imports' names' offsets.
#[test]
fn what_stands_in_an_order_among_the_names_and_the_outside_is_refused_out_of_it() {
    let planted: [Planted; 8] = [
        (
            "the names `q`, `pkg`",
            &[Byte(ModuleNameText, 0, b'q')],
            ModuleNameText,
        ),
        (
            "the roots `zttpx`, `pytest`",
            &[Byte(ExternalNameText, 0, b'z')],
            ExternalNameText,
        ),
        (
            "a file's external edges falling",
            &[Set(ExternalTargets, 1, 1), Set(ExternalTargets, 2, 0)],
            ExternalTargets,
        ),
        (
            "an external edge twice",
            &[Set(ExternalTargets, 2, 0), Byte(ExternalLoads, 2, 6)],
            ExternalTargets,
        ),
        (
            "a file's missing imports falling",
            &[Byte(MissingLoads, 0, 1), Byte(MissingLoads, 1, 0)],
            MissingNameOffsets,
        ),
        (
            "a missing import twice",
            &[Byte(MissingLoads, 1, 0)],
            MissingNameOffsets,
        ),
        (
            "the last file's missing imports falling",
            &[
                Set(MissingOffsets, 1, 0),
                Set(MissingOffsets, 2, 0),
                Byte(MissingLoads, 0, 1),
                Byte(MissingLoads, 1, 0),
            ],
            MissingNameOffsets,
        ),
        (
            "a missing import of the last file twice",
            &[
                Set(MissingOffsets, 1, 0),
                Set(MissingOffsets, 2, 0),
                Byte(MissingLoads, 1, 0),
            ],
            MissingNameOffsets,
        ),
    ];

    let last_file = [Set(MissingOffsets, 1, 0), Set(MissingOffsets, 2, 0)];
    assert_eq!(opened(&last_file), Ok(()));
    assert_each_is_refused(Fault::Unsorted, &planted);
}

/// A hop word of the outside that is none, and a number that names no file or no package, are refused.
///
/// Scenario: the members are 5 changes of the small graph, of 3 files and 2 external packages, each sealed again: the byte of the first edge into an external package made 12, the hop word 3, which stands for none, by an import statement, and made 3, at import by the means 3, which stands for none; the hop word of the second missing import made 3; what the first dotted name gives made 3, the first number past the files; and the package of the first edge made 2, the first past the packages.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each hop word and the means is refused as `Unknown`, at the hop words that it changed;
/// - each number is refused as `OutOfRange`, at the section that it changed.
#[test]
fn a_hop_word_that_is_none_and_a_number_that_names_nothing_are_refused_in_the_outside() {
    let unknown: [Planted; 3] = [
        (
            "an external hop word of 3, by a statement",
            &[Byte(ExternalLoads, 0, 12)],
            ExternalLoads,
        ),
        (
            "an external edge at import, by a means of 3",
            &[Byte(ExternalLoads, 0, 3)],
            ExternalLoads,
        ),
        (
            "a missing hop word of 3",
            &[Byte(MissingLoads, 1, 3)],
            MissingLoads,
        ),
    ];
    let stray: [Planted; 2] = [
        (
            "a name that gives the file 3",
            &[Set(ModuleFiles, 0, 3)],
            ModuleFiles,
        ),
        (
            "an edge into the package 2",
            &[Set(ExternalTargets, 0, 2)],
            ExternalTargets,
        ),
    ];

    assert_each_is_refused(Fault::Unknown, &unknown);
    assert_each_is_refused(Fault::OutOfRange, &stray);
}

/// A module name that is past the names is refused as unpaired, and a file with no module name is not.
///
/// Scenario: the module name of `a.py` in the small graph, of 3 dotted names, is made the number 3, the first past the names, and the snapshot is sealed again. Then it is made none, though `a` gives the file still.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - the number past the names is refused as `Unpaired`, at the files' module names;
/// - the snapshot whose first file has no module name opens.
#[test]
fn a_module_name_that_is_past_the_names_is_refused_and_a_file_with_none_is_not() {
    let planted: [Planted; 1] = [(
        "a number past the names",
        &[Set(FileModules, 0, 3)],
        FileModules,
    )];

    assert_each_is_refused(Fault::Unpaired, &planted);
    assert_eq!(opened(&[Set(FileModules, 0, NONE)]), Ok(()));
}

/// An external package that no edge goes into is refused as unused.
///
/// Scenario: the one edge of the small graph into `pytest` is made to go into `httpx`, for types only, so that the edges of its file stand in their order still, and the snapshot is sealed again.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - the change is refused as `Unused`, at the import roots' offsets.
#[test]
fn an_external_package_that_no_edge_goes_into_is_refused_as_unused() {
    let planted: [Planted; 1] = [(
        "no edge into `pytest`",
        &[Set(ExternalTargets, 2, 0), Byte(ExternalLoads, 2, 8)],
        ExternalNameOffsets,
    )];

    assert_each_is_refused(Fault::Unused, &planted);
}

/// A snapshot of 65,536 external packages opens, and one of 65,537 is refused.
///
/// Scenario: a graph of one file with an edge into each of 65,536 external packages, whose import roots are the five digits `00000` to `65535`, is frozen, and its bytes are opened. Its sections are then read from its table; the import root `65536` is added after the last, with the offset where it ends, 5 bytes on; and the sections are put together and sealed again.
///
/// Expected behavior:
/// - the snapshot of 65,536 external packages opens, as a graph of 65,536 of them;
/// - the snapshot of 65,537 is refused as `Miscounted`, at the import roots' offsets.
#[test]
fn a_snapshot_of_65_536_external_packages_opens_and_one_of_65_537_is_refused() {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    for package in 0..65_536 {
        builder.external("a.py", &format!("{package:05}"), Loads::AtImport, None);
    }
    let whole = builder.freeze().unwrap().into_bytes();
    let mut parts = Parts::of_snapshot(&whole);
    parts.of(ExternalNameText).extend(b"65536");
    parts
        .of(ExternalNameOffsets)
        .extend((5 * 65_537_u32).to_le_bytes());

    let opened =
        Snapshot::open(whole).map(|snapshot| Graph::<Head>::of(&snapshot).externals().len());
    let one_more = Snapshot::open(parts.assembled()).map(|_| ());

    assert_eq!(opened, Ok(65_536));
    let refused = OpenError::Malformed {
        section: ExternalNameOffsets,
        fault: Fault::Miscounted,
    };
    assert_eq!(one_more, Err(refused));
}

/// A name of the names or of the outside that is not well made is refused, and a missing import kept as it is written is not.
///
/// Scenario: the members are 9 changes of the small graph, whose dotted names are `a`, `pkg` and `pkg.b`, whose import roots are `httpx` and `pytest`, and whose two missing imports are both `pkg.gone`, each sealed again. The dotted name `pkg.b` is made `pkh.b`. The first import root is made empty; the second is made `py.est`; and the first is made `a`. The first missing import is made empty, `pkg..one`, and `.kg..one`; it is made `a`; and the second is made `pxg.gone`. Two more changes make a missing import one as it is written: the first made `.kg.gone`; and the two made `.` and `.g.gonepkg.gone`.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - `pkh.b`, whose parent is not held, is refused as `Unparented`, at the dotted names;
/// - the empty name of an external package is refused as `EmptyPart`, `py.est`, whose first part gives nothing, as `Rootless` and `a` as `Given`, each at the external packages' names;
/// - the empty missing import, `pkg..one` and `.kg..one` are refused as `EmptyPart` and `pxg.gone` as `Rootless`, each at the missing imports' names;
/// - each of the two snapshots whose missing import is kept as it is written opens.
#[test]
fn a_name_of_the_names_or_of_the_outside_that_is_not_well_made_is_refused() {
    let refused = |fault, planted: &[Planted]| assert_each_is_refused(fault, planted);

    refused(
        Fault::Unparented,
        &[("`pkh.b`", &[Byte(ModuleNameText, 6, b'h')], ModuleNameText)],
    );
    refused(
        Fault::EmptyPart,
        &[
            (
                "an empty import root",
                &[Set(ExternalNameOffsets, 1, 0)],
                ExternalNameText,
            ),
            (
                "an empty missing import",
                &[Set(MissingNameOffsets, 1, 0)],
                MissingNameText,
            ),
            (
                "`pkg..one`",
                &[Byte(MissingNameText, 4, b'.')],
                MissingNameText,
            ),
            (
                "`.kg..one`",
                &[
                    Byte(MissingNameText, 0, b'.'),
                    Byte(MissingNameText, 4, b'.'),
                ],
                MissingNameText,
            ),
        ],
    );
    refused(
        Fault::Rootless,
        &[(
            "the external package `py.est`",
            &[Byte(ExternalNameText, 7, b'.')],
            ExternalNameText,
        )],
    );
    refused(
        Fault::Given,
        &[(
            "the import root `a`",
            &[
                Byte(ExternalNameText, 0, b'a'),
                Set(ExternalNameOffsets, 1, 1),
            ],
            ExternalNameText,
        )],
    );
    refused(
        Fault::Rootless,
        &[(
            "`pxg.gone`",
            &[Byte(MissingNameText, 9, b'x')],
            MissingNameText,
        )],
    );
    assert_eq!(opened(&[Byte(MissingNameText, 0, b'.')]), Ok(()));
    let dots_alone = [
        Byte(MissingNameText, 0, b'.'),
        Byte(MissingNameText, 1, b'.'),
        Set(MissingNameOffsets, 1, 1),
    ];
    assert_eq!(opened(&dots_alone), Ok(()));
}
