// SPDX-License-Identifier: MIT OR Apache-2.0
//! The file of import-linter's contracts at the top of a tree, and its options, as `check --compat` reads them, and the check that the building engine answers of them, on the graph of the files that their verdicts can depend on (2.1 and 2.11 of `docs/spec/compat.md`).

use std::path::Path;

use compat::{FILES, Given, Options, Packages};
use graph::{Graph, Head, Point, Snapshot};
use ports::{
    Caches, Entry, Parser, Projects, ReadThrough, Revisions, Tool, Tree, TreeError, TreePath,
    WorkingTrees,
};

use super::asked::Asked;
use super::building::{Building, through};
use super::declaring::unconfigured;
use crate::build::{self, Linked, Reads, Said};
use crate::compatible::{Checked, Cure, Unchecked};
use crate::migrated::{Migrated, Unmigrated};
use crate::question::{Unanswered, unanswered};

mod unread;

pub(super) use unread::UnreadFile;

/// A graph's roots: their folders, in the order that stands for Python's path, and whether the configuration states them.
type Rooted<'a> = (&'a [String], bool);

/// A file of contracts by its path, and what they are judged on: the graph, its roots, and the file's options.
type JudgedOn<'a, 'bytes> = (&'a str, &'a Graph<'bytes, Head>, Rooted<'a>, &'a Options);

/// Returns why import-linter stops before it judges a contract, `why`, with the roots that find a root package that those of `on` do not.
fn stopped((file, graph, (folders, stated), options): JudgedOn<'_, '_>, why: String) -> Unchecked {
    Unchecked::Unread {
        file: file.to_owned(),
        why,
        cure: compat::roots_that_find(graph, folders, options).map(|roots| Cure { roots, stated }),
    }
}

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the check of the folder that `asked` names in the compatible
    /// reading, on its working tree, or on the files of the revision that
    /// `asked` names, read from the history with no checkout, as
    /// [`Building::compatible_on`] answers it of either tree.
    ///
    /// # Errors
    ///
    /// Those of [`Building::compatible_on`], and the refusal of the folder,
    /// its history or its revision.
    pub(super) fn compatible(
        &self,
        asked: &Asked,
        file: Option<&str>,
    ) -> Result<Checked, Unchecked> {
        let (folder, trees) = (asked.folder(), &self.outside().trees);
        let refused = |refused| Unchecked::from(unanswered(folder, refused));
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(at).map_err(refused)?;
            return self.compatible_on(asked, &tree, file);
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(refused)?;
        self.compatible_on(asked, &tree, file)
    }

    /// Returns what a migration writes in the folder that `asked` names,
    /// of its working tree, or of the files of the revision that `asked`
    /// names, read from the history with no checkout, as
    /// [`Building::migrated_on`] answers it of either tree: what a program
    /// that judges a migration on a revision asks, which writes no file.
    ///
    /// # Errors
    ///
    /// Those of [`Building::migrated_on`], and the refusal of the folder,
    /// its history or its revision.
    pub(super) fn migrated(
        &self,
        asked: &Asked,
        file: Option<&str>,
    ) -> Result<Migrated, Unmigrated> {
        let (folder, trees) = (asked.folder(), &self.outside().trees);
        let refused = |refused| Unmigrated::from(Unchecked::from(unanswered(folder, refused)));
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(at).map_err(refused)?;
            return self.migrated_on(asked, &tree, file);
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(refused)?;
        self.migrated_on(asked, &tree, file)
    }

    /// Returns the check of the folder that `asked` names in the compatible reading, of `tree`, with the file of contracts that `file` names, or the first that holds them: the file read first, as import-linter reads it, so that a check with no contracts builds nothing; then the graph of the working tree there, which the contracts are judged on: where the contracts leave out what only a type checker reads, that of their packages' files, each guard told by its name; else the graph of a whole reading, taken or linked anew, where the tree's place keeps one under the roots given, so that a check keeps it for the reading after it as it would have been kept; else, or where that build is refused, every file listed and the facts read of those alone that the root packages' folders may hold and of every `__init__.py`. A whole graph and a part's give the same answer, so the answer never depends on what the cache keeps. Where a file of the root packages was not read whole, no contract is judged.
    ///
    /// # Errors
    ///
    /// Those of [`contracts`], those of the graph's build, and
    /// [`Unchecked::Unread`] where import-linter stops before it judges a
    /// contract.
    fn compatible_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        tree: &T,
        file: Option<&str>,
    ) -> Result<Checked, Unchecked> {
        let folder = asked.folder();
        let (file, options, _) = contracts(tree, &self.outside().projects, folder, file)?;
        let packages = Packages::of(&options);
        let entries = self.entries_of(folder, tree)?;
        let through = through(folder, &entries)?;
        let roots = self
            .roots_of((tree, &through), folder, asked.roots())
            .map_err(|unjudged| unconfigured(folder, unjudged))?;
        let listed = (entries.as_slice(), &through);
        let reads = match options.point() {
            Point::Loaded => Reads::Named(&packages),
            Point::Mentioned | Point::AtImport => Reads::Packages(&packages),
        };
        let (snapshot, said, linked) = self.built_checked(folder, (tree, listed), &roots, reads)?;
        // The roots, in their order, stand for Python's path, on which grimp finds the root packages.
        let folders: Vec<String> = linked
            .found
            .roots()
            .into_iter()
            .map(|root| root.folder)
            .collect();
        let graph = Graph::<Head>::of(&snapshot);
        let rooted = (folders.as_slice(), !roots.is_empty());
        let on = (file.as_str(), &graph, rooted, &options);
        let report = compat::check(&graph, &folders, &options, self.readers())
            .map_err(|why| stopped(on, why))?;
        let report = match self.unread_of((tree, &said), on)? {
            Some(unread) => report.unjudged(&unread.why),
            None => report,
        };
        Ok(Checked { file, report })
    }

    /// Returns what a migration of import-linter's contracts writes in the folder that `asked` names, of `tree`, read from the file that `file` names, or from the first that holds them, as a check in the compatible reading reads them: the contracts migrated on the graph that such a check judges, save that a guard is told by what binds its name whatever the contracts leave out, and each file's whole text, made, or following the configuration at the top where it declares nothing (`docs/spec/migrate.md`).
    ///
    /// # Errors
    ///
    /// Those of [`Building::compatible`], as [`Unmigrated::Unchecked`];
    /// [`Unchecked::Unread`] where the contracts migrate to no rules,
    /// [`Unchecked::UnreadFile`] where a file of the root packages was not
    /// read whole; and
    /// those of what is written, in the order of `migrating::texts`.
    fn migrated_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        tree: &T,
        file: Option<&str>,
    ) -> Result<Migrated, Unmigrated> {
        let folder = asked.folder();
        let projects = &self.outside().projects;
        let (file, options, given) = contracts(tree, projects, folder, file)?;
        let packages = Packages::of(&options);
        let entries = self.entries_of(folder, tree).map_err(Unchecked::from)?;
        let through = through(folder, &entries).map_err(Unchecked::from)?;
        let roots = self
            .roots_of((tree, &through), folder, asked.roots())
            .map_err(|unjudged| Unchecked::from(unconfigured(folder, unjudged)))?;
        let listed = (entries.as_slice(), &through);
        let (snapshot, said, linked) = self
            .built_checked(folder, (tree, listed), &roots, Reads::Packages(&packages))
            .map_err(Unchecked::from)?;
        let folders: Vec<String> = linked
            .found
            .roots()
            .into_iter()
            .map(|root| root.folder)
            .collect();
        let graph = Graph::<Head>::of(&snapshot);
        let rooted = (folders.as_slice(), !roots.is_empty());
        let on = (file.as_str(), &graph, rooted, &options);
        if let Some(UnreadFile { file, why }) = self.unread_of((tree, &said), on)? {
            return Err(Unchecked::UnreadFile { file, why }.into());
        }
        let migration =
            compat::migrate(&graph, &folders, &given).map_err(|why| stopped(on, why))?;
        let head = (folder, &graph);
        let texts = super::migrating::texts((tree, listed), projects, head, &migration)?;
        Ok(Migrated {
            file,
            migration,
            texts,
        })
    }

    /// Returns the first file of the root packages of the contracts that `on` holds that was not read whole of `tree`, as `said` says of its codebase; none where each was.
    ///
    /// # Errors
    ///
    /// [`Unchecked::Unread`], where a root package is not found.
    fn unread_of<T: Tree + Sync>(
        &self,
        (tree, said): (&T, &Said),
        on: JudgedOn<'_, '_>,
    ) -> Result<Option<UnreadFile>, Unchecked> {
        if said.not_admitted.is_empty() && said.capped.is_empty() {
            return Ok(None);
        }
        let (_, graph, (folders, _), options) = on;
        let files = compat::read_files(graph, folders, options).map_err(|why| stopped(on, why))?;
        Ok(self.unread_file((tree, said), |path| files.contains(path)))
    }

    /// Returns the graph of `tree`, the tree at `folder`, whose entries and the reading through its links `listed` gives, that a check judges which reads the files that `reads` holds, under the roots `given`: that of a whole reading, taken or linked anew, where the tree's place keeps one under those roots and guards are not told by their names, which no whole reading does; else, or where that build is refused, that of `reads`.
    ///
    /// # Errors
    ///
    /// Those of the build of the folders' files.
    fn built_checked<T: Tree + Sync>(
        &self,
        folder: &str,
        (tree, listed): (&T, (&[Entry], &ReadThrough<'_>)),
        given: &[String],
        reads: Reads<'_>,
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        let native = !matches!(reads, Reads::Named(_));
        let whole = (native && self.keeps_whole(tree, given))
            .then(|| self.built_reading(folder, tree, listed, (given, Reads::Every), None))
            .and_then(Result::ok);
        match whole {
            Some(built) => Ok(built),
            None => self.built_reading(folder, tree, listed, (given, reads), None),
        }
    }

    /// Returns whether the place of `tree`, a tree that no history holds,
    /// keeps the graph of a whole reading under the roots `given`, whatever
    /// the tree holds now: one that a check takes, or links anew, in place
    /// of its part's.
    fn keeps_whole(&self, tree: &impl Tree, given: &[String]) -> bool {
        let outside = self.outside();
        let (extractor, reader) = (outside.parser.extractor(), outside.projects.reader());
        let key = build::context_reading(extractor, reader, given, Reads::Every);
        let place = tree.place().filter(|_| tree.files_id().is_none());
        place.is_some_and(|place| outside.caches.graph(&place, &key).is_some())
    }
}

/// The key under `[tool]` of a TOML file that holds import-linter's options.
const TOOL: &str = "importlinter";

/// The keys, either of which at the top of a TOML file other than a
/// `pyproject.toml` makes that top import-linter's options.
const ROOTS: [&str; 2] = ["root_package", "root_packages"];

/// Returns the file of import-linter's contracts at the top of `tree`, its options, and what it gives: `named`, where `--config` named one, or else the first of `setup.cfg`, `.importlinter`, `pyproject.toml` and `importlinter.toml` that holds them, as import-linter looks (2.1 of `docs/spec/compat.md`).
///
/// # Errors
///
/// [`Unchecked::NoFile`], where none holds them; [`Unchecked::Unread`],
/// where the first that holds them does not read; and the refusal of the
/// folder, where a file cannot be read.
pub(super) fn contracts(
    tree: &impl Tree,
    projects: &impl Projects,
    folder: &str,
    named: Option<&str>,
) -> Result<(String, Options, Given), Unchecked> {
    let named = named.map(from_top);
    let looked: Vec<&str> = named
        .as_deref()
        .map_or_else(|| FILES.to_vec(), |named| vec![named]);
    for name in &looked {
        let Ok(path) = TreePath::new(name.as_bytes()) else {
            continue;
        };
        let bytes = match tree.bytes(&path) {
            Ok(bytes) => bytes,
            Err(TreeError::NoSuchFile { .. } | TreeError::NotAFile { .. }) => continue,
            Err(refused) => return Err(unanswered(folder, refused).into()),
        };
        let unread = |why: String| Unchecked::Unread {
            file: (*name).to_owned(),
            why,
            cure: None,
        };
        let given = if Path::new(name)
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            Given::Toml(table(projects, &bytes, name).map_err(unread)?)
        } else {
            let text =
                String::from_utf8(bytes).map_err(|_| unread("the file is not UTF-8".to_owned()))?;
            Given::Ini(text)
        };
        if let Some(options) = compat::options(&given).map_err(unread)? {
            return Ok(((*name).to_owned(), options, given));
        }
    }
    Err(Unchecked::NoFile {
        folder: folder.to_owned(),
        file: looked.join(" "),
    })
}

/// Returns the table of import-linter's options in `bytes`, a TOML file's,
/// as 2.18 reads it: its `[tool.importlinter]`, or else, in a file whose
/// name is not `pyproject.toml`, its own top where that names the root
/// packages; none where it holds neither.
///
/// # Errors
///
/// Why the file is no TOML.
fn table(projects: &impl Projects, bytes: &[u8], name: &str) -> Result<Option<Tool>, String> {
    let tool = projects.tool(bytes, TOOL)?;
    if tool.is_some() || Path::new(name).file_name() == Some("pyproject.toml".as_ref()) {
        return Ok(tool);
    }
    let top = projects.table(bytes, &[])?;
    Ok(top.filter(|top| ROOTS.iter().any(|key| top.contains_key(*key))))
}

/// Returns the path from the top that `named` gives, as a file is opened
/// by it from the top: its parts `.` and its empty parts dropped. A path
/// from the root of the file system is kept as it is, and names no file
/// of the tree.
pub(super) fn from_top(named: &str) -> String {
    if named.starts_with('/') {
        return named.to_owned();
    }
    named
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}
