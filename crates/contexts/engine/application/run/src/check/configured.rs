// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of a check, looked for at the top alone: `ordy.toml`, or the table `[tool.ordy]` of the top's `pyproject.toml`, each read as the tree reads a file through its links (section 3 of `docs/spec/check.md`).

use ports::{NotThrough, Projects, ReadThrough, Tool, Tree, TreeError, TreePath};

use super::answer::{Configured, Unjudged};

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
        why,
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
            why: format!("`{OWN}` is a folder, not a file"),
        });
    }
    Ok(bytes)
}

/// Returns the keys of the table at `at` of the file `file`, whose bytes
/// are `bytes`, as `projects` reads them: none where it holds no table
/// there, and no key where the reader reads no TOML.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], where the file does not read, or
/// holds a value there that is no table.
fn keys(
    projects: &impl Projects,
    (file, bytes): (&str, &[u8]),
    at: &[&str],
) -> Result<Option<Vec<String>>, Unjudged> {
    projects
        .keys(bytes, at)
        .map_err(|why| Unjudged::InvalidConfiguration {
            file: file.to_owned(),
            why,
        })
}

/// The keys that a configuration may hold: `impact`, the table of the
/// repository's policy of selection (section 7 of `docs/spec/impact.md`).
const KNOWN: [&str; 1] = ["impact"];

/// The table `impact` of a configuration: its values as TOML gives them,
/// and each key beneath it, by its path, in the order that the file writes
/// them.
pub(crate) type Table = (Tool, Vec<String>);

/// Returns the configuration that the top of `tree` holds, which `through`
/// reads through its links, read by `projects`, where it holds one:
/// `ordy.toml`, or the table `[tool.ordy]` of `pyproject.toml`; none where
/// it holds neither. Each is read as the tree reads a file: a link that
/// leads to a file is read as that file. With it, its table `impact`, where
/// it holds one.
///
/// # Errors
///
/// `refused` of the tree's refusal, where a file cannot be read;
/// [`Unjudged::InvalidConfiguration`], where `ordy.toml`, or
/// `pyproject.toml`, is a link that the reading leaves out, or does not
/// read as TOML, `ordy.toml` first, where `ordy.toml` is a folder, where
/// `tool.ordy` is no table, or where `impact` is no table;
/// [`Unjudged::TwoConfigurations`], where both hold one, `folder` naming
/// the folder asked of; and [`Unjudged::UnknownKey`], with the first key in
/// the file's order that this version does not know.
pub(crate) fn configuration(
    tree: (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    folder: &str,
    refused: impl Fn(TreeError) -> Unjudged,
) -> Result<Option<(Configured, Option<Table>)>, Unjudged> {
    let own = own_at_top(tree, &refused)?;
    let project = at_top(tree, PROJECT, &refused)?;
    let own = own
        .map(|bytes| keys(projects, (OWN, &bytes), &[]).map(|keys| (bytes, keys)))
        .transpose()?;
    let table = project
        .map(|bytes| {
            keys(projects, (PROJECT, &bytes), &TABLE).map(|keys| keys.map(|keys| (bytes, keys)))
        })
        .transpose()?
        .flatten();
    let (file, table, (bytes, written)) = match (own, table) {
        (Some(_), Some(_)) => {
            return Err(Unjudged::TwoConfigurations {
                folder: folder.to_owned(),
            });
        }
        (Some((bytes, keys)), None) => (OWN, None, (bytes, keys.unwrap_or_default())),
        (None, Some(read)) => (PROJECT, Some(TABLE.join(".")), read),
        (None, None) => return Ok(None),
    };
    if let Some(key) = written
        .into_iter()
        .find(|key| !KNOWN.contains(&key.as_str()))
    {
        let nearest = KNOWN
            .iter()
            .min_by_key(|known| spelling::distance(&key, known));
        return Err(Unjudged::UnknownKey {
            file: file.to_owned(),
            nearest: nearest.map_or_else(String::new, |known| (*known).to_owned()),
            key,
        });
    }
    let mut at: Vec<&str> = if table.is_some() {
        TABLE.to_vec()
    } else {
        Vec::new()
    };
    at.extend(KNOWN);
    let invalid = |why: String| Unjudged::InvalidConfiguration {
        file: file.to_owned(),
        why,
    };
    let impact = match keys(projects, (file, &bytes), &at)? {
        Some(_) => {
            let table = projects.table(&bytes, &at).map_err(&invalid)?;
            let paths = projects.paths(&bytes, &at).map_err(&invalid)?;
            table.map(|table| (table, paths.unwrap_or_default()))
        }
        None => None,
    };
    let configured = Configured {
        file: file.to_owned(),
        table,
    };
    Ok(Some((configured, impact)))
}
