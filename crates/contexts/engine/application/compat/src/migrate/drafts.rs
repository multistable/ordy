// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration drafts before it writes: each contract's rules, the units that they and their files need, and each ignored import's exceptions and accepts, beside the rules that they set aside; and the migration's whole course, from the contracts read to the documents written.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role};

use crate::contract::{Contract, Form as Declared};
use crate::modules::Modules;
use crate::translate::{Session, Translated, translated};

use super::places::Places;
use super::read::Aside as Kind;
use super::read::{Notes, Read};
use super::{Cause, Left, Migration};

/// A rule that a contract is drafted into, which a configuration
/// declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    /// Its id, among the rules of its file.
    pub(super) id: String,
    /// What it says.
    pub(super) form: Form,
    /// The paths that its subject can name, from the top, which place it.
    pub(super) subject: Vec<String>,
    /// The paths that its second set can name.
    pub(super) second: Vec<String>,
    /// The folder of the local file that declares it, none at the top.
    pub(super) home: Option<String>,
}

/// What a drafted rule says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// A forbid: its sets, each a list of selectors' texts.
    Forbid {
        /// Its members.
        from: Vec<String>,
        /// Its second set.
        to: Vec<String>,
        /// Its set to avoid.
        avoiding: Option<Vec<String>>,
        /// Whether it judges what its members name.
        direct: bool,
    },
    /// An acyclic rule over units, each by the path of its folder or
    /// module.
    Acyclic {
        /// Its members' paths.
        members: Vec<String>,
        /// Its universe's text.
        universe: String,
        /// Its set to avoid, where its members are units of their own.
        avoiding: String,
        /// The place among the migration's patterns of the match whose
        /// units are its members, where one is.
        pattern: Option<usize>,
    },
}

/// A match of units that one `[[units]]` declares: every folder and module
/// a number of parts below a folder, each a `*` (13.2 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Pattern {
    /// What its units' names open with, before a `/`.
    pub(super) prefix: String,
    /// The folder that its units stand below.
    pub(super) top: String,
    /// How many parts below it.
    pub(super) generation: usize,
    /// The paths of its units on the head.
    pub(super) members: Vec<String>,
}

impl Pattern {
    /// Returns the text of its parts, each a `*`, joined by `/`.
    pub(super) fn stars(&self) -> String {
        vec!["*"; self.generation].join("/")
    }

    /// Returns the name of its unit at `path`, where it is one.
    pub(super) fn name(&self, path: &str) -> Option<String> {
        let rest = path.strip_prefix(&self.top)?.strip_prefix('/')?;
        Some(format!("{}/{rest}", self.prefix))
    }
}

/// A unit that the migration declares, open, at a folder or a module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Unit {
    /// Its layers, top first, each a list of paths inside it, and whether
    /// those of one level may load each other; none where it has none.
    pub(super) layers: Vec<(Vec<String>, bool)>,
    /// Whether every child must be a layer, and the children that need
    /// not, where it is exhaustive.
    pub(super) exhaustive: Option<Vec<String>>,
    /// The words of its layers' rules: why and what to do.
    pub(super) words: (Option<String>, Option<String>),
}

/// The rule that an exception or an accept sets aside.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Target {
    /// A rule that the contract declares, by its place among the
    /// contract's rules.
    Declared(usize),
    /// The rule of a layer of the unit at a path, by the layer's path.
    Layer(String, String),
}

/// An exception or an accept drafted from an ignored import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Aside {
    /// The rule that it sets aside.
    pub(super) target: Target,
    /// Whether it is an exception or an accept.
    pub(super) kind: Kind,
    /// Its first end, the paths of the importing modules' own files.
    pub(super) from: Vec<String>,
    /// Its second end, the paths of the imported modules' own files and
    /// `ext:` and the external packages.
    pub(super) to: Vec<String>,
    /// The paths from the top of the files of its two ends.
    pub(super) paths: (Vec<String>, Vec<String>),
    /// Why.
    pub(super) why: String,
    /// The owner that its note names.
    pub(super) owner: Option<String>,
    /// The place of its ignored import among the contract's.
    pub(super) ignore: usize,
}

/// A contract drafted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Drafted {
    /// The contract's id, as the file gives it.
    pub(super) id: String,
    /// Its type.
    pub(super) kind: String,
    /// Why it is not migrated, where it is not.
    pub(super) not: Option<String>,
    /// Its rules that a configuration declares.
    pub(super) rules: Vec<Rule>,
    /// The paths of the units whose layers' rules or exhaustive set are its
    /// own, with the paths of the layers that make rules.
    pub(super) layered: Vec<(String, Vec<String>)>,
    /// Its exceptions and accepts.
    pub(super) asides: Vec<Aside>,
    /// Its ignored imports, each as written, with its line and whether it
    /// matches an import of the graph.
    pub(super) ignores: Vec<(String, Option<usize>, bool)>,
    /// Its why and its fix.
    pub(super) words: (Option<String>, Option<String>),
    /// What of it is left.
    pub(super) left: Vec<Left>,
    /// The places of the ignored imports that it keeps, as an exception or
    /// as the accepts of what they hide.
    pub(super) held: BTreeSet<usize>,
}

/// What every drafting reads.
pub(super) struct Drafting<'a, 'g, 'bytes, R: Role> {
    /// The modules of the compatible reading.
    pub(super) modules: &'a Modules<'g, 'bytes, R>,
    /// Their paths among the repository's.
    pub(super) places: &'a Places,
    /// The session, as the compatible reading reads it.
    pub(super) session: &'a Session,
    /// The units declared so far, by their paths.
    pub(super) units: &'a mut BTreeMap<String, Unit>,
    /// The matches of units declared so far.
    pub(super) patterns: &'a mut Vec<Pattern>,
}

impl Drafted {
    /// Lists `what` of the contract as left, for `cause`.
    pub(super) fn leave(&mut self, cause: Cause, what: &str, line: Option<usize>) {
        self.left.push(Left {
            cause,
            contract: self.id.clone(),
            what: what.to_owned(),
            line,
        });
    }
}

/// Returns `contract` drafted, or not migrated where the compatible
/// reading does not judge it or no native form says it.
fn drafted<R: Role>(
    drafting: &mut Drafting<'_, '_, '_, R>,
    (contract, notes): (&Contract, &Notes),
) -> Drafted {
    let mut drafted = Drafted {
        id: contract.id.clone(),
        kind: contract.kind.clone(),
        words: (notes.why.clone(), notes.fix.clone()),
        ..Drafted::default()
    };
    let undeclared = match translated(drafting.modules, drafting.session, contract) {
        Translated::NotJudged(why) => {
            drafted.leave(Cause::NotMigrated, &contract.id, notes.line);
            drafted.not = Some(why);
            return drafted;
        }
        Translated::Rules { undeclared, .. } => undeclared,
        Translated::Siblings { .. } => Vec::new(),
    };
    let ignored = match &contract.form {
        Declared::Forbidden(form) => {
            super::forbids::forbidden(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::Protected(form) => {
            super::forbids::protected(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::Independence(form) => {
            super::layered::independence(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::Layers(form) => {
            super::layered::layers(drafting, (form, &undeclared), &mut drafted);
            &form.ignored
        }
        Declared::Siblings(form) => {
            super::siblings::siblings(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::NotJudged(why) => {
            drafted.not = Some(why.clone());
            return drafted;
        }
    };
    if drafted.not.is_some() {
        drafted.leave(Cause::NotMigrated, &contract.id, notes.line);
        return drafted;
    }
    super::asides::drafted(drafting, (ignored, notes), &mut drafted);
    drafted
}

/// Returns the contracts of `read` migrated on `graph`, whose modules, as
/// the compatible reading reads them, are `modules`, standing at `places`.
///
/// # Errors
///
/// Why nothing is migrated: a root package is not found, or what the
/// migration writes does not read as a configuration, which is a fault of
/// the migration's own.
pub(super) fn migrated<R: Role, M: Role>(
    graph: &Graph<'_, R>,
    modules: &Modules<'_, '_, M>,
    places: &Places,
    read: &Read,
) -> Result<Migration, String> {
    let external = read.options.says("include_external_packages");
    let excluded = read.options.says("exclude_type_checking_imports");
    let session = Session::of(modules, read.roots.clone(), (external, excluded))?;
    let mut units: BTreeMap<String, Unit> = BTreeMap::new();
    let mut patterns: Vec<Pattern> = Vec::new();
    let mut drafting = Drafting {
        modules,
        places,
        session: &session,
        units: &mut units,
        patterns: &mut patterns,
    };
    let mut contracts: Vec<Drafted> = read
        .contracts
        .iter()
        .map(|(contract, notes)| drafted(&mut drafting, (contract, notes)))
        .collect();
    super::homes::placed(&mut contracts, (&mut units, &patterns), places);
    let names = super::homes::named(&units, &patterns);
    let when = if excluded { "loaded" } else { "mentioned" };
    let settings = super::written::Settings {
        universe: places.universe().to_owned(),
        when: when.to_owned(),
        roots: read
            .roots
            .iter()
            .map(|root| (root.clone(), places.folders(root)))
            .collect(),
        names,
        patterns,
    };
    super::taken::kept(graph, (&mut contracts, &units), &settings)?;
    Ok(super::written::migration(&contracts, &units, &settings))
}
