// SPDX-License-Identifier: MIT OR Apache-2.0
//! Codebases as written, drawn from seeds, under roots that are given or under the roots of several projects; `written/small.rs` draws small ones of two to four projects, as the reference model draws those that it reads on every order; `written/modelled.rs` gives each to `link` as files with their facts, and to the reference model as its own codebase, with the hop word of each statement and the names that each file binds stated by its own table.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use facts::{Body, Clause, Guard, Within};
use fastrand::Rng;
use model::written::writable;
use model::{Imported, Origin};
use ordy_graph::LazyMode;

mod layout;
pub(crate) mod modelled;
mod small;

pub(crate) use layout::{Layout, Projects};
use layout::{PROJECTS, ROOTS, mirrored};
pub(crate) use small::small;

/// Where a drawn statement stands in its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    /// At the top level of the file.
    Top,
    /// In a top-level `if` block.
    If,
    /// In the body of a top-level `if __name__ == "__main__":`, a main
    /// guard.
    Main,
    /// In a top-level `with` block.
    With,
    /// In the `try` clause of a top-level `try` statement.
    Try,
    /// In the body of a class.
    Class,
    /// In the body of a function.
    Function,
    /// In the body of a method.
    Method,
    /// In the body of a class that stands in a function.
    ClassInFunction,
    /// In the body of an `if TYPE_CHECKING:`.
    TypeChecking,
    /// In a function that stands in the body of an `if TYPE_CHECKING:`.
    FunctionUnderTypeChecking,
    /// In the body of an `if TYPE_CHECKING:` that stands in a function.
    TypeCheckingInFunction,
}

/// The twelve places where a statement is drawn to stand.
const STANDS: [Stands; 12] = [
    Stands::Top,
    Stands::If,
    Stands::Main,
    Stands::With,
    Stands::Try,
    Stands::Class,
    Stands::Function,
    Stands::Method,
    Stands::ClassInFunction,
    Stands::TypeChecking,
    Stands::FunctionUnderTypeChecking,
    Stands::TypeCheckingInFunction,
];

impl Stands {
    /// Returns the bodies and the guards of a statement that stands so,
    /// from the outside in, as a file's facts hold them.
    pub(super) fn within(self) -> Vec<Within> {
        let class = || Within::Body(Body::Class { name: "C".into() });
        let function = || Within::Body(Body::Function { name: "f".into() });
        let method = || Within::Body(Body::Method { name: "m".into() });
        let checking = Within::Guard(Guard::TypeChecking);
        match self {
            Self::Top => Vec::new(),
            Self::If | Self::Main => vec![Within::Guard(Guard::If)],
            Self::With => vec![Within::Guard(Guard::With)],
            Self::Try => vec![Within::Guard(Guard::Try(Clause::Try { finally: false }))],
            Self::Class => vec![class()],
            Self::Function => vec![function()],
            Self::Method => vec![class(), method()],
            Self::ClassInFunction => vec![function(), class()],
            Self::TypeChecking => vec![checking],
            Self::FunctionUnderTypeChecking => vec![checking, function()],
            Self::TypeCheckingInFunction => vec![function(), Within::Guard(Guard::If), checking],
        }
    }

    /// Returns whether a statement that stands so binds a name of its
    /// module: at the top level or in a top-level block, a main guard
    /// among them, and not in the body of an `if TYPE_CHECKING:`.
    pub(super) const fn binds_in_the_module(self) -> bool {
        matches!(
            self,
            Self::Top | Self::If | Self::Main | Self::With | Self::Try
        )
    }
}

/// One drawn import: what it names, the name that `as` binds it to, where
/// it stands, the line on which its statement starts, and whether it is
/// written `lazy` and its name used while its module loads.
#[derive(Clone, Debug)]
pub(crate) struct Statement {
    /// What the import names, in the model's own form.
    pub(crate) imported: Imported,
    /// The name after `as`, where one is drawn.
    pub(super) alias: Option<&'static str>,
    /// Where the statement stands.
    pub(super) stands: Stands,
    /// The line on which the statement starts: one of the lines 2 to 9,
    /// after the first, on which a file's list of lazy modules stands.
    pub(crate) line: NonZeroU32,
    /// Whether the statement is written `lazy`.
    pub(super) lazy: bool,
    /// Whether the bound name is used while the module loads.
    pub(super) used: bool,
    /// Whether the run's lazy mode, or the file's list of lazy modules,
    /// makes the import lazy.
    pub(super) made_lazy: bool,
}

/// Under what a codebase is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Under {
    /// Roots that are given.
    Given,
    /// The roots of several projects.
    Projects,
}

/// A drawn codebase as written.
#[derive(Clone, Debug)]
pub(crate) struct Written {
    /// The files' paths, each once.
    pub(crate) paths: Vec<String>,
    /// How the roots are found.
    pub(crate) layout: Layout,
    /// The roots, in the codebase's order, each once.
    pub(crate) roots: Vec<String>,
    /// Each file's imports.
    pub(crate) imports: Vec<Vec<Statement>>,
    /// Each file's definitions: the name and where its statement stands.
    pub(super) definitions: Vec<Vec<(&'static str, Stands)>>,
    /// The modules that each file lists as lazy, by one statement that
    /// stands before its imports; none for a file with no list.
    pub(super) listed: Vec<Option<Vec<String>>>,
    /// The lazy mode of the codebase's runs.
    pub(crate) lazy: LazyMode,
}

/// Returns a text drawn from `texts`; the empty text where there is none.
fn one(rng: &mut Rng, texts: &[&'static str]) -> &'static str {
    rng.choice(texts).copied().unwrap_or_default()
}

/// Returns a dotted name of 1 to `most` parts drawn from `parts`.
fn dotted(rng: &mut Rng, parts: &[&'static str], most: usize) -> String {
    let parts: Vec<&str> = (0..rng.usize(1..=most)).map(|_| one(rng, parts)).collect();
    parts.join(".")
}

/// Returns a drawn folder: the top, `src` or `lib`, or up to two folders
/// under one of them; the empty path for the top. Where the codebase is
/// drawn under several projects, the folders are drawn from fewer names, and
/// more often under `src` and `lib`, so that two projects often hold a
/// folder of one name.
fn folder(rng: &mut Rng, under: Under) -> String {
    let (firsts, laters): (&[&str], &[&str]) = if under == Under::Projects {
        (&["", "src", "src", "lib", "lib"], &["a", "ns", "ns", "ns"])
    } else {
        (
            &["", "", "", "src", "lib"],
            &["a", "a", "b", "b", "ns", "ns", "my-pkg"],
        )
    };
    let mut parts = vec![one(rng, firsts)];
    for _ in 0..rng.usize(0..=2) {
        parts.push(one(rng, laters));
    }
    parts.retain(|part| !part.is_empty());
    parts.join("/")
}

/// Returns a drawn path in `folder`: a package's file, a module, or a
/// file that is neither.
fn path(rng: &mut Rng, folder: &str) -> String {
    let file = one(
        rng,
        &[
            "__init__.py",
            "__init__.py",
            "__init__.py",
            "a.py",
            "a.py",
            "b.py",
            "b.py",
            "c.py",
            "c.py",
            "__main__.py",
            "class.py",
            "note.txt",
            "a.pyi",
        ],
    );
    if folder.is_empty() {
        file.to_owned()
    } else {
        format!("{folder}/{file}")
    }
}

/// Returns the dotted names that `paths` spell under `roots`: each path's
/// folders from a root that holds it, one after the other, and then its
/// file's name less its ending `.py`, an `__init__.py` adding none; and
/// of those names, the ones that an import statement can write.
pub(crate) fn spelled(paths: &[String], roots: &[String]) -> Vec<String> {
    let mut names = BTreeSet::new();
    for path in paths {
        for root in roots {
            let rest = if root == "." {
                Some(path.as_str())
            } else {
                path.strip_prefix(root)
                    .and_then(|rest| rest.strip_prefix('/'))
            };
            let Some(rest) = rest else {
                continue;
            };
            let mut parts: Vec<&str> = rest.split('/').collect();
            let file = parts.pop().unwrap_or_default();
            parts.extend(file.strip_suffix(".py").filter(|name| *name != "__init__"));
            for count in 1..=parts.len() {
                let name: Vec<&str> = parts.iter().take(count).copied().collect();
                if name.iter().all(|part| writable(part)) {
                    names.insert(name.join("."));
                }
            }
        }
    }
    names.into_iter().collect()
}

/// Returns a dotted name: three times in four one of `spelled`, where
/// there is one, and else 1 to 3 parts drawn from a few, some of which no
/// path holds.
fn name(rng: &mut Rng, spelled: &[String]) -> String {
    match rng.choice(spelled) {
        Some(name) if rng.usize(0..4) > 0 => name.clone(),
        _ => dotted(rng, &["a", "b", "c", "ns", "ext", "gone"], 3),
    }
}

/// Returns a drawn origin: a dotted name from the top, or 1 to 3 dots
/// with up to 2 parts after them.
fn origin(rng: &mut Rng, spelled: &[String]) -> Origin {
    if rng.bool() {
        Origin::Absolute {
            module: name(rng, spelled),
        }
    } else {
        let level = NonZeroU32::new(rng.u32(1..=3)).unwrap_or(NonZeroU32::MIN);
        let module = rng.bool().then(|| dotted(rng, &["a", "b", "c", "ns"], 2));
        Origin::Relative { level, module }
    }
}

/// Returns a drawn import, whose names are mostly among `spelled`; one
/// in five that is no star import is given another name to bind, which
/// is `__getattr__` for one in seven of those.
fn statement(rng: &mut Rng, spelled: &[String]) -> Statement {
    let imported = match rng.usize(0..10) {
        0 | 1 => Imported::Module {
            module: name(rng, spelled),
        },
        2 => Imported::Star {
            origin: origin(rng, spelled),
        },
        3..=6 => {
            let whole = name(rng, spelled);
            match whole.rsplit_once('.') {
                Some((module, last)) => Imported::Name {
                    origin: Origin::Absolute {
                        module: module.to_owned(),
                    },
                    name: last.to_owned(),
                },
                None => Imported::Module { module: whole },
            }
        }
        _ => Imported::Name {
            origin: origin(rng, spelled),
            name: one(rng, &["a", "b", "c", "x"]).to_owned(),
        },
    };
    let star = matches!(imported, Imported::Star { .. });
    Statement {
        imported,
        alias: (!star && rng.usize(0..5) == 0)
            .then(|| one(rng, &["a", "b", "c", "a", "b", "c", "__getattr__"])),
        stands: rng.choice(STANDS).unwrap_or(Stands::Top),
        line: NonZeroU32::new(rng.u32(2..=9)).unwrap_or(NonZeroU32::MIN),
        lazy: rng.usize(0..4) == 0,
        used: rng.bool(),
        made_lazy: false,
    }
}

/// Returns `statement` written once more in its file, where it stands and
/// on a line drawn again.
fn again(rng: &mut Rng, statement: &Statement) -> Statement {
    Statement {
        line: NonZeroU32::new(rng.u32(2..=9)).unwrap_or(NonZeroU32::MIN),
        ..statement.clone()
    }
}

/// Returns `import a.b` for the first `from a import b` of `imports` that
/// names its module from the top, standing where that one stands and on
/// a line below it, so that it gives the edges of that statement once
/// more, and the edge to the file of `a.b` as certain; none where
/// `imports` holds no such statement.
fn as_a_module(imports: &[Statement]) -> Option<Statement> {
    imports
        .iter()
        .find_map(|statement| match &statement.imported {
            Imported::Name {
                origin: Origin::Absolute { module },
                name,
            } => Some(Statement {
                imported: Imported::Module {
                    module: format!("{module}.{name}"),
                },
                alias: None,
                line: statement.line.saturating_add(1),
                ..statement.clone()
            }),
            Imported::Name {
                origin: Origin::Relative { .. },
                ..
            }
            | Imported::Module { .. }
            | Imported::Star { .. } => None,
        })
}

/// Returns a codebase drawn from `rng` under roots that are given: up to
/// 14 files in 1 to 4 folders, under one of eight lists of roots, each
/// file with up to 5 imports, one file in two with one of them written
/// once more on a drawn line, one in three with its first `from a import
/// b` written as `import a.b` on the line below, and up to 3 definitions,
/// `__getattr__` and `__path__` among their names; `__getattr__` is also
/// among the names that an import is given to bind.
pub(crate) fn written(rng: &mut Rng) -> Written {
    drawn(rng, Under::Given)
}

/// Returns a codebase drawn from `rng` as [`written`] draws one, under
/// the roots of one of seven lists of projects, its folders drawn so that
/// two projects often hold a folder of one name.
pub(crate) fn in_projects(rng: &mut Rng) -> Written {
    drawn(rng, Under::Projects)
}

/// Returns up to 3 definitions for each of `paths`, drawn from `rng`:
/// the name and where its statement stands; with `__path__` among those
/// of an `__init__.py`, in place of each `x` that one defines, and,
/// where the codebase is drawn under several projects, at the top level
/// of one in two more.
fn definitions(rng: &mut Rng, paths: &[String], under: Under) -> Vec<Vec<(&'static str, Stands)>> {
    let mut definitions: Vec<Vec<(&'static str, Stands)>> = paths
        .iter()
        .map(|_| {
            (0..rng.usize(0..=3))
                .map(|_| {
                    let name = one(rng, &["a", "b", "c", "a", "b", "c", "x", "__getattr__"]);
                    let stands = [Stands::Top, Stands::Top, Stands::If, Stands::With];
                    let stands = if rng.bool() {
                        &stands
                    } else {
                        STANDS.as_slice()
                    };
                    (name, rng.choice(stands).copied().unwrap_or(Stands::Top))
                })
                .collect()
        })
        .collect();
    for (path, definitions) in paths.iter().zip(&mut definitions) {
        if !path.ends_with("__init__.py") {
            continue;
        }
        for definition in definitions
            .iter_mut()
            .filter(|definition| definition.0 == "x")
        {
            definition.0 = "__path__";
        }
        if under == Under::Projects && rng.bool() {
            definitions.push(("__path__", Stands::Top));
        }
    }
    definitions
}

/// Returns a codebase drawn from `rng`, under given roots or under the
/// roots of several projects.
fn drawn(rng: &mut Rng, under: Under) -> Written {
    let folders: Vec<String> = (0..rng.usize(1..=4)).map(|_| folder(rng, under)).collect();
    let paths: BTreeSet<String> = (0..rng.usize(3..=14))
        .map(|_| {
            let folder = rng.choice(&folders).cloned().unwrap_or_default();
            path(rng, &folder)
        })
        .collect();
    let paths: Vec<String> = if under == Under::Projects {
        mirrored(rng, &paths)
    } else {
        paths.into_iter().collect()
    };
    let layout = if under == Under::Projects {
        Layout::projects(rng.choice(PROJECTS).unwrap_or_default())
    } else {
        Layout::given(rng.choice(ROOTS).unwrap_or_default())
    };
    let roots = layout.roots();
    let spelled = spelled(&paths, &roots);
    let imports = paths
        .iter()
        .map(|_| {
            let mut imports: Vec<Statement> = (0..rng.usize(0..=5))
                .map(|_| statement(rng, &spelled))
                .collect();
            if rng.bool() {
                let written = rng.choice(&imports).map(|first| again(rng, first));
                imports.extend(written);
            }
            if rng.usize(0..3) == 0 {
                imports.extend(as_a_module(&imports));
            }
            imports
        })
        .collect();
    let definitions = definitions(rng, &paths, under);
    let listed: Vec<Option<Vec<String>>> = paths
        .iter()
        .map(|_| {
            (rng.usize(0..3) == 0)
                .then(|| (0..rng.usize(1..=3)).map(|_| name(rng, &spelled)).collect())
        })
        .collect();
    let lazy = if rng.usize(0..5) == 0 {
        LazyMode::All
    } else {
        LazyMode::Normal
    };
    let mut written = Written {
        paths,
        layout,
        roots,
        imports,
        definitions,
        listed,
        lazy,
    };
    written.mark_lazy();
    written
}
