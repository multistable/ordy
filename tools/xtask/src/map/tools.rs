// SPDX-License-Identifier: MIT OR Apache-2.0
//! `MAP-002` for the members outside the rows: nothing depends on a tool,
//! save a member in its tests, and never through a bench or an example, on
//! a tool that states so; and a tool depends only on what the map lists for
//! it, crates by their places and such a tool by its own, `tools.<name>`.

use crate::map::broken::{Answer, Broken, moved, verb};
use crate::map::place::{self, Place, Placed};
use crate::map::table::{DependedOn, Table};
use crate::map::workspace::{Dependency, Section};
use crate::stages::quoted;

/// Returns what `MAP-002` says of a dependency on a tool, or of a tool's
/// dependency; silent when neither crate is a tool.
#[must_use]
pub fn tools(table: &Table, from: &Placed<'_>, to: &Placed<'_>, dependency: &Dependency) -> Answer {
    let (a, b) = (&from.member.word, &to.member.word);
    let verb = verb(dependency.section);
    if let Place::Tool(tool) = &to.place {
        let in_tests = table
            .tool(tool)
            .is_some_and(|known| known.depended_on == DependedOn::InTestsAlone);
        if !in_tests {
            return Answer::Breaks(Broken {
                lint: place::LINT,
                message: format!(
                    "`{a}` {verb} `{b}`, the tool in `{}`, and nothing depends on that tool.",
                    to.member.folder
                ),
                fix: format!(
                    "Remove the dependency, and move what both need into a crate that `{a}` may depend on."
                ),
            });
        }
        if dependency.section != Section::Tests {
            return Answer::Breaks(Broken {
                lint: place::LINT,
                message: format!(
                    "`{a}` {verb} `{b}`, the tool in `{}`, and a crate depends on that tool in its tests alone.",
                    to.member.folder
                ),
                fix: format!(
                    "Move `{}` from `[{}]` to `[dev-dependencies]`, or remove it.",
                    dependency.key,
                    dependency.section.table()
                ),
            });
        }
        if let Some(target) = from.member.examples_and_benches.first() {
            return Answer::Breaks(Broken {
                lint: place::LINT,
                message: format!(
                    "`{a}` depends in its tests on `{b}`, the tool in `{}`, and Cargo gives its {target} that dependency too, while a crate depends on that tool in its tests alone.",
                    to.member.folder
                ),
                fix: moved(target, b),
            });
        }
        if !matches!(from.place, Place::Tool(_)) {
            return Answer::Holds;
        }
    }
    let Place::Tool(tool) = &from.place else {
        return Answer::Silent;
    };
    let may_depend_on = table
        .tool(tool)
        .map_or_else(Vec::new, |known| known.may_depend_on.clone());
    if may_depend_on.contains(&to.spelled(table)) {
        return Answer::Holds;
    }
    // By its place, since a crate of the same word may sit elsewhere.
    let may = if may_depend_on.is_empty() {
        "depends on no crate of the workspace".to_owned()
    } else {
        format!("may depend only on {}", quoted(&may_depend_on))
    };
    Answer::Breaks(Broken {
        lint: place::LINT,
        message: format!(
            "The tool `{a}` {verb} `{b}`, in {}, and the tool `{a}` {may}.",
            to.place.shown()
        ),
        fix: format!(
            "Remove the dependency: `[tool.{tool}]` in `crates/map.toml` lists what `{a}` may depend on."
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::tools;
    use crate::map::broken::{Answer, Broken};
    use crate::map::place::{Place, Placed};
    use crate::map::read::read;
    use crate::map::workspace::{Dependency, Member, Section};

    /// A map of three rows, one context and one layer, and two tools: `ordy-model`,
    /// which a member may depend on in its tests, and `replay`, whose list
    /// names it by its place.
    const MAP: &str = "rows = [\"contexts\", \"formats\", \"utils\"]\ncontexts = [\"engine\"]\nlayers = [\"domain\"]\n\n[row.contexts]\nsays = \"The contexts.\"\nholds = \"contexts\"\nmay_depend_on = [\"formats\", \"utils\"]\n\n[row.formats]\nsays = \"The published language.\"\nholds = \"itself\"\nmay_depend_on = []\n\n[row.utils]\nsays = \"Plumbing.\"\nholds = \"crates\"\nmay_depend_on = []\n\n[context.engine]\nsays = \"The engine.\"\nmay_depend_on = []\n\n[layer.domain]\nsays = \"The pure core.\"\nmay_depend_on = []\n\n[tool.ordy-model]\nsays = \"The model.\"\nmay_depend_on = []\ndepended_on = \"in tests alone\"\n\n[tool.replay]\nsays = \"The comparers.\"\nmay_depend_on = [\"tools.ordy-model\"]\n";

    /// A tool's member, named `name` for its folder, with `targets` its examples and benches.
    fn member(name: &str, targets: &[&str]) -> Member {
        Member {
            name: name.to_owned(),
            word: crate::map::workspace::word(name).to_owned(),
            folder: format!("tools/{name}"),
            manifest: format!("tools/{name}/Cargo.toml"),
            dependencies: Vec::new(),
            examples_and_benches: targets.iter().map(|&target| target.to_owned()).collect(),
        }
    }

    /// What `MAP-002` answers of `replay`'s dependency on `model` under `section`, by the map `map`, where `replay` has `targets`.
    fn answered(map: &str, section: Section, targets: &[&str]) -> Answer {
        let table = read(map).unwrap();
        let (replay, model) = (member("replay", targets), member("ordy-model", &[]));
        let from = Placed {
            member: &replay,
            place: Place::Tool("replay".to_owned()),
        };
        let to = Placed {
            member: &model,
            place: Place::Tool("ordy-model".to_owned()),
        };
        let dependency = Dependency {
            name: "ordy-model".to_owned(),
            key: "model".to_owned(),
            section,
            folder: Some("tools/ordy-model".to_owned()),
            target: None,
        };
        tools(&table, &from, &to, &dependency)
    }

    /// A tool depends in its tests on a tool that allows it, where its list names that tool by its place.
    ///
    /// Scenario: in a map whose `[tool.replay]` names `tools.ordy-model`, a tool that states `depended_on = "in tests alone"`, `replay` depends on `model` under `[dev-dependencies]`; then the same with `replay`'s list empty.
    ///
    /// Expected behavior:
    /// - with `tools.ordy-model` in the list, the dependency holds;
    /// - with the list empty, it is one `MAP-002`, which says that `replay` depends on no crate of the workspace.
    #[test]
    fn a_tool_depends_in_its_tests_on_a_tool_that_allows_it_where_its_list_names_it() {
        let empty = MAP.replace(
            "may_depend_on = [\"tools.ordy-model\"]",
            "may_depend_on = []",
        );

        assert_eq!(answered(MAP, Section::Tests, &[]), Answer::Holds);
        assert_eq!(
            answered(&empty, Section::Tests, &[]),
            Answer::Breaks(Broken {
                lint: "MAP-002",
                message: "The tool `replay` depends in its tests on `model`, in tool `ordy-model`, and the tool `replay` depends on no crate of the workspace.".to_owned(),
                fix: "Remove the dependency: `[tool.replay]` in `crates/map.toml` lists what `replay` may depend on.".to_owned(),
            })
        );
    }

    /// A tool never depends on such a tool outside its tests, nor in tests that a bench or an example shares.
    ///
    /// Scenario: by the same map, `replay` depends on `model` under `[dependencies]`; then under `[dev-dependencies]`, while `replay` has the example `demo`.
    ///
    /// Expected behavior:
    /// - under `[dependencies]`, one `MAP-002` that says a crate depends on that tool in its tests alone, and moves it to `[dev-dependencies]`;
    /// - with the example, one `MAP-002` that says Cargo gives the example the dependency too, and moves the example.
    #[test]
    fn a_tool_never_depends_on_such_a_tool_outside_its_tests_or_through_an_example() {
        let normal = answered(MAP, Section::Normal, &[]);
        let example = answered(MAP, Section::Tests, &["example `demo`"]);

        assert_eq!(
            normal,
            Answer::Breaks(Broken {
                lint: "MAP-002",
                message: "`replay` depends on `model`, the tool in `tools/ordy-model`, and a crate depends on that tool in its tests alone.".to_owned(),
                fix: "Move `model` from `[dependencies]` to `[dev-dependencies]`, or remove it.".to_owned(),
            })
        );
        assert_eq!(
            example,
            Answer::Breaks(Broken {
                lint: "MAP-002",
                message: "`replay` depends in its tests on `model`, the tool in `tools/ordy-model`, and Cargo gives its example `demo` that dependency too, while a crate depends on that tool in its tests alone.".to_owned(),
                fix: "Move the example `demo` to a crate whose tests do not depend on `model`, or remove it.".to_owned(),
            })
        );
    }
}
