// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that the building engine answers in the native reading: the head's tree and the history, the configuration at the head's top, the head's commit and the base, both graphs built, the files that the change touches and the head does not read whole, and the default rules, with those that the configuration declares, judged on both (`docs/spec/check.md`).

use std::collections::BTreeMap;
use std::path::Path;

use declarations::{
    Attached, Declarations, Found, Grants, Placed, Resolved, RuleFiles, Says, Taken, Why, resolve,
};
use graph::{Alignment, Atoms, Base, Builder, FileId, Forest, Graph, Head};
use ports::{Caches, Parser, Projects, Revisions, Tree, TreeError, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, through};
use super::contracts::contracts;
use super::scoped::scoped;
use crate::Because;
use crate::build;
use crate::check::{self, Judged, LocalFile, Misdeclared, Named, RuleChanges, Unjudged, Wrong};
use crate::impact;
use crate::resolve::{self, Side, refused, unbuilt};

/// Returns the moves from the base's tree `base` to the head's tree `head`,
/// as the trees tell them, each from a path of the base to a path of the
/// head (7.11 of `docs/spec/rules.md`); a move whose path is no text pairs
/// nothing, since no file of a graph stands at such a path.
///
/// # Errors
///
/// As [`Tree::moved_since`].
fn moves<H: Tree, B: Tree>(head: &H, base: &B) -> Result<check::Moves, TreeError> {
    let moved = head.moved_since(base)?;
    let texts = moved.into_iter().filter_map(|each| {
        let (from, to) = (each.from.text()?, each.to.text()?);
        Some((from.to_owned(), to.to_owned()))
    });
    Ok(texts.collect())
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
    /// Returns the check of the change of the folder that `asked` names:
    /// its head, the working tree there, or the revision that `asked`
    /// names, against the base, each merge base of the head's commit and
    /// `base`, or of the default branch of the history's remote where
    /// `base` names none, naming as many rules and breaches of each as
    /// `named` says.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::judge`](super::Engine::judge).
    pub(super) fn judged(
        &self,
        asked: &Asked,
        base: Option<&str>,
        named: Named,
    ) -> Result<Judged, Unjudged> {
        let folder = asked.folder();
        let trees = &self.outside().trees;
        let head = refused(folder, Side::Head);
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(&head)?;
            let tree = history.tree(at).map_err(&head)?;
            return self.judged_on(asked, (&tree, &history), (base, named));
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(&head)?;
        let history = trees.history(Path::new(folder)).map_err(&head)?;
        self.judged_on(asked, (&tree, &history), (base, named))
    }

    /// Returns the check of [`Building::judged`], whose head is `tree`, in
    /// the repository whose history is `history`.
    fn judged_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        (tree, history): (&T, &W::History),
        (base, most): (Option<&str>, Named),
    ) -> Result<Judged, Unjudged> {
        let folder = asked.folder();
        let projects = &self.outside().projects;
        let entries = self.entries_of(folder, tree).map_err(unbuilt(Side::Head))?;
        let listed = through(folder, &entries).map_err(unbuilt(Side::Head))?;
        let (configuration, files, policy, beneath) =
            self.configured_on((tree, &listed), folder)?;
        let declarations = &files.declarations;
        let resolved = resolve::resolved(history, folder, asked.revision(), base)?;
        let (snapshot, said, linked) = self
            .built_through(folder, tree, (&entries, &listed), asked.roots())
            .map_err(unbuilt(Side::Head))?;
        let (mut bases, mut snapshots, mut moved) = (Vec::new(), Vec::new(), Vec::new());
        for commit in &resolved.base.commits {
            let at_base = history.tree(commit).map_err(refused(folder, Side::Base))?;
            let (snapshot, said, _) = self
                .built(folder, &at_base, asked.roots())
                .map_err(unbuilt(Side::Base))?;
            moved.push(moves(tree, &at_base).map_err(refused(folder, Side::Head))?);
            bases.push((at_base, said));
            snapshots.push(snapshot);
        }
        let head = Graph::of(&snapshot);
        if let Some(policy) = &policy {
            matched(policy, &head)?;
        }
        let file = configuration.as_ref().map(|it| it.file.as_str());
        let plain: Vec<Graph<'_, Base>> = snapshots.iter().map(Graph::of).collect();
        let (made, forest, carried) = units_on(&head, declarations, (&plain, &moved), file)?;
        let head = head.with_units(&forest);
        // The head's atoms are lent to all that the check asks of the head
        // beside the judging, so that a universe, a glob or a kind that many
        // rules share is found once.
        let atoms = Atoms::of(&head);
        let base_graphs: Vec<Graph<'_, Base>> = plain
            .iter()
            .zip(&carried)
            .map(|(base, forest)| base.with_units(forest))
            .collect();
        // A file with no module name is no member of a default rule and no
        // file of a route of one, so reading it whole could change no breach
        // of either; a rule that the configuration declares may weigh it,
        // named or not; and one that a base names otherwise, or not at all,
        // is moved into what they judge (4.3 of `docs/spec/check.md`).
        let (rules, made_rules, refused, scope) = scoped(&atoms, declarations, &made, file)?;
        let weighed: Vec<_> = rules.iter().chain(&made_rules).cloned().collect();
        let unread = check::unread_of(&head, &said, &weighed);
        let named = |path: &str| head.file(path).and_then(|file| head.module(file));
        let named_at = |at: usize, path: &str| {
            let graph = base_graphs.get(at)?;
            graph.file(path).and_then(|file| graph.module(file))
        };
        let changed = check::changed((tree, &said), &bases, &unread, named, named_at);
        check::unread_refused(folder, changed)?;
        let graphs: Vec<(Graph<'_, Base>, &check::Moves)> =
            base_graphs.into_iter().zip(&moved).collect();
        let outside = (said.installers.as_slice(), linked.ignored.as_slice());
        let mut told = findings(&atoms, &made, &weighed);
        told.extend(scope.found.iter().map(misdeclared).chain(beneath));
        let base_files = self.based(folder, &bases);
        let standing = standing(&base_files, &made.asides);
        let declared = (
            &rules[..],
            &made_rules[..],
            &scope.narrowed,
            (&made.asides[..], &standing[..]),
        );
        let ruling = (declared, refused.as_slice(), told);
        let checked = check::ruled_with(&atoms, &graphs, ruling, (outside, most));
        Ok(Judged {
            commit: resolved.head,
            working: asked.revision().is_none(),
            base: resolved.base,
            configuration,
            local_files: made.locals.iter().map(local_file).collect(),
            refuses: checked.refuses,
            totals: checked.totals,
            rules: checked.rules,
            declarations: checked.declarations,
            rule_changes: rule_changes(&base_files, &files),
            new: checked.new,
            owed: checked.owed,
            paid: checked.paid,
            profile: build::profiled(&snapshot, &said, &linked, tree.revision()),
            contracts: contracts(tree, projects, folder, None).is_ok(),
        })
    }

    /// Returns the rule files of each tree of `bases`, the base's trees of
    /// the folder at `folder`, read as the head's are: none of one whose
    /// configuration or a local file does not read or is refused, which
    /// refuses nothing of the check (3.11 of `docs/spec/check.md`).
    fn based<T: Tree, S>(&self, folder: &str, bases: &[(T, S)]) -> Vec<Option<RuleFiles>> {
        let read = |tree: &T| {
            let entries = self.entries_of(folder, tree).ok()?;
            let listed = through(folder, &entries).ok()?;
            let (_, files, _, _) = self.configured_on((tree, &listed), folder).ok()?;
            Some(files)
        };
        bases.iter().map(|(tree, _)| read(tree)).collect()
    }
}

/// Returns, of each of `asides`, the head's exceptions and accepts, whether
/// a tree of the base, whose rule files `based` holds, declares it too: a
/// standing one, which the change does not add (16.6 of
/// `docs/spec/rules.md`). Where a tree's rule files do not read, every
/// accept of the head is standing, so that it takes on only what the base
/// owes and growth is new: a check that cannot read the base loosens
/// nothing (3.11 of `docs/spec/check.md`). Where the head holds no accept,
/// the one aside that standing changes, none is.
fn standing(based: &[Option<RuleFiles>], asides: &[Placed]) -> Vec<bool> {
    let accept = |placed: &Placed| matches!(placed.aside.taken, Taken::Accept { .. });
    if !asides.iter().any(accept) {
        return vec![false; asides.len()];
    }
    let Some(read) = based.iter().map(Option::as_ref).collect::<Option<Vec<_>>>() else {
        return asides.iter().map(accept).collect();
    };
    let standing = |placed: &Placed| {
        read.iter()
            .any(|base| base.declarations.declares(&placed.aside))
    };
    asides.iter().map(standing).collect()
}

/// Returns what the change did to what the rule files of the base, as
/// `based` holds each tree's, declare, against `head`, the head's: each
/// rule change, or that a tree's rule files do not read (3.12 of
/// `docs/spec/check.md`).
fn rule_changes(based: &[Option<RuleFiles>], head: &RuleFiles) -> RuleChanges {
    let Some(read) = based.iter().map(Option::as_ref).collect::<Option<Vec<_>>>() else {
        return RuleChanges::Unread;
    };
    RuleChanges::Listed(declarations::rule_changes(&read, head))
}

/// What a check's tree declares: the configuration at the top, where one
/// is; its rule files, the configuration's and the local files beneath it,
/// with the rules that they declare; the policy of its `impact`, where it
/// states one, with its file; and the finding of each `[tool.ordy]` beneath
/// the top.
pub(super) type Configured = (
    Option<check::Configured>,
    RuleFiles,
    Option<(::impact::Policy, String)>,
    Vec<Misdeclared>,
);

/// Returns what the tree `tree` of the folder at `folder`, which `through`
/// reads through its links, declares, each file read by `projects`: the
/// configuration at its top, then its local files (section 3 of
/// `docs/spec/check.md`).
///
/// # Errors
///
/// As [`check::configuration`], [`check::locals`] and [`policed`].
pub(super) fn configured(
    (tree, through): (&impl Tree, &ports::ReadThrough<'_>),
    projects: &impl Projects,
    folder: &str,
) -> Result<Configured, Unjudged> {
    let refuse = |error| -> Unjudged { refused(folder, Side::Head)(error).into() };
    let read = check::configuration((tree, through), projects, folder, refuse)?;
    let policy = policed(folder, read.as_ref())?;
    let (locals, documents, beneath) = check::locals((tree, through), projects, &refuse)?;
    let (configuration, files) = rule_files(read, (locals, documents));
    Ok((configuration, files, policy, beneath))
}

/// Returns the configuration that `read` holds, where it holds one, and
/// the rule files of its tree: its document and what it declares, with
/// `locals`, the local files beneath it, each with its document.
pub(super) fn rule_files(
    read: Option<check::Read>,
    (locals, documents): (Vec<declarations::Local>, Vec<(String, declarations::Table)>),
) -> (Option<check::Configured>, RuleFiles) {
    let (configuration, root, mut declarations) = match read {
        Some((configured, _, declarations, document)) => {
            let root = (configured.file.clone(), document);
            (Some(configured), Some(root), declarations)
        }
        None => (None, None, Declarations::default()),
    };
    declarations.locals = locals;
    let files = RuleFiles {
        root,
        locals: documents,
        declarations,
    };
    (configuration, files)
}

/// Holds that `policy`, with the file that holds it, names tests of `head`
/// wherever it names some.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], with the first key that names none, as
/// [`impact::unmatched_declarations`] gives it.
pub(super) fn matched(
    (policy, file): &(::impact::Policy, String),
    head: &Graph<'_, Head>,
) -> Result<(), Unjudged> {
    impact::unmatched_declarations(policy, head).map_or(Ok(()), |why| {
        Err(Unjudged::InvalidConfiguration {
            file: file.clone(),
            line: None,
            why: Because::of(why),
        })
    })
}

/// Returns the policy that the configuration `read` of the folder at
/// `folder` holds in its table `impact`, where it holds one, with its
/// file: read as `impact` reads it, so that a policy that `impact` would
/// refuse refuses the check too.
///
/// # Errors
///
/// [`Unjudged::UnknownKey`] and [`Unjudged::InvalidConfiguration`], as the
/// policy's reading gives them.
pub(super) fn policed(
    folder: &str,
    read: Option<&check::Read>,
) -> Result<Option<(::impact::Policy, String)>, Unjudged> {
    let Some((configured, Some((table, paths)), _, _)) = read else {
        return Ok(None);
    };
    let empty = Builder::default()
        .freeze()
        .map_err(|refused| crate::question::Unanswered::Unbuilt {
            folder: folder.to_owned(),
            why: refused.to_string(),
        })
        .map_err(unbuilt(Side::Head))?;
    let policy = impact::policy(&configured.file, (table, paths), &Graph::of(&empty))?;
    Ok(Some((policy, configured.file.clone())))
}

/// Returns `attached`, a local file as the head places it, as the check
/// tells it.
fn local_file(attached: &Attached) -> LocalFile {
    LocalFile {
        file: attached.file.clone(),
        units: attached.units.clone(),
        rules: attached.rules.clone(),
        grants: attached.grants,
    }
}

/// Returns the finding of the declarations that `found` is (13.9 of
/// `docs/spec/rules.md`).
fn misdeclared(found: &Found) -> Misdeclared {
    let related = match &found.says {
        Says::Overridden {
            by,
            place: Some(place),
            ..
        } => vec![(by.clone(), place.clone())],
        Says::OverLimit(limited) => vec![(found.code.clone(), limited.place.clone())],
        Says::MatchesNothing(..)
        | Says::NotExhaustive(_)
        | Says::SameName(_)
        | Says::Unused { .. }
        | Says::Overridden { place: None, .. }
        | Says::NotAUnit(_)
        | Says::Outside(..) => Vec::new(),
    };
    Misdeclared {
        code: found.code.clone(),
        place: found.place.clone(),
        related,
        what: match &found.says {
            Says::MatchesNothing(of, pattern) => Wrong::NoUnit(*of, found.alone, pattern.clone()),
            Says::NotExhaustive(child) => Wrong::NotExhaustive {
                child: child.clone(),
                why: found.why.clone(),
                fix: found.fix.clone(),
            },
            Says::SameName(unit) => Wrong::SameName(unit.clone()),
            Says::Unused { path, to } => Wrong::Unused {
                path: path.clone(),
                to: to.clone(),
            },
            Says::Overridden {
                grant,
                echoed,
                to,
                by,
                ..
            } => Wrong::Overridden((key(grant), echoed.clone()), to.clone(), by.clone()),
            Says::NotAUnit(folder) => Wrong::NotAUnit(folder.clone()),
            Says::Outside(text, unit) => Wrong::Outside(text.clone(), unit.clone()),
            Says::OverLimit(limited) => Wrong::OverLimit(limited.clone()),
        },
    }
}

/// Returns the findings of the declarations that `made`, what they make on the
/// head whose atoms are `head`, tells beside the rules `weighed` that the check
/// judges: those of the units, and those of their grants (13.12, 13.13 of
/// `docs/spec/rules.md`).
fn findings(
    head: &Atoms<'_, Head>,
    made: &Resolved,
    weighed: &[rules::Declaration],
) -> Vec<Misdeclared> {
    let of_grants = declarations::weighed(head, &made.grants, weighed);
    let found = made.found.iter().chain(&of_grants).map(misdeclared);
    found.chain(unmembered(head, made)).collect()
}

/// Returns the finding of each rule that a template gives whose every instance
/// on the head whose atoms are `head`, of those that `made` judges, matches
/// nothing (1.24): once, of the template, at the rule's line (14.6 of
/// `docs/spec/rules.md`). None of a rule that is an error (1.29).
fn unmembered(head: &Atoms<'_, Head>, made: &Resolved) -> Vec<Misdeclared> {
    let mut found = Vec::new();
    for given in &made.given {
        let instances = given.rules.iter().filter_map(|id| {
            let at = made
                .rules
                .binary_search_by(|rule| rule.rule.id.as_str().cmp(id))
                .ok()?;
            Some(rules::declared(&made.rules.get(at)?.rule, head))
        });
        let unmatched: Result<Vec<_>, _> = instances.collect();
        let Ok(unmatched) = unmatched else {
            continue;
        };
        let none = |declared: &rules::Declared| declared.contains(&rules::Unmatched::Rule);
        if !unmatched.is_empty() && unmatched.iter().all(none) {
            found.push(Misdeclared {
                code: given.code.clone(),
                place: given.place.clone(),
                what: Wrong::Unmembered(given.id.clone()),
                related: Vec::new(),
            });
        }
    }
    found
}

/// Returns the key of `grant`, an entry that grants.
const fn key(grant: &Grants) -> &'static str {
    match grant {
        Grants::Reads(_) => "reads",
        Grants::Publishes(_) | Grants::PublishesTo(_) => "publishes",
    }
}

/// The units that declarations make on a head: what they make there, the
/// head's forest, and each base's, carried by the pairing of its files.
type Made = (Resolved, Forest<Head>, Vec<Forest<Base>>);

/// Returns what `declarations`, read from the file `file`, make on `head`
/// and on each of `bases`, whose moves from the head are `moved` (13.1 of
/// `docs/spec/rules.md`).
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`] where the units make no forest.
fn units_on(
    head: &Graph<'_, Head>,
    declarations: &Declarations,
    (bases, moved): (&[Graph<'_, Base>], &[check::Moves]),
    file: Option<&str>,
) -> Result<Made, Unjudged> {
    let paths: Vec<&str> = head
        .files()
        .map(|file| head.path(file).unwrap_or_default())
        .collect();
    let made = resolve(declarations, &paths);
    let units = made.units.iter().map(|unit| {
        let files = unit
            .files
            .iter()
            .filter_map(|at| head.file(paths.get(*at)?));
        (unit.name.clone(), files.collect())
    });
    let forest = Forest::of(head, units).map_err(|tangled| Unjudged::InvalidConfiguration {
        file: file.unwrap_or_default().to_owned(),
        line: None,
        why: Because::of(
            Why::words("The units make no forest: ")
                .quoting(&format!("{tangled:?}"))
                .then("."),
        ),
    })?;
    let carried = bases
        .iter()
        .zip(moved)
        .map(|(base, moves)| {
            let pairs = moves.iter().map(|(from, to)| (from.as_str(), to.as_str()));
            let aligned = Alignment::of(*base, *head).moved(pairs);
            let placed = placed(declarations, base, &aligned);
            let placed = |name: &str| placed.get(name).cloned().unwrap_or_default();
            Forest::carried(&forest, base, |file| aligned.base_file(file), placed)
        })
        .collect();
    Ok((made, forest, carried))
}

/// Returns the files of `base` that no file of the head is paired with by
/// `aligned`, each under the name of each unit that `declarations` make of
/// it by its path on the base: a file that the head lacks, or an empty
/// `__init__.py` whose move the pairing does not see, is placed by its
/// path, as units are declared (13.1 of `docs/spec/rules.md`). Where every
/// file of the base is paired, none is placed, and no unit is made of them.
fn placed(
    declarations: &Declarations,
    base: &Graph<'_, Base>,
    aligned: &Alignment<'_, '_>,
) -> BTreeMap<String, Vec<FileId<Base>>> {
    let unpaired: Vec<bool> = base
        .files()
        .map(|file| aligned.head_file(file).is_none())
        .collect();
    if !unpaired.contains(&true) {
        return BTreeMap::new();
    }
    let paths: Vec<&str> = base
        .files()
        .map(|file| base.path(file).unwrap_or_default())
        .collect();
    let mut placed: BTreeMap<String, Vec<FileId<Base>>> = BTreeMap::new();
    for unit in resolve(declarations, &paths).units {
        let files = unit
            .files
            .iter()
            .filter(|at| unpaired.get(**at) == Some(&true));
        let files = files.filter_map(|at| base.file(paths.get(*at)?));
        placed.entry(unit.name).or_default().extend(files);
    }
    placed
}
