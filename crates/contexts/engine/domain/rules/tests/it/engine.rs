// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine as an implementation of the reference model's pages: a model's graph frozen through a builder, a model's rule written in the engine's types through its selectors' canonical texts, and each answer read back into the model's types.

use std::collections::BTreeSet;

use graph::{
    Alignment, Base, Certainty, Cut, Followed, Graph, Head, Hop, Loads, Node, Point, Role,
    Selector, Signs, Witness,
};
use model::graph::{Certainty as Sure, Files, IMPORT_STATEMENT};
use model::laws::{Implementation, Model};
use model::rules::{
    self, Breach, Compared, Declared, Holds, Identity, Judgment, OnUnits, Proof, Rule, State,
};
use model::{Selector as Drawn, Unbound};
use ordy_rules as engine;

pub(crate) use self::frozen::frozen;

mod frozen;

/// The engine: each answer of the rules page from `ordy_rules` on a graph
/// that `graph` froze. A selector that no text writes, as a reach
/// given its own mechanisms, is asked of the model, which the graph crate's
/// sets are held to elsewhere; a rule that holds one is not judged.
pub(crate) struct Engine;

/// Returns `certainty` in the engine's words.
const fn certainty(certainty: Sure) -> Certainty {
    match certainty {
        Sure::Certain => Certainty::Certain,
        Sure::Possible => Certainty::Possible,
    }
}

/// Returns `certainty` in the model's words.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns `loads` in the engine's words.
const fn loads(loads: model::graph::Loads) -> Loads {
    match loads {
        model::graph::Loads::AtImport => Loads::AtImport,
        model::graph::Loads::Later => Loads::Later,
        model::graph::Loads::ForTypes => Loads::ForTypes,
    }
}

/// Returns `point` in the engine's words.
const fn point(point: model::graph::Point) -> Point {
    match point {
        model::graph::Point::AtImport => Point::AtImport,
        model::graph::Point::Loaded => Point::Loaded,
        model::graph::Point::Mentioned => Point::Mentioned,
    }
}

/// Returns the engine's selector of `selector`, read from its canonical
/// text; none where no text writes it.
fn selector(selector: &Drawn) -> Option<Selector> {
    Selector::read(&model::selector::canonical(selector)?, "").ok()
}

/// Returns the model's selector that `plain` names a universe by.
fn plain(plain: &rules::Plain) -> Drawn {
    let boxed = |part: &rules::Plain| Box::new(self::plain(part));
    match plain {
        rules::Plain::Paths(paths) => Drawn::Paths(paths.clone()),
        rules::Plain::Unit(name) => Drawn::Unit(name.clone()),
        rules::Plain::Kind(kind) => Drawn::Kind(*kind),
        rules::Plain::Union(one, other) => Drawn::Union(boxed(one), boxed(other)),
        rules::Plain::Intersection(one, other) => Drawn::Intersection(boxed(one), boxed(other)),
        rules::Plain::Difference(one, other) => Drawn::Difference(boxed(one), boxed(other)),
        rules::Plain::Units(part) => Drawn::Units(boxed(part)),
        rules::Plain::Files(part) => Drawn::Files(boxed(part)),
    }
}

/// Returns `rule` in the engine's types; none where it is a bound, or a
/// selector of it has no text.
pub(crate) fn rule(rule: &Rule) -> Option<engine::Rule> {
    let subject = |subject: &rules::Subject| {
        Some(engine::Subject {
            set: selector(&subject.set)?,
            grain: match subject.grain {
                rules::Grain::Files => engine::Grain::Files,
                rules::Grain::Units => engine::Grain::Units,
            },
        })
    };
    let form = match &rule.form {
        rules::Form::Forbid {
            subject: of,
            to,
            forbids,
            avoiding,
            granted,
        } => engine::Form::Forbid {
            subject: subject(of)?,
            to: selector(to)?,
            forbids: match forbids {
                rules::Forbids::Reaching => engine::Forbids::Reaching,
                rules::Forbids::Naming => engine::Forbids::Naming,
            },
            avoiding: match avoiding {
                Some(set) => Some(selector(set)?),
                None => None,
            },
            granted: granted
                .iter()
                .map(|grant| {
                    Some(engine::Grant {
                        path: selector(&grant.path)?,
                        to: selector(&grant.to)?,
                    })
                })
                .collect::<Option<_>>()?,
        },
        rules::Form::Acyclic {
            subject: of,
            avoiding,
        } => engine::Form::Acyclic {
            subject: subject(of)?,
            avoiding: match avoiding {
                Some(set) => Some(selector(set)?),
                None => None,
            },
        },
        rules::Form::Bound { .. } => return None,
    };
    let universe = match &rule.universe {
        rules::Universe::Sources => engine::Universe::Sources,
        rules::Universe::WithTests => engine::Universe::WithTests,
        rules::Universe::Named(set) => {
            engine::Universe::Named(engine::Named::of(selector(&plain(set))?)?)
        }
    };
    let labels: Vec<&str> = rule
        .followed
        .mechanisms
        .iter()
        .flatten()
        .map(String::as_str)
        .collect();
    Some(engine::Rule {
        id: rule.id.clone(),
        form,
        followed: Followed::naming(point(rule.followed.up_to), &labels),
        universe,
    })
}

/// Returns `rule` in the engine's types, for a rule that the engine judges.
#[expect(
    clippy::panic,
    reason = "a law asks only the rules that the engine judges; another is a crash that the harness reports with its seed"
)]
fn judged(rule: &Rule) -> engine::Rule {
    self::rule(rule)
        .unwrap_or_else(|| panic!("a law asks only the rules that the engine judges: {rule:?}"))
}

/// Returns the paths of the nodes of `chain`, in the route's order.
fn route<R: Role>(graph: &Graph<'_, R>, chain: &Witness<R>) -> Vec<String> {
    let path = |node| match node {
        Node::File(file) => graph.path(file).unwrap_or_default().to_owned(),
        Node::External(package) => graph.external_name(package).unwrap_or_default().to_owned(),
    };
    std::iter::once(chain.start)
        .chain(chain.hops.iter().filter_map(Hop::to))
        .map(path)
        .collect()
}

/// Returns the names of the nodes of `one`, the one hop that proves a
/// breach of `rule` found as `certainty`, into a file or an external
/// package, and after them its hop word and certainty where the model
/// shows another hop between those nodes: on the graph of the rule's
/// universe in `model`, read at `certainty`, by the import statements up
/// to the rule's point (3.1 and 3.2 of `docs/spec/rules.md`, 3.11 of
/// `docs/spec/graph.md`).
fn hop<R: Role>(
    graph: &Graph<'_, R>,
    model: &model::Graph,
    rule: &Rule,
    one: &Hop<R>,
    certainty: Sure,
) -> Vec<String> {
    let from = graph.path(one.from()).unwrap_or_default().to_owned();
    let (to, by) = match one {
        Hop::File(edge) => (
            model::Node::File(graph.path(edge.to).unwrap_or_default().to_owned()),
            (edge.loads, edge.certainty),
        ),
        Hop::External(edge) => (
            model::Node::External(
                graph
                    .external_name(edge.package)
                    .unwrap_or_default()
                    .to_owned(),
            ),
            (edge.loads, Certainty::Certain),
        ),
        Hop::Missing(missing) => {
            let name = graph.written(*missing).unwrap_or_default().to_owned();
            return vec![from, name];
        }
    };
    let followed = model::graph::Followed {
        up_to: rule.followed.up_to,
        mechanisms: Some(BTreeSet::from([IMPORT_STATEMENT.to_owned()])),
    };
    let shown = model::witness::shown(&rule.universe.of(model), certainty, &followed, &from, &to);
    let same =
        shown.is_some_and(|hop| (self::loads(hop.loads), self::certainty(hop.certainty)) == by);
    let name = match to {
        model::Node::File(name) | model::Node::External(name) | model::Node::Missing(name) => name,
    };
    let mut paths = vec![from, name];
    if !same {
        paths.push(format!("shown by {:?}, {:?}", by.0, by.1));
    }
    paths
}

/// Returns `member` in the model's words.
fn member(member: &engine::Member) -> rules::Member {
    match member {
        engine::Member::File(path) => rules::Member::File(path.clone()),
        engine::Member::Unit(name) => rules::Member::Unit(name.clone()),
    }
}

/// Returns `breach` of the engine, of `rule` on `model`, in the model's
/// words; a hop that proves it is the model's, or its paths are followed by
/// what it shows.
fn breach<R: Role>(
    graph: &Graph<'_, R>,
    model: &model::Graph,
    rule: &Rule,
    breach: &engine::Breach<R>,
) -> Breach {
    Breach {
        identity: match &breach.identity {
            engine::Identity::Forbid {
                rule,
                member: of,
                reached,
            } => Identity::Forbid {
                rule: rule.clone(),
                member: member(of),
                reached: match reached {
                    engine::Forbidden::File(path) => model::Node::File(path.clone()),
                    engine::Forbidden::Package(name) => model::Node::External(name.clone()),
                    engine::Forbidden::Missing(name) => model::Node::Missing(name.clone()),
                },
            },
            engine::Identity::Acyclic {
                rule,
                first,
                second,
            } => Identity::Acyclic {
                rule: rule.clone(),
                first: member(first),
                second: member(second),
            },
        },
        proof: match &breach.proof {
            engine::Proof::Chain(chain) => Proof::Chain(route(graph, chain)),
            engine::Proof::Hop(one) => {
                Proof::Chain(hop(graph, model, rule, one, sure(breach.certainty)))
            }
            engine::Proof::Cycle { there, back } => Proof::Cycle {
                there: passing(graph, there),
                back: passing(graph, back),
            },
        },
        certainty: sure(breach.certainty),
    }
}

/// Returns `route`, an acyclic rule's route on `graph`, in the model's
/// words: each chain by its files' paths, each member passed by its name.
fn passing<R: Role>(graph: &Graph<'_, R>, route: &engine::Route<R>) -> rules::Route {
    rules::Route {
        chain: self::route(graph, &route.chain),
        passed: route
            .passed
            .iter()
            .map(|(passed, chain)| (member(passed), self::route(graph, chain)))
            .collect(),
    }
}

/// Returns `judgment` of the engine, of `rule` on `model`, in the model's
/// words, each breach as [`breach`] gives it.
pub(crate) fn judgment(
    graph: &Graph<'_, Head>,
    model: &model::Graph,
    rule: &Rule,
    judgment: &engine::Judgment<Head>,
) -> Judgment {
    let breaches = judgment
        .breaches
        .iter()
        .map(|one| breach(graph, model, rule, one))
        .collect();
    Judgment {
        verdict: match judgment.verdict {
            engine::Verdict::Kept => rules::Verdict::Kept,
            engine::Verdict::PossiblyBroken => rules::Verdict::PossiblyBroken,
            engine::Verdict::Broken => rules::Verdict::Broken,
        },
        breaches,
    }
}

/// Returns `hop`, a hop of a cause on `graph`, as the model's step: its
/// first file's path, and its second file's path or its package's name.
fn step(graph: &Graph<'_, Head>, hop: &Hop<Head>) -> rules::Step {
    let path = |file| graph.path(file).unwrap_or_default().to_owned();
    rules::Step {
        from: path(hop.from()),
        to: match hop {
            Hop::File(edge) => model::Node::File(path(edge.to)),
            Hop::External(edge) => model::Node::External(
                graph
                    .external_name(edge.package)
                    .unwrap_or_default()
                    .to_owned(),
            ),
            Hop::Missing(missing) => {
                model::Node::Missing(graph.written(*missing).unwrap_or_default().to_owned())
            }
        },
    }
}

/// Returns the model's unbound for the graph's.
const fn unbound(_: graph::Unbound) -> Unbound {
    Unbound
}

impl Implementation for Engine {
    fn select(&self, graph: &model::Graph, drawn: &Drawn) -> Result<Files, Unbound> {
        let Some(asked) = selector(drawn) else {
            return Model.select(graph, drawn);
        };
        let snapshot = frozen(graph);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let every = Followed::up_to(Point::Mentioned);
        let signs = Signs {
            positive: Certainty::Possible,
            negative: Certainty::Certain,
            followed: &every,
        };
        let set = asked.set(&graph, signs, None).map_err(unbound)?;
        Ok(set
            .files(&graph)
            .filter_map(|file| graph.path(file).map(str::to_owned))
            .collect())
    }

    fn judges(&self, rule: &Rule) -> bool {
        self::rule(rule).is_some()
    }

    fn judge(&self, model: &model::Graph, rule: &Rule) -> Result<Judgment, Unbound> {
        let snapshot = frozen(model);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let judged = engine::judge(&graph, &judged(rule)).map_err(unbound)?;
        Ok(judgment(&graph, model, rule, &judged))
    }

    fn judge_without(
        &self,
        model: &model::Graph,
        rule: &Rule,
        cut: &rules::Cut,
    ) -> Result<Judgment, Unbound> {
        let snapshot = frozen(model);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let files = cut
            .files
            .iter()
            .filter_map(|(from, to)| Some((graph.file(from)?, Node::File(graph.file(to)?))));
        let packages = cut.packages.iter().filter_map(|(from, package)| {
            Some((graph.file(from)?, Node::External(graph.external(package)?)))
        });
        let missing = cut
            .missing
            .iter()
            .filter_map(|(from, name)| Some((graph.file(from)?, name.clone())));
        let cut = Cut::of(files.chain(packages)).with_missing(missing);
        let judged =
            engine::judge_all_without(&graph, std::slice::from_ref(&judged(rule)), &[&cut])
                .into_iter()
                .next()
                .unwrap_or(Err(graph::Unbound))
                .map_err(unbound)?;
        Ok(judgment(&graph, model, rule, &judged))
    }

    fn holds(&self, rule: &Rule) -> Holds {
        match engine::holds(&judged(rule)) {
            engine::Holds::OnSmaller => Holds::OnSmaller,
            engine::Holds::OnLarger => Holds::OnLarger,
            engine::Holds::OnBoth => Holds::OnBoth,
            engine::Holds::Unknown => Holds::Unknown,
        }
    }

    fn on_units(&self, graph: &model::Graph, rule: &Rule) -> Result<OnUnits, Unbound> {
        let snapshot = frozen(graph);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        Ok(
            match engine::on_units(&graph, &judged(rule)).map_err(unbound)? {
                engine::OnUnits::Kept => OnUnits::Kept,
                engine::OnUnits::NotShown => OnUnits::NotShown,
                engine::OnUnits::FilesAlone => OnUnits::FilesAlone,
            },
        )
    }

    fn compare(
        &self,
        rule: &Rule,
        base: &model::Graph,
        head: &model::Graph,
    ) -> Result<Vec<(Breach, State)>, Unbound> {
        Ok(self
            .compared(rule, base, head, &rules::Moves::default())?
            .head
            .into_iter()
            .map(|stated| (stated.breach, stated.state))
            .collect())
    }

    fn compared(
        &self,
        rule: &Rule,
        base: &model::Graph,
        head: &model::Graph,
        moves: &rules::Moves,
    ) -> Result<Compared, Unbound> {
        let (old, new) = (frozen(base), frozen(head));
        let (on_base, on_head): (Graph<'_, Base>, Graph<'_, Head>) =
            (Graph::of(&old), Graph::of(&new));
        let asked = [judged(rule)];
        let (judged_base, judged_head) = (
            engine::judge_all(&on_base, &asked),
            engine::judge_all(&on_head, &asked),
        );
        let aligned = Alignment::of(on_base, on_head).moved(moves.each());
        let compared = engine::compare(&aligned, &asked, &judged_base, &judged_head);
        let Some(Ok(one)) = compared.into_iter().next() else {
            return Err(Unbound);
        };
        Ok(Compared {
            head: one
                .head
                .iter()
                .map(|stated| rules::Stated {
                    breach: breach(&on_head, head, rule, stated.breach),
                    state: match stated.state {
                        engine::State::New => State::New,
                        // An accepted breach is owed, and the comparison
                        // that the model's laws hold takes no accept.
                        engine::State::Owed | engine::State::Accepted => State::Owed,
                    },
                    cause: stated.cause.iter().map(|hop| step(&on_head, hop)).collect(),
                })
                .collect(),
            paid: one
                .paid
                .iter()
                .map(|paid| breach(&on_base, base, rule, paid))
                .collect(),
        })
    }

    fn declared(
        &self,
        rule: &Rule,
        _base: Option<&model::Graph>,
        head: &model::Graph,
    ) -> Result<Declared, Unbound> {
        let snapshot = frozen(head);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let found = engine::declared(&judged(rule), &graph).map_err(unbound)?;
        Ok(found
            .into_iter()
            .map(|unmatched| match unmatched {
                engine::Unmatched::Path(path) => rules::Unmatched::Path(path),
                engine::Unmatched::Unit(name) => rules::Unmatched::Unit(name),
                engine::Unmatched::Rule => rules::Unmatched::Rule,
            })
            .collect())
    }
}
