// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a first layer expects: each rule's verdict and breaches on a graph, with their states against a base where one is named, what of its declaration matches nothing there, and the set that a selector names.
//!
//! A `[[judged]]` table names the `rule` (and its `side`, for a bound), the
//! graph it is judged `on`, the graph it is compared `against` if any, its
//! `verdict` (`kept`, `possibly broken` or `broken`) and its `breaches`. A
//! breach is a table of the identity and the proof of its form, as section 2
//! and 3 of the rules page give them, its `certainty`, and its `state` (`new`
//! or `owed`) where the rule is compared: a forbid's `member`, `reached` (a
//! file's path, or `missing:` and a missing name) and `chain`; an acyclic rule's `first`, `second`, `there` and `back`; a bound's
//! `member` where it has a subject, `count`, and `counted` for its upper side
//! or `lacks` for its lower. A `[[selected]]` table names the graph `on`, the
//! `selector` and the `files` it names, on the strict reading. A judgment
//! may also state the rule's sign, `holds` (`smaller`, `larger`, `both` or
//! `unknown`), and what the unit graph of the graph judged shows of it,
//! `on_units` (`kept`, `not shown` or `files alone`). And it states what
//! of the rule's declaration matches nothing on the graph judged,
//! `matches_nothing`: a table of `paths` and `units`, each a list, and of
//! `rule = true` where the rule itself does; the implementation must find
//! exactly those, and none where the key is not given. Where the rule is
//! compared, a breach may state its `cause`, a list of hops, each the
//! `[from, to]` of its two files, which the implementation must give
//! exactly where it is stated (7.8 of the rules page); and the judgment
//! may state what of the base is `paid`, a list of the base's breaches,
//! each a table as above with no state, which the implementation must give
//! exactly where the key is given (7.6).

use model::{
    Breach, Certainty, Declared, Files, Form, Grain, Holds, Identity, Member, Node, OnUnits, Proof,
    Route, Rule, Selector, Side, State, Step, Unmatched, Verdict,
};

use super::fields::{At, Fields, Value, list, number, table, text, texts, truth, word};
use super::graphs::Known;
use super::rules::selector;

/// One rule's judgment that a case expects.
pub(crate) struct Judged {
    /// Which of the layer's rules: its place in their list.
    pub(crate) rule: usize,
    /// The graph that the rule is judged on.
    pub(crate) on: String,
    /// The graph that each breach is compared against, if any.
    pub(crate) against: Option<String>,
    /// The verdict expected, and the byte of the block where it is given.
    pub(crate) verdict: (Verdict, usize),
    /// The breaches expected, each with its state where the rule is
    /// compared, its cause where the case states one, and the byte of the
    /// block where it is given.
    pub(crate) breaches: Vec<Expected>,
    /// The breaches of the base expected to be paid, each with the byte of
    /// the block where it is given, where the case states them.
    pub(crate) paid: Option<Vec<(Breach, usize)>>,
    /// The byte of the block where the judgment is given.
    pub(crate) start: usize,
    /// The sign expected of the rule (4.5 of the rules page), if the case
    /// states one, and the byte of the block where it is given.
    pub(crate) holds: Option<(Holds, usize)>,
    /// What the unit graph of the graph judged is expected to show of the
    /// rule (section 6 of the rules page), if the case states it, and the
    /// byte of the block where it is given.
    pub(crate) on_units: Option<(OnUnits, usize)>,
    /// What of the rule's declaration is expected to match nothing on the
    /// graph judged (1.23 and 1.24 of the rules page), nothing where the
    /// case states none, and the byte of the block where it is given, or
    /// the judgment's.
    pub(crate) matches_nothing: (Declared, usize),
}

/// A breach as a table gives it: the breach, its state where the rule is
/// compared, and its cause where the case states one.
type Read = (Breach, Option<State>, Option<Vec<Step>>);

/// A breach that a case expects: the breach, its state where the rule is
/// compared, its cause where the case states one, and the byte of the block
/// where it is given.
pub(crate) type Expected = (Breach, Option<State>, Option<Vec<Step>>, usize);

/// Returns what the table at `matches_nothing` states to match nothing, with
/// its byte: each of its `paths`, each of its `units`, and the rule where it
/// says `rule = true`; `None` where the key is not given, and a fault where
/// the table states nothing or says `rule = false`.
fn matches_nothing(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
) -> Result<Option<(Declared, usize)>, String> {
    let Some(given) = fields.optional("matches_nothing") else {
        return Ok(None);
    };
    let start = given.span().start;
    let mut stated = Fields::new(at, table(at, given)?, start);
    let mut found = Declared::new();
    if let Some(paths) = stated.optional("paths") {
        found.extend(texts(at, paths)?.into_iter().map(Unmatched::Path));
    }
    if let Some(units) = stated.optional("units") {
        found.extend(texts(at, units)?.into_iter().map(Unmatched::Unit));
    }
    if let Some(rule) = stated.optional("rule") {
        if !truth(at, rule)? {
            return Err(at.fault(
                rule.span().start,
                "`rule` is `true`, where the rule itself matches nothing, or is not given.",
            ));
        }
        found.insert(Unmatched::Rule);
    }
    stated.done()?;
    if found.is_empty() {
        return Err(at.fault(
            start,
            "A `matches_nothing` states a path, a unit or the rule, and this one states none.",
        ));
    }
    Ok(Some((found, start)))
}

/// One set that a case expects a selector to name.
pub(crate) struct Selected {
    /// The graph that the selector is asked of.
    pub(crate) on: String,
    /// The selector.
    pub(crate) selector: Selector,
    /// The files expected, and the byte of the block where they are given.
    pub(crate) files: (Files, usize),
}

/// Returns the fault of a breach given where no rule of the layer is
/// judged, at `start`.
fn unjudged(at: At<'_>, start: usize) -> String {
    at.fault(start, "No rule of the layer is judged here.")
}

/// Returns the breaches of the base that `fields` states to be paid by its
/// key `paid`, of the rule `judging`, each with its byte; none where the key
/// is not given, and a fault where it is given and the judgment names no
/// graph it is compared `against`.
fn paid(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    judging: Option<&Rule>,
    against: Option<&str>,
) -> Result<Option<Vec<(Breach, usize)>>, String> {
    let Some(given) = fields.optional("paid") else {
        return Ok(None);
    };
    if against.is_none() {
        return Err(at.fault(
            given.span().start,
            "A judgment states what is `paid` only where it names the graph it is compared `against`.",
        ));
    }
    let mut paid = Vec::new();
    for item in list(at, given)? {
        let start = item.span().start;
        let (breach, _, _) = judging.map_or_else(
            || Err(unjudged(at, start)),
            |judging| breach(at, item, judging, None),
        )?;
        paid.push((breach, start));
    }
    Ok(Some(paid))
}

/// Returns the judgment of the table `value`, of one of `rules`.
pub(crate) fn judged(
    at: At<'_>,
    value: &Value<'_>,
    rules: &[(Rule, usize)],
) -> Result<Judged, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let named = fields.required("rule")?;
    let id = text(at, named)?;
    let side = fields
        .optional("side")
        .map(|side| word(at, side, &["lower", "upper"]))
        .transpose()?;
    let rule = rules
        .iter()
        .position(|(rule, _)| rule.id == id && side_of(rule).map(name_of) == side.as_deref())
        .ok_or_else(|| {
            at.fault(
                named.span().start,
                &format!(
                    "No rule of the layer is `{id}`{}.",
                    side.map_or_else(String::new, |side| format!(" on its {side} side"))
                ),
            )
        })?;
    let on = text(at, fields.required("on")?)?;
    let against = fields
        .optional("against")
        .map(|base| text(at, base))
        .transpose()?;
    let given = fields.required("verdict")?;
    let verdict = match word(at, given, &["kept", "possibly broken", "broken"])?.as_str() {
        "kept" => Verdict::Kept,
        "possibly broken" => Verdict::PossiblyBroken,
        _ => Verdict::Broken,
    };
    let mut breaches = Vec::new();
    let judging = rules.get(rule).map(|(rule, _)| rule);
    for item in list(at, fields.required("breaches")?)? {
        let start = item.span().start;
        let (breach, state, cause) = judging.map_or_else(
            || Err(unjudged(at, start)),
            |judging| self::breach(at, item, judging, against.as_deref()),
        )?;
        breaches.push((breach, state, cause, start));
    }
    let paid = paid(at, &mut fields, judging, against.as_deref())?;
    let holds = fields
        .optional("holds")
        .map(|given| {
            let holds = match word(at, given, &["smaller", "larger", "both", "unknown"])?.as_str() {
                "smaller" => Holds::OnSmaller,
                "larger" => Holds::OnLarger,
                "both" => Holds::OnBoth,
                _ => Holds::Unknown,
            };
            Ok::<_, String>((holds, given.span().start))
        })
        .transpose()?;
    let on_units = fields
        .optional("on_units")
        .map(|given| {
            let shown = match word(at, given, &["kept", "not shown", "files alone"])?.as_str() {
                "kept" => OnUnits::Kept,
                "not shown" => OnUnits::NotShown,
                _ => OnUnits::FilesAlone,
            };
            Ok::<_, String>((shown, given.span().start))
        })
        .transpose()?;
    let unmatched = matches_nothing(at, &mut fields)?;
    fields.done()?;
    Ok(Judged {
        rule,
        on,
        against,
        verdict: (verdict, given.span().start),
        breaches,
        paid,
        start: named.span().start,
        holds,
        on_units,
        matches_nothing: unmatched.unwrap_or((Declared::new(), named.span().start)),
    })
}

/// Returns the set that the table `value` expects.
pub(crate) fn selected(at: At<'_>, value: &Value<'_>, known: &Known) -> Result<Selected, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let on = text(at, fields.required("on")?)?;
    let selector = selector(at, fields.required("selector")?, known)?;
    let given = fields.required("files")?;
    let files = texts(at, given)?.into_iter().collect();
    fields.done()?;
    Ok(Selected {
        on,
        selector,
        files: (files, given.span().start),
    })
}

/// Returns the side of `rule`, if it is a bound.
pub(crate) const fn side_of(rule: &Rule) -> Option<Side> {
    match &rule.form {
        Form::Bound { side, .. } => Some(*side),
        Form::Forbid { .. } | Form::Acyclic { .. } => None,
    }
}

/// Returns the word of `side`.
pub(crate) const fn name_of(side: Side) -> &'static str {
    match side {
        Side::Lower => "lower",
        Side::Upper => "upper",
    }
}

/// Returns what a forbid's breach reaches as a case spells it: a missing
/// name after `missing:`, and otherwise a file by its path.
fn reached(spelled: &str) -> Node {
    spelled.strip_prefix("missing:").map_or_else(
        || Node::File(spelled.to_owned()),
        |name| Node::Missing(name.to_owned()),
    )
}

/// Returns the breach of `rule` that the table `value` gives, with its state
/// and the cause that it states, if any, where the rule is compared
/// `against` a graph.
fn breach(
    at: At<'_>,
    value: &Value<'_>,
    rule: &Rule,
    against: Option<&str>,
) -> Result<Read, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let id = rule.id.clone();
    let (identity, proof) = match &rule.form {
        Form::Forbid { subject, .. } => (
            Identity::Forbid {
                rule: id,
                member: member(at, fields.required("member")?, subject.grain)?,
                reached: reached(&text(at, fields.required("reached")?)?),
            },
            Proof::Chain(texts(at, fields.required("chain")?)?),
        ),
        Form::Acyclic { subject, .. } => (
            Identity::Acyclic {
                rule: id,
                first: member(at, fields.required("first")?, subject.grain)?,
                second: member(at, fields.required("second")?, subject.grain)?,
            },
            Proof::Cycle {
                there: Route::direct(texts(at, fields.required("there")?)?),
                back: Route::direct(texts(at, fields.required("back")?)?),
            },
        ),
        Form::Bound { subject, side, .. } => {
            let member = match subject {
                Some(subject) => Some(member(at, fields.required("member")?, subject.grain)?),
                None => None,
            };
            let count = number(at, fields.required("count")?)?;
            let proof = match side {
                Side::Upper => Proof::Over {
                    count,
                    counted: texts(at, fields.required("counted")?)?,
                },
                Side::Lower => Proof::Under {
                    count,
                    lacks: number(at, fields.required("lacks")?)?,
                },
            };
            (
                Identity::Bound {
                    rule: id,
                    side: *side,
                    member,
                },
                proof,
            )
        }
    };
    let certainty =
        match word(at, fields.required("certainty")?, &["certain", "possible"])?.as_str() {
            "certain" => Certainty::Certain,
            _ => Certainty::Possible,
        };
    let (state, cause) = compared(at, &mut fields, against)?;
    fields.done()?;
    Ok((
        Breach {
            identity,
            proof,
            certainty,
        },
        state,
        cause,
    ))
}

/// Returns the state of a breach that `fields` gives where its rule is
/// compared `against` a graph, and the cause that it states, if any; a
/// fault where it states a cause and the rule is not compared.
fn compared(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    against: Option<&str>,
) -> Result<(Option<State>, Option<Vec<Step>>), String> {
    let state = if against.is_some() {
        Some(
            match word(at, fields.required("state")?, &["new", "owed"])?.as_str() {
                "new" => State::New,
                _ => State::Owed,
            },
        )
    } else {
        None
    };
    let cause = match (fields.optional("cause"), against) {
        (None, _) => None,
        (Some(given), Some(_)) => Some(cause(at, given)?),
        (Some(given), None) => {
            return Err(at.fault(
                given.span().start,
                "A breach states its `cause` only where its rule is compared `against` a graph.",
            ));
        }
    };
    Ok((state, cause))
}

/// Returns the cause that `value` states: each hop, the `[from, to]` of its
/// two files' paths.
fn cause(at: At<'_>, value: &Value<'_>) -> Result<Vec<Step>, String> {
    list(at, value)?
        .iter()
        .map(|hop| match texts(at, hop)?.as_slice() {
            [from, to] => Ok(Step {
                from: from.clone(),
                to: Node::File(to.clone()),
            }),
            _ => Err(at.fault(
                hop.span().start,
                "A hop of a cause is the `[from, to]` of its two files.",
            )),
        })
        .collect()
}

/// Returns the member that `value` names, at `grain`.
fn member(at: At<'_>, value: &Value<'_>, grain: Grain) -> Result<Member, String> {
    let name = text(at, value)?;
    Ok(match grain {
        Grain::Files => Member::File(name),
        Grain::Units => Member::Unit(name),
    })
}
