// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a profile: it ignores a field that it does not know, and refuses a version that it does not know and a profile that does not hold together.

use std::collections::BTreeSet;
use std::fmt;

use serde_json::{Map, Value};

use super::imports::imports;
use super::links;
use super::listed::Listed;
use super::parts::roots;
use super::result::{
    Cycles, Files, LeftOut, PROFILE_VERSION, Possible, Profile, Revision, Unread, WHEN,
};
use super::typical;
use super::unresolved;
use crate::PROGRAM;
use crate::version::reads_as;

/// Why a value was not read as a profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// The value is JSON and not an object.
    NotAnObject,
    /// The profile's `format_version` is not the one this reader reads; it holds what the profile gave, as JSON, or `nothing`.
    UnknownVersion(String),
    /// A field is missing, or does not hold what the format gives it.
    Field {
        /// The field, by its path in the profile.
        field: &'static str,
        /// What the reader expected there, in plain words.
        expected: &'static str,
    },
}

impl fmt::Display for ProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnObject => write!(
                formatter,
                "The value is JSON and not an object. Give the reader the `result` of `profile`."
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The profile states `format_version` {found}, and this reader reads version {PROFILE_VERSION}. Read the profile with a reader of its own version."
            ),
            Self::Field { field, expected } => write!(
                formatter,
                "The profile's `{field}` is not {expected}. Give the reader a profile of version {PROFILE_VERSION}."
            ),
        }
    }
}

impl std::error::Error for ProfileError {}

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
pub(super) const fn refuse(field: &'static str, expected: &'static str) -> ProfileError {
    ProfileError::Field { field, expected }
}

/// Returns the object at `key` of `fields`.
pub(crate) fn object<'v>(
    fields: &'v Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<&'v Map<String, Value>, ProfileError> {
    fields
        .get(key)
        .and_then(Value::as_object)
        .ok_or(refuse(field, "an object"))
}

/// Returns the whole number at `key` of `fields`, which is not negative.
pub(crate) fn count(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<u64, ProfileError> {
    fields
        .get(key)
        .and_then(Value::as_u64)
        .ok_or(refuse(field, "a whole number that is not negative"))
}

/// Returns the files that `part` names, held together: its `count`, its `total`, its `truncated` and its `files`.
pub(crate) fn listed(
    part: &Map<String, Value>,
    field: &'static str,
) -> Result<Listed, ProfileError> {
    let expected = "`count`, how many paths `files` names, the lesser of `total` and 100; `total`, how many files there are; `truncated`, whether `total` is more than `count`; and `files`, the paths in their order, each once and none empty";
    let refused = || refuse(field, expected);
    let whole = |key: &str| part.get(key).and_then(Value::as_u64).ok_or_else(refused);
    let files = part
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(|path| path.as_str().map(str::to_owned))
        .collect::<Option<Vec<String>>>()
        .ok_or_else(refused)?;
    let truncated = part
        .get("truncated")
        .and_then(Value::as_bool)
        .ok_or_else(refused)?;
    Listed::read(whole("count")?, whole("total")?, files)
        .filter(|listed| listed.truncated() == truncated)
        .ok_or_else(refused)
}

/// Returns what `fields` say wrote the profile: the program's name, one space, and a version that is not empty and holds no space.
fn producer(fields: &Map<String, Value>) -> Result<String, ProfileError> {
    let expected = "the program's name, one space, and a version that is not empty and holds no space, as `ordy 0.1.0`";
    fields
        .get("producer")
        .and_then(Value::as_str)
        .filter(|stated| {
            stated
                .strip_prefix(PROGRAM)
                .and_then(|rest| rest.strip_prefix(' '))
                .is_some_and(|version| !version.is_empty() && !version.contains(' '))
        })
        .map(str::to_owned)
        .ok_or(refuse("producer", expected))
}

/// Returns which state of the files `fields` say was read: the one whose key the object under `revision` holds, and it alone.
fn revision(fields: &Map<String, Value>) -> Result<Revision, ProfileError> {
    let expected = "one object whose one key is `working`, with an object, or `fixed`, with an object whose `id` is a text that is not empty";
    let refused = || refuse("revision", expected);
    let stated = fields
        .get("revision")
        .and_then(Value::as_object)
        .ok_or_else(refused)?;
    let fixed = stated.get(Revision::FIXED);
    let working = stated.get(Revision::WORKING);
    match (fixed, working) {
        (Some(Value::Object(fixed)), None) => fixed
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(|id| Revision::Fixed { id: id.to_owned() })
            .ok_or_else(refused),
        (None, Some(Value::Object(_))) => Ok(Revision::Working),
        (None | Some(_), None | Some(_)) => Err(refused()),
    }
}

/// Returns what `fields` say the tree holds and the codebase leaves out: the links that are left out, each with why, and its nested trees, its environments and its files whose path is no text, each a list of entries.
fn left_out(fields: &Map<String, Value>) -> Result<LeftOut, ProfileError> {
    Ok(LeftOut {
        links: links::links(object(fields, "links", "unread.left_out.links")?)?,
        nested: listed(
            object(fields, "nested", "unread.left_out.nested")?,
            "unread.left_out.nested",
        )?,
        environments: listed(
            object(fields, "environments", "unread.left_out.environments")?,
            "unread.left_out.environments",
        )?,
        not_text: listed(
            object(fields, "not_text", "unread.left_out.not_text")?,
            "unread.left_out.not_text",
        )?,
    })
}

/// Returns how many cycles `fields` count under `field`, and the largest exactly when there is one, of 2 files or more.
fn counted(
    fields: &Map<String, Value>,
    field: &'static str,
    largest_field: &'static str,
    expected: &'static str,
) -> Result<(u64, Option<Listed>), ProfileError> {
    let count = count(fields, "count", field)?;
    let largest = match (fields.get("largest"), count) {
        (None, 0) => None,
        (Some(Value::Object(part)), 1..) => Some(
            listed(part, largest_field)
                .ok()
                .filter(|largest| largest.total() >= 2)
                .ok_or(refuse(largest_field, expected))?,
        ),
        (None | Some(_), _) => return Err(refuse(largest_field, expected)),
    };
    Ok((count, largest))
}

/// Returns the cycles that `fields` state: the point, how many, the largest exactly when there is one, and those that only possible edges close, counted alike.
pub(crate) fn cycles(fields: &Map<String, Value>) -> Result<Cycles, ProfileError> {
    if fields.get("when").and_then(Value::as_str) != Some(WHEN) {
        return Err(refuse("cycles.when", "`at-import`"));
    }
    let (count, largest) = counted(
        fields,
        "cycles.count",
        "cycles.largest",
        "an object when `cycles.count` is 1 or more, of 2 files or more, and absent when it is 0",
    )?;
    let (possible, possible_largest) = counted(
        object(fields, "possible", "cycles.possible")?,
        "cycles.possible.count",
        "cycles.possible.largest",
        "an object when `cycles.possible.count` is 1 or more, of 2 files or more, and absent when it is 0",
    )?;
    Ok(Cycles {
        count,
        largest,
        possible: Possible {
            count: possible,
            largest: possible_largest,
        },
    })
}

/// Returns whether `list` provably lacks `path`: it does not name it, and either names every file that it counts or names a later path, since it names its first paths in their order.
fn lacks(list: &Listed, path: &str) -> bool {
    let named = list.files();
    named
        .binary_search_by(|named| named.as_str().cmp(path))
        .is_err()
        && (!list.truncated() || named.last().is_some_and(|last| path < last.as_str()))
}

/// Returns whether `lists` can all be lists of the files of a graph of `files` files: none whose `total`, with the paths that the others name and that it provably lacks, is more than `files`.
fn stand_among(lists: &[&Listed], files: u128) -> bool {
    lists.iter().enumerate().all(|(place, list)| {
        let others: BTreeSet<&str> = lists
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != place)
            .flat_map(|(_, other)| other.files())
            .map(String::as_str)
            .collect();
        let lacked = others.into_iter().filter(|path| lacks(list, path)).count();
        u64::try_from(lacked)
            .is_ok_and(|lacked| u128::from(list.total()) + u128::from(lacked) <= files)
    })
}

/// Returns `profile` when its parts hold together with its files: its cycles fit its source files, it counts no more files unread than the graph holds, and its lists can all be lists of the graph's files.
///
/// Cycles share no file and each holds two at least, so the largest's
/// `total` and two files for each other cycle are no more than the source
/// files, a sum that is refused where it is past what a whole number
/// holds. A file that was not read whole is a file of the graph, as each
/// file that a list counts is: so a list's `total`, with the paths that
/// the other lists name and that it provably lacks, is no more than the
/// graph's files, which are added up with room to spare. The cycles that
/// only possible edges close fit the source files as the certain ones do,
/// and their largest is a list of the graph's files. The files at paths
/// through links are files of the graph, and so no more than it holds;
/// and each name that several files bear is borne by two of them at
/// least, a file bearing one name at most. The tests that reach a call's
/// file are test files of the graph. What was left out, the roots,
/// and each project's `pyproject.toml`, are no files of the graph, and
/// are held to no count of files.
fn coherent(profile: Profile) -> Result<Profile, ProfileError> {
    let fits = |count: u64, largest: Option<&Listed>| {
        largest.is_none_or(|largest| {
            count
                .checked_sub(1)
                .and_then(|others| others.checked_mul(2))
                .and_then(|others| largest.total().checked_add(others))
                .is_some_and(|needed| needed <= profile.files.source)
        })
    };
    if !fits(profile.cycles.count, profile.cycles.largest.as_ref()) {
        return Err(refuse(
            "cycles",
            "cycles that fit the source files: the largest's `total`, and two files for each other cycle, no more than `files.source`",
        ));
    }
    let possible = &profile.cycles.possible;
    if !fits(possible.count, possible.largest.as_ref()) {
        return Err(refuse(
            "cycles.possible",
            "cycles that fit the source files: the largest's `total`, and two files for each other cycle, no more than `files.source`",
        ));
    }
    let files = u128::from(profile.files.source) + u128::from(profile.files.test);
    let expected = "a list that counts no more files than `files` holds";
    if u128::from(profile.unread.not_admitted.total()) > files {
        return Err(refuse("unread.not_admitted", expected));
    }
    if u128::from(profile.unread.capped.total()) > files {
        return Err(refuse("unread.capped", expected));
    }
    let lists: Vec<&Listed> = profile
        .cycles
        .largest
        .iter()
        .chain(&profile.cycles.possible.largest)
        .chain([&profile.unread.not_admitted, &profile.unread.capped])
        .collect();
    if !stand_among(&lists, files) {
        return Err(refuse(
            "files",
            "as many files as each list counts with the paths that the other lists name and that it lacks, or more",
        ));
    }
    if u128::from(profile.files.through_links) > files {
        return Err(refuse(
            "files.through_links",
            "no more files at paths through links than `files.source` and `files.test` together",
        ));
    }
    if profile
        .unresolved
        .items()
        .iter()
        .any(|call| call.tests > profile.files.test)
    {
        return Err(refuse(
            "unresolved",
            "calls each reached by no more tests than `files.test` counts",
        ));
    }
    if u128::from(profile.imports.several.names) * 2 > files {
        return Err(refuse(
            "imports.several.names",
            "no more names that several files bear than half of `files.source` and `files.test` together: two files or more bear each",
        ));
    }
    Ok(profile)
}

impl Profile {
    /// Reads `result`, the result of `profile`, as a profile.
    ///
    /// A field that this version does not know is ignored, wherever it
    /// stands, so that a later writer can add one.
    ///
    /// # Errors
    ///
    /// [`ProfileError::NotAnObject`] for a value that is no object;
    /// [`ProfileError::UnknownVersion`], before any other field is read,
    /// when `format_version` is not [`PROFILE_VERSION`] in its plain
    /// spelling. Then [`ProfileError::Field`], for the first field, in the
    /// page's order, that is missing or does not hold what the page gives
    /// it:
    ///
    /// - a producer of another form, a revision that names no state or
    ///   both, and a digest that is not 64 hexadecimal digits in small
    ///   letters;
    /// - a count that is not written in its plain spelling;
    /// - a list that does not name exactly its first items, and a list of
    ///   files whose paths do not stand each once and in their order;
    /// - a root named twice, or whose `file` does not follow its source;
    /// - roots dropped out of their files' order, with no folder or file,
    ///   or judged by a path that is not under their folder;
    /// - projects passed over out of the order of their files, or without
    ///   the `detail` that their `why` calls for;
    /// - a list by project that does not hold together in itself (2.9 of
    ///   `docs/spec/profile.md`): a project that is not written as the
    ///   page writes one, projects out of their order, a later one with
    ///   no file, a project whose own roots, roots dropped or `why` do
    ///   not hold together with it, a `pyproject.toml` at a path through
    ///   a link that is given a root (2.12 there);
    /// - a list by project that contradicts the other lists of the roots
    ///   (2.10 there): a root given beside a project; a root of
    ///   `roots.used`, the roots of `roots.dropped` or a project of
    ///   `roots.passed_over` that name a listed project's file and that
    ///   this project does not hold as they are written; a project with
    ///   more roots than `roots.used` counts; totals that the projects do
    ///   not add up to; where the list names every project, an item
    ///   whose file is that of none; and, where neither that list nor
    ///   `roots.used` is truncated, roots of `roots.used` that are not
    ///   the projects' own, in the list's order; and what a truncated
    ///   list still shows (2.13 there);
    /// - packages out of their order, named twice, named by no statement
    ///   or by more statements than name any, or that do not say whether
    ///   they are of the standard library;
    /// - statements that name an external package where there is none, or
    ///   the other way about, counts of the standard library that the
    ///   packages cannot hold, and statements that write a missing import
    ///   where there is none, or the other way about (2.11 there);
    /// - a largest cycle of either kind that does not fit its count;
    /// - links left out out of the order of their paths, a path twice, a
    ///   `why` of another word, and a `cut_at_bound` that is absent, is
    ///   no boolean or contradicts the links that the list names (2.14
    ///   there);
    /// - calls not worked out out of the order of their paths, then of
    ///   their lines, then of what is called, a call twice, an empty path
    ///   or callee, and a line of 0 (2.17 there);
    /// - where it is given, an `impact` that is not of its shape, or whose
    ///   quartiles no count could be (2.18 there);
    /// - where it is given, an `assumed` that is not of its shape (2.19
    ///   there).
    ///
    /// And last, once each field is read, for what does not hold across
    /// them: cycles of either kind that do not fit the source files, a
    /// list that counts more files unread than the graph holds, and a list
    /// of a largest cycle, of the files not admitted or of the capped
    /// files whose `total`, with the paths that the other such lists name
    /// and that it provably lacks, is more than the graph holds files;
    /// more files at paths through links than the graph holds; a call not
    /// worked out that more tests reach than the graph holds test files;
    /// and more names that several files bear than half the files (2.15
    /// and 2.17 there).
    pub fn read(result: &Value) -> Result<Self, ProfileError> {
        let fields = result.as_object().ok_or(ProfileError::NotAnObject)?;
        let version = fields.get("format_version");
        if !reads_as(version, PROFILE_VERSION) {
            return Err(ProfileError::UnknownVersion(
                version.map_or_else(|| "nothing".to_owned(), Value::to_string),
            ));
        }
        let producer = producer(fields)?;
        let revision = revision(fields)?;
        let digest = unresolved::digest(fields)?;
        let files = object(fields, "files", "files")?;
        let files = Files {
            source: count(files, "source", "files.source")?,
            test: count(files, "test", "files.test")?,
            through_links: count(files, "through_links", "files.through_links")?,
        };
        let roots = roots(object(fields, "roots", "roots")?)?;
        let imports = imports(object(fields, "imports", "imports")?)?;
        let cycles = cycles(object(fields, "cycles", "cycles")?)?;
        let unread = object(fields, "unread", "unread")?;
        let not_admitted = listed(
            object(unread, "not_admitted", "unread.not_admitted")?,
            "unread.not_admitted",
        )?;
        let capped = listed(object(unread, "capped", "unread.capped")?, "unread.capped")?;
        let left_out = left_out(object(unread, "left_out", "unread.left_out")?)?;
        let unread = Unread {
            cut_at_bound: links::cut(unread, &left_out.links)?,
            not_admitted,
            capped,
            left_out,
        };
        let unresolved = unresolved::unresolved(object(fields, "unresolved", "unresolved")?)?;
        let impact = typical::impact(fields)?;
        let assumed = typical::assumed(fields)?;
        coherent(Self {
            producer,
            revision,
            digest,
            files,
            roots,
            imports,
            cycles,
            unread,
            unresolved,
            impact,
            assumed,
        })
    }
}
