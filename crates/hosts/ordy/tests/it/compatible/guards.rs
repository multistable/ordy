// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard for type checking told by its name, where a contract file leaves out what only a type checker reads, and by what binds it everywhere else (2.10 of `docs/spec/compat.md`).

use serde_json::Value;

use super::unread::{placed, said};

/// Returns the four parts of each form of `trees/guards.forms`: `out` where import-linter leaves its import out, and where ordy's own reading does, else `in`; the name of its module; and its text.
fn forms() -> Vec<[&'static str; 4]> {
    let lines = include_str!("../trees/guards.forms").lines();
    let forms = lines.filter(|line| !line.starts_with('#'));
    let parts = |line: &'static str| line.splitn(4, ' ').collect::<Vec<_>>();
    forms
        .filter_map(|line| parts(line).try_into().ok())
        .collect()
}

/// Returns a contract file of the package `app` that says `excludes` of leaving out what only a type checker reads, with a contract of each of `forms`: its module never imports `app.db`.
fn contracts(forms: &[[&str; 4]], excludes: &str) -> String {
    let contract = |form: &[&str; 4]| {
        let name = form[2];
        format!(
            "\n[importlinter:contract:{name}]\nname = {name}\ntype = forbidden\nsource_modules = app.{name}\nforbidden_modules = app.db\n"
        )
    };
    let contracts: String = forms.iter().map(contract).collect();
    format!(
        "[importlinter]\nroot_package = app\nexclude_type_checking_imports = {excludes}\n{contracts}"
    )
}

/// A check that leaves out what only a type checker reads tells a guard by its name, as grimp does, whatever binds it; a check that does not, and ordy's own reading, tell it as they did, whichever of the three was asked before and kept its graph.
///
/// Scenario: a repository holds the package `app`, a module of it for each of the 48 forms of `guards.forms`, each importing `app.db` under an `if`, or beside one, and a contract for each that forbids the import; the contracts are checked with `exclude_type_checking_imports = True` and with it `False`, and the files that load `app/db.py` up to `loaded` are asked, seven questions over one cache, so that each of the three comes after each other.
///
/// Expected behavior:
/// - each check that excludes keeps the contract of each form whose import grimp leaves out: a test that is, whole, the name `TYPE_CHECKING` or an attribute so named of any value, of an `if` or an `elif`, at any depth above the import; and breaks every other: an alias, another name, a constant, `not`, `and`, `or`, a comparison, a call, `:=`, a `while`, an `else`, and an import that runs as well;
/// - each check that does not exclude breaks all 48;
/// - each question of ordy's own reading names `app/db.py` and every form save the eight whose guard is bound to `typing`'s name or to `False`.
#[test]
fn a_check_that_excludes_type_checking_tells_a_guard_by_its_name_and_no_other_reading_does() {
    let forms = forms();
    let (excluding, including) = (contracts(&forms, "True"), contracts(&forms, "False"));
    let module = |form: &[&str; 4]| (format!("app/{}.py", form[2]), form[3].replace("\\n", "\n"));
    let modules: Vec<(String, String)> = forms.iter().map(module).collect();
    let of_texts = modules
        .iter()
        .map(|(path, text)| (&**path, text.as_bytes()));
    let mut files: Vec<(&str, &[u8])> = of_texts.collect();
    files.extend([
        ("app/__init__.py", b"".as_slice()),
        ("app/db.py", b""),
        ("app/core/__init__.py", b""),
        ("app/core/typing.py", b"TYPE_CHECKING = False\n"),
        (".importlinter", excluding.as_bytes()),
        ("including.ini", including.as_bytes()),
    ]);
    let made = placed("guards-by-name", &[&files]).unwrap();
    let verdict = |form: &[&str; 4]| if form[0] == "out" { "kept" } else { "broken" };
    let told = forms.iter().map(verdict).collect();
    let loads = modules
        .iter()
        .zip(&forms)
        .filter(|(_, form)| form[1] == "in");
    let mut loading: Vec<&str> = loads.map(|((path, _), _)| path.as_str()).collect();
    loading.push("app/db.py");
    loading.sort_unstable();

    assert_eq!((forms.len(), loading.len()), (48, 41));
    let of_contracts = ("/result/contracts", "verdict");
    let named = ("check --compat", of_contracts, told);
    let config = "check --compat --config including.ini";
    let all = (config, of_contracts, vec!["broken"; 48]);
    let asks = "dependents app/db.py --when loaded";
    let own = (asks, ("/result/files/members", "path"), loading);
    for (line, (list, key), expected) in [&named, &own, &all, &named, &all, &own, &named] {
        let (_, answer) = said(&made, line).unwrap();
        let list = answer.pointer(list).and_then(Value::as_array).unwrap();
        let answered: Vec<&str> = list.iter().filter_map(|one| one[*key].as_str()).collect();
        assert_eq!(&answered, expected, "{line}");
    }
}
