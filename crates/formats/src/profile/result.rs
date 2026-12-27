// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile and its parts, as a reader holds them, and the JSON value that a line carries.

use serde_json::{Map, Value, json};

use super::imports::Imports;
use super::links::{self, LeftLink};
use super::listed::{Bounded, Listed};
use super::parts::Roots;
use super::typical::{self, Assumed, Typical};
use super::unresolved::{self, UnresolvedCall};

/// The version of the profile's format, which every profile carries as `format_version`.
///
/// It is also the number in the name of the profile's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const PROFILE_VERSION: u32 = 2;

/// The point up to which a profile's cycles follow the edges, as a profile spells it under `when`.
pub const WHEN: &str = "at-import";

/// Which state of the files a profile read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    /// A revision that a history holds, by the id that the history gives it.
    Fixed {
        /// The revision's id.
        id: String,
    },
    /// The files as they stand in a folder: nothing names that state.
    Working,
}

impl Revision {
    /// The key of a revision that a history holds.
    pub const FIXED: &'static str = "fixed";
    /// The key of the files as they stand in a folder.
    pub const WORKING: &'static str = "working";

    /// Returns the revision as a JSON value: one object whose one key names which state it is.
    pub(crate) fn value(&self) -> Value {
        match self {
            Self::Fixed { id } => json!({ Self::FIXED: { "id": id } }),
            Self::Working => json!({ Self::WORKING: {} }),
        }
    }
}

/// What `profile` returns: what wrote it, which state of the files it read and the graph's digest, how many files of each kind the graph holds, the roots it was read under with the stated roots dropped, the projects passed over and each project with its own roots, what its import statements name outside it, its cycles at import, what was not read whole, and the calls whose names their files do not work out.
///
/// # Examples
///
/// ```
/// use ordy_formats::{
///     Affect, AtImport, Bounded, Cycles, External, Files, Imports, LeftLink, LeftOut, Listed, Missing,
///     NotThrough, Package, Possible, Profile, Project, Revision, RootSource, Roots, Several,
///     StandardLibrary, Typical, Unread, UnresolvedCall, UsedRoot,
/// };
///
/// let top = UsedRoot { folder: ".".to_owned(), source: RootSource::Inferred };
///
/// let profile = Profile {
///     producer: "ordy 0.1.0".to_owned(),
///     revision: Revision::Working,
///     digest: "ab".repeat(32),
///     files: Files { source: 2, test: 1, through_links: 0 },
///     roots: Roots {
///         used: Bounded::of(vec![top.clone()]),
///         dropped: Bounded::of(Vec::new()),
///         passed_over: Bounded::of(Vec::new()),
///         by_project: Bounded::of(vec![Project {
///             file: None,
///             used: Bounded::of(vec![top]),
///             dropped: Bounded::of(Vec::new()),
///             why: None,
///         }]),
///     },
///     imports: Imports {
///         external: External {
///             statements: 3,
///             standard_library: StandardLibrary { packages: 0, statements: 0 },
///             packages: Bounded::of(vec![Package { name: "requests".to_owned(), statements: 3, standard_library: false }]),
///         },
///         missing: Missing { statements: 1, names: 2 },
///         several: Several { names: 0 },
///     },
///     cycles: Cycles { count: 0, largest: None, possible: Possible { count: 0, largest: None } },
///     unread: Unread {
///         not_admitted: Listed::of(&["legacy.py".to_owned()]),
///         capped: Listed::of(&[]),
///         left_out: LeftOut {
///             links: Bounded::of(vec![LeftLink { path: "venv".to_owned(), why: NotThrough::Outside }]),
///             nested: Listed::of(&[]),
///             environments: Listed::of(&[]),
///             not_text: Listed::of(&[]),
///         },
///         cut_at_bound: false,
///     },
///     unresolved: Bounded::of(vec![UnresolvedCall {
///         path: "plugins.py".to_owned(),
///         line: 4,
///         called: "importlib.import_module".to_owned(),
///         tests: 1,
///     }]),
///     impact: Some(Typical {
///         changes: 12,
///         tests: 1,
///         affect: Affect::Quartiles { lower_quartile: 0, median: 1, upper_quartile: 1, sum: Some(8),
///             at_import: AtImport { lower_quartile: 0, median: 0, upper_quartile: 1, sum: Some(4) } },
///     }),
///     assumed: None,
/// };
///
/// assert_eq!(
///     profile.value().to_string(),
///     r#"{"format_version":2,"producer":"ordy 0.1.0","revision":{"working":{}},"digest":"abababababababababababababababababababababababababababababababab","files":{"source":2,"test":1,"through_links":0},"roots":{"used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":".","source":"inferred"}]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"passed_over":{"count":0,"total":0,"truncated":false,"projects":[]},"by_project":{"count":1,"total":1,"truncated":false,"projects":[{"used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":".","source":"inferred"}]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]}}]}},"imports":{"external":{"statements":3,"packages":{"count":1,"total":1,"truncated":false,"names":[{"name":"requests","statements":3,"standard_library":false}]},"standard_library":{"packages":0,"statements":0}},"missing":{"statements":1,"names":2},"several":{"names":0}},"cycles":{"when":"at-import","count":0,"possible":{"count":0}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":1,"total":1,"truncated":false,"links":[{"path":"venv","why":"outside"}]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"environments":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"cut_at_bound":false},"unresolved":{"count":1,"total":1,"truncated":false,"calls":[{"path":"plugins.py","line":4,"called":"importlib.import_module","tests":1}]},"impact":{"changes":12,"tests":1,"lower_quartile":0,"median":1,"upper_quartile":1,"sum":8,"at_import":{"lower_quartile":0,"median":0,"upper_quartile":1,"sum":4}}}"#
/// );
/// assert_eq!(Profile::read(&profile.value()), Ok(profile));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// What wrote the profile: the program's name and its version, one space apart.
    pub producer: String,
    /// Which state of the files was read.
    pub revision: Revision,
    /// The graph's digest, as 64 hexadecimal digits in small letters: one for two profiles by one producer exactly where they have one graph, with the same calls not worked out and the same files not read whole (section 11 of `docs/spec/profile.md`).
    pub digest: String,
    /// How many files of each kind the graph holds.
    pub files: Files,
    /// The roots that the graph was read under, and the projects passed over.
    pub roots: Roots,
    /// What the codebase's import statements name that is no file of it.
    pub imports: Imports,
    /// The graph's cycles at import.
    pub cycles: Cycles,
    /// What of the tree was not read whole, so that no count is taken for more than it is.
    pub unread: Unread,
    /// The calls whose names their files do not work out, each with how many tests reach its file (section 12 of `docs/spec/profile.md`).
    pub unresolved: Bounded<UnresolvedCall>,
    /// How many tests a typical change can affect, or why that is not known (section 13 of `docs/spec/profile.md`): what a profile written before it lacks.
    pub impact: Option<Typical>,
    /// What a typical change would be without what `--cut` takes, where it was asked (13.8 to 13.12 of `docs/spec/profile.md`).
    pub assumed: Option<Assumed>,
}

/// How many files of each kind a graph holds, and how many of them stand at paths through links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Files {
    /// How many source files.
    pub source: u64,
    /// How many test files.
    pub test: u64,
    /// How many of the files stand at paths through links: each is counted in `source` or in `test` too (3.6 of `docs/spec/profile.md`).
    pub through_links: u64,
}

/// A graph's cycles at import: how many there are, the largest, and those that only possible edges close.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cycles {
    /// How many cycles the graph holds.
    pub count: u64,
    /// The files of the largest cycle; none when the graph holds no cycle.
    pub largest: Option<Listed>,
    /// The cycles that only possible edges close.
    pub possible: Possible,
}

/// The cycles that only possible edges close: those of the possible graph that are no cycle of the certain graph (4.10 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Possible {
    /// How many there are.
    pub count: u64,
    /// The files of the largest of them; none when there is none.
    pub largest: Option<Listed>,
}

/// What of the tree a profile did not read whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The files that are not admitted.
    pub not_admitted: Listed,
    /// The capped files: of each, a part passed a cap and was not read.
    pub capped: Listed,
    /// What the tree holds and the codebase leaves out.
    pub left_out: LeftOut,
    /// Whether the reading of the tree's links is cut at the bound: a link is left out as past it, so that the links would have given more (5.12 of `docs/spec/profile.md`).
    pub cut_at_bound: bool,
}

/// What a tree holds and its codebase leaves out, each entry by its written path: the links that are left out, its nested trees, its environments, and its files whose name ends in `.py` and whose path is no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The links that are left out, each at a path at which it stands, with why, in the order of the written paths; a link that is read through is none of them.
    pub links: Bounded<LeftLink>,
    /// The nested trees, which are not entered.
    pub nested: Listed,
    /// The environments: the folders beneath the top that hold a `pyvenv.cfg`, whose files are not read.
    pub environments: Listed,
    /// The files whose name ends in `.py` and whose path is no text.
    pub not_text: Listed,
}

impl LeftOut {
    /// Returns what was left out as a JSON value: `links`, a list of links each with why, and `nested`, `environments` and `not_text`, each a list of entries.
    pub(crate) fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("links".to_owned(), links::value(&self.links));
        fields.insert("nested".to_owned(), self.nested.value());
        fields.insert("environments".to_owned(), self.environments.value());
        fields.insert("not_text".to_owned(), self.not_text.value());
        Value::Object(fields)
    }
}

impl Cycles {
    /// Returns the cycles as a JSON value: the point, how many, the largest where there is one, and those that only possible edges close.
    pub(crate) fn value(&self) -> Value {
        let mut cycles = Map::new();
        cycles.insert("when".to_owned(), json!(WHEN));
        cycles.insert("count".to_owned(), json!(self.count));
        if let Some(largest) = &self.largest {
            cycles.insert("largest".to_owned(), largest.value());
        }
        let mut possible = Map::new();
        possible.insert("count".to_owned(), json!(self.possible.count));
        if let Some(largest) = &self.possible.largest {
            possible.insert("largest".to_owned(), largest.value());
        }
        cycles.insert("possible".to_owned(), Value::Object(possible));
        Value::Object(cycles)
    }
}

impl Profile {
    /// Returns the profile as a JSON value, its fields in the page's order: the `result` of `profile`.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut unread = Map::new();
        unread.insert("not_admitted".to_owned(), self.unread.not_admitted.value());
        unread.insert("capped".to_owned(), self.unread.capped.value());
        unread.insert("left_out".to_owned(), self.unread.left_out.value());
        unread.insert("cut_at_bound".to_owned(), json!(self.unread.cut_at_bound));
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(PROFILE_VERSION));
        fields.insert("producer".to_owned(), json!(self.producer));
        fields.insert("revision".to_owned(), self.revision.value());
        fields.insert("digest".to_owned(), json!(self.digest));
        fields.insert(
            "files".to_owned(),
            json!({
                "source": self.files.source,
                "test": self.files.test,
                "through_links": self.files.through_links
            }),
        );
        fields.insert("roots".to_owned(), self.roots.value());
        fields.insert("imports".to_owned(), self.imports.value());
        fields.insert("cycles".to_owned(), self.cycles.value());
        fields.insert("unread".to_owned(), Value::Object(unread));
        fields.insert("unresolved".to_owned(), unresolved::value(&self.unresolved));
        if let Some(impact) = &self.impact {
            fields.insert("impact".to_owned(), typical::value(impact));
        }
        if let Some(assumed) = &self.assumed {
            fields.insert("assumed".to_owned(), typical::assumed_value(assumed));
        }
        Value::Object(fields)
    }
}
