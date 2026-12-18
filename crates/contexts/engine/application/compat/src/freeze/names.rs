// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module names of a head's paths, as a contract writes a module: each file that bears one, each folder above it, and what a selector's path or glob names among them, a glob written as a module expression whose `*` is one part and `**` one part or more.

mod reads;

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Kind, Role};

use reads::{package, read};

/// The file of a package's own module.
const OWN: &str = "__init__.py";

/// What a path names, as a contract writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Named {
    /// The module, or the module expression of a glob.
    pub(super) module: String,
    /// Whether the path is a package's own file alone, `__init__.py`, and
    /// not the package's folder: the module without its descendants.
    pub(super) own: bool,
}

/// How much of the modules that it matches an expression names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reach {
    /// Each module alone, as an ignored import's pattern names one.
    Alone,
    /// Each module with the modules below it.
    Below,
}

/// What globs name on the head, as a contract writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Globbed {
    /// The modules and module expressions, in their order of names.
    pub(super) modules: BTreeSet<String>,
    /// Whether each names the module alone, without its descendants.
    pub(super) own: bool,
    /// The modules, with those below them, that the expressions name and
    /// the globs do not.
    pub(super) taken: BTreeSet<String>,
}

impl Globbed {
    /// Returns `modules`, each named as `reach` says, with nothing taken
    /// out.
    const fn of(modules: BTreeSet<String>, reach: Reach) -> Self {
        Self {
            modules,
            own: matches!(reach, Reach::Alone),
            taken: BTreeSet::new(),
        }
    }
}

/// Returns the folder that holds every path of `paths`, a glob's up to its
/// first part with a `*`, and a path's above it, with a `/` after it; none
/// at the top.
fn folder(paths: &[&str]) -> String {
    let mut common: Option<Vec<&str>> = None;
    for path in paths {
        let mut parts: Vec<&str> = path.split('/').collect();
        match parts.iter().position(|part| part.contains('*')) {
            Some(first) => parts.truncate(first),
            None => {
                parts.pop();
            }
        }
        common = Some(match common {
            None => parts,
            Some(held) => held
                .iter()
                .zip(&parts)
                .take_while(|(one, other)| one == other)
                .map(|(one, _)| *one)
                .collect(),
        });
    }
    match common {
        Some(parts) if !parts.is_empty() => format!("{}/", parts.join("/")),
        Some(_) | None => String::new(),
    }
}

/// The module names of a head's paths.
#[derive(Debug, Default)]
pub(super) struct Names {
    /// The module of each path that holds one: a file's, a folder's that a
    /// file below it names, and a package's own file's.
    by_path: BTreeMap<String, String>,
    /// The modules one part below each module that a path names.
    children: BTreeMap<String, BTreeSet<String>>,
    /// The top-level packages that hold a source file, each with its
    /// folders: the first part of each module of one below the top, and
    /// each module of a package's own file at the top; not a module of one
    /// file at the top.
    packages: BTreeMap<String, BTreeSet<String>>,
    /// The modules of the source files.
    sources: BTreeSet<String>,
    /// The module of each file that import-linter reads, by its path.
    files: BTreeMap<String, String>,
    /// The modules that import-linter reads: those files', and the folders
    /// that hold them where they have no file of their own.
    modules: BTreeSet<String>,
}

/// Returns `path` without the file that stands for its module: a package's
/// own file, or `.py` or `.pyi`.
fn stem(path: &str) -> &str {
    path.strip_suffix(&format!("/{OWN}"))
        .or_else(|| path.strip_suffix(".py"))
        .or_else(|| path.strip_suffix(".pyi"))
        .unwrap_or(path)
}

/// Returns whether `path` is a package's own file, `__init__.py` or
/// `__init__.pyi`.
fn own(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == OWN || name == "__init__.pyi"
}

impl Names {
    /// Returns the names of the paths of `graph`, each file read for the
    /// module that import-linter reads it as, or, where it reads none, as
    /// of a module of one file at the top, for the one that the graph names
    /// it by; and each folder above it for the module that its parts name
    /// there.
    pub(super) fn of<R: Role>(graph: &Graph<'_, R>) -> Self {
        let mut by_path = BTreeMap::new();
        let mut packages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut sources = BTreeSet::new();
        let mut files = BTreeMap::new();
        let table = read(graph);
        for file in graph.files() {
            let held = table.names.get(&file).map(String::as_str);
            let (Some(path), Some(module)) =
                (graph.path(file), held.or_else(|| graph.module(file)))
            else {
                continue;
            };
            if held.is_some() {
                files.insert(path.to_owned(), module.to_owned());
            }
            if graph.kind(file) == Some(Kind::Source) {
                sources.insert(module.to_owned());
                if let Some((top, folder)) = package(path, module) {
                    packages.entry(top.to_owned()).or_default().insert(folder);
                }
            }
            by_path
                .entry(path.to_owned())
                .or_insert_with(|| module.to_owned());
            let mut folder = stem(path);
            let mut name = module;
            loop {
                by_path
                    .entry(folder.to_owned())
                    .or_insert_with(|| name.to_owned());
                match (folder.rsplit_once('/'), name.rsplit_once('.')) {
                    (Some((up, part)), Some((above, last))) if part == last => {
                        folder = up;
                        name = above;
                    }
                    _ => break,
                }
            }
        }
        let mut children: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for module in by_path.values() {
            if let Some((parent, _)) = module.rsplit_once('.') {
                children
                    .entry(parent.to_owned())
                    .or_default()
                    .insert(module.clone());
            }
        }
        Self {
            by_path,
            children,
            packages,
            sources,
            files,
            modules: table.modules.into_keys().collect(),
        }
    }

    /// Returns the top-level packages that hold a source file and that a
    /// file may name as root packages, in their order of names: not one
    /// whose folder holds another's, whose files import-linter would read
    /// under two names.
    pub(super) fn packages(&self) -> BTreeSet<&str> {
        let folders: Vec<&String> = self.packages.values().flatten().collect();
        self.packages
            .iter()
            .filter(|(_, own)| {
                own.iter().all(|folder| {
                    let below = format!("{folder}/");
                    !folders.iter().any(|other| other.starts_with(&below))
                })
            })
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// Returns the modules that import-linter reads, as its wildcards match
    /// them, in their order of names.
    pub(super) fn modules(&self) -> impl Iterator<Item = &str> {
        self.modules.iter().map(String::as_str)
    }

    /// Returns the module of the file at `path`; none where it has none.
    pub(super) fn module(&self, path: &str) -> Option<&str> {
        self.by_path.get(path).map(String::as_str)
    }

    /// Returns each file that import-linter reads under the folder that
    /// holds every path of `paths`, by its path, with its module.
    pub(super) fn under<'n>(&'n self, paths: &[&str]) -> impl Iterator<Item = (&'n str, &'n str)> {
        let prefix = folder(paths);
        self.files
            .range(prefix.clone()..)
            .take_while(move |(file, _)| file.starts_with(&prefix))
            .map(|(file, module)| (file.as_str(), module.as_str()))
    }

    /// Returns whether `module` is a source file's.
    pub(super) fn source(&self, module: &str) -> bool {
        self.sources.contains(module)
    }

    /// Returns the modules of the source files, in their order of names.
    pub(super) fn sources(&self) -> impl Iterator<Item = &str> {
        self.sources.iter().map(String::as_str)
    }

    /// Returns the modules of the files that import-linter reads under the
    /// paths and globs `paths` that `names` names, by their paths: none
    /// where it names none.
    /// They are written as a contract names modules: by expressions of the
    /// globs, each `**` kept or taken as no part, where import-linter's
    /// wildcards name those modules and no other, alone or with those below
    /// them; where `taking`, by such expressions that name more, with what
    /// they name more taken out; else by the fewest of the modules that name
    /// those below them too; and else each alone, without those below.
    pub(super) fn globbed(
        &self,
        (paths, taking): (&[&str], bool),
        selected: impl Fn(&str) -> bool,
    ) -> Option<Globbed> {
        let prefix = folder(paths);
        let files: Vec<(&String, &String)> = self
            .files
            .range(prefix.clone()..)
            .take_while(|(file, _)| file.starts_with(&prefix))
            .collect();
        let under: BTreeSet<&str> = files.iter().map(|(_, module)| module.as_str()).collect();
        let named: BTreeSet<&str> = files
            .iter()
            .filter(|(file, _)| selected(file))
            .map(|(_, module)| module.as_str())
            .collect();
        if named.is_empty() {
            return None;
        }
        let mut spread: Vec<String> = Vec::new();
        for expression in paths.iter().filter_map(|path| self.named(path)) {
            for written in self::spread(&expression.module) {
                if !spread.contains(&written) {
                    spread.push(written);
                }
            }
        }
        let subsets = subsets(&spread);
        for reach in [Reach::Below, Reach::Alone] {
            let alike = subsets
                .iter()
                .find(|written| written_names(&under, written, reach) == named);
            if let Some(written) = alike {
                return Some(Globbed::of(written.iter().cloned().collect(), reach));
            }
        }
        if taking {
            let wider = subsets.iter().find_map(|written| {
                let more = written_names(&under, written, Reach::Below);
                let extra: BTreeSet<&str> = more.difference(&named).copied().collect();
                more.is_superset(&named)
                    .then(|| (written, fewest(&under, &extra)))
            });
            if let Some((written, Some(taken))) = wider {
                let mut globbed = Globbed::of(written.iter().cloned().collect(), Reach::Below);
                globbed.taken = taken;
                return Some(globbed);
            }
        }
        if let Some(fewest) = fewest(&under, &named) {
            return Some(Globbed::of(fewest, Reach::Below));
        }
        Some(Globbed::of(
            named.into_iter().map(str::to_owned).collect(),
            Reach::Alone,
        ))
    }

    /// Returns each module of the files that import-linter reads that a
    /// module or expression of `written` names, or a package that holds it,
    /// in their order of names: what they name read without their modules
    /// below. Where it reads none of them, they are those that the paths
    /// bear.
    pub(super) fn expanded(&self, written: &BTreeSet<String>) -> BTreeSet<String> {
        let held = |module: &&String| written.iter().any(|name| covers(name, module));
        let read: BTreeSet<String> = self.files.values().filter(held).cloned().collect();
        if read.is_empty() {
            return self.by_path.values().filter(held).cloned().collect();
        }
        read
    }

    /// Returns the modules one part below `module` that a path names, in
    /// their order of names.
    pub(super) fn children(&self, module: &str) -> BTreeSet<&str> {
        self.children
            .get(module)
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect()
    }

    /// Returns what the path or glob `path`, from the top, names: the module
    /// of a path, or the module expression of a glob; none where no module
    /// stands there, or where a part of the glob is no `*`, `**` or name.
    pub(super) fn named(&self, path: &str) -> Option<Named> {
        let (path, own) = match path.strip_suffix(&format!("/{OWN}")) {
            Some(folder) => (folder, true),
            None => (path, path == OWN),
        };
        if !path.contains('*') {
            let module = self
                .by_path
                .get(path)
                .or_else(|| self.by_path.get(stem(path)))?;
            return Some(Named {
                module: module.clone(),
                own,
            });
        }
        let parts: Vec<&str> = path.split('/').collect();
        let fixed = parts.iter().take_while(|part| !part.contains('*')).count();
        let top = parts.get(..fixed)?.join("/");
        let module = self.by_path.get(&top)?;
        let mut rest: Vec<&str> = parts.get(fixed..)?.to_vec();
        if let Some(last) = rest.last_mut() {
            *last = last.strip_suffix(".py").unwrap_or(last);
        }
        let mut written: Vec<&str> = Vec::new();
        for part in rest {
            match (written.last().copied(), part) {
                (Some("*"), "**") | (Some("**"), "*") => {
                    written.pop();
                    written.push("**");
                }
                (_, "*" | "**") => written.push(part),
                (_, name) if !name.contains('*') && !name.is_empty() => written.push(name),
                _ => return None,
            }
        }
        let tail = written.join(".");
        Some(Named {
            module: format!("{module}.{tail}"),
            own,
        })
    }
}

/// Returns whether the module expression `expression` names `module` or a
/// package that holds it: each `*` one part, and each `**` one part or
/// more.
pub(super) fn covers(expression: &str, module: &str) -> bool {
    let wanted: Vec<&str> = expression.split('.').collect();
    let held: Vec<&str> = module.split('.').collect();
    covered(&wanted, &held, Reach::Below)
}

/// Returns whether the module expression `expression` names `module`
/// itself, as an ignored import's pattern names a module: each `*` one part,
/// each `**` one part or more, and no module below.
pub(super) fn names_alone(expression: &str, module: &str) -> bool {
    let wanted: Vec<&str> = expression.split('.').collect();
    let held: Vec<&str> = module.split('.').collect();
    covered(&wanted, &held, Reach::Alone)
}

/// Returns whether the parts `wanted` name a run of `held` from its first
/// part, as [`covers`] reads it, or, where `reach` is [`Reach::Alone`], all
/// of `held`.
fn covered(wanted: &[&str], held: &[&str], reach: Reach) -> bool {
    match (wanted.split_first(), held.split_first()) {
        (None, rest) => reach == Reach::Below || rest.is_none(),
        (Some(_), None) => false,
        (Some((&"**", rest)), Some((_, after))) => (0..=after.len()).any(|skip| {
            after
                .get(skip..)
                .is_some_and(|tail| covered(rest, tail, reach))
        }),
        (Some((part, rest)), Some((name, after))) => {
            (*part == "*" || part == name) && covered(rest, after, reach)
        }
    }
}

/// Returns the modules among `under` that an expression of `written`
/// names, as `reach` says.
fn written_names<'m>(
    under: &BTreeSet<&'m str>,
    written: &[String],
    reach: Reach,
) -> BTreeSet<&'m str> {
    under
        .iter()
        .filter(|module| {
            written.iter().any(|expression| {
                let wanted: Vec<&str> = expression.split('.').collect();
                let held: Vec<&str> = module.split('.').collect();
                covered(&wanted, &held, reach)
            })
        })
        .copied()
        .collect()
}

/// Returns the fewest modules of `named`, among the modules `under`, each
/// of which names with those below it modules of `named` alone, and which
/// together name each module of `named`; none where no such modules do.
fn fewest(under: &BTreeSet<&str>, named: &BTreeSet<&str>) -> Option<BTreeSet<String>> {
    let mut fewest: Vec<&str> = Vec::new();
    for module in named {
        let below = format!("{module}.");
        let whole = under
            .range(*module..)
            .take_while(|held| *held == module || held.starts_with(&below))
            .all(|held| named.contains(held));
        if whole && !fewest.iter().any(|kept| covers(kept, module)) {
            fewest.push(module);
        }
    }
    named
        .iter()
        .all(|module| fewest.iter().any(|kept| covers(kept, module)))
        .then(|| fewest.into_iter().map(str::to_owned).collect())
}

/// Returns the sets of the expressions of `spread` that are not empty, the
/// smaller first and, of one size, in the order of `spread`; `spread` alone
/// where it holds more than six.
fn subsets(spread: &[String]) -> Vec<Vec<String>> {
    if spread.len() > 6 {
        return vec![spread.to_vec()];
    }
    let mut subsets: Vec<Vec<String>> = (1_u32..1 << spread.len())
        .map(|mask| {
            spread
                .iter()
                .zip(0_u32..)
                .filter(|(_, at)| mask & (1 << at) != 0)
                .map(|(expression, _)| expression.clone())
                .collect()
        })
        .collect();
    subsets.sort_by_key(Vec::len);
    subsets
}

/// Returns each expression that `expression` stands for where each `**`
/// is kept or taken as no part: import-linter's `**` is one part or more,
/// and a native glob's none or more.
fn spread(expression: &str) -> Vec<String> {
    let mut spread: Vec<Vec<&str>> = vec![Vec::new()];
    for part in expression.split('.') {
        let mut grown = Vec::new();
        for parts in spread {
            let mut kept = parts.clone();
            kept.push(part);
            grown.push(kept);
            if part == "**" {
                grown.push(parts);
            }
        }
        spread = grown;
    }
    spread
        .into_iter()
        .filter(|parts| !parts.is_empty())
        .map(|parts| parts.join("."))
        .collect()
}
