// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract's session, its sides and its rules: what each form's reading shares, and the reading of a contract by its form.

use std::collections::BTreeMap;
use std::sync::Arc;

use graph::{Cut, Followed, IMPORT_STATEMENT, Node, Point, Role, Selector};
use rules::{Forbids, Form, Grain, Named, Rule, Subject, Universe};

use crate::contract::{Contract, Form as Declared, Ignored};
use crate::fields::Expression;
use crate::ignores;
use crate::modules::{Modules, Scope};

/// What a run of contracts shares: the session's options, read.
pub(crate) struct Session {
    /// The root packages, by name.
    pub(crate) roots: Vec<String>,
    /// Whether an external package may be named: the session's
    /// `include_external_packages`.
    pub(crate) external: bool,
    /// The edges that every rule follows.
    pub(crate) followed: Followed,
    /// The universe of every rule: the root packages' folders.
    pub(crate) universe: Universe,
    /// The universe's selector, as text.
    pub(crate) text: String,
}

/// How the modules of one side of a rule's breaches are named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// By each of these modules that holds the file or the package, each
    /// as a package where it says so: one list, which every rule that
    /// names a side by it shares.
    Among(Arc<Among>),
    /// By the module of the file itself.
    Own,
}

/// The modules that a side is named among, each with its scope, by name.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Among(BTreeMap<String, Scope>);

impl Among {
    /// Returns the side named among `names`, each in its scope, to share.
    pub(crate) fn of(names: impl IntoIterator<Item = (String, Scope)>) -> Arc<Self> {
        Arc::new(Self(names.into_iter().collect()))
    }

    /// Returns those of these modules that `node` is of, in the order of
    /// their names: of a file, its own module and each package above it
    /// that is among them, where the file is of it in its scope; of an
    /// external package, it and each package above it. Only those can
    /// hold it, so the side is looked up by them and never read whole.
    pub(crate) fn naming<R: Role>(
        &self,
        modules: &Modules<'_, '_, R>,
        node: Node<R>,
    ) -> Vec<String> {
        let own = match node {
            Node::File(file) => modules.name(file),
            Node::External(package) => modules.graph().external_name(package),
        };
        let mut named: Vec<String> =
            std::iter::successors(own, |name| name.rsplit_once('.').map(|(above, _)| above))
                .filter(|name| {
                    self.0.get(*name).is_some_and(|scope| match node {
                        Node::File(file) => modules.of_module(file, name, *scope),
                        Node::External(_) => true,
                    })
                })
                .map(str::to_owned)
                .collect();
        named.sort();
        named
    }
}

/// A native rule, with how its breaches are named in import-linter's
/// terms: the importing module and the imported one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Paired {
    /// The rule.
    pub(crate) rule: Rule,
    /// How its members are named.
    pub(crate) importer: Side,
    /// How what they reach is named.
    pub(crate) imported: Side,
    /// The scope in which a pair whose two modules overlap, the same module
    /// or, as packages, one inside the other, is none of the rule's, as
    /// import-linter skips it: the rule's sets are made once for every
    /// source module; none where every pair is the rule's.
    pub(crate) overlapping: Option<Scope>,
}

/// Returns whether `from`, the importing module, and `to`, the imported
/// one, overlap in `scope`: the same module, or, as packages, one inside
/// the other.
pub(crate) fn overlap(from: &str, to: &str, scope: Scope) -> bool {
    from == to || (scope == Scope::Package && (within(from, to) || within(to, from)))
}

/// What a contract is read into.
pub(crate) enum Translated<R: Role> {
    /// Rules, judged on the graph without the cut.
    Rules {
        /// The rules.
        rules: Vec<Paired>,
        /// The edges that its rules do not follow.
        cut: Cut<R>,
        /// How many imports, module to module, its ignored imports leave
        /// out.
        ignored: usize,
        /// Its warnings, each a line.
        warnings: Vec<String>,
        /// The children of an exhaustive contract's containers that no
        /// layer declares, in order; none for any other contract.
        undeclared: Vec<String>,
    },
    /// Packages whose children are judged for cycles, as import-linter's
    /// `acyclic_siblings` judges them.
    Siblings {
        /// The packages, the ancestors and those below them within the
        /// depth, outside the descendants skipped.
        packages: Vec<String>,
        /// The edges that are not followed.
        cut: Cut<R>,
        /// How many imports its ignored imports leave out.
        ignored: usize,
        /// Its warnings.
        warnings: Vec<String>,
    },
    /// The contract is not judged, with why.
    NotJudged(String),
}

/// Returns the union of `texts` as a selector's text, none where there is
/// none.
pub(crate) fn union(texts: &[String]) -> Option<String> {
    match texts {
        [] => None,
        [one] => Some(one.clone()),
        many => Some(format!("({})", many.join(" union "))),
    }
}

/// Returns the selector of `text`.
///
/// # Errors
///
/// Why the selector is refused, which a text written here never is.
pub(crate) fn selector(text: &str) -> Result<Selector, String> {
    Selector::read(text, "")
        .map_err(|refused| format!("the selector `{text}` is refused: {refused:?}"))
}

/// Returns a forbid of `rule`'s id, from `from` to `to`, avoiding
/// `avoiding` where it is some, read in `session`.
///
/// # Errors
///
/// Why a selector is refused.
pub(crate) fn forbid(
    session: &Session,
    id: String,
    (from, to, avoiding): (&str, &str, Option<&str>),
    forbids: Forbids,
) -> Result<Rule, String> {
    let avoiding = avoiding.map(selector).transpose()?;
    Ok(forbid_of(
        session,
        id,
        (selector(from)?, selector(to)?, avoiding),
        forbids,
    ))
}

/// Returns a forbid of `rule`'s id, from `from` to `to`, avoiding
/// `avoiding` where it is some, each a selector already read, in
/// `session`: a selector that several rules share is read once.
pub(crate) fn forbid_of(
    session: &Session,
    id: String,
    (from, to, avoiding): (Selector, Selector, Option<Selector>),
    forbids: Forbids,
) -> Rule {
    Rule {
        id,
        form: Form::Forbid {
            subject: Subject {
                set: from,
                grain: Grain::Files,
            },
            to,
            forbids,
            avoiding,
            granted: Vec::new(),
        },
        followed: session.followed.clone(),
        universe: session.universe.clone(),
    }
}

/// Returns whether `name` is in the package `package`: the package itself
/// or below it.
pub(crate) fn within(name: &str, package: &str) -> bool {
    name == package
        || name
            .strip_prefix(package)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// Returns the modules that `expressions` name, each once, in the order of
/// their names.
pub(crate) fn expanded<R: Role>(
    modules: &Modules<'_, '_, R>,
    expressions: &[Expression],
) -> Vec<String> {
    let mut names: Vec<String> = expressions
        .iter()
        .flat_map(|expression| modules.expand(expression))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Returns the first module of `names` that the graph does not hold, in
/// import-linter's words: neither a module of the codebase nor an external
/// package that a file imports.
pub(crate) fn absent<R: Role>(modules: &Modules<'_, '_, R>, names: &[String]) -> Option<String> {
    names
        .iter()
        .find(|name| !modules.holds(name) && modules.external(name).is_none())
        .map(|name| format!("Module '{name}' does not exist."))
}

impl Session {
    /// Returns the session of `roots`, its externals allowed where
    /// `external` says, and type-checking imports left out where
    /// `excluded` says.
    ///
    /// # Errors
    ///
    /// Where a root package is one that the codebase does not hold, in
    /// import-linter's words.
    pub(crate) fn of<R: Role>(
        modules: &Modules<'_, '_, R>,
        roots: Vec<String>,
        (external, excluded): (bool, bool),
    ) -> Result<Self, String> {
        let mut texts = Vec::new();
        for root in &roots {
            let Some(text) = modules.text(root, Scope::Package) else {
                return Err(format!(
                    "Could not find package '{root}' in your Python path."
                ));
            };
            texts.push(text);
        }
        let Some(text) = union(&texts) else {
            return Err("No root packages are named.".to_owned());
        };
        let named = Named::of(selector(&text)?)
            .ok_or_else(|| format!("the universe `{text}` names no plain set"))?;
        let point = if excluded {
            Point::Loaded
        } else {
            Point::Mentioned
        };
        Ok(Self {
            roots,
            external,
            followed: Followed::naming(point, &[IMPORT_STATEMENT]),
            universe: Universe::Named(named),
            text,
        })
    }
}

/// Returns what `contract` is read into on `modules`.
#[must_use]
pub(crate) fn translated<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    contract: &Contract,
) -> Translated<R> {
    let ignored: &Ignored = match &contract.form {
        Declared::NotJudged(why) => return Translated::NotJudged(why.clone()),
        Declared::Forbidden(form) => &form.ignored,
        Declared::Layers(form) => &form.ignored,
        Declared::Independence(form) => &form.ignored,
        Declared::Protected(form) => &form.ignored,
        Declared::Siblings(form) => &form.ignored,
    };
    let view = modules
        .graph()
        .view(graph::Certainty::Possible, &session.followed);
    let read = match ignores::read(modules, (&view, &session.followed), ignored) {
        Ok(read) => read,
        Err(why) => return Translated::NotJudged(why),
    };
    let alone = |rules: Vec<Paired>| (rules, Vec::new());
    let rules = match &contract.form {
        Declared::NotJudged(why) => Err(why.clone()),
        Declared::Forbidden(form) => {
            super::forbidden::rules(modules, session, &contract.id, form).map(alone)
        }
        Declared::Layers(form) => super::layers::layered(modules, session, &contract.id, form),
        Declared::Independence(form) => {
            super::layers::independent(modules, session, &contract.id, form).map(alone)
        }
        Declared::Protected(form) => {
            super::protected::rules(modules, session, &contract.id, form).map(alone)
        }
        Declared::Siblings(form) => {
            return match crate::nominate::packages(modules, form) {
                Ok(packages) => Translated::Siblings {
                    packages,
                    cut: read.cut,
                    ignored: read.count,
                    warnings: read.warnings,
                },
                Err(why) => Translated::NotJudged(why),
            };
        }
    };
    match rules {
        Ok((rules, undeclared)) => Translated::Rules {
            rules,
            cut: read.cut,
            ignored: read.count,
            warnings: read.warnings,
            undeclared,
        },
        Err(why) => Translated::NotJudged(why),
    }
}
