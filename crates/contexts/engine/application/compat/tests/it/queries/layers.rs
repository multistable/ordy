// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dependencies that layers forbid, as grimp 3.20 finds them: a lower layer's on a higher one's, a sibling's on another of an independent layer, and a higher one's on a lower one's past a closed layer, each through no other layer, its routes split at their heads and tails (7.12 to 7.14 of `docs/spec/compat.md`).

use ordy_compat::{Dependency, Layer, Route, Unqueried};

use super::{drawn, import};

/// The modules of an application of four layers in one package, and a
/// module beside them.
const APP: [&str; 9] = [
    "app",
    "app.high",
    "app.high.a",
    "app.mid",
    "app.mid.b",
    "app.side",
    "app.low",
    "app.low.d",
    "app.util",
];

/// Returns an open layer of `modules`, which may depend on each other.
fn layer(modules: &[&str]) -> Layer {
    Layer {
        modules: modules.iter().map(|module| (*module).to_owned()).collect(),
        independent: false,
        closed: false,
    }
}

/// Returns an open layer of `modules`, which may not depend on each other.
fn independent(modules: &[&str]) -> Layer {
    Layer {
        independent: true,
        ..layer(modules)
    }
}

/// Returns the route through `middle` from `heads` to `tails`.
fn route(heads: &[&str], middle: &[&str], tails: &[&str]) -> Route {
    let owned = |names: &[&str]| names.iter().map(|one| (*one).to_owned()).collect();
    Route {
        heads: owned(heads),
        middle: owned(middle),
        tails: owned(tails),
    }
}

/// Returns the dependency of the layer `from` on the layer `to` by
/// `routes`.
fn dependency(from: &str, to: &str, routes: Vec<Route>) -> Dependency {
    Dependency {
        importer: from.to_owned(),
        imported: to.to_owned(),
        routes,
    }
}

/// A lower layer may not depend on a higher one, nor a sibling of an independent layer on another, and a chain through a third layer is no dependency of the two.
///
/// Scenario: in the container `app`, the layers `high`, then `mid` and `side` independent, then `gone`, which the graph does not hold, then `low`; `low.d` imports `high.a` and `mid.b`; `mid.b` imports `side` and `util`, which imports `high`; `high.a` imports `low.d`.
///
/// Expected behavior:
/// - `low` depends on `high` directly, and not through `mid`, a layer;
/// - `low` depends on `mid`, and `mid` on `side`, directly;
/// - `mid` depends on `high` through `util`, from `mid.b` to `high`;
/// - `high` importing `low` breaks nothing, and `gone` is passed over.
#[test]
fn a_lower_layer_or_an_independent_sibling_may_not_depend_on_another_but_through_a_third_layer() {
    let graph = drawn(
        &APP,
        &[
            import("app.low.d", "app.high.a"),
            import("app.low.d", "app.mid.b"),
            import("app.mid.b", "app.side"),
            import("app.mid.b", "app.util"),
            import("app.util", "app.high"),
            import("app.high.a", "app.low.d"),
        ],
    );
    let layers = [
        layer(&["high"]),
        independent(&["mid", "side"]),
        layer(&["gone"]),
        layer(&["low"]),
    ];

    assert_eq!(
        graph.illegal_for_layers(&layers, &["app".to_owned()]),
        Ok(vec![
            dependency(
                "app.low",
                "app.high",
                vec![route(&["app.low.d"], &[], &["app.high.a"])]
            ),
            dependency(
                "app.low",
                "app.mid",
                vec![route(&["app.low.d"], &[], &["app.mid.b"])]
            ),
            dependency(
                "app.mid",
                "app.high",
                vec![route(&["app.mid.b"], &["app.util"], &["app.high"])]
            ),
            dependency(
                "app.mid",
                "app.side",
                vec![route(&["app.mid.b"], &[], &["app.side"])]
            ),
        ])
    );
}

/// A higher layer may not depend on a lower one past a closed layer between them, and may where the layer is open.
///
/// Scenario: the layers `app.high`, `app.mid` and `app.low`, by whole names; `high.a` imports `low.d`; asked with `mid` closed and with it open.
///
/// Expected behavior:
/// - with `mid` closed, `high` depends on `low` directly;
/// - with it open, nothing is forbidden.
#[test]
fn a_higher_layer_may_not_depend_on_a_lower_one_past_a_closed_layer() {
    let graph = drawn(&APP, &[import("app.high.a", "app.low.d")]);
    let mut layers = [
        layer(&["app.high"]),
        layer(&["app.mid"]),
        layer(&["app.low"]),
    ];
    let open = graph.illegal_for_layers(&layers, &[]);
    if let Some(mid) = layers.get_mut(1) {
        mid.closed = true;
    }

    assert_eq!(
        graph.illegal_for_layers(&layers, &[]),
        Ok(vec![dependency(
            "app.high",
            "app.low",
            vec![route(&["app.high.a"], &[], &["app.low.d"])]
        )])
    );
    assert_eq!(open, Ok(Vec::new()));
}

/// Layers that name one module twice, a container that the graph does not hold, and a layer below another are refused.
///
/// Scenario: the application, asked with `high` in two layers; with the container `nothing`; and with the layers `app` and `app.high`.
///
/// Expected behavior:
/// - the first is refused naming `high`, the second naming `nothing`, the third as sharing modules.
#[test]
fn layers_that_share_a_module_or_a_missing_container_are_refused() {
    let graph = drawn(&APP, &[]);

    assert_eq!(
        graph.illegal_for_layers(&[layer(&["high"]), layer(&["high", "low"])], &[]),
        Err(Unqueried::TwoLayers(vec!["high".to_owned()]))
    );
    assert_eq!(
        graph.illegal_for_layers(&[layer(&["high"])], &["nothing".to_owned()]),
        Err(Unqueried::NoContainer("nothing".to_owned()))
    );
    assert_eq!(
        graph.illegal_for_layers(&[layer(&["app"]), layer(&["app.high"])], &[]),
        Err(Unqueried::Shared)
    );
}
