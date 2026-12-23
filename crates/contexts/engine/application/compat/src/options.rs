// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract file's options as import-linter reads them before any contract is made: the session's, and each contract's, each value one text or a list of texts (2.4 to 2.9 of `docs/spec/compat.md`).

use std::collections::BTreeMap;

use graph::Point;
use ports::{Tool, Value};

use crate::fields::boolean;
use crate::ini::{Ini, Unread, strip};

/// The section of an INI file that holds the session's options, and whose
/// name, followed by `:`, starts each contract's section.
const SECTION: &str = "importlinter";

/// The session's options that are booleans.
const BOOLEANS: [&str; 2] = ["include_external_packages", "exclude_type_checking_imports"];

/// Why a file that holds no contract is refused.
const NO_CONTRACT: &str = "the file holds no contract";

/// Why a TOML file whose `contracts` is no array of tables is refused.
const NO_TABLES: &str = "the file holds no contract: its `contracts` is no array of tables";

/// One option's value as import-linter reads it: one text, or a list of
/// texts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Raw {
    /// One text.
    One(String),
    /// A list of texts, in their order.
    Many(Vec<String>),
    /// A number, a date or a time of a TOML file, a whole number in base
    /// ten and any other as the file writes it: one text, save to a field of
    /// a whole number, which reads it as Python's `int` reads the value that
    /// `tomllib` gives.
    Number(String),
    /// A value that is neither, as a table within a contract's table: no
    /// option reads it.
    Neither,
}

/// One contract's options, by their keys, with its id where the file
/// gives one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Declared {
    /// The id that the file gives the contract: an INI section's last part
    /// after `:`, or an `id` key; none where a TOML table has no `id`.
    pub(crate) id: Option<String>,
    /// Its options, by their keys.
    pub(crate) options: BTreeMap<String, Raw>,
}

/// A contract file's options: the session's, and each contract's in the
/// order written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The session's options, by their keys.
    pub(crate) session: BTreeMap<String, Raw>,
    /// Each contract's options, in the order written.
    pub(crate) contracts: Vec<Declared>,
}

impl Raw {
    /// Returns the value as import-linter's INI reader gives it: a text
    /// that holds a line break is its lines, from the text without the
    /// white space at either end, and any other text is itself.
    fn of_ini(value: &str) -> Self {
        if value.contains('\n') {
            Self::Many(strip(value).split('\n').map(str::to_owned).collect())
        } else {
            Self::One(value.to_owned())
        }
    }

    /// Returns the value as import-linter's TOML reader gives it: a
    /// boolean as Python writes it, `True` or `False`, a list as a list of
    /// texts, and anything else as the port gives it.
    fn of_toml(value: &Value) -> Self {
        match value {
            Value::List(items) => Self::Many(items.iter().filter_map(Self::text).collect()),
            Value::Table(_) => Self::Neither,
            Value::Written(written) => Self::Number(written.clone()),
            Value::Text(_) | Value::Boolean(_) => {
                Self::text(value).map_or(Self::Neither, Self::One)
            }
        }
    }

    /// Returns one value of a TOML file as a text, where it is not a
    /// table or a list.
    fn text(value: &Value) -> Option<String> {
        match value {
            Value::Text(text) | Value::Written(text) => Some(text.clone()),
            Value::Boolean(true) => Some("True".to_owned()),
            Value::Boolean(false) => Some("False".to_owned()),
            Value::List(_) | Value::Table(_) => None,
        }
    }
}

impl Options {
    /// Returns the options of an INI file, as import-linter reads
    /// `setup.cfg` or `.importlinter`: none where it has no section
    /// `importlinter`; else that section's keys as the session's, and each
    /// section whose name starts with `importlinter:` as a contract, its
    /// id the last part of its name after `:` unless it gives an `id` key.
    ///
    /// # Errors
    ///
    /// Returns [`Unread`] where Python's `configparser` refuses the file,
    /// or a `%` of a section that import-linter reads.
    pub(crate) fn of_ini(ini: &Ini) -> Result<Option<Self>, Unread> {
        let Some(session) = ini.section(SECTION)? else {
            return Ok(None);
        };
        let session = session
            .into_iter()
            .map(|(key, value)| (key, Raw::of_ini(&value)))
            .collect();
        let prefix = format!("{SECTION}:");
        let mut contracts = Vec::new();
        for name in ini.sections().filter(|name| name.starts_with(&prefix)) {
            let keys = ini.section(name)?.unwrap_or_default();
            let mut options: BTreeMap<String, Raw> = BTreeMap::new();
            options.insert(
                "id".to_owned(),
                Raw::One(name.rsplit(':').next().unwrap_or_default().to_owned()),
            );
            options.extend(
                keys.into_iter()
                    .map(|(key, value)| (key, Raw::of_ini(&value))),
            );
            let id = match options.get("id") {
                Some(Raw::One(id) | Raw::Number(id)) => Some(id.clone()),
                Some(Raw::Many(_) | Raw::Neither) | None => None,
            };
            contracts.push(Declared { id, options });
        }
        Ok(Some(Self { session, contracts }))
    }

    /// Returns the options of a TOML file's table of import-linter's
    /// options, as import-linter reads it: none where it is empty; else its
    /// keys but `contracts` as the session's, and each table of `contracts`
    /// as a contract, its id its `id` key where it has one.
    ///
    /// # Errors
    ///
    /// As 2.18 refuses it, where `contracts` is no array of tables.
    pub(crate) fn of_toml(tool: &Tool) -> Result<Option<Self>, String> {
        if tool.is_empty() {
            return Ok(None);
        }
        let session = tool
            .iter()
            .filter(|(key, _)| key.as_str() != "contracts")
            .map(|(key, value)| (key.clone(), Raw::of_toml(value)))
            .collect();
        let tables = match tool.get("contracts") {
            Some(Value::List(tables)) => tables.as_slice(),
            None => &[],
            Some(Value::Text(_) | Value::Boolean(_) | Value::Written(_) | Value::Table(_)) => {
                return Err(NO_TABLES.to_owned());
            }
        };
        let mut contracts = Vec::new();
        for table in tables {
            let Value::Table(keys) = table else {
                return Err(NO_TABLES.to_owned());
            };
            let options: BTreeMap<String, Raw> = keys
                .iter()
                .map(|(key, value)| (key.clone(), Raw::of_toml(value)))
                .collect();
            let id = match options.get("id") {
                Some(Raw::One(id) | Raw::Number(id)) => Some(id.clone()),
                Some(Raw::Many(_) | Raw::Neither) | None => None,
            };
            contracts.push(Declared { id, options });
        }
        Ok(Some(Self { session, contracts }))
    }

    /// Returns these options where import-linter 2.18 reads them: each of
    /// the session's booleans one text, `true` or `false` in any case, and
    /// one contract at least.
    ///
    /// # Errors
    ///
    /// Each in 2.18's words where it has them: a boolean that does not
    /// read, as `Invalid 'include_external_packages': Could not parse a
    /// boolean from 'yes'.`; and a file that holds no contract.
    pub(crate) fn checked(self) -> Result<Self, String> {
        for key in BOOLEANS {
            if let Some(raw) = self.session.get(key) {
                boolean(raw).map_err(|refused| format!("Invalid '{key}': {refused}"))?;
            }
        }
        if self.contracts.is_empty() {
            return Err(NO_CONTRACT.to_owned());
        }
        Ok(self)
    }

    /// Returns the root packages that the session names, as import-linter
    /// 2.15 hands them to grimp: `root_packages`, a list as it is, an empty
    /// line within it an empty name, or a text one name for each of its
    /// characters, as Python iterates a text; else `root_package`, one
    /// name.
    #[must_use]
    pub(crate) fn roots(&self) -> Vec<String> {
        match self.session.get("root_packages") {
            Some(Raw::Many(many)) => many.clone(),
            Some(Raw::One(one) | Raw::Number(one)) => one.chars().map(String::from).collect(),
            Some(Raw::Neither) => Vec::new(),
            None => match self.session.get("root_package") {
                Some(Raw::One(one) | Raw::Number(one)) => vec![one.clone()],
                Some(Raw::Many(many)) => many.clone(),
                Some(Raw::Neither) | None => Vec::new(),
            },
        }
    }

    /// Returns whether the session's option `key` is `true` in any case, as
    /// import-linter 2.18 reads `include_external_packages` and
    /// `exclude_type_checking_imports`.
    #[must_use]
    pub(crate) fn says(&self, key: &str) -> bool {
        self.session
            .get(key)
            .is_some_and(|raw| boolean(raw) == Ok(true))
    }

    /// Returns the point up to which the session follows imports: every
    /// import that a statement names, or, where
    /// `exclude_type_checking_imports` leaves them out, none that only a type
    /// checker reads.
    #[must_use]
    pub(crate) fn point(&self) -> Point {
        if self.says("exclude_type_checking_imports") {
            Point::Loaded
        } else {
            Point::Mentioned
        }
    }

    /// Returns the custom contract types that the session names, by the
    /// name that each gives its type: the part of `name: module.Class`
    /// before `:`.
    #[must_use]
    pub(crate) fn custom(&self) -> Vec<String> {
        let listed = match self.session.get("contract_types") {
            Some(Raw::One(one) | Raw::Number(one)) => vec![one.clone()],
            Some(Raw::Many(many)) => many.clone(),
            Some(Raw::Neither) | None => Vec::new(),
        };
        listed
            .iter()
            .filter_map(|typed| typed.split(':').next())
            .map(|name| strip(name).to_owned())
            .filter(|name| !name.is_empty())
            .collect()
    }
}
