// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pin of what the extractor gives: a digest of the facts that
//! [`extract`] gives over fixed inputs, held beside [`EXTRACTOR`], so that a
//! change to what it gives that does not raise [`EXTRACTOR`] fails, before a
//! store keyed by the extractor's number keeps a wrong answer.
//!
//! The inputs are the crate's own sources (the three goldens and the
//! benchmark's sample), the cases below, each written to give a part of the
//! facts, the last ones a folded string of each form, anchor and scope,
//! statements at the bound of depth that hold each weight above zero
//! that `src/syntax/weight.rs` states, and texts drawn from a fixed seed, each
//! two to five cases joined, some of them inside a class. A weight of zero, and
//! the rules of the comma and of the semicolon, which start a level's count
//! again, are not held by the pin: its inputs at the bound hold some of the
//! kinds that weigh nothing, and no comma or semicolon. The digest is the seal,
//! the first 8 bytes of the SHA-256, of the facts of each input as Rust writes
//! them for debugging, every field of every list, each after its length. A
//! census holds that the inputs give every list of the facts and every
//! alternative of their sums, so that a change to any of them can move the
//! digest, and that each statement at the bound stands there.
//!
//! The digest moves in two ways, and the pin is written again in each, as
//! the line that the test's message gives in place of `PINNED` in
//! `src/extract.rs`. Where what `extract` gives for some bytes has changed,
//! [`EXTRACTOR`] is raised first, so that the pin's number moves with it.
//! Where nothing that `extract` gives has changed, and the digest moved
//! because the toolchain, the random generator, the seal or the inputs
//! themselves did, the pin is written again at the same number, in that
//! change, which says why for its reviewer to read.

use std::fmt::Write as _;

use facts::seal;

use crate::extract::{EXTRACTOR, PINNED, extract};
use crate::tests::on_the_parser_s_stack;

/// The cases: each a text written to give a part of the facts.
const CASES: [&str; 35] = [
    "import os.path\nimport a.b as c\nfrom x import y\nfrom x import y as z\nfrom . import w\nfrom ..p import *\nlazy import heavy\nos.path.join(p)\nc.d.e\n",
    "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import typed\n",
    "try:\n    import t1\nexcept (ImportError, errors.Bad):\n    import t2\nelse:\n    import t3\nfinally:\n    import t4\n",
    "ImportError = OSError\ntry:\n    import s1\nexcept ImportError:\n    pass\ntry:\n    import s2\nexcept:\n    pass\n",
    "if flag:\n    import i1\nwith ctx:\n    import i2\nfor k in ks:\n    import i3\nwhile w:\n    import i4\nmatch m:\n    case 1:\n        import i5\n",
    "class K:\n    import inside\n    def method(self, a, b=1):\n        import deeper\ndef func(x):\n    import local\nX = 1\n",
    "__all__ = [\"a\", \"b\"]\n__all__ += [\"c\"]\n__all__.remove(\"a\")\n__all__.extend(names)\ndel __all__\n__lazy_modules__ = [\"heavy\"]\npytest_plugins = \"p.one,p.two\"\n",
    "import pytest\n@pytest.fixture\ndef plain(tmp_path):\n    pass\n@pytest.fixture(name=\"db\", autouse=True)\ndef database():\n    pass\n@pytest.fixture(name=NAME, autouse=flag, **opts)\ndef computed():\n    pass\n@pytest.fixture(autouse=False)\ndef off():\n    pass\n@factory().fixture\ndef built():\n    pass\n",
    "import pytest\nfrom pytest import fixture as fx\n@fx\ndef aliased():\n    pass\npytestmark = pytest.mark.usefixtures(\"a\", \"b\")\ndef test_x(request, db=None):\n    request.getfixturevalue(\"n\")\n    request.getfixturevalue(name)\n",
    "x = \"pkg.mod.Name\"  # tool: verb(a, b)\n# gate: needs(src.a)  # other: later(z)\ny = (\"p.\" \"q\")\n",
    "import json\njson.dumps(1)\ndef later():\n    import json as j\n    return j.loads\n",
    "import (\n",
    "lazy from m import n\n__all__ = [\"n\"] + other\npytest_plugins = \"\"\n",
    "import pytest\ndef outer(a):\n    def inner(b, c=1):\n        pass\n    @pytest.fixture\n    def nested(d):\n        pass\n",
    "import errors\ntry:\n    pass\nexcept (errors.Bad, getattr(errors, \"pkg.Error\")):\n    pass\n",
    "from elsewhere import fixture as fz\n@fz\ndef not_one(e):\n    pass\n# tool: loads(a # inner: verb(b)) # after: go(c)\n",
    "for k in ks:\n    pass\nelse:\n    import fe\n",
    "import json\ny = (\"\u{e9}\", json.dumps)\n",
    "# -*- coding: utf-8 -*-\nimport u\n",
    "# coding: utf8\nimport u\n",
    "import c1\r\nimport c2\r\n",
    "import sys as s\nfrom sys import modules as m\nhooks = s.meta_path\nm[\"virt\"] = s\nhooks.append(None)\n",
    "import plugins\nKIND = \"csv\"\nNAME = f\"plugins.{KIND}\"\nLOADER = \"%s.loader\" % __name__\nPARENT = f\"{__package__}.sub\"\nFOUND = f\"{plugins.__name__}.{KIND}\"\nTEXT = \"plugins.\" + str(KIND)\nWHICH = f\"{KIND if flag else \"tsv\"}.kind\"\n",
    "def make(kind, mode=\"r\"):\n    if kind:\n        route = \"app.{}\".format(kind)\n    path = \".\".join((\"app\", mode))\n    return \"{}.{}\".format(path, kind or \"x\")\n",
    "import tool\nif __name__ == \"__main__\":\n    import run\nelif '__main__' == __name__:\n    import other\nif '__main__' == __name__:\n    from . import cli\nelse:\n    import kept\nglobals()[\"__name__\"] = \"__main__\"\nif __name__ == \"__main__\":\n    import loaded\n",
    "X = \"outer.a\"\ndef f():\n    X = \"inner.b\"\n    return f\"{X}.c\"\nclass C:\n    Y = \"c.y\"\n    Z = f\"{Y}.z\" + \"\" + f\"{X}.d\"\n",
    "import importlib, pkgutil, pkg\nfrom unittest import mock\npkgutil.walk_packages(pkg.__path__, pkg.__name__ + \".\")\npkgutil.iter_modules(pkg.__path__)\ndef load(kind):\n    importlib.import_module(f\"pkg.{kind}\")\n    __import__(kind, fromlist=[\"x\"])\n    return importlib.util.find_spec(\"helpers\")\n@mock.patch(\"pkg.a.b\")\ndef test(m):\n    pass\n",
    "import importlib, pkgutil\nimportlib.__import__(\"helpers\")\n__import__(\"base\", globals(), locals(), [\"x\"], 2)\n__import__(\"base\", globals(), level=lvl)\npkgutil.walk_packages(None)\n",
    "import importlib, pkgutil, pkg.sub\nfrom unittest.mock import patch\nNAMES = (\"pkg.a\", \"pkg.b\")\nfor name in NAMES:\n    importlib.import_module(f\"{name}.{kind}\")\nfor info in pkgutil.walk_packages(pkg.sub.__path__, pkg.sub.__name__ + \".\"):\n    importlib.import_module(info.name)\npatch.dict(\"pkg.conf.S\", {})\nmonkeypatch.setattr(\"pkg.c.x\", 1)\ndef resolve_name(n):\n    pass\nresolve_name(\"pkg.d:e\")\nx = \".\".join((\"pkg\", *rest))\nfrom helpers import import_module\nimport_module(\"pkg.f\")\n",
    "def _setup():\n    global import_module\n    from importlib import import_module\ndef outer():\n    def import_module(name):\n        pass\n    def middle():\n        import_module = None\n        def inner():\n            nonlocal import_module\n            from importlib import import_module\n        inner()\n        import_module(\"a_mod\")\nfrom consts import TARGET\ndef test(monkeypatch):\n    monkeypatch.setattr(TARGET, 1)\n    monkeypatch.setattr(\"pkg.mod:Thing.attr\", 1)\n",
    "import subprocess, sys\nsubprocess.run([sys.executable, \"-c\", \"import pkg.a\\nfrom pkg.b import c\"])\n[sys.executable, \"-m\", \"pkg.tool\"]\n[sys.executable, \"-m\", \"pytest\", \"tests/unit/\"]\n[\"git\", \"-c\", \"user.name=x\"]\nexec(\"import pkg.d\")\nexec(compile(\"import pkg.e\", \"<e>\", \"exec\"))\n",
    "import asyncio, os, sys, textwrap\nfrom sys import executable\nCODE = textwrap.dedent(\"\"\"\n    import pkg.f\n    \"\"\")\nRUN = (executable, \"-sm\", \"pkg.g\")\n[sys.executable] + [\"-W\", \"error\", \"-c\", CODE]\nasyncio.create_subprocess_exec(sys.executable, \"-mpytest\", \"tests\", \"--doctest-modules\")\nos.spawnl(os.P_WAIT, sys.executable, sys.executable, \"-scimport pkg.h\")\n(\"bash\", \"-c\", \"echo\")\nexec(compile(\"import pkg.i\", \"<i>\", \"exec\"))\nfrom re import compile\ncompile(\"x\")\n",
    "import importlib\nHOMES = {\"a\": \"pkg.a\", \"b\": \"pkg.b\"}\nROWS = {\"c\": (\"pkg.c\", 1)}\ndef load(kind):\n    importlib.import_module(HOMES.get(kind, \"pkg.z\"))\n    importlib.import_module(ROWS[kind][0])\n",
    "from typing import TYPE_CHECKING\ndef load():\n    run(  # ordy: loads(a.b)\n        [\"x\"],\n    )  # ordy: loads(c.d)\nif TYPE_CHECKING:\n    import t  # ordy: loads(t.u)\n# ordy: loads(e)\n",
    "import compat\nif compat.TYPE_CHECKING:\n    import n1\nelif TYPE_CHECKING:\n    import n2\n",
];

/// The seed of the drawn texts, and how many it draws.
const SEED: u64 = 10;
/// See `SEED`.
const DRAWN: usize = 200;

/// Returns a well-formed statement at the bound of depth and `past` units more,
/// which holds every kind of token that weighs something, each at least once,
/// at its deepest token: an indentation, the nineteen kinds that weigh one
/// (from `not` to `:=`), `lambda`, `yield`, `async`, each bracket and the start
/// of an f-string and of a t-string, so that any of their weights raised or
/// lowered by one moves it across the bound. It counts 55 units before the run
/// of `-` that fills it.
fn formed(past: usize) -> String {
    format!(
        "async def f():\n    x = not await -+~a * b ** c / d // e % g @ h << i >> j & k | l ^ m.n if o else lambda: (yield [p async for p in {{f\"{{t\"{{(y := {}z)}}\"}}\"}}])\n",
        "-".repeat(4_041 + past)
    )
}

/// Returns a statement that is not well formed, a bracket left open, at
/// the bound and `past` units more, which holds every character and every
/// word that such a text weighs, each at least once, and a word written
/// against a number, so that any of their weights raised or lowered by one
/// moves it across the bound. It counts 44 units before the run of `-` that
/// fills it.
fn unformed(past: usize) -> String {
    format!(
        "x = (\n [] {{}} '' \"\" - + ~ * / % @ < > & | ^ . : not await if async lambda yield 0if {}\n",
        "-".repeat(4_052 + past)
    )
}

/// Returns each input at the bound of depth, with how many caps its facts
/// hold: the well-formed statement at the bound and one unit past it, in
/// one input, one cap, the second's; and the statement that is not well
/// formed, which runs to the end of its file, at the bound and one unit
/// past it, in two.
fn at_the_bound() -> Vec<(String, usize)> {
    vec![
        (formed(0) + &formed(1), 1),
        (unformed(0), 0),
        (unformed(1), 1),
    ]
}

/// Returns every input, in a fixed order: the crate's sources, the cases,
/// bytes that are not read, a statement past the bound of depth, the
/// statements at the bound, and the drawn texts.
fn inputs() -> Vec<Vec<u8>> {
    let mut inputs: Vec<Vec<u8>> = [
        include_str!("../tests/it/goldens/plugin.py"),
        include_str!("../tests/it/goldens/settings.py"),
        include_str!("../tests/it/goldens/package.py"),
        include_str!("../benches/sample/grammar.py"),
    ]
    .into_iter()
    .chain(CASES)
    .map(|text| text.as_bytes().to_vec())
    .collect();
    inputs.push(b"import a\n\xff\xfe\n".to_vec());
    inputs.push(b"# -*- coding: latin-1 -*-\nimport a\n".to_vec());
    inputs.push(b"# -*- coding: latin-1 -*-\nimport caf\xe9\n".to_vec());
    inputs.push(
        format!(
            "import a\nx = {}{}\nimport b\n",
            "[".repeat(5_000),
            "]".repeat(5_000)
        )
        .into_bytes(),
    );
    inputs.extend(
        at_the_bound()
            .into_iter()
            .map(|(text, _)| text.into_bytes()),
    );
    let mut random = fastrand::Rng::with_seed(SEED);
    for _ in 0..DRAWN {
        let mut text = String::new();
        for _ in 0..random.usize(2..=5) {
            text.push_str(CASES[random.usize(..CASES.len())]);
        }
        if random.u8(..4) == 0 {
            let mut indented = String::from("class Drawn:\n");
            for line in text.lines() {
                indented.push_str("    ");
                indented.push_str(line);
                indented.push('\n');
            }
            text = indented;
        }
        inputs.push(text.into_bytes());
    }
    inputs
}

/// Returns the facts of every input, each as Rust writes them for
/// debugging.
fn written() -> Vec<String> {
    let inputs = inputs();
    on_the_parser_s_stack(|| {
        inputs
            .iter()
            .map(|input| format!("{:?}", extract(input)))
            .collect()
    })
}

/// Returns the digest of `written`, in hexadecimal: the seal of each text,
/// each after its length.
fn digest(written: &[String]) -> String {
    let lengths: Vec<[u8; 8]> = written
        .iter()
        .map(|text| (text.len() as u64).to_le_bytes())
        .collect();
    let mut parts: Vec<&[u8]> = Vec::new();
    for (length, text) in lengths.iter().zip(written) {
        parts.push(length);
        parts.push(text.as_bytes());
    }
    seal(&parts).iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// What each list of the facts and each alternative of their sums is
/// written as, one of which some input's facts must hold.
const CENSUS: [&str; 72] = [
    "parse: Valid",
    "parse: NotUtf8",
    "parse: Invalid(",
    "parse: Encoded",
    "Depth {",
    "enclosures: [Enclosure",
    "definitions: [Definition",
    "imports: [Import",
    "lazy_modules: [Names",
    "all: [Names",
    "strings: [Literal",
    "chains: [Chain",
    "fixtures: [Fixture",
    "requests: [Request",
    "pytest_plugins: [Names",
    "pragmas: [Pragma",
    "defined: Class",
    "defined: Function",
    "defined: Assignment",
    "imported: Module {",
    "imported: Name {",
    "imported: Star {",
    "Absolute {",
    "Relative {",
    "lazy: true",
    "used_while_loading: Some(",
    "change: Sets",
    "change: Extends",
    "change: Removes",
    "change: Deletes",
    "extent: Whole",
    "extent: Partial",
    "options: Partial",
    "name: Function",
    "name: Given(",
    "name: Computed",
    "autouse: Absent",
    "autouse: False",
    "autouse: True",
    "autouse: Computed",
    "Parameter {",
    "defaulted: true",
    "UseFixtures {",
    "Value {",
    "value: Named(",
    "value: Computed",
    "Body(Class {",
    "Body(Function {",
    "Body(Method {",
    "Guard(TypeChecking)",
    "Try(Except {",
    "Try(Finally)",
    "folded: [Folded",
    "start: None",
    "start: Some(Module)",
    "start: Some(Package)",
    "start: Some(Imported(",
    "value: Known(",
    "value: Open {",
    "catching: [Catching { clause: 0, catches: ImportError",
    "installs: true",
    "main_guards: [",
    "calls: [Call",
    "callee: WalkPackages",
    "callee: IterModules",
    "callee: ImportModule",
    "callee: Import,",
    "callee: FindSpec",
    "callee: Patch",
    "called: Some(",
    "pragmas_within: [Some(",
    "named_guards: [",
];

/// What each guard of a body is written as, one of which some input's
/// facts must hold.
const GUARDS: [&str; 7] = [
    "Guard(Try(Try {",
    "Guard(Try(Else {",
    "Guard(If)",
    "Guard(With)",
    "Guard(For)",
    "Guard(While)",
    "Guard(Match)",
];

/// What the extractor gives over the fixed inputs moves only with the extractor's number, as the pin beside `EXTRACTOR` holds them.
///
/// Scenario: the inputs are the three goldens, the benchmark's sample, 35 cases each written to give a part of the facts (a main guard, its `elif` and its `else`, two named guards, a declaration in a function's body and under a guard, a `try` clause that catches and one whose handler names a built-in that the file binds, a `for` loop's `else`, a file that installs names, a column past a character of two bytes, `utf-8` and `utf8` declared, `\r\n` line ends, and a folded string of each form, anchor and scope among them), bytes that are not UTF-8, a declared encoding over bytes of ASCII alone and over others, a statement past the bound of depth, a well-formed statement that holds every kind of token that weighs something at the bound and one unit past it, a statement that is not well formed that holds every character and word that weighs something at the bound and one unit past it, and 200 texts that seed 10 draws from the cases; the facts of each are written as Rust writes them for debugging, and sealed, each after its length.
///
/// Expected behavior:
/// - where the digest differs from the pin's and `EXTRACTOR` is the pin's number, the test fails, naming both digests and the number, and gives the two ways on: a raise where a reading changed, or the line to write at the same number where none did, with the reason in the change;
/// - otherwise the pin is `EXTRACTOR`'s number and the digest, and the message gives the line to write where they differ;
/// - the facts of the inputs hold every list of the facts and every alternative of their sums, each guard among them;
/// - each input at the bound holds the caps it is written for: one for the two well-formed statements, none for the statement that is not well formed at the bound, and one for it a unit past.
#[test]
fn what_the_extractor_gives_moves_only_with_its_number() {
    let written = written();
    let all = written.concat();
    let lacking: Vec<&str> = CENSUS
        .iter()
        .chain(&GUARDS)
        .copied()
        .filter(|shape| !all.contains(shape))
        .collect();
    let digest = digest(&written);
    let number = EXTRACTOR.number();
    let (pinned_number, pinned) = PINNED;
    let line = format!("pub(crate) const PINNED: (u32, &str) = ({number}, \"{digest}\");");
    let bound = at_the_bound();
    let astray: Vec<(usize, usize, usize)> = on_the_parser_s_stack(|| {
        bound
            .iter()
            .enumerate()
            .map(|(index, (text, caps))| (index, *caps, extract(text.as_bytes()).header.caps.len()))
            .filter(|(_, caps, held)| caps != held)
            .collect()
    });

    assert!(
        digest == pinned || number != pinned_number,
        "What `extract` gives over the pinned inputs has changed: its digest is {digest}, the pin's {pinned}, and `EXTRACTOR` is still {number}. Where what it gives for some bytes changed, raise `EXTRACTOR` in `src/extract.rs`, then write the line that this test gives in place of `PINNED`. Where it gives the same and the digest moved with the toolchain, the random generator, the seal or the inputs, write `{line}` in place of `PINNED`, and say why in the change, for its reviewer to read."
    );
    assert_eq!(
        (number, digest.as_str()),
        PINNED,
        "`EXTRACTOR` is {number} and the pin was written at {pinned_number}: write `{line}` in place of `PINNED` in `src/extract.rs`."
    );
    assert!(
        lacking.is_empty(),
        "No input gives {lacking:?}: add a case that does."
    );
    assert!(
        astray.is_empty(),
        "These inputs at the bound, each as its index, the caps it is written for and the caps it holds, no longer stand at the bound: {astray:?}. Write each again at the levels that the bound now admits."
    );
}
