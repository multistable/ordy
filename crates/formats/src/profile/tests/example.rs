// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the page's form, as the tests read it: its line, the profile that it states, and the line changed for a planted case.

use serde_json::Value;

use crate::{
    Bounded, Cycles, DroppedRoot, External, Files, Imports, LeftLink, LeftOut, Listed, Missing,
    NotThrough, PROFILE_SCHEMA, Package, PassedOver, Possible, Profile, Project, Revision,
    RootSource, Roots, Several, StandardLibrary, Unread, UnresolvedCall, UsedRoot, Why,
};

/// The words of the example's project passed over: which thing makes its form one that is not read.
pub(super) const DETAIL: &str = "the build backend `mesonpy` is not read";

/// A profile in the page's form, as one line: 6 source files and 1 test file; the root `src`, which the top's `pyproject.toml` states beside `plugins`, which holds no file and is dropped, and `tools`, inferred for the project `tools`, passed over for a form that is not read, its backend being `mesonpy`; each of the two projects with its own roots; 5 statements into two external packages, `requests` by 3 and `yaml` by 2, neither of the standard library, so that no package and no statement is counted for it, and one statement writing two missing imports; a cycle of three files and one of two, and none that only possible edges close; one file that is not admitted; one link left out; and one call whose name its file does not work out, which no test reaches.
pub(super) const EXAMPLE: &str = r#"{"format_version":2,"producer":"ordy 0.1.0","revision":{"working":{}},"digest":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","files":{"source":6,"test":1,"through_links":0},"roots":{"used":{"count":2,"total":2,"truncated":false,"roots":[{"folder":"src","source":"stated","file":"pyproject.toml"},{"folder":"tools","source":"inferred"}]},"dropped":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"plugins","file":"pyproject.toml"}]},"passed_over":{"count":1,"total":1,"truncated":false,"projects":[{"file":"tools/pyproject.toml","why":"form","detail":"the build backend `mesonpy` is not read"}]},"by_project":{"count":2,"total":2,"truncated":false,"projects":[{"file":"pyproject.toml","used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"src","source":"stated","file":"pyproject.toml"}]},"dropped":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"plugins","file":"pyproject.toml"}]}},{"file":"tools/pyproject.toml","used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"tools","source":"inferred"}]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"why":"form","detail":"the build backend `mesonpy` is not read"}]}},"imports":{"external":{"statements":5,"packages":{"count":2,"total":2,"truncated":false,"names":[{"name":"requests","statements":3,"standard_library":false},{"name":"yaml","statements":2,"standard_library":false}]},"standard_library":{"packages":0,"statements":0}},"missing":{"statements":1,"names":2},"several":{"names":0}},"cycles":{"when":"at-import","count":2,"largest":{"count":3,"total":3,"truncated":false,"files":["billing/invoice.py","billing/ledger.py","billing/totals.py"]},"possible":{"count":0}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy/old.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":1,"total":1,"truncated":false,"links":[{"path":"venv","why":"outside"}]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"environments":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"cut_at_bound":false},"unresolved":{"count":1,"total":1,"truncated":false,"calls":[{"path":"billing/totals.py","line":12,"called":"importlib.import_module","tests":0}]}}"#;

/// A change that a test makes to the example's profile.
pub(super) type Plant = fn(&mut Value);

/// Returns `names` as owned paths, in the order given.
pub(super) fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the roots that [`EXAMPLE`] states: the two used, the one dropped, the project passed over, and the two projects of the list by project.
fn example_roots() -> Roots {
    let src = UsedRoot {
        folder: "src".to_owned(),
        source: RootSource::Stated {
            file: "pyproject.toml".to_owned(),
        },
    };
    let tools = UsedRoot {
        folder: "tools".to_owned(),
        source: RootSource::Inferred,
    };
    let plugins = DroppedRoot {
        folder: "plugins".to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: None,
    };
    let form = Why::Form {
        detail: DETAIL.to_owned(),
    };
    Roots {
        used: Bounded::of(vec![src.clone(), tools.clone()]),
        dropped: Bounded::of(vec![plugins.clone()]),
        passed_over: Bounded::of(vec![PassedOver {
            file: "tools/pyproject.toml".to_owned(),
            why: form.clone(),
        }]),
        by_project: Bounded::of(vec![
            Project {
                file: Some("pyproject.toml".to_owned()),
                used: Bounded::of(vec![src]),
                dropped: Bounded::of(vec![plugins]),
                why: None,
            },
            Project {
                file: Some("tools/pyproject.toml".to_owned()),
                used: Bounded::of(vec![tools]),
                dropped: Bounded::of(Vec::new()),
                why: Some(form),
            },
        ]),
    }
}

/// Returns the profile that [`EXAMPLE`] states, field by field.
pub(super) fn example() -> Profile {
    Profile {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        digest: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_owned(),
        files: Files {
            source: 6,
            test: 1,
            through_links: 0,
        },
        roots: example_roots(),
        imports: Imports {
            external: External {
                statements: 5,
                standard_library: StandardLibrary {
                    packages: 0,
                    statements: 0,
                },
                packages: Bounded::of(vec![
                    Package {
                        name: "requests".to_owned(),
                        statements: 3,
                        standard_library: false,
                    },
                    Package {
                        name: "yaml".to_owned(),
                        statements: 2,
                        standard_library: false,
                    },
                ]),
            },
            missing: Missing {
                statements: 1,
                names: 2,
            },
            several: Several { names: 0 },
        },
        cycles: Cycles {
            count: 2,
            largest: Some(Listed::of(&paths(&[
                "billing/invoice.py",
                "billing/ledger.py",
                "billing/totals.py",
            ]))),
            possible: Possible {
                count: 0,
                largest: None,
            },
        },
        unread: Unread {
            not_admitted: Listed::of(&paths(&["legacy/old.py"])),
            capped: Listed::of(&[]),
            left_out: LeftOut {
                links: Bounded::of(vec![LeftLink {
                    path: "venv".to_owned(),
                    why: NotThrough::Outside,
                }]),
                nested: Listed::of(&[]),
                environments: Listed::of(&[]),
                not_text: Listed::of(&[]),
            },
            cut_at_bound: false,
        },
        unresolved: Bounded::of(vec![UnresolvedCall {
            path: "billing/totals.py".to_owned(),
            line: 12,
            called: "importlib.import_module".to_owned(),
            tests: 0,
        }]),
        impact: None,
        assumed: None,
    }
}

/// Returns a package as a profile's line writes one that is not of the standard library: `name`, named by `statements` statements.
pub(super) fn package(name: &str, statements: u64) -> Value {
    serde_json::json!({ "name": name, "statements": statements, "standard_library": false })
}

/// Returns `items`, a JSON list, as a list of a profile that names every one of them under `key`.
pub(super) fn whole(key: &str, items: &Value) -> Value {
    let count = items.as_array().map_or(0, Vec::len);
    serde_json::json!({ "count": count, "total": count, "truncated": false, key: items })
}

/// Gives `profile`, the example's, `roots` as its roots dropped, each stated by the top's `pyproject.toml`: in `roots.dropped`, and under the top's project in the list by project, whose file states them.
pub(super) fn drop_at_the_top(profile: &mut Value, roots: &Value) {
    profile["roots"]["dropped"] = whole("roots", roots);
    profile["roots"]["by_project"]["projects"][0]["dropped"] = whole("roots", roots);
}

/// Returns [`EXAMPLE`] as JSON, changed by `plant`.
pub(super) fn planted(plant: impl FnOnce(&mut Value)) -> Value {
    let mut value: Value = serde_json::from_str(EXAMPLE).unwrap();
    plant(&mut value);
    value
}

/// Returns whether `value` meets the committed schema of a profile.
pub(super) fn meets(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(PROFILE_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns the field at which the reader refuses the example's profile changed by `plant`, or `None` when it reads it or refuses it otherwise.
pub(super) fn refused_at(plant: impl FnOnce(&mut Value)) -> Option<&'static str> {
    refused_in(&planted(plant))
}

/// Returns what the reader says that it expected where it refuses the example's profile changed by `plant`, at the field `field`, or `None` when it reads it, or refuses it otherwise or at another field.
pub(super) fn expected_at(field: &str, plant: impl FnOnce(&mut Value)) -> Option<&'static str> {
    match Profile::read(&planted(plant)) {
        Err(crate::ProfileError::Field {
            field: at,
            expected,
        }) if at == field => Some(expected),
        Ok(_) | Err(_) => None,
    }
}

/// Returns the field at which the reader refuses `value`, or `None` when it reads it or refuses it otherwise.
pub(super) fn refused_in(value: &Value) -> Option<&'static str> {
    match Profile::read(value) {
        Err(crate::ProfileError::Field { field, .. }) => Some(field),
        Ok(_) | Err(crate::ProfileError::NotAnObject | crate::ProfileError::UnknownVersion(_)) => {
            None
        }
    }
}
