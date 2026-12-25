// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration drafts before it writes: each contract's rules, the units that they and their files need, and each ignored import's exceptions and accepts, beside the rules that they set aside; and the migration's whole course, from the contracts read to the documents written.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Point, Role};

use crate::contract::{Contract, Form as Declared};
use crate::fields::Expression;
use crate::modules::Modules;
use crate::translate::{Session, Translated, translated};

use super::places::{Places, Standing};
use super::read::Aside as Kind;
use super::read::{Notes, Read};
use super::{Cause, Left, Migration};

mod forbids;
mod layered;
mod pairs;
mod siblings;
mod through;

/// A rule that a contract is drafted into, which a configuration
/// declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    /// Its id, among the rules of its file.
    pub(super) id: String,
    /// What it says.
    pub(super) form: Form,
    /// The paths that its subject can name, from the top, which place it;
    /// none where an external package is in it, which no folder holds.
    pub(super) subject: Vec<String>,
    /// The paths that its second set can name, as `subject` gives its own.
    pub(super) second: Vec<String>,
    /// The folder of the local file that declares it, none at the top.
    pub(super) home: Option<String>,
    /// The paths that its universe leaves out: those that compat's walk
    /// leaves out and that would give it a breach that compat does not find.
    pub(super) left_out: Vec<String>,
    /// What its second set names by its path that compat's walk does not
    /// name, outside the root packages or inside them, which its universe
    /// joins to them, so that it sees an import of it.
    pub(super) joined: Vec<Standing>,
}

impl Rule {
    /// Returns the rule `id` that says `form`, whose sets can name the paths
    /// `subject` and `second`, placed nowhere yet.
    pub(super) fn of(
        id: String,
        form: Form,
        (subject, second): (Vec<String>, Vec<String>),
    ) -> Self {
        Self {
            id,
            form,
            subject,
            second,
            home: None,
            left_out: Vec::new(),
            joined: Vec::new(),
        }
    }

    /// Returns it with a universe that joins `joined` to the root packages.
    pub(super) fn joining(self, joined: Vec<Standing>) -> Self {
        Self { joined, ..self }
    }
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
        /// The folder that it judges.
        top: String,
        /// Its set to avoid, where its members are units of their own.
        avoiding: String,
        /// The place among the migration's matches of the one whose units
        /// are its members, where one is.
        matched: Option<usize>,
    },
    /// A forbid from each unit of a match, by its place among the
    /// migration's matches, to the others, avoiding them.
    Siblings(usize),
}

/// A match of units that one `[[units]]` declares: every folder and module
/// below a folder whose parts are those of the match, each a `*` or a name
/// (13.2 of `docs/spec/rules.md`). Each contract whose units it gives
/// shares it, and one of them alone gives it layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Match {
    /// The folder that its units stand below, that before its first `*`.
    pub(super) top: String,
    /// Its parts below the folder.
    pub(super) parts: Vec<String>,
    /// The paths of its units on the head.
    pub(super) members: Vec<String>,
    /// The layers and the exhaustive set of its units.
    pub(super) unit: Unit,
}

impl Match {
    /// Returns its path from the top.
    pub(super) fn path(&self) -> String {
        format!("{}/{}", self.top, self.parts.join("/"))
    }

    /// Returns the name that its units' take, which opens with `prefix`: a
    /// `*` for each of its own.
    pub(super) fn named(&self, prefix: &str) -> String {
        let stars = self.parts.iter().filter(|part| *part == "*").cloned();
        let named: Vec<String> = std::iter::once(prefix.to_owned()).chain(stars).collect();
        named.join("/")
    }

    /// Returns the name of its unit at `path`, where it is one.
    pub(super) fn name(&self, prefix: &str, path: &str) -> Option<String> {
        let rest = path.strip_prefix(&self.top)?.strip_prefix('/')?;
        let held = rest.split('/').zip(&self.parts);
        let stood = held.filter(|(_, part)| *part == "*").map(|(held, _)| held);
        let named: Vec<&str> = std::iter::once(prefix).chain(stood).collect();
        Some(named.join("/"))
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
    /// The rule of a layer of a unit, by the layer's path.
    Layer(At, String),
}

/// A unit by where it is declared: the place of its match among the
/// migration's, where one makes it, and its path.
pub(super) type At = (Option<usize>, String);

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
    /// The units whose layers' rules or exhaustive set are its own, with the
    /// paths of the layers that make rules.
    pub(super) layered: Vec<(At, Vec<String>)>,
    /// Its exceptions and accepts.
    pub(super) asides: Vec<Aside>,
    /// Its ignored imports, each as written, with its line and whether it
    /// matches an import of the graph.
    pub(super) ignores: Vec<(String, Option<usize>, bool)>,
    /// Its why and its fix.
    pub(super) words: (Option<String>, Option<String>),
    /// The lines of its values, each with its key and its text.
    pub(super) lines: Vec<(String, String, usize)>,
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
    /// The statements that name something through a basedir.
    through: &'a [through::Through<R>],
    /// The units declared so far, by their paths.
    pub(super) units: &'a mut BTreeMap<String, Unit>,
    /// The matches of units declared so far.
    pub(super) matches: &'a mut Vec<Match>,
    /// The place of the contract drafted among the file's.
    pub(super) at: usize,
    /// The containers, each by its contract's place and its path, or its
    /// match's, whose units' layers find other breaches than compat.
    pub(super) parted: &'a BTreeSet<(usize, String)>,
}

impl<R: Role> Drafting<'_, '_, '_, R> {
    /// Returns the folder, the parts and the units on the head of a match
    /// that names what `expression`, whose modules are `names`, names: none
    /// where it is no pattern, its first part is one, it holds `**`, or the
    /// match names other modules on the head.
    pub(super) fn alike(
        &self,
        expression: &Expression,
        names: &[String],
    ) -> Option<(String, Vec<String>, Vec<String>)> {
        let parts: Vec<&str> = expression.parts().collect();
        let first = parts.iter().position(|part| part.contains('*'))?;
        if parts.contains(&"**") {
            return None;
        }
        let top = match self
            .places
            .folders(&parts.get(..first)?.join("."))
            .as_slice()
        {
            [top] => top.clone(),
            _ => return None,
        };
        let parts: Vec<String> = parts
            .iter()
            .skip(first)
            .map(|part| (*part).to_owned())
            .collect();
        let units: Option<BTreeSet<String>> =
            names.iter().map(|name| self.places.unit(name)).collect();
        let members = self.places.matched(&top, &parts);
        (units? == members).then(|| (top, parts, members.into_iter().collect()))
    }

    /// Returns the place of the match of `parts` below `top`, whose units on
    /// the head are `members`, with the layers and the exhaustive set of
    /// `unit` where it is some: that of another contract where one is
    /// declared and takes them, else one declared now.
    pub(super) fn matching(
        &mut self,
        (top, parts, members): (String, Vec<String>, Vec<String>),
        unit: Option<Unit>,
    ) -> usize {
        let taken = |held: &Match| unit.is_some() && held.unit != Unit::default();
        let standing = self
            .matches
            .iter_mut()
            .position(|held| held.top == top && held.parts == parts && !taken(held));
        if let Some(at) = standing {
            if let (Some(held), Some(unit)) = (self.matches.get_mut(at), unit) {
                held.unit = unit;
            }
            return at;
        }
        self.matches.push(Match {
            top,
            parts,
            members,
            unit: unit.unwrap_or_default(),
        });
        self.matches.len() - 1
    }
}

/// Returns whether a value's text `written`, of one line, holds `what`: as
/// the whole of it, or as one of the elements of a layer, with its
/// brackets or without.
fn says(written: &str, what: &str) -> bool {
    let bare = |text: &str| text.trim().trim_matches(['(', ')']).trim() == what;
    written == what || written.split(['|', ':']).any(bare)
}

impl Drafted {
    /// Lists `what` of the contract as left, for `cause`, with its line
    /// where one of its values under `key` says it, and the module `of` that
    /// it was left for, where its contract names several; once.
    pub(super) fn leave(&mut self, cause: Cause, (key, what): (&str, &str), of: Option<&str>) {
        let line = self
            .lines
            .iter()
            .find(|(held, text, _)| held == key && says(text, what))
            .map(|(_, _, line)| *line);
        self.list(cause, (what, line), of);
    }

    /// Lists `what`, at `line`, as [`Self::leave`] does.
    pub(super) fn list(
        &mut self,
        cause: Cause,
        (what, line): (&str, Option<usize>),
        of: Option<&str>,
    ) {
        let left = Left {
            cause,
            contract: self.id.clone(),
            what: what.to_owned(),
            module: of.map(str::to_owned),
            line,
        };
        if !self.left.contains(&left) {
            self.left.push(left);
        }
    }

    /// Returns whether it has no rule at all, nor a unit's exhaustive set.
    fn empty(&self) -> bool {
        self.rules.is_empty() && self.layered.is_empty()
    }
}

/// Why a contract that has no rule on the tree is not migrated, where what
/// it names is absent.
const ABSENT: &str = "No rule says it on this tree: what it would judge is in no module yet. Write its rule when the first one is added.";

/// Why one has no rule where each of its pairs is one that import-linter
/// skips.
const SKIPPED: &str = "No rule says it: import-linter judges none of its pairs, since each of its pairs is one module twice, or it has no pair.";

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
        lines: notes.lines.clone(),
        ..Drafted::default()
    };
    let read = translated(drafting.modules, drafting.session, contract);
    drafted.not = through::unsaid(drafting.modules, drafting.through, &read);
    let undeclared = match read {
        Translated::NotJudged(why) => {
            drafted.not = Some(why);
            Vec::new()
        }
        Translated::Rules { undeclared, .. } => undeclared,
        Translated::Siblings { .. } => Vec::new(),
    };
    if drafted.not.is_some() {
        drafted.list(Cause::NotMigrated, (&contract.id, notes.line), None);
        return drafted;
    }
    let ignored = match &contract.form {
        Declared::Forbidden(form) => {
            forbids::forbidden(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::Protected(form) => {
            forbids::protected(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::Independence(form) => {
            layered::independence(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::Layers(form) => {
            layered::layers(drafting, (form, &undeclared), &mut drafted);
            &form.ignored
        }
        Declared::Siblings(form) => {
            siblings::siblings(drafting, form, &mut drafted);
            &form.ignored
        }
        Declared::NotJudged(why) => {
            drafted.not = Some(why.clone());
            return drafted;
        }
    };
    if drafted.not.is_none() {
        drafted.not = through::shared(drafting.places, &drafted.rules);
    }
    if drafted.not.is_none() && drafted.empty() {
        let why = if drafted.left.is_empty() {
            SKIPPED
        } else {
            ABSENT
        };
        drafted.not = Some(why.to_owned());
    }
    if drafted.not.is_some() {
        drafted.rules.clear();
        drafted.layered.clear();
        drafted.list(Cause::NotMigrated, (&contract.id, notes.line), None);
        return drafted;
    }
    super::asides::drafted(drafting, (ignored, notes), &mut drafted);
    drafted
}

/// Returns the contracts of `read` migrated on `graph`, whose modules, as
/// the compatible reading reads them, are `modules`, standing at `places`:
/// drafted, and drafted again as long as the units' layers of a container
/// find other breaches than compat, each such container then one forbid for
/// each element.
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
    let point = read.options.point();
    let session = Session::of(modules, read.roots.clone(), (external, point))?;
    let when = match point {
        Point::AtImport => "at-import",
        Point::Loaded => "loaded",
        Point::Mentioned => "mentioned",
    };
    let through = through::through(modules, places, point);
    let mut parted: BTreeSet<(usize, String)> = BTreeSet::new();
    loop {
        let mut units: BTreeMap<String, Unit> = BTreeMap::new();
        let mut matches: Vec<Match> = Vec::new();
        let mut contracts: Vec<Drafted> = Vec::new();
        for (at, (contract, notes)) in read.contracts.iter().enumerate() {
            let mut drafting = Drafting {
                modules,
                places,
                session: &session,
                through: &through,
                units: &mut units,
                matches: &mut matches,
                at,
                parted: &parted,
            };
            contracts.push(drafted(&mut drafting, (contract, notes)));
        }
        super::homes::placed(&mut contracts, (&mut units, &matches), places);
        let roots = read.roots.iter();
        let settings = super::written::Settings {
            places,
            when: when.to_owned(),
            roots: roots
                .map(|root| (root.clone(), places.folders(root)))
                .collect(),
            names: super::homes::named(&units, &matches),
            matches,
        };
        let found = super::both::judged(graph, (&mut contracts, &units), &settings)?;
        if found.is_empty() {
            super::taken::kept(graph, (&mut contracts, &units), &settings)?;
            return Ok(super::written::migration(&contracts, &units, &settings));
        }
        parted.extend(found);
    }
}
