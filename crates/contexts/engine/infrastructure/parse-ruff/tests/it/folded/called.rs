// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that import, list or run modules by their names: each kept at
//! its place, by what is called as written, with the value of its argument
//! that names the modules, as the file's own text sets it. Each callee and
//! the argument read are those of `CPython` 3.15's `importlib`, `pkgutil`
//! and `builtins`, of `unittest.mock` and of pytest.

use facts::{Anchor, Call, Callee, Facts, Values};

use crate::given::read;

/// Returns any string, the value of an argument that is not worked out.
fn any() -> Values {
    Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    }
}

/// Returns the known strings `strings`.
fn known(strings: &[&str]) -> Values {
    Values::Known(strings.iter().map(|text| (*text).to_owned()).collect())
}

/// Returns each call of `facts` as its callee, what is called, its anchor
/// and its value, in the order of where they start.
fn calls(facts: &Facts) -> Vec<(Callee, Option<&str>, Option<Anchor>, &Values)> {
    facts
        .calls
        .iter()
        .map(|call: &Call| (call.callee, call.called.as_deref(), call.start, &call.value))
        .collect()
}

/// Each callee is kept by its name alone or written after its module's last name, with the argument that names its modules, by place or by keyword; a method of the same name on anything else is not kept.
///
/// Scenario: a file imports `importlib`, `pkgutil`, `pytest` and `unittest.mock`'s `mock`, then calls `importlib.import_module("pkg.plugins")`, `import_module(name="helpers")`, `__import__("pkg.a")`, `importlib.__import__("pkg.f")`, `pytest.importorskip("numpy")`, `importlib.util.find_spec("pkg.b")`, `pkgutil.resolve_name("pkg.c:attr")`, `mock.patch("pkg.d.thing")` and `mocker.patch(target="pkg.e.thing")`; then `client.patch("/users")`, `finder.find_spec(name)`, `self.import_module(name)` and `service.tasks().patch(body=task)`.
///
/// Expected behavior:
/// - the first nine are kept, each with its callee, what is called as written and its one known string, `helpers` of one part among them;
/// - the last four are not kept.
#[test]
fn each_callee_is_kept_by_its_name_and_a_method_of_another_object_is_not() {
    let source = "import importlib\nimport pkgutil\nimport pytest\nfrom unittest import mock\nimportlib.import_module(\"pkg.plugins\")\nimport_module(name=\"helpers\")\n__import__(\"pkg.a\")\nimportlib.__import__(\"pkg.f\")\npytest.importorskip(\"numpy\")\nimportlib.util.find_spec(\"pkg.b\")\npkgutil.resolve_name(\"pkg.c:attr\")\nmock.patch(\"pkg.d.thing\")\nmocker.patch(target=\"pkg.e.thing\")\nclient.patch(\"/users\")\nfinder.find_spec(name)\nself.import_module(name)\nservice.tasks().patch(body=task)\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [
            (
                Callee::ImportModule,
                Some("importlib.import_module"),
                None,
                &known(&["pkg.plugins"])
            ),
            (
                Callee::ImportModule,
                Some("import_module"),
                None,
                &known(&["helpers"])
            ),
            (Callee::Import, Some("__import__"), None, &known(&["pkg.a"])),
            (
                Callee::Import,
                Some("importlib.__import__"),
                None,
                &known(&["pkg.f"])
            ),
            (
                Callee::ImportOrSkip,
                Some("pytest.importorskip"),
                None,
                &known(&["numpy"])
            ),
            (
                Callee::FindSpec,
                Some("importlib.util.find_spec"),
                None,
                &known(&["pkg.b"])
            ),
            (
                Callee::ResolveName,
                Some("pkgutil.resolve_name"),
                None,
                &known(&["pkg.c:attr"])
            ),
            (
                Callee::Patch,
                Some("mock.patch"),
                None,
                &known(&["pkg.d.thing"])
            ),
            (
                Callee::Patch,
                Some("mocker.patch"),
                None,
                &known(&["pkg.e.thing"])
            ),
        ]
    );
}

/// An argument's value is folded as a computed string is, whatever it is: a name's value, an anchor, an open value, any string where the text does not work it out or the argument is not given, and no string where it is none.
///
/// Scenario: a file binds `NAME = "pkg.one"`, then calls `import_module(NAME)`; in a function, `import_module(f"{__name__}.{kind}")` and `import_module(kind)`, `kind` its parameter; `import_module()`; `import_module(None)`; and `import_module("pkg." + ("a" if flag else "b"))`.
///
/// Expected behavior:
/// - the first is the known string `pkg.one`;
/// - the second starts with the module's name and is any string after a dot;
/// - the third and the fourth are any string;
/// - the fifth is no string;
/// - the sixth is the known strings `pkg.a` and `pkg.b`, in order.
#[test]
fn an_argument_is_folded_whatever_it_is_and_any_string_where_it_is_not_worked_out() {
    let source = "from importlib import import_module\nNAME = \"pkg.one\"\nimport_module(NAME)\ndef load(kind):\n    import_module(f\"{__name__}.{kind}\")\n    import_module(kind)\nimport_module()\nimport_module(None)\nimport_module(\"pkg.\" + (\"a\" if flag else \"b\"))\n";

    let facts = read(source);

    let open = Values::Open {
        prefix: ".".to_owned(),
        suffix: String::new(),
    };
    let called = Some("import_module");
    assert_eq!(
        calls(&facts),
        [
            (Callee::ImportModule, called, None, &known(&["pkg.one"])),
            (Callee::ImportModule, called, Some(Anchor::Module), &open),
            (Callee::ImportModule, called, None, &any()),
            (Callee::ImportModule, called, None, &any()),
            (
                Callee::ImportModule,
                called,
                None,
                &Values::Known(Vec::new())
            ),
            (
                Callee::ImportModule,
                called,
                None,
                &known(&["pkg.a", "pkg.b"])
            ),
        ]
    );
}

/// A call that lists modules is read by its prefix where it is given one, and else, for `iter_modules`, by its path where that is a package's `__path__`, as the names that its caller goes on to load start; `walk_packages` given no prefix names the packages that it imports from the top, any string.
///
/// Scenario: a file imports `pkg.plugins as plugins` and `pkgutil`, then calls `pkgutil.walk_packages(plugins.__path__, plugins.__name__ + ".")`, `pkgutil.iter_modules(plugins.__path__)`, `pkgutil.iter_modules(__path__)`, `pkgutil.iter_modules([folder], prefix="")`, `pkgutil.walk_packages()`, `pkgutil.walk_packages(path, "pkg.tools.")`, `pkgutil.walk_packages(path=None)`, `pkgutil.iter_modules(None, "")`, `pkgutil.walk_packages(plugins.__path__)`, `pkgutil.walk_packages(plugins.__path__, "")` and `pkgutil.iter_modules(plugins.__path__, "")`.
///
/// Expected behavior:
/// - the first and the second start with the import of `pkg.plugins`, the first import, and are `.`;
/// - the third starts with the module's name and is `.`;
/// - the fourth and the fifth are any string;
/// - the sixth is the known string `pkg.tools.`;
/// - the seventh and the eighth are any string: a path of `None` is no path given, which lists every module on Python's path;
/// - the ninth and the tenth are any string, and the last starts with the import of `pkg.plugins` and is `.`.
#[test]
fn a_listing_call_is_read_by_its_prefix_and_else_by_a_package_s_path() {
    let source = "import pkg.plugins as plugins\nimport pkgutil\npkgutil.walk_packages(plugins.__path__, plugins.__name__ + \".\")\npkgutil.iter_modules(plugins.__path__)\npkgutil.iter_modules(__path__)\npkgutil.iter_modules([folder], prefix=\"\")\npkgutil.walk_packages()\npkgutil.walk_packages(path, \"pkg.tools.\")\npkgutil.walk_packages(path=None)\npkgutil.iter_modules(None, \"\")\npkgutil.walk_packages(plugins.__path__)\npkgutil.walk_packages(plugins.__path__, \"\")\npkgutil.iter_modules(plugins.__path__, \"\")\n";

    let facts = read(source);

    let walk = Some("pkgutil.walk_packages");
    let list = Some("pkgutil.iter_modules");
    let plugins = Some(Anchor::Imported(0));
    let dot = known(&["."]);
    assert_eq!(
        calls(&facts),
        [
            (Callee::WalkPackages, walk, plugins, &dot),
            (Callee::IterModules, list, plugins, &dot),
            (Callee::IterModules, list, Some(Anchor::Module), &dot),
            (Callee::IterModules, list, None, &any()),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::WalkPackages, walk, None, &known(&["pkg.tools."])),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::IterModules, list, None, &any()),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::WalkPackages, walk, None, &any()),
            (Callee::IterModules, list, plugins, &dot),
        ]
    );
}

/// `patch.dict` and `patch.multiple` given a string are read as `resolve_name` reads its name, and given what may be no string are not kept; pytest's `monkeypatch.setattr` given two arguments is read as `import_module` reads the target but for its last part, whatever the target, since pytest raises unless it is a string, and given three arguments is not kept.
///
/// Scenario: a file writes `from unittest import mock` and `from unittest.mock import patch`, then calls `patch.dict("pkg.conf.SETTINGS", {})`, `mock.patch.multiple(target="pkg.conf", a=1)`, `module_mocker.patch("pkg.a.thing")`, `monkeypatch.setattr("pkg.b.thing", 1)`, `patch.dict(os.environ, {})`, `monkeypatch.setattr(module, "thing", 1)` and `monkeypatch.setattr(target, 1)`, `target` a name that nothing binds; another file is a test that calls `monkeypatch.setattr("pkg.c.thing", 1)` alone.
///
/// Expected behavior:
/// - the first four are kept, each with what is called as written: `patch.dict` and `patch.multiple` as `resolve_name` and `module_mocker.patch` as `patch`, each of its one known string, and `monkeypatch.setattr` as `import_module`, of `pkg.b`;
/// - `patch.dict(os.environ, {})` and the three-argument `monkeypatch.setattr` are not kept;
/// - `monkeypatch.setattr(target, 1)` is kept as `import_module` of any string, which linking reads as unresolved;
/// - in a file that names no other function that loads modules, `monkeypatch.setattr("pkg.c.thing", 1)` in a test is kept, as `import_module` of `pkg.c`.
#[test]
fn a_patch_of_a_mapping_or_of_names_and_monkeypatch_setattr_given_a_string_are_read() {
    let source = "from unittest import mock\nfrom unittest.mock import patch\npatch.dict(\"pkg.conf.SETTINGS\", {})\nmock.patch.multiple(target=\"pkg.conf\", a=1)\nmodule_mocker.patch(\"pkg.a.thing\")\nmonkeypatch.setattr(\"pkg.b.thing\", 1)\npatch.dict(os.environ, {})\nmonkeypatch.setattr(module, \"thing\", 1)\nmonkeypatch.setattr(target, 1)\n";

    let facts = read(source);

    assert_eq!(
        calls(&facts),
        [
            (
                Callee::ResolveName,
                Some("patch.dict"),
                None,
                &known(&["pkg.conf.SETTINGS"])
            ),
            (
                Callee::ResolveName,
                Some("mock.patch.multiple"),
                None,
                &known(&["pkg.conf"])
            ),
            (
                Callee::Patch,
                Some("module_mocker.patch"),
                None,
                &known(&["pkg.a.thing"])
            ),
            (
                Callee::ImportModule,
                Some("monkeypatch.setattr"),
                None,
                &known(&["pkg.b"])
            ),
            (
                Callee::ImportModule,
                Some("monkeypatch.setattr"),
                None,
                &any()
            ),
        ]
    );
    let alone = read("def test(monkeypatch):\n    monkeypatch.setattr(\"pkg.c.thing\", 1)\n");
    assert_eq!(
        calls(&alone),
        [(
            Callee::ImportModule,
            Some("monkeypatch.setattr"),
            None,
            &known(&["pkg.c"])
        )]
    );
}

/// pytest's `monkeypatch.setattr` imports its target but for its last part, cut at the last dot, by the import system, part by part: it reads no `:`, as `patch` does, and refuses a target with no dot.
///
/// Scenario: a test calls `monkeypatch.setattr` given `"pkg.mod:Thing.attribute"`, `"pkg.my-mod.attribute"`, `"single"`, `f"{__name__}.attribute"`, `f"{__name__}{name}"` over the loop `for name in ("x", "y.z")`, and `f"pkg.{kind}.attribute"`, `kind` a name that nothing binds, each with the value 1; then `mock.patch("pkg.mod:Thing.attribute")`.
///
/// Expected behavior:
/// - the first is kept as `import_module` of `pkg.mod:Thing`, the second of `pkg.my-mod`, and the third of no name;
/// - after the module's own name, the fourth is kept as the known empty string, and the fifth once for each item: as any string for `x`, which holds no dot, and as `y` for `y.z`;
/// - the sixth keeps its open value as it is, any string between `pkg.` and `.attribute`;
/// - `mock.patch` is kept as `patch` of its whole target.
#[test]
fn monkeypatch_setattr_imports_its_target_but_for_its_last_part_and_reads_no_colon() {
    let source = "def test(monkeypatch):\n    monkeypatch.setattr(\"pkg.mod:Thing.attribute\", 1)\n    monkeypatch.setattr(\"pkg.my-mod.attribute\", 1)\n    monkeypatch.setattr(\"single\", 1)\n    monkeypatch.setattr(f\"{__name__}.attribute\", 1)\n    for name in (\"x\", \"y.z\"):\n        monkeypatch.setattr(f\"{__name__}{name}\", 1)\n    monkeypatch.setattr(f\"pkg.{kind}.attribute\", 1)\n    mock.patch(\"pkg.mod:Thing.attribute\")\n";

    let facts = read(source);

    let setattr = |start, value| {
        (
            Callee::ImportModule,
            Some("monkeypatch.setattr"),
            start,
            value,
        )
    };
    let open = Values::Open {
        prefix: "pkg.".to_owned(),
        suffix: ".attribute".to_owned(),
    };
    assert_eq!(
        calls(&facts),
        [
            setattr(None, &known(&["pkg.mod:Thing"])),
            setattr(None, &known(&["pkg.my-mod"])),
            setattr(None, &known(&[])),
            setattr(Some(Anchor::Module), &known(&[""])),
            setattr(Some(Anchor::Module), &any()),
            setattr(Some(Anchor::Module), &known(&["y"])),
            setattr(None, &open),
            (
                Callee::Patch,
                Some("mock.patch"),
                None,
                &known(&["pkg.mod:Thing.attribute"])
            ),
        ]
    );
}

/// `__import__` given a list of names that may be other than empty imports them beneath its module: its value is the module's name followed by a dot and any string.
///
/// Scenario: a file calls `__import__("pkg.a", fromlist=["b"])`, `__import__("pkg.c", None, None, ["*"])`, `__import__("pkg.d", fromlist=[])` and `__import__(name, fromlist=["x"])`.
///
/// Expected behavior:
/// - the first is any string after `pkg.a.`, the second after `pkg.c.`;
/// - the third is the known string `pkg.d`, its list empty;
/// - the fourth is any string.
#[test]
fn import_given_a_list_of_names_imports_them_beneath_its_module() {
    let source = "__import__(\"pkg.a\", fromlist=[\"b\"])\n__import__(\"pkg.c\", None, None, [\"*\"])\n__import__(\"pkg.d\", fromlist=[])\n__import__(name, fromlist=[\"x\"])\n";

    let facts = read(source);

    let after = |prefix: &str| Values::Open {
        prefix: prefix.to_owned(),
        suffix: String::new(),
    };
    let values: Vec<&Values> = facts.calls.iter().map(|call| &call.value).collect();
    assert_eq!(
        values,
        [
            &after("pkg.a."),
            &after("pkg.c."),
            &known(&["pkg.d"]),
            &any()
        ]
    );
}

/// `__import__` given a literal level of 1 or more is kept as the relative name that a `from` statement writes for it, its dots first, a name not worked out as any string after them; at level 0 as written, after its anchor as a folded string is; and as any string where its level is not worked out, where its name follows an anchor at a level of 1 or more, or where, after no anchor, its name starts with a dot.
///
/// Scenario: a file calls `__import__("tools", globals(), locals(), [], 2)`, `__import__("", globals(), fromlist=["util"], level=1)`, `__import__("conf", globals(), level=3, fromlist=["a"])`, `__import__("conf", level=0)`, `__import__("conf", level=depth)`, `__import__(".conf")` and `__import__(name, globals(), level=2)`. Another file, which calls no `globals()` and so binds `__name__` and `__package__` as Python does, calls `__import__(__name__ + "x")`, `__import__(__name__ + "x", level=1)`, `__import__(__name__ + ".x")`, `__import__(__package__, fromlist=["b"])` and `__import__(__package__ + ".b")`.
///
/// Expected behavior:
/// - the first is the known string `..tools`, its list empty;
/// - the second is any string after `.`, the dots alone followed by no other dot;
/// - the third is any string after `...conf.`;
/// - the fourth is the known string `conf`;
/// - the fifth and the sixth are any string;
/// - the seventh is any string after `..`;
/// - of the other file, the first starts with the module's name and is the known string `x`; the second is any string; the third starts with the module's name and is the known string `.x`; the fourth starts with the package's name and is any string after `.`; and the fifth starts with the package's name and is the known string `.b`.
#[test]
fn import_at_a_level_is_kept_as_a_relative_name_and_any_string_where_its_level_is_not_worked_out() {
    let source = "__import__(\"tools\", globals(), locals(), [], 2)\n__import__(\"\", globals(), fromlist=[\"util\"], level=1)\n__import__(\"conf\", globals(), level=3, fromlist=[\"a\"])\n__import__(\"conf\", level=0)\n__import__(\"conf\", level=depth)\n__import__(\".conf\")\n__import__(name, globals(), level=2)\n";
    let anchored = "__import__(__name__ + \"x\")\n__import__(__name__ + \"x\", level=1)\n__import__(__name__ + \".x\")\n__import__(__package__, fromlist=[\"b\"])\n__import__(__package__ + \".b\")\n";

    let facts = read(source);
    let of_the_anchored = read(anchored);

    let after = |prefix: &str| Values::Open {
        prefix: prefix.to_owned(),
        suffix: String::new(),
    };
    let kept: Vec<(Option<Anchor>, &Values)> = facts
        .calls
        .iter()
        .map(|call| (call.start, &call.value))
        .collect();
    assert_eq!(
        kept,
        [
            (None, &known(&["..tools"])),
            (None, &after(".")),
            (None, &after("...conf.")),
            (None, &known(&["conf"])),
            (None, &any()),
            (None, &any()),
            (None, &after("..")),
        ]
    );
    let anchored: Vec<(Option<Anchor>, &Values)> = of_the_anchored
        .calls
        .iter()
        .map(|call| (call.start, &call.value))
        .collect();
    assert_eq!(
        anchored,
        [
            (Some(Anchor::Module), &known(&["x"])),
            (None, &any()),
            (Some(Anchor::Module), &known(&[".x"])),
            (Some(Anchor::Package), &after(".")),
            (Some(Anchor::Package), &known(&[".b"])),
        ]
    );
}

/// A call is kept at each place that it stands at, from what is called to its closing bracket, in its innermost enclosure, in the order of where the calls start.
///
/// Scenario: a file calls `import_module(` on line 2 with its argument on line 3 and its bracket on line 4; then, in a function, `import_module("pkg.a")` twice on one line, the second inside the first's other argument.
///
/// Expected behavior:
/// - the first call starts on line 2, column 1, ends on line 4 and stands at the top level;
/// - the two others start on line 6, at columns 5 and 40, end on line 6 and stand in the function's body, enclosure 0.
#[test]
fn a_call_is_kept_at_each_place_from_what_is_called_to_its_closing_bracket() {
    let source = "from importlib import import_module\nimport_module(\n    \"pkg.a\"\n)\ndef load():\n    import_module(\"pkg.a\", package=str(import_module(\"pkg.a\")))\n";

    let facts = read(source);

    let at: Vec<(u32, u32, u32, Option<u32>)> = facts
        .calls
        .iter()
        .map(|call| {
            (
                call.place.line.get(),
                call.place.column.get(),
                call.last.get(),
                call.within,
            )
        })
        .collect();
    assert_eq!(
        at,
        [(2, 1, 4, None), (6, 5, 6, Some(0)), (6, 40, 6, Some(0))]
    );
}

/// Once a file's fuel is out, an argument that its form makes a string, such as an f-string, is any string, so that `monkeypatch.setattr`, `patch.dict` and `patch.multiple` are kept and read as unresolved, as `patch` is; one that may be no string is still not kept.
///
/// Scenario: a file of 320 bytes, past whose fuel its arguments are folded, imports `M` from `consts`, binds ten names of packages and ten of modules, folds `f"{a}.{b}.{a}.{b}.{a}.{b}"` over both in two loops, and in a function given `monkeypatch` calls `monkeypatch.setattr(f"{M}.attr", 1)`; three more files, which import `mock` from `unittest` too, each call one of `mock.patch.dict(f"{M}.CONF", {})`, `mock.patch.multiple(f"{M}", a=1)` and `mock.patch.dict(os.environ, {})` in its place.
///
/// Expected behavior:
/// - `monkeypatch.setattr` is kept as `import_module` of any string;
/// - `patch.dict` and `patch.multiple` given an f-string are kept as `resolve_name` of any string;
/// - `patch.dict(os.environ, {})` is not kept.
#[test]
fn past_the_fuel_an_argument_that_its_form_makes_a_string_is_any_string() {
    let loops = "A = (\"app.p0\", \"app.p1\", \"app.p2\", \"app.p3\", \"app.p4\", \"app.p5\", \"app.p6\", \"app.p7\", \"app.p8\", \"app.p9\")\nB = (\"m0\", \"m1\", \"m2\", \"m3\", \"m4\", \"m5\", \"m6\", \"m7\", \"m8\", \"m9\")\nfor a in A:\n    for b in B:\n        x = f\"{a}.{b}.{a}.{b}.{a}.{b}\"\n";
    let setattr = format!(
        "from consts import M\n{loops}def run(monkeypatch):\n    monkeypatch.setattr(f\"{{M}}.attr\", 1)\n"
    );
    let patched = |call: &str| {
        read(&format!(
            "from consts import M\nfrom unittest import mock\n{loops}def run():\n    mock.patch.{call}\n"
        ))
    };

    let first = read(&setattr);
    let dict = patched("dict(f\"{M}.CONF\", {})");
    let multiple = patched("multiple(f\"{M}\", a=1)");
    let environ = patched("dict(os.environ, {})");

    assert_eq!(setattr.len(), 320);
    assert_eq!(
        calls(&first),
        [(
            Callee::ImportModule,
            Some("monkeypatch.setattr"),
            None,
            &any()
        )]
    );
    assert_eq!(
        calls(&dict),
        [(Callee::ResolveName, Some("mock.patch.dict"), None, &any())]
    );
    assert_eq!(
        calls(&multiple),
        [(
            Callee::ResolveName,
            Some("mock.patch.multiple"),
            None,
            &any()
        )]
    );
    let none: [(Callee, Option<&str>, Option<Anchor>, &Values); 0] = [];
    assert_eq!(calls(&environ), none);
}

/// `X.__module__` of a class that the file defines itself is the module's own name, as `__name__` is; of a class whose attribute the file sets, of a file that binds `__module__`, and of a class that another module defines, it is not worked out. `CPython` 3.15.2 gives the defining module's name.
///
/// Scenario: three files each call `patch` given `f"{Box.__module__}.helper"`: the first defines `class Box`; the second defines it and sets `Box.__module__ = "elsewhere"`; the third imports `Box` from `pkg.boxes`.
///
/// Expected behavior:
/// - the first is kept anchored at the module's own name, with `.helper` after it;
/// - the second and the third are kept with any string before `.helper`.
#[test]
fn a_class_s_module_is_the_file_s_own_where_the_file_defines_the_class() {
    let defined = read(
        "from unittest.mock import patch\nclass Box:\n    pass\npatch(f\"{Box.__module__}.helper\")\n",
    );
    let moved = read(
        "from unittest.mock import patch\nclass Box:\n    pass\nBox.__module__ = \"elsewhere\"\npatch(f\"{Box.__module__}.helper\")\n",
    );
    let imported = read(
        "from unittest.mock import patch\nfrom pkg.boxes import Box\npatch(f\"{Box.__module__}.helper\")\n",
    );
    let (prefix, suffix) = (String::new(), ".helper".to_owned());
    let after = Values::Open { prefix, suffix };

    assert_eq!(
        calls(&defined),
        [(
            Callee::Patch,
            Some("patch"),
            Some(Anchor::Module),
            &known(&[".helper"])
        )]
    );
    for facts in [&moved, &imported] {
        assert_eq!(calls(facts), [(Callee::Patch, Some("patch"), None, &after)]);
    }
}
