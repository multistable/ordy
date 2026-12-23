// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of a check, looked for at the top alone: `ordy.toml`, or the table `[tool.ordy]` of the top's `pyproject.toml`, each read as the tree reads a file through its links, with the rules that it declares (section 3 of `docs/spec/check.md`, `docs/spec/documents.md`).

use declarations::{Declarations, Reason, Table as Document, Unrooted};

use crate::Because;
use ports::{NotThrough, Projects, ReadThrough, Tool, Tree, TreeError, TreePath};

use super::answer::{Configured, Unjudged};
use crate::build;
use crate::impact;

/// The configuration's own file.
const OWN: &str = "ordy.toml";

/// The project's file that may hold the configuration as a table.
const PROJECT: &str = "pyproject.toml";

/// The keys of the table of `pyproject.toml` that holds the configuration.
const TABLE: [&str; 2] = ["tool", "ordy"];

/// Returns why a link at the top named `name` is left out, as the
/// refusal of a configuration says it.
fn left(name: &str, why: NotThrough) -> String {
    let leads = match why {
        NotThrough::Outside => "leads outside the tree",
        NotThrough::Nothing => "leads to nothing",
        NotThrough::Loop => "leads back to itself",
        NotThrough::Bound => "is past the bound of what links may add",
    };
    format!("`{name}` is a link that {leads}")
}

/// Returns whether `through` holds a folder, or a nested tree, at `path`:
/// a nested tree there, or a file beneath it.
fn folder_at(through: &ReadThrough<'_>, path: &TreePath) -> bool {
    let mut beneath = path.as_bytes().to_vec();
    beneath.push(b'/');
    let first = through
        .files
        .partition_point(|file| file.path.as_bytes() < beneath.as_slice());
    let filed = through
        .files
        .get(first)
        .is_some_and(|file| file.path.as_bytes().starts_with(&beneath));
    filed || through.nested.contains(path)
}

/// Returns the bytes of the file `name` at the top of `tree`, which
/// `through` reads through its links: the file's own, or those of the file
/// that a link there leads to; none where nothing stands there, or a
/// folder.
///
/// # Errors
///
/// `refused` of the tree's refusal, where the file cannot be read;
/// [`Unjudged::InvalidConfiguration`], where a link there is left out.
fn at_top(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    name: &str,
    refused: &impl Fn(TreeError) -> Unjudged,
) -> Result<Option<Vec<u8>>, Unjudged> {
    let Ok(path) = TreePath::new(name.as_bytes()) else {
        return Ok(None);
    };
    match tree.bytes(&path) {
        Ok(bytes) => return Ok(Some(bytes)),
        Err(TreeError::NoSuchFile { .. } | TreeError::NotAFile { .. }) => {}
        Err(other) => return Err(refused(other)),
    }
    let invalid = |why: String| Unjudged::InvalidConfiguration {
        file: name.to_owned(),
        line: None,
        why: Because::of(why),
    };
    if let Ok(at) = through.files.binary_search_by(|file| file.path.cmp(&path)) {
        let of = through.files.get(at).map(|file| file.bytes_of);
        return of.map(|of| tree.bytes(of).map_err(refused)).transpose();
    }
    if let Some(link) = through.left_out.iter().find(|link| link.path == path) {
        return Err(invalid(left(name, link.why)));
    }
    Ok(None)
}

/// Returns the bytes of `ordy.toml` at the top of `tree`, as [`at_top`]
/// reads them.
///
/// # Errors
///
/// Those of [`at_top`], and [`Unjudged::InvalidConfiguration`] where a
/// folder, or a nested tree, stands there.
fn own_at_top(
    tree: (&impl Tree, &ReadThrough<'_>),
    refused: &impl Fn(TreeError) -> Unjudged,
) -> Result<Option<Vec<u8>>, Unjudged> {
    let bytes = at_top(tree, OWN, refused)?;
    let folder = TreePath::new(OWN.as_bytes()).is_ok_and(|path| folder_at(tree.1, &path));
    if bytes.is_none() && folder {
        return Err(Unjudged::InvalidConfiguration {
            file: OWN.to_owned(),
            line: None,
            why: Because::words(format!("`{OWN}` is a folder, not a file")),
        });
    }
    Ok(bytes)
}

/// Returns the table at `at` of the file `file`, whose bytes are `bytes`,
/// as `projects` reads it, each key and value with its line: none where it
/// holds none there, or where the reader reads no TOML.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], where the file does not read, or
/// holds a value there that is no table, at the line of the fault.
fn document(
    projects: &impl Projects,
    (file, bytes): (&str, &[u8]),
    at: &[&str],
) -> Result<Option<Document>, Unjudged> {
    projects
        .document(bytes, at)
        .map_err(|fault| Unjudged::InvalidConfiguration {
            file: file.to_owned(),
            line: Some(fault.line),
            why: Because::of(fault.why),
        })
}

/// The table `impact` of a configuration: its values as TOML gives them,
/// and each key beneath it, by its path, in the order that the file writes
/// them.
pub(crate) type Table = (Tool, Vec<String>);

/// What a configuration holds: the file, the policy of `impact`, where it
/// states one, the rules that it declares, and its document, which a
/// rule change compares (3.12 of `docs/spec/check.md`).
pub(crate) type Read = (Configured, Option<Table>, Declarations, Document);

/// Returns the first key of `document`, the configuration of the file
/// `file`, that this version does not know, in the order in which the file
/// writes the keys: of the rules and the top, as `declared` found it, or of
/// `impact`, whose keys are `paths`, each line read from `document`.
fn unknown(
    file: &str,
    document: &Document,
    declared: &Result<Declarations, declarations::Fault>,
    paths: Option<&[String]>,
) -> Option<Unjudged> {
    let of_rules = declared
        .as_ref()
        .err()
        .and_then(|fault| unknown_of_rules(file, fault));
    let of_impact = paths.and_then(|paths| impact::unknown(file, paths, document));
    let line = |refused: &Unjudged| {
        let Unjudged::UnknownKey { line, .. } = refused else {
            return u32::MAX;
        };
        *line
    };
    match (of_rules, of_impact) {
        (Some(rules), Some(impact)) if line(&impact) < line(&rules) => Some(impact),
        (Some(rules), _) => Some(rules),
        (None, impact) => impact,
    }
}

/// Returns the refusal of `fault`, of the rules of `file`, where it is a key
/// that its table does not hold.
fn unknown_of_rules(file: &str, fault: &declarations::Fault) -> Option<Unjudged> {
    let Reason::UnknownKey { path, nearest, .. } = &fault.reason else {
        return None;
    };
    Some(Unjudged::UnknownKey {
        file: file.to_owned(),
        key: path.clone(),
        nearest: nearest.clone(),
        line: fault.line,
    })
}

/// Returns of `one` and `other`, two faults of one file, the one of the
/// earlier line: `one` where they share it, or where either has none.
fn first(one: Unjudged, other: Unjudged) -> Unjudged {
    let line = |refused: &Unjudged| {
        let Unjudged::InvalidConfiguration { line, .. } = refused else {
            return None;
        };
        *line
    };
    match (line(&one), line(&other)) {
        (Some(at), Some(earlier)) if earlier < at => other,
        _ => one,
    }
}

/// The bytes of `ordy.toml` and of `pyproject.toml` at the top of a tree,
/// each none where no file stands there.
pub(crate) type Standing = (Option<Vec<u8>>, Option<Vec<u8>>);

/// Returns the bytes of the two files of the top of `tree`, which `through`
/// reads through its links, that may hold a configuration.
///
/// # Errors
///
/// Those of [`own_at_top`], and then those of [`at_top`].
pub(crate) fn standing(
    tree: (&impl Tree, &ReadThrough<'_>),
    refused: &impl Fn(TreeError) -> Unjudged,
) -> Result<Standing, Unjudged> {
    let own = own_at_top(tree, refused)?;
    Ok((own, at_top(tree, PROJECT, refused)?))
}

/// Returns the configuration that the top of `tree` holds, which `through`
/// reads through its links, read by `projects`, where it holds one:
/// `ordy.toml`, or the table `[tool.ordy]` of `pyproject.toml`; none where
/// it holds neither. Each is read as the tree reads a file: a link that
/// leads to a file is read as that file. With it, its table `impact`, where
/// it holds one, and the rules that it declares. Every key is closed before
/// any value is read.
///
/// # Errors
///
/// `refused` of the tree's refusal, where a file cannot be read;
/// [`Unjudged::InvalidConfiguration`], where `ordy.toml`, or
/// `pyproject.toml`, is a link that the reading leaves out, or does not
/// read as TOML, `ordy.toml` first, where `ordy.toml` is a folder, where
/// `tool.ordy` is no table, or where `impact` is no table;
/// [`Unjudged::TwoConfigurations`], where both hold one, `folder` naming
/// the folder asked of; [`Unjudged::UnknownKey`], with the first key in
/// the file's order that this version does not know, of the top, of a
/// rule or of `impact`; and [`Unjudged::InvalidConfiguration`] again, with
/// the fault of a rule on the first line that holds one.
pub(crate) fn configuration(
    tree: (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    folder: &str,
    refused: impl Fn(TreeError) -> Unjudged,
) -> Result<Option<Read>, Unjudged> {
    held(projects, standing(tree, &refused)?, folder)
}

/// Returns the configuration that `own`, the bytes of `ordy.toml`, or
/// `project`, those of `pyproject.toml`, holds, as [`configuration`] returns
/// it, `folder` naming the folder asked of.
///
/// # Errors
///
/// Those of [`configuration`] that a file's bytes give.
pub(crate) fn held(
    projects: &impl Projects,
    (own, project): Standing,
    folder: &str,
) -> Result<Option<Read>, Unjudged> {
    let own = own
        .map(|bytes| document(projects, (OWN, &bytes), &[]).map(|read| (bytes, read)))
        .transpose()?;
    let table = project
        .map(|bytes| {
            document(projects, (PROJECT, &bytes), &TABLE).map(|read| read.map(|read| (bytes, read)))
        })
        .transpose()?
        .flatten();
    let (file, table, (bytes, document)) = match (own, table) {
        (Some(_), Some(_)) => {
            return Err(Unjudged::TwoConfigurations {
                folder: folder.to_owned(),
            });
        }
        (Some((bytes, read)), None) => (OWN, None, (bytes, read.unwrap_or_default())),
        (None, Some(read)) => (PROJECT, Some(TABLE.join(".")), read),
        (None, None) => return Ok(None),
    };
    let mut at: Vec<&str> = if table.is_some() {
        TABLE.to_vec()
    } else {
        Vec::new()
    };
    at.push(impact::KEY);
    let invalid = |why: String| Unjudged::InvalidConfiguration {
        file: file.to_owned(),
        line: None,
        why: Because::of(why),
    };
    let shaped = match document.entry(impact::KEY) {
        Some(_) => self::document(projects, (file, &bytes), &at).map(|read| read.is_some()),
        None => Ok(false),
    };
    let impact = if matches!(shaped, Ok(true)) {
        let table = projects.table(&bytes, &at).map_err(&invalid)?;
        let paths = projects.paths(&bytes, &at).map_err(&invalid)?;
        table.map(|table| (table, paths.unwrap_or_default()))
    } else {
        None
    };
    let declared = declarations::read(&document, file);
    let paths = impact.as_ref().map(|(_, paths)| paths.as_slice());
    if let Some(refused) = unknown(file, &document, &declared, paths) {
        return Err(refused);
    }
    let declared = declared.map_err(|fault| Unjudged::InvalidConfiguration {
        file: file.to_owned(),
        line: Some(fault.line),
        why: Because::of(fault.reason),
    });
    let rooted = declarations::roots(&document)
        .err()
        .map(|fault| unrooted(file, fault));
    let refused = [shaped.err(), declared.as_ref().err().cloned(), rooted]
        .into_iter()
        .flatten()
        .reduce(first);
    if let Some(refused) = refused {
        return Err(refused);
    }
    let declarations = declared?;
    let configured = Configured {
        file: file.to_owned(),
        table,
        declined: declarations.declined.clone(),
    };
    Ok(Some((configured, impact, declarations, document)))
}

/// Returns the refusal of `fault`, of the key `roots` of the configuration
/// `file`.
fn unrooted(file: &str, fault: Unrooted) -> Unjudged {
    Unjudged::InvalidConfiguration {
        file: file.to_owned(),
        line: Some(fault.line),
        why: Because::of(fault.why),
    }
}

/// Returns whether `path`, a path from the top, stands under `folder`, a
/// folder by its path from the top, `.` for the top itself.
fn under(folder: &str, path: &str) -> bool {
    folder == "."
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns the roots that the configuration at the top of `tree`, which
/// `through` reads through its links, gives in its key `roots`, read by
/// `projects` alone, every other key passed over: none where neither file
/// holds a configuration, or where it gives none (1.16 of
/// `docs/spec/graph.md`). A `pyproject.toml` that does not read as TOML
/// holds none here: its project is passed over, as the profile names it
/// (1.19 there), and `check` refuses it beside (3.4 of
/// `docs/spec/check.md`). Each root is a folder of the tree under which a
/// file of the codebase stands.
///
/// # Errors
///
/// `refused` of the tree's refusal, where a file cannot be read;
/// [`Unjudged::TwoConfigurations`], where both files hold one, `folder`
/// naming the folder asked of; and [`Unjudged::InvalidConfiguration`],
/// where a file is a link that the reading leaves out, where `ordy.toml`
/// does not read as TOML, where a file holds a value there that is no
/// table, where `ordy.toml` is a folder, or where `roots` is at fault, at
/// the line of its first fault: its value, then a folder that the tree
/// does not hold, then one under which no file of the codebase stands.
pub(crate) fn rooted(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    folder: &str,
    refused: impl Fn(TreeError) -> Unjudged,
) -> Result<Vec<String>, Unjudged> {
    let (own, project) = standing((tree, through), &refused)?;
    let own = own
        .map(|bytes| document(projects, (OWN, &bytes), &[]))
        .transpose()?;
    let table = project
        .filter(|bytes| projects.table(bytes, &[]).is_ok())
        .map(|bytes| document(projects, (PROJECT, &bytes), &TABLE))
        .transpose()?
        .flatten();
    let (file, document) = match (own, table) {
        (Some(_), Some(_)) => {
            return Err(Unjudged::TwoConfigurations {
                folder: folder.to_owned(),
            });
        }
        (Some(read), None) => (OWN, read.unwrap_or_default()),
        (None, Some(read)) => (PROJECT, read),
        (None, None) => return Ok(Vec::new()),
    };
    let given = declarations::roots(&document).map_err(|fault| unrooted(file, fault))?;
    let Some(given) = given else {
        return Ok(Vec::new());
    };
    let listed = build::listed(through);
    let code = listed.bytes_of();
    for (line, root) in &given.folders {
        if !listed.standing.iter().any(|path| under(root, path)) {
            return Err(unrooted(file, Unrooted::no_folder(*line, root)));
        }
        if !code.iter().any(|(path, _)| under(root, path)) {
            return Err(unrooted(file, Unrooted::no_file(*line, root)));
        }
    }
    Ok(given.folders())
}

/// Returns each of `roots`, folders by their paths from the top, under
/// which a file of the codebase that `through` lists stands, in their
/// order.
pub(crate) fn holding(roots: &[String], through: &ReadThrough<'_>) -> Vec<String> {
    let code = build::listed(through).bytes_of();
    roots
        .iter()
        .filter(|root| code.iter().any(|(path, _)| under(root, path)))
        .cloned()
        .collect()
}
