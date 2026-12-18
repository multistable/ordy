// SPDX-License-Identifier: MIT OR Apache-2.0
//! What two module expressions share, as their texts alone tell it, held to every module that they name.

use crate::fields::Expression;
use crate::modules::Scope;
use crate::translate::overlap;

use super::{Pair, covered, pair};

/// Returns every name of one part to `most`, each part one of `parts`.
fn every(parts: &[&str], most: usize) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut last = vec![String::new()];
    for _ in 0..most {
        last = last
            .iter()
            .flat_map(|name| parts.iter().map(move |part| format!("{name}.{part}")))
            .collect();
        all.extend(
            last.iter()
                .map(|name| name.trim_start_matches('.').to_owned()),
        );
    }
    all
}

/// Returns whether `pattern` names the module whose parts are `name`: a `*` any one part, a `**` one or more.
fn names(pattern: &[&str], name: &[&str]) -> bool {
    match (pattern.split_first(), name.split_first()) {
        (None, None) => true,
        (Some((part, rest)), Some((first, others))) => {
            let one = *part == "*" || *part == "**" || part == first;
            one && (names(rest, others) || (*part == "**" && names(pattern, others)))
        }
        (None, Some(_)) | (Some(_), None) => false,
    }
}

/// Each expression of up to three parts of `a`, `b`, `*` and `**`, with the modules of up to four parts of `a` and `b` that it names.
fn expressions() -> Vec<(Expression, Vec<String>)> {
    let modules = every(&["a", "b"], 4);
    let named = |pattern: &str| {
        let pattern: Vec<&str> = pattern.split('.').collect();
        let held = modules.iter();
        let held = held.filter(|name| names(&pattern, &name.split('.').collect::<Vec<_>>()));
        held.cloned().collect()
    };
    let every = every(&["a", "b", "*", "**"], 3).into_iter();
    every
        .map(|text| {
            let named = named(&text);
            (Expression(text), named)
        })
        .collect()
}

/// What two module expressions share, as their texts alone tell it, holds for every module that they name, whatever the tree comes to hold: which pairs import-linter skips.
///
/// Scenario: each pair of the expressions of up to three parts of `a`, `b`, `*` and `**`, in each scope, over every module of up to four parts of `a` and `b`.
///
/// Expected behavior:
/// - where they are apart, no module of one overlaps one of the other, and where they are skipped, each does;
/// - where a module is told, the pairs that overlap are those whose side is that module or, read as packages, stands in it;
/// - an expression that another covers names no module that the other neither names nor, read as packages, holds.
#[test]
fn what_two_expressions_share_holds_for_every_module_that_they_name() {
    let expressions = expressions();
    let inside = |name: &str, of: &str| {
        let rest = name.strip_prefix(of);
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    };
    let mut wrong = Vec::new();

    for scope in [Scope::Module, Scope::Package] {
        let held =
            |name: &str, of: &str| name == of || (scope == Scope::Package && inside(name, of));
        for (source, from) in &expressions {
            for (target, to) in &expressions {
                let shared = pair(source, target, scope);
                let skipped = |one: &str, other: &str| match &shared {
                    Pair::Apart => Some(false),
                    Pair::Skipped => Some(true),
                    Pair::Sources(name) => Some(held(one, name)),
                    Pair::Targets(name) => Some(held(other, name)),
                    Pair::Tangled => None,
                };
                let mut pairs = from
                    .iter()
                    .flat_map(|one| to.iter().map(move |other| (one, other)));
                if !pairs.all(|(one, other)| {
                    skipped(one, other).is_none_or(|told| told == overlap(one, other, scope))
                }) {
                    wrong.push(format!("{} {} {shared:?}", source.0, target.0));
                }
                let holds = |one: &String| to.iter().any(|other| held(one, other));
                if covered(std::slice::from_ref(target), source, scope) && !from.iter().all(holds) {
                    wrong.push(format!("{} does not cover {}", target.0, source.0));
                }
            }
        }
    }

    assert!(wrong.is_empty(), "{:?}", wrong.get(..wrong.len().min(8)));
}

/// What one part of text tells is told, so that a pattern that grows is not written module by module for nothing.
///
/// Scenario: a pattern beside a module that it can name, one that it can name below, one above all that it names, one that a package that it names holds, and one that a `**` can hold at more than one depth; and two patterns that can name one module.
///
/// Expected behavior:
/// - the first two are told by the module, the third skipped whole, the fourth told by the package; the last two no one module tells.
#[test]
fn what_one_module_tells_is_told() {
    let shared = |source: &str, target: &str| {
        let [source, target] = [source, target].map(|text| Expression(text.to_owned()));
        pair(&source, &target, Scope::Package)
    };

    let told = [
        shared("shop.*", "shop.db"),
        shared("shop.**.web", "shop.db"),
        shared("shop.a.*", "shop.a"),
        shared("shop.*", "shop.a.db"),
        shared("shop.**", "shop.a.db"),
        shared("shop.*.web", "shop.*.*"),
    ];

    assert_eq!(
        told,
        [
            Pair::Sources("shop.db".to_owned()),
            Pair::Sources("shop.db".to_owned()),
            Pair::Skipped,
            Pair::Sources("shop.a".to_owned()),
            Pair::Tangled,
            Pair::Tangled,
        ]
    );
    assert_eq!(
        pair(
            &Expression("shop.db".to_owned()),
            &Expression("shop.*".to_owned()),
            Scope::Module
        ),
        Pair::Targets("shop.db".to_owned())
    );
}
