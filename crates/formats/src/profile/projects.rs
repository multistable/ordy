// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list by project of a profile: each project with its own roots and those that it dropped, as a reader holds it, its JSON value, and how it is read (9.7 to 9.9 of `docs/spec/profile.md`).

use serde_json::{Map, Value, json};

use super::listed::Bounded;
use super::parts::{
    DroppedRoot, RootSource, UsedRoot, Why, bounded, dropped_root, dropped_value, each_once,
    optional, used_root, used_value, why, why_into,
};
use super::read::{ProfileError, refuse};

/// The list by project, by its path in a profile.
const FIELD: &str = "roots.by_project";

/// A project of the list by project, with its own roots as the roots were found (9.7 to 9.9 of `docs/spec/profile.md`); or a `pyproject.toml` at a path through a link, which founds no project and has no root (9.10 there).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The path of the `pyproject.toml`: none for the top that holds none.
    pub file: Option<String>,
    /// The project's own roots, each with the source by which this project found it: those that its file states and that are not dropped, in the order stated, or its inferred roots; none for a file at a path through a link.
    pub used: Bounded<UsedRoot>,
    /// The roots that its file states and that are dropped, in the order stated.
    pub dropped: Bounded<DroppedRoot>,
    /// Why it was passed over: none where it was not.
    pub why: Option<Why>,
}

impl Project {
    /// Returns the project as a JSON value: its `file` where it has one, `used`, `dropped`, and, where it was passed over, `why` with what that `why` calls for beside it.
    pub(super) fn value(&self) -> Value {
        let mut fields = Map::new();
        if let Some(file) = &self.file {
            fields.insert("file".to_owned(), json!(file));
        }
        fields.insert("used".to_owned(), self.used.value("roots", used_value));
        fields.insert(
            "dropped".to_owned(),
            self.dropped.value("roots", dropped_value),
        );
        if let Some(why) = &self.why {
            why_into(&mut fields, why);
        }
        Value::Object(fields)
    }

    /// Returns the project's folder as the list is ordered by it: none for the top, whether it holds a file or not, and else the path of its file less the file's name.
    fn folder(&self) -> Option<&str> {
        let file = self.file.as_deref()?;
        file.rsplit_once('/').map(|(folder, _)| folder)
    }

    /// Returns whether this is a `pyproject.toml` at a path through a link, which founds no project.
    fn linked(&self) -> bool {
        matches!(self.why, Some(Why::Link { .. }))
    }

    /// Returns whether the project's own roots hold together: one at least, each folder once, none `given`, each `stated` one by the project's own file, and `inferred` ones as [`Project::inferred`] says, so that they are of one source; and none at all for a file at a path through a link.
    fn rooted(&self) -> bool {
        if self.linked() {
            return self.used.total() == 0;
        }
        let roots = self.used.items();
        let own = |root: &UsedRoot| match &root.source {
            RootSource::Given => false,
            RootSource::Stated { file } => self.file.as_ref() == Some(file),
            RootSource::Inferred => self.inferred(),
        };
        let once = roots.iter().enumerate().all(|(place, root)| {
            roots
                .iter()
                .skip(place + 1)
                .all(|other| other.folder != root.folder)
        });
        self.used.total() >= 1 && once && roots.iter().all(own)
    }

    /// Returns whether the project's roots are inferred: its own folder alone, or its own folder and then its folder `src` (1.18 of `docs/spec/graph.md`), the top's folder being `.`.
    fn inferred(&self) -> bool {
        let home = self.folder().unwrap_or(".");
        let src = if home == "." {
            "src".to_owned()
        } else {
            format!("{home}/src")
        };
        let at = |root: &UsedRoot, folder: &str| {
            matches!(root.source, RootSource::Inferred) && root.folder == folder
        };
        match self.used.items() {
            [own] => at(own, home),
            [own, under] => at(own, home) && at(under, &src),
            _ => false,
        }
    }

    /// Returns whether the project's roots dropped hold together with it: each stated by the project's own file, each once for a path judged, and, where its roots are stated, none of a folder that is a root of its own.
    fn drops(&self) -> bool {
        let own = |dropped: &DroppedRoot| self.file.as_ref() == Some(&dropped.file);
        let rooted = |dropped: &DroppedRoot| {
            self.used
                .items()
                .iter()
                .any(|root| root.folder == dropped.folder)
        };
        each_once(self.dropped.items())
            && self
                .dropped
                .items()
                .iter()
                .all(|dropped| own(dropped) && (self.inferred() || !rooted(dropped)))
    }

    /// Returns whether what the project carries of being passed over holds together: no `why` where it has no file; where it carries `form` or `invalid`, its inferred roots and no root dropped; and where it carries `link`, no root dropped and a `listed_at` that is another path than its `file`.
    fn passed(&self) -> bool {
        let Some(why) = &self.why else {
            return true;
        };
        let held = match why {
            Why::Form { .. } | Why::Invalid { .. } => self.inferred(),
            Why::Link { listed_at } => self.file.as_ref() != Some(listed_at),
        };
        self.file.is_some() && held && self.dropped.total() == 0
    }

    /// Returns whether `after` may stand directly after this project in the list: its folder comes after this one's, or it is a `pyproject.toml` at a path through a link at the top, and this is the top with no file.
    fn before(&self, after: &Self) -> bool {
        self.folder() < after.folder()
            || (self.file.is_none() && after.folder().is_none() && after.linked())
    }
}

/// Returns the project that `fields` state: none where its `file` is no text or is empty, where `used` or `dropped` is no list that holds together, each of its items a root or a root dropped as the flat lists read one, where `why` is another word or lacks what it calls for beside it, or where a `detail` or a `listed_at` stands with no `why`.
fn project(fields: &Map<String, Value>) -> Option<Project> {
    let file = optional(fields, "file").ok()?;
    let used = bounded(fields.get("used")?.as_object()?, "roots", FIELD, used_root).ok()?;
    let dropped = bounded(
        fields.get("dropped")?.as_object()?,
        "roots",
        FIELD,
        dropped_root,
    )
    .ok()?;
    let beside = fields.get("detail").or_else(|| fields.get(Why::LISTED_AT));
    let why = match (fields.get("why"), beside) {
        (None, None) => None,
        (Some(_), _) => Some(why(fields)?),
        (None, Some(_)) => return None,
    };
    Some(Project {
        file,
        used,
        dropped,
        why,
    })
}

/// Returns the list by project that `part` states, held together by itself: its projects each once, the top first and then in the order of their folders' paths, only the first without a `file`, a `pyproject.toml` at a path through a link standing by its own folder, after the top where that is its folder; and each project with roots of its own, roots dropped and a `why` that hold together with it.
pub(super) fn by_project(part: &Map<String, Value>) -> Result<Bounded<Project>, ProfileError> {
    let projects = bounded(part, "projects", FIELD, project)?;
    let ordered = projects
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.before(after)));
    // A project with no file has no folder, as the top's has none: so the strict order leaves one of them at most, and it is first; a file at a path through a link at the top stands directly after it, and after no other entry of the top's folder, so it is never the list's first entry.
    let headed = !projects
        .items()
        .first()
        .is_some_and(|first| first.linked() && first.folder().is_none());
    if !(ordered && headed) {
        return Err(refuse(
            FIELD,
            "projects each once, the top first and then in the order of their folders' paths, only the first without a `file`",
        ));
    }
    if !projects.items().iter().all(Project::rooted) {
        return Err(refuse(
            FIELD,
            "projects that each have one root or more of their own, each once, none `given`, each `stated` by the project's own `file`, and `inferred` ones alone, the project's folder and then its `src` where two; and no root for a `why` of `link`",
        ));
    }
    if !projects.items().iter().all(Project::drops) {
        return Err(refuse(
            FIELD,
            "projects whose roots dropped are each stated by the project's own `file`, each once for a path judged, none of a folder that is a `stated` root of the project's own",
        ));
    }
    if !projects.items().iter().all(Project::passed) {
        return Err(refuse(
            FIELD,
            "projects that carry `why` only with a `file` and no root dropped: with their `inferred` roots for `form` or `invalid`, and with a `listed_at` that is another path than the `file` for `link`",
        ));
    }
    Ok(projects)
}
