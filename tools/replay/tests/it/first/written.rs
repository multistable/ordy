// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as a codebase is written: its roots, given or by project, and each file's import statements, read into edges by the reference model, with the external packages and the missing imports that the case states.
//!
//! `roots` is the ordered list of the roots as they are given, `.` for the
//! top; or, in its place, `projects` is the list of the projects, each a
//! table of `folder`, its folder, `.` for the top, and `roots`, the roots
//! that it gives, one at least, in their order, so that each file is read
//! on the orders allowed for it. The list is taken as it is given: the projects
//! in its order, which is the codebase's, and no project beside them, so a
//! case that does not list the top reads its graph under no root of the
//! top. Each project's folder holds a file of the graph, and each file
//! stands under the folder of one of the projects: a folder that holds
//! none, as a misspelt one does, is refused at its project's line, and a
//! file under none at the list's. `written` is a
//! list of statements, each a table of `in`, the file that holds it; either
//! `import`, a dotted name, or `from`, a dotted name or dots and then a
//! dotted name or none, with `names`, the names that it imports, one at
//! least, or `star = true`; and `stands`, the hop word of where it stands
//! (`at import`, `later` or `for types only`), at import where it is not
//! given. Each part of a dotted name, and each name imported, is one that a
//! statement can write: an identifier that is no keyword. `binds` is the
//! names that files bind at their top level, as 2.24 of the page reads
//! them, each a list of a file and a name, a file's `__getattr__` among
//! them; a file's star imports are among its statements. `external` and `missing` are what the reading keeps, each a list
//! of a file, an import root or a name, and a hop word: the reading must
//! keep exactly those, and none where the key is not given. The three are
//! given with `written` and `roots` or `projects` alone. A case states no line and
//! asserts none: each statement is read as standing on the line of its
//! place in `written`, counted from 1, and as the statement of that
//! number, which `placed` gives it; a name of `binds` is read as bound
//! under every statement of its file.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use model::written::{External, Found, Missing, Rooted, module_name, read, writable};
use model::{Codebase, Edge, Import, Imported, Loads, Origin};

use super::fields::{At, Fields, Value, list, table, text, texts, truth, word};

/// The hop words, as a case spells them.
const HOP_WORDS: [&str; 3] = ["at import", "later", "for types only"];

/// Returns the hop word that `spelled` is, one of `HOP_WORDS`.
fn hop_word(spelled: &str) -> Loads {
    match spelled {
        "later" => Loads::Later,
        "for types only" => Loads::ForTypes,
        _ => Loads::AtImport,
    }
}

/// Returns whether `name` is a dotted name that a statement can write:
/// parts joined by dots, each an identifier that is no keyword.
fn dotted(name: &str) -> bool {
    name.split('.').all(writable)
}

/// Returns the module that `from` spells: a dotted name from the top, or
/// dots and then a dotted name or none; or a fault at `given`.
fn origin(at: At<'_>, given: &Value<'_>) -> Result<Origin, String> {
    let spelled = text(at, given)?;
    let module = spelled.trim_start_matches('.');
    let dots = u32::try_from(spelled.len() - module.len()).unwrap_or(u32::MAX);
    let fault = || {
        at.fault(
            given.span().start,
            &format!(
                "`{spelled}` is no dotted name, and no dots with a dotted name or none after them."
            ),
        )
    };
    match NonZeroU32::new(dots) {
        None if dotted(module) => Ok(Origin::Absolute {
            module: module.to_owned(),
        }),
        Some(level) if module.is_empty() || dotted(module) => Ok(Origin::Relative {
            level,
            module: (!module.is_empty()).then(|| module.to_owned()),
        }),
        None | Some(_) => Err(fault()),
    }
}

/// Returns the imports of the statement `value`, which stands on `line`
/// and is the statement of that number, each with the file that holds it, one of `files`: one for `import`,
/// and one for each name of a `from`, or one for its star.
fn statement(
    at: At<'_>,
    value: &Value<'_>,
    files: &[String],
    line: NonZeroU32,
) -> Result<Vec<(String, Import)>, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let held = fields.required("in")?;
    let file = text(at, held)?;
    if !files.contains(&file) {
        return Err(at.fault(
            held.span().start,
            &format!("`{file}` is no file of the graph, so it holds no statement."),
        ));
    }
    let import = fields.optional("import");
    let from = fields.optional("from");
    let names = fields.optional("names");
    let star = fields.optional("star");
    let loads = fields
        .optional("stands")
        .map(|given| word(at, given, &HOP_WORDS))
        .transpose()?
        .map_or(Loads::AtImport, |spelled| hop_word(&spelled));
    fields.done()?;
    let imported = match (import, from, names, star) {
        (Some(module), None, None, None) => {
            let module = text(at, module)?;
            if !dotted(&module) {
                return Err(at.fault(
                    value.span().start,
                    &format!("`{module}` is no dotted name."),
                ));
            }
            vec![Imported::Module { module }]
        }
        (None, Some(from), Some(names), None) => {
            let origin = origin(at, from)?;
            let imported = texts(at, names)?;
            if imported.is_empty() {
                return Err(at.fault(
                    names.span().start,
                    "A `from` imports one name at least, and `names` holds none.",
                ));
            }
            if let Some(name) = imported.iter().find(|name| !writable(name)) {
                return Err(at.fault(
                    names.span().start,
                    &format!("`{name}` is no name that a statement imports: it is no identifier, or is a keyword."),
                ));
            }
            imported
                .into_iter()
                .map(|name| Imported::Name {
                    origin: origin.clone(),
                    name,
                })
                .collect()
        }
        (None, Some(from), None, Some(star)) if truth(at, star)? => vec![Imported::Star {
            origin: origin(at, from)?,
        }],
        _ => {
            return Err(at.fault(
                value.span().start,
                "A statement is `import`, a dotted name; or `from` with `names`; or `from` with `star = true`.",
            ));
        }
    };
    Ok(imported
        .into_iter()
        .map(|imported| {
            (
                file.clone(),
                Import {
                    imported,
                    loads,
                    statement: Some(line),
                    line,
                    binds: None,
                    caught: model::written::Caught::Nothing,
                },
            )
        })
        .collect())
}

/// Returns the imports of the list `statements`, in its order, each with
/// the file that holds it, one of `files`: each statement is read as
/// standing on the line of its place in the list, counted from 1, and as
/// the statement of that number, and every import of one statement shares
/// its statement's line and number; or a
/// fault where a statement cannot be read.
pub(crate) fn placed(
    at: At<'_>,
    statements: &Value<'_>,
    files: &[String],
) -> Result<Vec<(String, Import)>, String> {
    let mut imports = Vec::new();
    for (value, place) in list(at, statements)?.iter().zip(1..) {
        let line = NonZeroU32::new(place).unwrap_or(NonZeroU32::MIN);
        imports.extend(statement(at, value, files, line)?);
    }
    Ok(imports)
}

/// What a reading keeps of one sort: each a file, a name and a hop word.
type Kept = BTreeSet<(String, String, Loads)>;

/// Returns the triples of the list at `key`, each a file, a name and a hop
/// word, with the byte of the list; none, and no byte, where the key is not
/// given.
fn kept(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<(Kept, Option<usize>), String> {
    let Some(given) = fields.optional(key) else {
        return Ok((BTreeSet::new(), None));
    };
    let mut triples = BTreeSet::new();
    for item in list(at, given)? {
        let [file, name, stands] = <[String; 3]>::try_from(texts(at, item)?).map_err(|_| {
            at.fault(
                item.span().start,
                &format!("An item of `{key}` is a list of a file, a name and a hop word."),
            )
        })?;
        if !HOP_WORDS.contains(&stands.as_str()) {
            return Err(at.fault(
                item.span().start,
                &format!("`{stands}` is none of `at import`, `later`, `for types only`."),
            ));
        }
        triples.insert((file, name, hop_word(&stands)));
    }
    Ok((triples, Some(given.span().start)))
}

/// The names that files bind at their top level.
type Bound = Vec<model::Bound>;

/// Returns the names that files bind at their top level, of the list at
/// `binds`, each a file of `files` and a name, with the byte of the list;
/// none, and no byte, where the key is not given. A case states no line:
/// each name is read as bound on the last line that a file may have,
/// under every statement of its file.
fn binds(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    files: &[String],
) -> Result<(Bound, Option<usize>), String> {
    let Some(given) = fields.optional("binds") else {
        return Ok((Vec::new(), None));
    };
    let mut bound = Vec::new();
    for item in list(at, given)? {
        let pair = <[String; 2]>::try_from(texts(at, item)?).ok();
        let Some([file, name]) = pair.filter(|[file, name]| files.contains(file) && writable(name))
        else {
            return Err(at.fault(
                item.span().start,
                "An item of `binds` is a list of a file of the graph and a name that it binds, an identifier that is no keyword.",
            ));
        };
        bound.push(model::Bound::on_line(&file, &name, NonZeroU32::MAX));
    }
    Ok((bound, Some(given.span().start)))
}

/// Returns whether the file at `path` stands under `folder`, the top, `.`,
/// holding every file.
fn holds(folder: &str, path: &str) -> bool {
    let inside = |rest: &str| rest.starts_with('/');
    folder == "." || path.strip_prefix(folder).is_some_and(inside)
}

/// Returns what the list `projects` finds of the roots of a graph of
/// `files`: each project a table of `folder`, its folder, and `roots`, the
/// roots that it gives, one at least, in their order, the projects in the
/// order given; or a fault at an item that is no such table, at a project
/// whose folder holds no file of the graph, or at the list where a file
/// stands under no project's folder.
fn by_project(at: At<'_>, projects: &Value<'_>, files: &[String]) -> Result<Found, String> {
    let mut found: Vec<(String, Rooted)> = Vec::new();
    for item in list(at, projects)? {
        let mut fields = Fields::new(at, table(at, item)?, item.span().start);
        let folder = text(at, fields.required("folder")?)?;
        let roots = fields.required("roots")?;
        fields.done()?;
        if !files.iter().any(|file| holds(&folder, file)) {
            return Err(at.fault(
                item.span().start,
                &format!("The project `{folder}` holds no file of the graph."),
            ));
        }
        let mut given = texts(at, roots)?.into_iter();
        let Some(root) = given.next() else {
            return Err(at.fault(
                roots.span().start,
                "A project gives one root at least, and `roots` holds none.",
            ));
        };
        let rooted = Rooted::Stated {
            root,
            more: given.collect(),
            dropped: Vec::new(),
        };
        found.push((folder, rooted));
    }
    let placed = |file: &&String| found.iter().any(|(folder, _)| holds(folder, file));
    if let Some(file) = files.iter().find(|file| !placed(file)) {
        return Err(at.fault(
            projects.span().start,
            &format!("The file `{file}` stands under no project of `projects`. List the top, `.`, as a project where a file stands outside the others."),
        ));
    }
    Ok(Found::Projects(found))
}

/// What a graph's `written` is read into: its edges, its missing imports
/// with how each fails, and the files that have a module name.
pub(crate) type Read = (Vec<Edge>, Vec<model::graph::Missing>, model::graph::Files);

/// Returns what the graph's `written` is read into, under its `roots` or by
/// its `projects`, where the table gives them, as [`Read`] gives it, or
/// nothing where it gives none of the three; or a fault where it gives
/// `written` with
/// neither or with both, either without `written`, or `binds`, `external` or
/// `missing` without them, where a statement cannot be read, or where the
/// reading keeps other external packages or missing imports than
/// `external` and `missing` state.
pub(crate) fn written(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    files: &[String],
) -> Result<Read, String> {
    let roots = fields.optional("roots");
    let projects = fields.optional("projects");
    let statements = fields.optional("written");
    let (bound, bound_at) = binds(at, fields, files)?;
    let (external, external_at) = kept(at, fields, "external")?;
    let (missing, missing_at) = kept(at, fields, "missing")?;
    let (found, statements) = match (roots, projects, statements) {
        (Some(roots), None, Some(statements)) => (Found::Given(texts(at, roots)?), statements),
        (None, Some(projects), Some(statements)) => (by_project(at, projects, files)?, statements),
        (roots, projects, other) => {
            let alone = roots.or(projects).or(other).map(|value| value.span().start);
            let Some(start) = alone.or(bound_at).or(external_at).or(missing_at) else {
                return Ok(Read::default());
            };
            return Err(at.fault(
                start,
                "A graph that is read from its statements gives `written` with `roots` or with `projects`, one of the two, and `binds`, `external` and `missing` with them alone.",
            ));
        }
    };
    let imports = placed(at, statements, files)?;
    let codebase = Codebase {
        files: files.to_vec(),
        found,
        imports,
        binds: bound,
        installs: Vec::new(),
    };
    let reading = read(&codebase);
    let named = files
        .iter()
        .filter(|file| module_name(file, &codebase).is_some())
        .cloned()
        .collect();
    let fails = reading.missing_fails.clone();
    let read_external: Kept = reading
        .external
        .into_iter()
        .map(
            |External {
                 file,
                 package,
                 loads,
             }| (file, package, loads),
        )
        .collect();
    let read_missing: Kept = reading
        .missing
        .into_iter()
        .map(|Missing { file, name, loads }| (file, name, loads))
        .collect();
    for (what, read, stated) in [
        ("external packages", read_external, external),
        ("missing imports", read_missing, missing),
    ] {
        if read != stated {
            return Err(at.fault(
                statements.span().start,
                &format!(
                    "The statements keep the {what} {read:?}, and the graph states {stated:?}."
                ),
            ));
        }
    }
    let missing = fails
        .into_iter()
        .map(
            |(Missing { file, name, loads }, fails)| model::graph::Missing {
                file,
                name,
                loads,
                caught: fails.caught,
                in_a_module: fails.in_a_module,
                installed: fails.installed,
                declared: model::graph::Declared::Nothing,
                certainty: fails.certainty,
            },
        )
        .collect();
    Ok((reading.edges, missing, named))
}
