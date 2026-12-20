// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rows of the tables that stand within a `[[units]]` or a template, whose keys the page states in the row of the key that holds each, and those of an exception and an accept (sections 3 and 9 of `docs/spec/documents.md`).

use super::rows::{Holds, KeyRow, LABELS, POINTS, may, must};

/// The point of each of a unit's structural rules of order.
pub(super) const WHEN: &[KeyRow] = &[
    may("layers", POINTS, "a point: what the rules of layers count"),
    may("levels", POINTS, "a point: what the rules of levels count"),
];

/// The mechanisms that each of a unit's structural rules follows.
pub(super) const MECHANISMS: &[KeyRow] = &[
    may(
        "layers",
        LABELS,
        "an array of labels: the mechanisms that the rules of layers follow",
    ),
    may(
        "levels",
        LABELS,
        "an array of labels: the mechanisms that the rules of levels follow",
    ),
    may(
        "reads",
        LABELS,
        "an array of labels: the mechanisms that the rule of what the unit reads follows",
    ),
    may(
        "publishes",
        LABELS,
        "an array of labels: the mechanisms that the rule of what the unit publishes follows",
    ),
];

/// The words of each of a unit's structural rules, and of what is not
/// exhaustive: the keys of its `why` and of its `fix`.
pub(super) const WORDS: &[KeyRow] = &[
    may(
        "reads",
        Holds::Words,
        "a text: the words of the rule of what the unit reads, and of its findings",
    ),
    may(
        "publishes",
        Holds::Words,
        "a text: the words of the rule of what the unit publishes, and of its findings",
    ),
    may(
        "layers",
        Holds::Words,
        "a text: the words of the rules of layers, and of their findings",
    ),
    may(
        "levels",
        Holds::Words,
        "a text: the words of the rules of levels, and of their findings",
    ),
    may(
        "exhaustive",
        Holds::Words,
        "a text: the words of the finding of a child of the unit that no layer holds",
    ),
];

/// The children that an exhaustive unit excepts.
pub(super) const EXCEPT: &[KeyRow] = &[must(
    "except",
    Holds::Texts,
    "the children of the unit that need no layer, each spelled as a layer is, a module with no `.py`",
)];

/// The peers of a level of `layers` that may load each other.
pub(super) const PEERS: &[KeyRow] = &[must(
    "open",
    Holds::Texts,
    "paths inside the unit: peers that may load each other",
)];

/// The peers of a level of `levels` that may load each other.
pub(super) const PEER_UNITS: &[KeyRow] = &[must(
    "open",
    Holds::Texts,
    "units of the match by their names: peers that may load each other",
)];

/// What a unit publishes to some alone.
pub(super) const PUBLISHES: &[KeyRow] = &[
    must(
        "path",
        Holds::Words,
        "a set, read from the unit's folder: what of the unit those of `to` alone may name",
    ),
    must(
        "to",
        Holds::Texts,
        "a set, or an array of them, read from the unit's folder: the units or folders that may name it",
    ),
];

/// The limit of each of a template's structural rules.
pub(super) const LIMITS: &[KeyRow] = &[
    may(
        "reads",
        Holds::Limit,
        "a whole number, 0 or more: the most exceptions that each unit's rule of what it reads may have",
    ),
    may(
        "publishes",
        Holds::Limit,
        "a whole number, 0 or more: the most exceptions that each unit's rule of what it publishes may have",
    ),
    may(
        "layers",
        Holds::Limit,
        "a whole number, 0 or more: the most exceptions that each unit's rule of layers may have",
    ),
];

/// The rule that an exception or an accept sets aside, and its two ends.
pub(super) const ENDS: &[KeyRow] = &[
    must(
        "rule",
        Holds::Words,
        "a text: the id of the rule that it sets aside, in the root the rule's whole id, and in a local file its id after the name of the file's unit and `/`, as `names-no-http` or `layers/domain`",
    ),
    must(
        "from",
        Holds::Texts,
        "a set (section 4), read from the file's folder: the first end, the files that an import or a breach starts from",
    ),
    must(
        "to",
        Holds::Texts,
        "a set, read from the file's folder: the second end, the files, external packages and missing names that an import or a breach ends at",
    ),
];

/// The key by which an earlier file told design from debt.
pub(super) const MARK: &[KeyRow] = &[may(
    "mark",
    Holds::Refused,
    "refused: an exception is design, and debt is an `[[accept]]` (9.3)",
)];

/// Why an exception or an accept stands.
pub(super) const WHY: &[KeyRow] = &[must("why", Holds::Words, "a text: why")];

/// Who answers for an accept.
pub(super) const OWNER: &[KeyRow] = &[must(
    "owner",
    Holds::Words,
    "a text: who owes the breaches that it takes on",
)];
