// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two published schemas of a rule file beside the program, on the text that a person writes: each file that a page or a case of the specification shows, each that the program writes, the places where the two part, and the versions of the format.

use std::path::Path;

use formats::{CONFIGURATION_SCHEMA, LOCAL_FILE_SCHEMA, Outcome};
use jsonschema::Validator;
use serde_json::{Value, json};
use toml::de::{DeTable, DeValue};

use super::super::asked;
use super::{PAGE, Room};
use crate::lines::committed;
use crate::profile::{fresh, placed};
use crate::stated::block;

/// The repository's first page.
const README: &str = include_str!("../../../../../../../README.md");

/// The page for a user of import-linter.
const FROM: &str = include_str!("../../../../../../../docs/from-import-linter.md");

/// Why a test's own reading of a file failed.
type Failed = Box<dyn std::error::Error>;

/// Returns `value`, as a reader of TOML into JSON's values reads it: a date as its text, since JSON has none.
fn json(value: &DeValue<'_>) -> Result<Value, Failed> {
    Ok(match value {
        DeValue::String(text) => json!(text),
        DeValue::Integer(number) => {
            let whole = i128::from_str_radix(number.as_str(), number.radix())?;
            match i64::try_from(whole) {
                Ok(whole) => json!(whole),
                Err(_) => json!(u64::try_from(whole)?),
            }
        }
        DeValue::Float(number) => json!(number.as_str().parse::<f64>()?),
        DeValue::Boolean(flag) => json!(flag),
        DeValue::Datetime(when) => json!(when.to_string()),
        DeValue::Array(items) => {
            let items = items.iter().map(|item| json(item.get_ref()));
            Value::Array(items.collect::<Result<_, _>>()?)
        }
        DeValue::Table(held) => table(held)?,
    })
}

/// Returns `held` as an object of JSON.
fn table(held: &DeTable<'_>) -> Result<Value, Failed> {
    let entries = held
        .iter()
        .map(|(key, value)| Ok((key.get_ref().to_string(), json(value.get_ref())?)));
    Ok(Value::Object(entries.collect::<Result<_, Failed>>()?))
}

/// Returns `text`, a TOML file, as an object of JSON.
fn toml(text: &str) -> Result<Value, Failed> {
    let read = DeTable::parse(text).map_err(|error| error.to_string())?;
    table(read.get_ref())
}

/// The validators of the two schemas: the configuration's, and a local file's.
struct Schemas {
    /// The configuration's.
    root: Validator,
    /// A local file's.
    local: Validator,
}

impl Schemas {
    /// Returns those of the committed schemas.
    fn new() -> Result<Self, Failed> {
        let of = |schema: &str| -> Result<Validator, Failed> {
            let schema: Value = serde_json::from_str(schema)?;
            Ok(jsonschema::validator_for(&schema).map_err(|error| error.to_string())?)
        };
        Ok(Self {
            root: of(CONFIGURATION_SCHEMA)?,
            local: of(LOCAL_FILE_SCHEMA)?,
        })
    }

    /// Returns whether `text`, the rule file at `path`, meets the schema of its place: a local file's beneath the top, else the configuration's, which a `pyproject.toml` holds at `tool.ordy`.
    fn meets(&self, (path, text): (&str, &str)) -> Result<bool, Failed> {
        let read = toml(text)?;
        Ok(if path.contains('/') {
            self.local.is_valid(&read)
        } else if path == "pyproject.toml" {
            self.root
                .is_valid(read.pointer("/tool/ordy").ok_or("no `[tool.ordy]`")?)
        } else {
            self.root.is_valid(&read)
        })
    }
}

/// Returns what the program prints of a check of `room` with `text` as the rule file at `path`, which no other stands beside.
fn printed(room: &Room, (path, text): (&str, &str)) -> Result<formats::Output, Failed> {
    placed(&room.folder, path, text)?;
    let printed = asked(&room.folder, &room.home, &["check", "--base", "HEAD"])?;
    std::fs::remove_file(room.folder.join(path))?;
    let line = String::from_utf8(printed.stdout)?;
    Ok(formats::Output::read(&line).map_err(|error| format!("{error:?}"))?)
}

/// Returns why the program refuses a check of `room` with `text` as the rule file at `path`: the refusal's own name, and the key or the words that it gives; none where it reads the file.
fn refused(room: &Room, file: (&str, &str)) -> Result<Option<(String, String)>, Failed> {
    let output = printed(room, file)?;
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        return Ok(None);
    };
    let said = |name: &str| Some(refusal.details().get(name)?.as_str()?.to_owned());
    let about = said("key").or_else(|| said("why")).unwrap_or_default();
    Ok(Some((refusal.reason().to_owned(), about)))
}

/// A rule file that a page shows: the page, the file's path and its text.
type Shown = (String, String, String);

/// Puts in `found` each rule file that `value`, a layer of the case `case`, gives a tree: an `ordy.toml`, and a `pyproject.toml` with a `[tool.ordy]`.
fn files(case: &str, value: &Value, found: &mut Vec<Shown>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| files(case, item, found)),
        Value::Object(held) => {
            for (key, value) in held {
                let text = value.as_str().unwrap_or_default();
                let rules = key.ends_with("ordy.toml") && !text.is_empty();
                if rules || (key == "pyproject.toml" && text.contains("tool.ordy")) {
                    found.push((case.to_owned(), key.clone(), text.to_owned()));
                }
                files(case, value, found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Returns each rule file of the second layers of `docs/spec/cases/`, the case named by its number, as `u01`.
fn cases() -> Result<Vec<Shown>, Failed> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/spec/cases");
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        pages.push(entry?.path());
    }
    pages.sort();
    let mut found = Vec::new();
    for page in pages {
        let layer = block(&std::fs::read_to_string(&page)?, "toml layer-2");
        let name = page.file_name().unwrap_or_default().to_string_lossy();
        files(name.get(..3).unwrap_or(&name), &toml(&layer)?, &mut found);
    }
    Ok(found)
}

/// Returns the rule file that `text`, the page `page`, shows in the block that `opening` opens, as a file at `path`.
fn example((page, text, opening): (&str, &str, &str), path: &str) -> Shown {
    let shown = text
        .split_once(opening)
        .and_then(|(_, rest)| rest.split_once("```"));
    let shown = shown.map_or_default(|(shown, _)| shown);
    (page.to_owned(), path.to_owned(), shown.to_owned())
}

/// Each rule file that a page shows, and each that a case of the specification gives a tree, meets its schema where the program reads it, and does not where the program refuses it.
///
/// Scenario: the examples of `docs/spec/documents.md`, of `README.md`, of `docs/from-import-linter.md` and of `docs/writing-rules.md`, and every `ordy.toml` and `[tool.ordy]` of the second layers of the cases, are each judged by the schema of the file's place, and then stand alone in a repository that the program checks.
///
/// Expected behavior:
/// - the program refuses two alone, those of the cases U8 and U9, whose `[[bound]]` a later version reads, and they do not meet the schema;
/// - it reads every other, and each meets it;
/// - of the pages, `documents.md` alone states a `format_version`, so that the release that `README.md` installs, which reads version 0 and not 1, reads its example too.
#[test]
fn each_rule_file_that_the_pages_show_meets_its_schema_where_the_program_reads_it() {
    let fence = "```toml\n";
    let whole = format!("A configuration:\n\n{fence}");
    let beside = format!("beside the rule that it declares:\n\n{fence}");
    let mut shown = vec![
        example(("documents.md", PAGE, &whole), "ordy.toml"),
        example(("documents.md", PAGE, &beside), "shop/ordy.toml"),
        example(("README.md", README, fence), "ordy.toml"),
        example(("from-import-linter.md", FROM, fence), "ordy.toml"),
    ];
    assert!(shown.iter().all(|(_, _, text)| !text.is_empty()));
    let versioned = shown
        .iter()
        .filter(|(_, _, text)| text.contains("format_version"));
    let versioned: Vec<&str> = versioned.map(|(page, _, _)| page.as_str()).collect();
    assert_eq!(versioned, ["documents.md"]);
    shown.extend(crate::checked::written::rule_files());
    shown.extend(cases().unwrap());
    let room = Room::changed("schema-shown", &[("shop/a.py", "")]).unwrap();
    let schemas = Schemas::new().unwrap();

    let mut later = Vec::new();
    for (from, path, text) in &shown {
        let file = (path.as_str(), text.as_str());
        let refused = refused(&room, file).unwrap();
        assert_eq!(
            schemas.meets(file).unwrap(),
            refused.is_none(),
            "{from} {refused:?}"
        );
        later.extend(refused.map(|(reason, key)| format!("{from} {reason} {key}")));
    }

    assert!(shown.len() > 10, "{}", shown.len());
    assert_eq!(later, ["u08 unknown_key bound", "u09 unknown_key bound"]);
}

/// import-linter's contracts of a shop of two layers: an independence, a forbidden and a layers contract, with an import ignored.
const CONTRACTS: &str = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:one]\nname = The domain loads no client\ntype = forbidden\nsource_modules = shop.domain\nforbidden_modules = shop.web\nignore_imports = shop.domain.order -> shop.web.page\n\n[importlinter:contract:two]\nname = The shop's layers\ntype = layers\nlayers =\n    shop.web\n    shop.domain\n";

/// Each rule file that the program writes meets its schema.
///
/// Scenario: a repository whose `.importlinter` holds [`CONTRACTS`] is asked `ordy rules migrate`, and one with the same code and no contract `ordy init`; each `ordy.toml` that stands then, at the top or beneath it, is judged by the schema of its place.
///
/// Expected behavior:
/// - both answer, and write a file at the top, and the migration one beside the domain too, whose rules speak for that folder;
/// - each file meets its schema.
#[test]
fn each_rule_file_that_the_program_writes_meets_its_schema() {
    let (folder, home) = fresh("schema-written").unwrap();
    let code = |path: &'static str, text: &'static str| {
        [
            ("shop/__init__.py", ""),
            ("shop/domain/__init__.py", ""),
            ("shop/web/__init__.py", ""),
            ("shop/domain/order.py", "import shop.web.page\n"),
            ("shop/web/page.py", ""),
            (path, text),
        ]
    };
    let rooms = [
        (
            "migrated",
            code(".importlinter", CONTRACTS),
            vec!["rules", "migrate"],
        ),
        ("drafted", code("README.md", ""), vec!["init"]),
    ];
    let schemas = Schemas::new().unwrap();

    let mut written = Vec::new();
    for (name, files, words) in rooms {
        let room = folder.join(name);
        assert!(committed(&room, &home, &files).unwrap());
        let printed = asked(&room, &home, &words).unwrap();
        assert_eq!(printed.status.code(), Some(0), "{printed:?}");
        for path in ["ordy.toml", "shop/ordy.toml", "shop/domain/ordy.toml"] {
            if let Ok(text) = std::fs::read_to_string(room.join(path)) {
                assert!(
                    schemas.meets((path, &text)).unwrap(),
                    "{name} {path}\n{text}"
                );
                written.push(format!("{name} {path}"));
            }
        }
    }

    assert_eq!(
        written,
        [
            "migrated ordy.toml",
            "migrated shop/domain/ordy.toml",
            "drafted ordy.toml"
        ]
    );
}

/// A rule file of version 0, one of version 1 and one that states no version say the same, at the top and beneath it, and a file of another version is refused, with its own and the two that are read.
///
/// Scenario: the rule that `shop/a.py` loads no `shop/b.py`, which it does, stands in an `ordy.toml` at the top with no `format_version` and with each of 0, 1 and 2, and then so in an `shop/ordy.toml`, the same room checked under each.
///
/// Expected behavior:
/// - the check prints one line under the first three, at the top and beneath it, the file's own line numbers apart, and each file meets its schema;
/// - version 2 is refused `invalid_configuration` in both places, in words that hold `2`, `1` and `0`, and the file does not meet its schema.
#[test]
fn a_rule_file_of_version_0_and_of_none_is_read_as_one_of_version_1() {
    let files = [("shop/a.py", "import shop.b\n"), ("shop/b.py", "")];
    let room = Room::changed("schema-versions", &files).unwrap();
    let schemas = Schemas::new().unwrap();

    for path in ["ordy.toml", "shop/ordy.toml"] {
        let sets = if path.contains('/') { "" } else { "shop/" };
        let of = |version: &str| {
            format!(
                "{version}\n[[forbid]]\nid = \"one\"\nfrom = \"{sets}a.py\"\nto = \"{sets}b.py\"\n"
            )
        };
        let read = ["", "format_version = 0", "format_version = 1"].map(of);
        let said = read
            .each_ref()
            .map(|text| printed(&room, (path, text)).unwrap().line());
        let next = of("format_version = 2");
        let (reason, why) = refused(&room, (path, &next)).unwrap().unwrap();

        assert!(said[0].contains("\"ok\":true"), "{}", said[0]);
        assert_eq!((&said[1], &said[2]), (&said[0], &said[0]));
        assert!(read.iter().all(|text| schemas.meets((path, text)).unwrap()));
        assert_eq!(reason, "invalid_configuration");
        assert!(
            why.contains("`format_version = 2`") && why.contains("reads `1`, and `0`"),
            "{why}"
        );
        assert!(!schemas.meets((path, &next)).unwrap());
    }
}

/// Where JSON does not write a value as TOML does, a file that the program refuses may meet its schema, as section 10 of `docs/spec/documents.md` lists.
///
/// Scenario: a configuration states its version as `1.0`; a `[templates.<name>]`'s limit as a whole number past 64 bits; and a forbid's `why` as a date with no quotes. Each is judged as a reader of TOML into JSON's values gives it, a date as its text, and checked by the program.
///
/// Expected behavior:
/// - each meets the schema, and the program refuses each `invalid_configuration`, at the key;
/// - a whole number of `impact` in another base than ten, an `up` of `0x1`, `0o1` or `0b1` or a `ceiling` of `0x0`, meets the schema and is read, as one of any other table is.
#[test]
fn a_value_that_json_does_not_write_as_toml_does_is_where_a_schema_and_the_program_part() {
    let room = Room::changed("schema-parted", &[("shop/a.py", "")]).unwrap();
    let schemas = Schemas::new().unwrap();
    let up = |up: &str| {
        format!(
            "[[impact.stands_for]]\nchange = \"docs\"\nas = \"folder\"\nup = {up}\nwhy = \"Pages.\"\n"
        )
    };
    let parted = [
        ("format_version = 1.0\n".to_owned(), "`format_version` is a float"),
        (
            "[[units]]\nmatch = \"shop\"\ntemplate = \"one\"\n[templates.one]\nexceptions.reads = 9223372036854775808\n"
                .to_owned(),
            "an integer of more than 64 bits",
        ),
        (
            "[[forbid]]\nid = \"one\"\nfrom = \"shop\"\nto = \"web\"\nwhy = 2026-01-01\n".to_owned(),
            "`forbid[1].why` is a date",
        ),
    ];

    for (text, words) in parted {
        let file = ("ordy.toml", text.as_str());
        let (reason, why) = refused(&room, file).unwrap().unwrap();
        assert_eq!(reason, "invalid_configuration", "{text}");
        assert!(why.contains(words), "{text}{why}");
        assert!(schemas.meets(file).unwrap(), "{text}");
    }
    let based = ["1", "0x1", "0o1", "0b1"].map(up);
    let ceiling = "[impact]\nceiling = 0x0\n".to_owned();
    for text in based.iter().chain([&ceiling]) {
        let file = ("ordy.toml", text.as_str());
        assert_eq!(refused(&room, file).unwrap(), None, "{text}");
        assert!(schemas.meets(file).unwrap(), "{text}");
    }
}
