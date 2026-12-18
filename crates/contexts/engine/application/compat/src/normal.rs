// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract file in its normal form, which two files that say the same thing share: each contract as import-linter makes it, by its id spelled as a native id is, its type and its fields, each field read as its field class reads it with its default made explicit, the lists that import-linter reads as sets as sets, and `layers` as an ordered list of sets; with the session's options, and no name and no comment (`docs/spec/migrate.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::contract::{Contract, Form, Ignored, made};
use crate::fields::{Alerting, Expression, Layer};
use crate::given::Given;
use crate::modules::Scope;

/// A contract file in its normal form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Normalized {
    /// The session's options that a reading turns on: `root_packages`, a
    /// set, `include_external_packages` and `exclude_type_checking_imports`.
    pub session: BTreeMap<String, Vec<String>>,
    /// Each contract, in the order of the file.
    pub contracts: Vec<Normal>,
}

/// One contract in its normal form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Normal {
    /// Its id: the one that the file gives, or else the slug of its name,
    /// spelled as a native id is.
    pub id: String,
    /// Its type, as written.
    pub kind: String,
    /// Each field by its key, its value one text or the items of a list,
    /// those of a set in their order; of a contract that is not judged,
    /// `not judged` alone, with why.
    pub fields: BTreeMap<String, Vec<String>>,
}

/// Returns the texts of `expressions`, as a set.
fn set(expressions: &[Expression]) -> Vec<String> {
    let texts: BTreeSet<&str> = expressions.iter().map(|one| one.0.as_str()).collect();
    texts.into_iter().map(str::to_owned).collect()
}

/// Returns `held` as import-linter writes a boolean.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "`held` is the value of a field that the normal form writes, and chooses no behaviour of the function"
)]
fn boolean(held: bool) -> Vec<String> {
    vec![if held { "True" } else { "False" }.to_owned()]
}

/// Returns `scope` as the field `as_packages`.
fn packages(scope: Scope) -> Vec<String> {
    boolean(match scope {
        Scope::Package => true,
        Scope::Module => false,
    })
}

/// Returns `layer` as one text: its elements in their order of names, each
/// optional one in parentheses, joined as the layer joins them.
fn layer(layer: &Layer) -> String {
    let tails: BTreeSet<String> = layer
        .tails
        .iter()
        .map(|tail| {
            if tail.optional {
                format!("({})", tail.name)
            } else {
                tail.name.clone()
            }
        })
        .collect();
    let joined: Vec<String> = tails.into_iter().collect();
    joined.join(if layer.independent { " | " } else { " : " })
}

/// Adds to `fields` the ignored imports of `ignored`, as a set, and what is
/// done where one matches no import.
fn ignores(fields: &mut BTreeMap<String, Vec<String>>, ignored: &Ignored) {
    let imports: BTreeSet<String> = ignored
        .imports
        .iter()
        .map(|import| format!("{} -> {}", import.importer.0, import.imported.0))
        .collect();
    fields.insert("ignore_imports".to_owned(), imports.into_iter().collect());
    let alerting = match ignored.alerting {
        Alerting::Error => "error",
        Alerting::Warn => "warn",
        Alerting::Silent => "none",
    };
    fields.insert(
        "unmatched_ignore_imports_alerting".to_owned(),
        vec![alerting.to_owned()],
    );
}

/// Returns the fields of `contract`, in their normal form.
fn fields(contract: &Contract) -> BTreeMap<String, Vec<String>> {
    let mut fields = BTreeMap::new();
    let mut put = |key: &str, value: Vec<String>| fields.insert(key.to_owned(), value);
    let ignored = match &contract.form {
        Form::Forbidden(form) => {
            put("source_modules", set(&form.sources));
            put("forbidden_modules", set(&form.targets));
            put("allow_indirect_imports", boolean(form.indirect));
            put("as_packages", packages(form.scope));
            &form.ignored
        }
        Form::Layers(form) => {
            put("layers", form.stack.iter().map(layer).collect());
            put("containers", set(&form.containers));
            put("exhaustive", boolean(form.exhaustive));
            let ignores: BTreeSet<String> = form.exhaustive_ignores.iter().cloned().collect();
            put("exhaustive_ignores", ignores.into_iter().collect());
            &form.ignored
        }
        Form::Independence(form) => {
            put("modules", set(&form.modules));
            &form.ignored
        }
        Form::Protected(form) => {
            put("protected_modules", set(&form.modules));
            put("allowed_importers", set(&form.allowed));
            put("as_packages", packages(form.scope));
            &form.ignored
        }
        Form::Siblings(form) => {
            put("ancestors", set(&form.ancestors));
            put("depth", vec![form.depth.to_string()]);
            put("skip_descendants", set(&form.skipped));
            &form.ignored
        }
        Form::NotJudged(why) => {
            put("not judged", vec![why.clone()]);
            return fields;
        }
    };
    ignores(&mut fields, ignored);
    fields
}

/// Returns `given` in its normal form.
///
/// # Errors
///
/// Why the file does not read, or holds no options of import-linter's.
pub fn normalized(given: &Given) -> Result<Normalized, String> {
    let options = crate::given::options(given)?
        .ok_or_else(|| "the file holds no section of import-linter's".to_owned())?;
    let roots: BTreeSet<String> = options.roots().into_iter().collect();
    let mut session = BTreeMap::new();
    session.insert("root_packages".to_owned(), roots.into_iter().collect());
    for key in ["include_external_packages", "exclude_type_checking_imports"] {
        session.insert(key.to_owned(), boolean(options.says(key)));
    }
    let custom = options.custom();
    let contracts = options
        .contracts
        .iter()
        .map(|declared| {
            let contract = made(declared, &custom);
            Normal {
                fields: fields(&contract),
                id: crate::migrate::spelled(&contract.id),
                kind: contract.kind,
            }
        })
        .collect();
    Ok(Normalized { session, contracts })
}
