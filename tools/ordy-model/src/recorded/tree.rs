// SPDX-License-Identifier: MIT OR Apache-2.0
//! One small tree of the recorded cases: its roots, its files with what each holds, and the files whose statement is asked; and the families of trees, one for each committed file.

use crate::written::Imported;

use super::statement;
use super::{anywhere, first, hand, own_first, own_under, under};

/// Where an `__init__.py` assigns to `__path__`, one for each place that
/// 2.37 of `docs/spec/graph.md` names, and one whose value adds no folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Assigned {
    /// A plain assignment at the top level, of what `extend_path` gives.
    Plain,
    /// An annotated assignment at the top level, of the same.
    Annotated,
    /// An augmented assignment at the top level, which adds each folder of
    /// the package's name.
    Augmented,
    /// In the `try` clause of a `try` statement at the top level.
    Try,
    /// In the `except` clause of a `try` statement whose `try` clause
    /// raises nothing, so that no run takes it.
    Except,
    /// In an `if` block at the top level, which a run takes.
    If,
    /// In the body of a function that nothing calls.
    Function,
    /// In the body of a class.
    Class,
    /// In the body of an `if TYPE_CHECKING:`.
    TypeChecking,
    /// A plain assignment at the top level, of the path as it stands.
    Itself,
}

/// Each place of an assignment, with the word that the text spells it by.
const ASSIGNED: [(Assigned, &str); 10] = [
    (Assigned::Plain, "plain"),
    (Assigned::Annotated, "annotated"),
    (Assigned::Augmented, "augmented"),
    (Assigned::Try, "try"),
    (Assigned::Except, "except"),
    (Assigned::If, "if"),
    (Assigned::Function, "def"),
    (Assigned::Class, "class"),
    (Assigned::TypeChecking, "typing"),
    (Assigned::Itself, "itself"),
];

/// What `extend_path` gives a package for its path.
const EXTENDED: &str = "__import__(\"pkgutil\").extend_path(__path__, __name__)";

impl Assigned {
    /// Returns whether an `__init__.py` that assigns so extends its path as
    /// 2.37 reads it: by an assignment outside the body of every function,
    /// of every class and of an `if TYPE_CHECKING:`, whatever is assigned.
    #[must_use]
    pub const fn extends(self) -> bool {
        !matches!(self, Self::Function | Self::Class | Self::TypeChecking)
    }

    /// Returns the name that the file binds at its top level beside
    /// `__path__`: the function's, the class's, or `TYPE_CHECKING`.
    #[must_use]
    pub const fn beside(self) -> Option<&'static str> {
        match self {
            Self::Function => Some("extend"),
            Self::Class => Some("Extend"),
            Self::TypeChecking => Some("TYPE_CHECKING"),
            Self::Plain
            | Self::Annotated
            | Self::Augmented
            | Self::Try
            | Self::Except
            | Self::If
            | Self::Itself => None,
        }
    }

    /// Returns the file's text in Python.
    fn python(self) -> String {
        match self {
            Self::Plain => format!("__path__ = {EXTENDED}\n"),
            Self::Annotated => format!("__path__: list[str] = {EXTENDED}\n"),
            Self::Augmented => {
                "__path__ += __import__(\"pkgutil\").extend_path([], __name__)\n".to_owned()
            }
            Self::Try => {
                format!("try:\n    __path__ = {EXTENDED}\nexcept ImportError:\n    pass\n")
            }
            Self::Except => {
                format!("try:\n    pass\nexcept ImportError:\n    __path__ = {EXTENDED}\n")
            }
            Self::If => format!("if __name__:\n    __path__ = {EXTENDED}\n"),
            Self::Function => format!("def extend():\n    __path__ = {EXTENDED}\n"),
            Self::Class => format!("class Extend:\n    __path__ = {EXTENDED}\n"),
            Self::TypeChecking => {
                format!("TYPE_CHECKING = False\nif TYPE_CHECKING:\n    __path__ = {EXTENDED}\n")
            }
            Self::Itself => "__path__ = list(__path__)\n".to_owned(),
        }
    }
}

/// What one file of a tree holds: nothing, one statement, or two.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Text {
    /// Nothing: an empty file.
    Nothing,
    /// One import statement, at the top level.
    Import(Imported),
    /// An assignment to `__path__`.
    Path(Assigned),
    /// An assignment that binds a name at the top level, `name = None`.
    Binds(String),
    /// A function of a name at the top level, which raises
    /// `AttributeError` when it is called: under the name `__getattr__` it
    /// answers for no name.
    Defines(String),
    /// Two of them, the first and under it the second: an `__init__.py`
    /// that assigns to `__path__` and binds a name beside it.
    Two(Box<Self>, Box<Self>),
}

impl Text {
    /// Returns what `written` spells: an import statement as Python writes
    /// it, `path` and where it is assigned, `binds` or `defines` and a
    /// name, or two of them with `; ` between; none where it spells none
    /// of them.
    #[must_use]
    pub fn read(written: &str) -> Option<Self> {
        if let Some((first, second)) = written.split_once("; ") {
            let both = Self::read(first).zip(Self::read(second));
            return both.map(|(first, second)| Self::Two(Box::new(first), Box::new(second)));
        }
        let name = |name: &str| (!name.is_empty() && !name.contains(' ')).then(|| name.to_owned());
        if let Some(place) = written.strip_prefix("path ") {
            let assigned = ASSIGNED.iter().find(|(_, word)| *word == place)?;
            return Some(Self::Path(assigned.0));
        }
        if let Some(bound) = written.strip_prefix("binds ") {
            return name(bound).map(Self::Binds);
        }
        if let Some(defined) = written.strip_prefix("defines ") {
            return name(defined).map(Self::Defines);
        }
        statement::read(written).map(Self::Import)
    }

    /// Returns the text as [`Text::read`] reads it; none for an empty
    /// file, which is spelled by its path alone.
    #[must_use]
    pub fn written(&self) -> Option<String> {
        match self {
            Self::Nothing => None,
            Self::Import(imported) => Some(statement::written(imported)),
            Self::Path(assigned) => ASSIGNED
                .iter()
                .find(|(place, _)| place == assigned)
                .map(|(_, word)| format!("path {word}")),
            Self::Binds(name) => Some(format!("binds {name}")),
            Self::Defines(name) => Some(format!("defines {name}")),
            Self::Two(first, second) => {
                let both = first.written().zip(second.written());
                both.map(|(first, second)| format!("{first}; {second}"))
            }
        }
    }

    /// Returns the file's bytes, in Python: what the recorder writes.
    #[must_use]
    pub fn python(&self) -> String {
        match self {
            Self::Nothing => String::new(),
            Self::Import(imported) => format!("{}\n", statement::written(imported)),
            Self::Path(assigned) => assigned.python(),
            Self::Binds(name) => format!("{name} = None\n"),
            Self::Defines(name) => {
                format!("def {name}(*name):\n    raise AttributeError(*name)\n")
            }
            Self::Two(first, second) => format!("{}{}", first.python(), second.python()),
        }
    }

    /// Returns each statement of the file, in the file's order: none for
    /// an empty file, and each of the two of a file of two.
    #[must_use]
    pub fn statements(&self) -> Vec<&Self> {
        match self {
            Self::Nothing => Vec::new(),
            Self::Import(_) | Self::Path(_) | Self::Binds(_) | Self::Defines(_) => vec![self],
            Self::Two(first, second) => [first.statements(), second.statements()].concat(),
        }
    }
}

/// One small tree: what the recorder makes as folders and files, and what
/// a reader builds a codebase from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    /// The tree's name, one word, which no other tree bears.
    pub name: String,
    /// The roots that stand in every order, each a folder from the top, or
    /// `.` for the top itself.
    pub roots: Vec<String>,
    /// The roots that stand last on every order, after the others, in
    /// this order: they hold files that ask, and nothing that is asked for.
    pub last: Vec<String>,
    /// Each project of the tree, by its folder, with the roots that it
    /// gives in its own order (1.17, 2.36); none for a tree whose every
    /// root is one project's own folder. Python reads none of it.
    pub projects: Vec<(String, Vec<String>)>,
    /// The files, each by its path from the top with what it holds, in the
    /// order of their paths.
    pub files: Vec<(String, Text)>,
    /// The files whose one import statement is asked, in the order asked.
    pub asked: Vec<String>,
}

impl Tree {
    /// Returns each order of the tree's roots: every order of
    /// [`Tree::roots`], in the order of the places that each root takes,
    /// with [`Tree::last`] after them.
    #[must_use]
    pub fn orders(&self) -> Vec<Vec<String>> {
        let mut orders = vec![Vec::new()];
        for _ in &self.roots {
            orders = orders
                .into_iter()
                .flat_map(|order: Vec<String>| {
                    let rest = self.roots.iter().filter(|root| !order.contains(root));
                    let longer =
                        rest.map(|root| [order.as_slice(), std::slice::from_ref(root)].concat());
                    longer.collect::<Vec<_>>()
                })
                .collect();
        }
        for order in &mut orders {
            order.extend(self.last.iter().cloned());
        }
        orders
    }

    /// Returns `order`, one of [`Tree::orders`], as the text spells it: the
    /// roots that are ordered, with `>` between them.
    #[must_use]
    pub fn spelled(&self, order: &[String]) -> String {
        let ordered = order.len().saturating_sub(self.last.len());
        let roots: Vec<&str> = order.iter().take(ordered).map(String::as_str).collect();
        roots.join(">")
    }

    /// Returns each project of the tree, by its folder, with the roots
    /// that it gives in its own order, the top first and then in the
    /// order of the folders' paths: those that the description names, or,
    /// where it names none, each root as the one root of a project whose
    /// folder it is.
    #[must_use]
    pub fn by_project(&self) -> Vec<(String, Vec<String>)> {
        let mut projects = self.projects.clone();
        if projects.is_empty() {
            let roots = self.roots.iter().chain(&self.last);
            projects = roots
                .map(|root| (root.clone(), vec![root.clone()]))
                .collect();
        }
        projects.sort_by_key(|(folder, _)| (folder != ".", folder.clone()));
        projects
    }

    /// Returns the folder of the own project of the file at `path` (2.36):
    /// the deepest of [`Tree::by_project`] that the file stands under,
    /// the top standing above every file; none where no project holds it.
    #[must_use]
    pub fn own(&self, path: &str) -> Option<String> {
        let holds = |folder: &String| {
            let below = path.strip_prefix(folder.as_str());
            folder == "." || below.is_some_and(|below| below.starts_with('/'))
        };
        let depth = |folder: &String| if folder == "." { 0 } else { folder.len() };
        let folders = self.by_project().into_iter().map(|(folder, _)| folder);
        folders.filter(holds).max_by_key(depth)
    }

    /// Returns what the file at `path` holds; none for a path that is no
    /// file of the tree.
    #[must_use]
    pub fn text(&self, path: &str) -> Option<&Text> {
        let held = self.files.iter().find(|(file, _)| file == path);
        held.map(|(_, text)| text)
    }

    /// Returns the import statement of the file at `path`; none where the
    /// file holds none.
    #[must_use]
    pub fn statement(&self, path: &str) -> Option<&Imported> {
        match self.text(path)? {
            Text::Import(imported) => Some(imported),
            Text::Nothing | Text::Path(_) | Text::Binds(_) | Text::Defines(_) | Text::Two(..) => {
                None
            }
        }
    }
}

/// Returns the families of trees, each with the name of the file of
/// `tests/python/` that holds its answers, without its ending. First
/// those asked from a fourth root: the grid's trees of a first part;
/// those of a part inside an outer package whose name 0, 1, 2 and 3
/// `__init__.py` bear, those of 2 in two families, by whether the place
/// with no `__init__.py`, the third, holds the part as a package or a
/// module, so that no file is long to read; and the trees made by hand.
/// Then the same trees of the grid asked from the places themselves,
/// those of a part inside an outer package in the parts that `PARTS`
/// names, so that no file is long to read; and last the few trees whose
/// fourth root stands in every place of the order.
#[must_use]
pub fn families() -> Vec<(&'static str, Vec<Tree>)> {
    let holds = |tree: &Tree| {
        tree.text("c/ns/sub.py").is_some() || tree.text("c/ns/sub/__init__.py").is_some()
    };
    let (held, bare) = under(2).into_iter().partition(holds);
    let mut families = vec![
        ("first", first()),
        ("under-0", under(0)),
        ("under-1", under(1)),
        ("under-2-held", held),
        ("under-2-bare", bare),
        ("under-3", under(3)),
        ("hand", hand()),
        ("own-first", own_first()),
    ];
    for (inits, most, names) in PARTS {
        let trees = own_under(*inits);
        let parts = names.iter().zip(trees.chunks(*most));
        families.extend(parts.map(|(name, trees)| (*name, trees.to_vec())));
    }
    families.push(("anywhere", anywhere()));
    families
}

/// The families of the trees of a part inside an outer package that are
/// asked from the places: for each count of `__init__.py` that bear the
/// outer package's name, how many trees one family holds at most, in the
/// grid's order, and the families' names.
const PARTS: &[(usize, usize, &[&str])] = &[
    (0, 18, &["own-under-0-a", "own-under-0-b"]),
    (1, 38, &["own-under-1-a", "own-under-1-b"]),
    (2, 25, &["own-under-2-a", "own-under-2-b", "own-under-2-c"]),
    (3, 18, &["own-under-3-a", "own-under-3-b"]),
];
