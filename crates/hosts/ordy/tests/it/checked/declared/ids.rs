// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record carries each rule's id once: two units of other names that would make one id, since a name holds a `/` or a layer is a path, refuse the configuration (6.1 of `docs/spec/record.md`, 13.9 of `docs/spec/rules.md`).

use super::Room;
use crate::checked::asked;
use crate::profile::{fresh, placed};

/// A case: the room's name, its tree, its configuration, and the id that it makes twice.
type Case = (
    &'static str,
    Vec<(&'static str, &'static str)>,
    &'static str,
    &'static str,
);

/// Returns the exit and the line that the program prints of `configuration` over `tree`, made in a room named `name`.
///
/// # Errors
///
/// Where the room cannot be made or the program cannot be run.
fn refused(
    name: &str,
    tree: &[(&str, &str)],
    configuration: &str,
) -> std::io::Result<(Option<i32>, String)> {
    let room = Room::changed(name, tree)?;
    let printed = room.under(configuration)?;
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    Ok((printed.status.code(), line))
}

/// Two units of other names that make one rule id refuse the configuration `invalid_configuration`, naming the id and both lines, in each way that a name or a layer can make it.
///
/// Scenario: four configurations, each of two `[[units]]`, and the first again in `[[tool.ordy.units]]` of a `pyproject.toml`:
/// - `x`, open, with the layers `web` over `reads`, beside `y` named `x/layers`, closed;
/// - `x` with the layers `web` over `a/reads`, beside `y` named `x/layers/a`;
/// - `x` with the layers `web` over `levels`, beside `p/*` named `x/*` on the levels `x/top` over `x/layers`;
/// - `a/x`, its unit `x` with the layers `web` over `reads`, beside `x/**`, whose unit `x/layers` is named by its path.
///
/// Expected behavior:
/// - each exits `6`, refused `invalid_configuration`, its words naming the id made twice and telling to give a unit another name.
#[test]
fn two_units_that_make_one_rule_id_refuse_the_configuration() {
    let folders = |paths: &[&'static str]| -> Vec<(&'static str, &'static str)> {
        paths.iter().map(|path| (*path, "")).collect()
    };
    let cases: [Case; 4] = [
        (
            "ids-layer",
            folders(&[
                "x/__init__.py",
                "x/web/__init__.py",
                "x/reads/__init__.py",
                "y/__init__.py",
            ]),
            "[[units]]\nmatch = \"x\"\nopen = true\nlayers = [\"web\", \"reads\"]\n\n[[units]]\nmatch = \"y\"\nname = \"x/layers\"\n",
            "x/layers/reads",
        ),
        (
            "ids-path",
            folders(&[
                "x/__init__.py",
                "x/web/__init__.py",
                "x/a/__init__.py",
                "x/a/reads/__init__.py",
                "y/__init__.py",
            ]),
            "[[units]]\nmatch = \"x\"\nopen = true\nlayers = [\"web\", \"a/reads\"]\n\n[[units]]\nmatch = \"y\"\nname = \"x/layers/a\"\n",
            "x/layers/a/reads",
        ),
        (
            "ids-levels",
            folders(&[
                "x/__init__.py",
                "x/web/__init__.py",
                "x/levels/__init__.py",
                "p/__init__.py",
                "p/top/__init__.py",
                "p/layers/__init__.py",
            ]),
            "[[units]]\nmatch = \"x\"\nopen = true\nlayers = [\"web\", \"levels\"]\n\n[[units]]\nmatch = \"p/*\"\nname = \"x/*\"\nopen = true\nlevels = [\"x/top\", \"x/layers\"]\n",
            "x/layers/levels",
        ),
        (
            "ids-glob",
            folders(&[
                "a/__init__.py",
                "a/x/__init__.py",
                "a/x/web/__init__.py",
                "a/x/reads/__init__.py",
                "x/__init__.py",
                "x/layers/__init__.py",
            ]),
            "[[units]]\nmatch = \"a/x\"\nopen = true\nlayers = [\"web\", \"reads\"]\n\n[[units]]\nmatch = \"x/**\"\n",
            "x/layers/reads",
        ),
    ];

    let told: Vec<(Option<i32>, bool, bool, bool)> = cases
        .iter()
        .map(|(name, tree, configuration, id)| {
            let (exit, line) = refused(name, tree, configuration).unwrap();
            let refusal = line.contains("invalid_configuration");
            let named = line.contains(&format!("`{id}`"));
            let fix = line.contains("Give one of the units another name");
            (exit, refusal, named, fix)
        })
        .collect();
    let (folder, home) = fresh("ids-tool").unwrap();
    let tree = &cases[0].1;
    assert!(crate::lines::committed(&folder, &home, tree).unwrap());
    let tool = "[project]\nname = \"x\"\n\n[[tool.ordy.units]]\nmatch = \"x\"\nopen = true\nlayers = [\"web\", \"reads\"]\n\n[[tool.ordy.units]]\nmatch = \"y\"\nname = \"x/layers\"\n";
    placed(&folder, "pyproject.toml", tool).unwrap();
    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();

    for (at, told) in told.iter().enumerate() {
        assert_eq!(*told, (Some(6), true, true, true), "case {at}");
    }
    assert_eq!(printed.status.code(), Some(6), "{line}");
    assert!(line.contains("`x/layers/reads`"), "{line}");
}
