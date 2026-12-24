// SPDX-License-Identifier: MIT OR Apache-2.0
//! A contract made from its options as import-linter 2.15 makes it: its id, its name, its type and its fields, each field required, defaulted or left out as its class says, or why it is not judged, with the two options that 2.18 renamed read under either name and an option that its type does not read not judged (2.9 and section 3 of `docs/spec/compat.md`).

use std::collections::BTreeMap;

use crate::fields::{
    self, Alerting, Expression, Import, Layer, Refused, alerting, boolean, expression, import,
    items, text, whole,
};
use crate::modules::Scope;
use crate::options::{Declared, Raw};

/// How deep an acyclic siblings contract looks below its ancestors where
/// it says nothing, as import-linter's `DEFAULT_DEPTH`.
const DEPTH: i64 = 10;

/// The option of a contract's ignored imports, by its name before
/// import-linter 2.18 and its name since (2.9 of `docs/spec/compat.md`).
pub(crate) const IGNORED: (&str, &str) = ("ignore_imports", "ignored_imports");

/// The option of what is done where an ignored import matches none, by its
/// name before import-linter 2.18 and its name since.
pub(crate) const UNMATCHED: (&str, &str) = (
    "unmatched_ignore_imports_alerting",
    "unmatched_ignored_imports_alerting",
);

/// The options that every type reads, each under each of its names.
const EVERY: [&str; 8] = [
    "id",
    "name",
    "type",
    "broken_contract_guidance",
    IGNORED.0,
    IGNORED.1,
    UNMATCHED.0,
    UNMATCHED.1,
];

/// The options that a `forbidden` contract reads beside [`EVERY`].
const FORBIDDEN: [&str; 4] = [
    "source_modules",
    "forbidden_modules",
    "allow_indirect_imports",
    "as_packages",
];

/// The same of a `layers` contract.
const LAYERS: [&str; 4] = ["layers", "containers", "exhaustive", "exhaustive_ignores"];

/// The same of an `independence` contract.
const INDEPENDENCE: [&str; 1] = ["modules"];

/// The same of a `protected` contract.
const PROTECTED: [&str; 3] = ["protected_modules", "allowed_importers", "as_packages"];

/// The same of an `acyclic_siblings` contract.
const SIBLINGS: [&str; 3] = ["ancestors", "depth", "skip_descendants"];

/// A contract, made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Contract {
    /// Its id: the one that the file gives, or else the slug of its name.
    pub(crate) id: String,
    /// Its name, as written.
    pub(crate) name: String,
    /// Its type, as written.
    pub(crate) kind: String,
    /// What it says, or why it is not judged.
    pub(crate) form: Form,
}

/// What a contract says, by its type, or why it is not judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// A `forbidden` contract.
    Forbidden(Forbidden),
    /// A `layers` contract.
    Layers(Layers),
    /// An `independence` contract.
    Independence(Independence),
    /// A `protected` contract.
    Protected(Protected),
    /// An `acyclic_siblings` contract.
    Siblings(Siblings),
    /// A contract that is not judged, with why.
    NotJudged(String),
}

/// What each contract's ignored imports are, and what is done where one
/// matches no import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ignored {
    /// The ignored imports, each once, in order.
    pub(crate) imports: Vec<Import>,
    /// What is done where one matches no import.
    pub(crate) alerting: Alerting,
}

/// A `forbidden` contract's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Forbidden {
    /// The modules that may not import the others.
    pub(crate) sources: Vec<Expression>,
    /// The modules that they may not import.
    pub(crate) targets: Vec<Expression>,
    /// Whether an import through other modules is allowed.
    pub(crate) indirect: bool,
    /// Whether a module stands for its descendants too.
    pub(crate) scope: Scope,
    /// Its ignored imports.
    pub(crate) ignored: Ignored,
}

/// A `layers` contract's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Layers {
    /// The layers, the highest first.
    pub(crate) stack: Vec<Layer>,
    /// The packages that hold the layers, none where the layers are named
    /// whole.
    pub(crate) containers: Vec<Expression>,
    /// Whether every child of a container must be in a layer.
    pub(crate) exhaustive: bool,
    /// The last parts of children that need not be in a layer where it is
    /// exhaustive, each as written: its `exhaustive_ignores`.
    pub(crate) exhaustive_ignores: Vec<String>,
    /// Its ignored imports.
    pub(crate) ignored: Ignored,
}

/// An `independence` contract's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Independence {
    /// The modules that may not import each other.
    pub(crate) modules: Vec<Expression>,
    /// Its ignored imports.
    pub(crate) ignored: Ignored,
}

/// A `protected` contract's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Protected {
    /// The modules that only the allowed may import directly.
    pub(crate) modules: Vec<Expression>,
    /// The modules that may.
    pub(crate) allowed: Vec<Expression>,
    /// Whether a module stands for its descendants too.
    pub(crate) scope: Scope,
    /// Its ignored imports.
    pub(crate) ignored: Ignored,
}

/// An `acyclic_siblings` contract's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Siblings {
    /// The packages below which siblings are judged.
    pub(crate) ancestors: Vec<Expression>,
    /// How many levels below them.
    pub(crate) depth: usize,
    /// The packages whose descendants are not judged.
    pub(crate) skipped: Vec<Expression>,
    /// Its ignored imports.
    pub(crate) ignored: Ignored,
}

/// Whether a field must be given.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Need {
    /// It must.
    Required,
    /// It may be left out.
    Optional,
}

/// Whether a list keeps an item given twice.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Twice {
    /// Each item is kept once.
    Once,
    /// Each is kept as often as it is given.
    Kept,
}

/// The options of one contract, with the errors found so far by field.
struct Reading<'d> {
    /// The options.
    options: &'d BTreeMap<String, Raw>,
    /// Each field's error, by its name.
    errors: BTreeMap<String, Refused>,
}

impl Reading<'_> {
    /// Returns the name under which the contract gives an option that 2.18
    /// renamed, given by both its names: its name before 2.18 where the
    /// contract gives that, else its name since.
    fn named(&self, (before, since): (&'static str, &'static str)) -> &'static str {
        if self.options.contains_key(before) {
            before
        } else {
            since
        }
    }

    /// Returns the error of 2.18 for an option given under both its names,
    /// the option of the ignored imports first, which it raises before it
    /// reads any field.
    fn doubled(&self) -> Option<String> {
        [IGNORED, UNMATCHED]
            .into_iter()
            .find(|(before, since)| {
                self.options.contains_key(*before) && self.options.contains_key(*since)
            })
            .map(|(before, since)| {
                format!("{before}: Deprecated; it cannot be used together with '{since}'.")
            })
    }

    /// Returns the field `name` parsed by `parse`, or `default` where the
    /// contract leaves it out; a required field left out, or one refused,
    /// is noted and gives `default`.
    fn field<T>(
        &mut self,
        name: &str,
        need: Need,
        default: T,
        parse: impl FnOnce(&Raw) -> Result<T, Refused>,
    ) -> T {
        let Some(raw) = self.options.get(name) else {
            if need == Need::Required {
                self.errors
                    .insert(name.to_owned(), "This is a required field.".to_owned());
            }
            return default;
        };
        parse(raw).unwrap_or_else(|refused| {
            self.errors.insert(name.to_owned(), refused);
            default
        })
    }

    /// Returns the field `name`, a list of module expressions.
    fn expressions(&mut self, name: &str, need: Need, twice: Twice) -> Vec<Expression> {
        self.field(name, need, Vec::new(), |raw| {
            let mut parsed: Vec<Expression> = Vec::new();
            for item in items(raw) {
                let one = expression(&item)?;
                if twice == Twice::Kept || !parsed.contains(&one) {
                    parsed.push(one);
                }
            }
            Ok(parsed)
        })
    }

    /// Returns the field `as_packages`, true where it is left out.
    fn scope(&mut self) -> Scope {
        let whole = self.field("as_packages", Need::Optional, true, boolean);
        if whole { Scope::Package } else { Scope::Module }
    }

    /// Returns the ignored imports and their alert level, each under either
    /// of its names.
    fn ignored(&mut self) -> Ignored {
        let imports = self.named(IGNORED);
        let unmatched = self.named(UNMATCHED);
        let imports = self.field(imports, Need::Optional, Vec::new(), |raw| {
            let mut parsed: Vec<Import> = Vec::new();
            for item in items(raw) {
                let one = import(&item)?;
                if !parsed.contains(&one) {
                    parsed.push(one);
                }
            }
            Ok(parsed)
        });
        let alerting = self.field(unmatched, Need::Optional, Alerting::Error, alerting);
        Ignored { imports, alerting }
    }

    /// Returns `form`, or the contract not judged: where an option is given
    /// under both its names, with that error alone; where it gives an
    /// option that neither [`EVERY`] nor `own`, its type's, names, with
    /// each such option; or where a field was refused, with each refusal by
    /// its field's name.
    fn made(self, form: Form, own: &[&str]) -> Form {
        if let Some(doubled) = self.doubled() {
            return Form::NotJudged(format!("its options are invalid: {doubled}"));
        }
        let unknown: Vec<String> = self
            .options
            .keys()
            .filter(|key| !EVERY.contains(&key.as_str()) && !own.contains(&key.as_str()))
            .map(|key| format!("`{key}`"))
            .collect();
        if let [one] = unknown.as_slice() {
            return Form::NotJudged(format!(
                "it gives {one}, an option that the reading does not read"
            ));
        }
        if let Some((last, rest)) = unknown.split_last() {
            return Form::NotJudged(format!(
                "it gives {} and {last}, options that the reading does not read",
                rest.join(", ")
            ));
        }
        if self.errors.is_empty() {
            return form;
        }
        let why: Vec<String> = self
            .errors
            .iter()
            .map(|(field, refused)| format!("{field}: {refused}"))
            .collect();
        Form::NotJudged(format!("its options are invalid: {}", why.join("; ")))
    }

    /// Returns a `forbidden` contract.
    fn forbidden(mut self) -> Form {
        let sources = self.expressions("source_modules", Need::Required, Twice::Once);
        let targets = self.expressions("forbidden_modules", Need::Required, Twice::Once);
        let ignored = self.ignored();
        let indirect = self.field("allow_indirect_imports", Need::Optional, false, boolean);
        let scope = self.scope();
        self.made(
            Form::Forbidden(Forbidden {
                sources,
                targets,
                indirect,
                scope,
                ignored,
            }),
            &FORBIDDEN,
        )
    }

    /// Returns a `layers` contract; one that is exhaustive with no
    /// container is refused only where each of its fields reads, as
    /// import-linter validates it only then.
    fn layers(mut self) -> Form {
        let stack = self.field("layers", Need::Required, Vec::new(), |raw| {
            items(raw).iter().map(|item| fields::layer(item)).collect()
        });
        let containers = self.expressions("containers", Need::Optional, Twice::Kept);
        let ignored = self.ignored();
        let exhaustive = self.field("exhaustive", Need::Optional, false, boolean);
        let exhaustive_ignores =
            self.field("exhaustive_ignores", Need::Optional, Vec::new(), |raw| {
                Ok(items(raw))
            });
        if exhaustive && containers.is_empty() && self.errors.is_empty() {
            self.errors.insert(
                "exhaustive".to_owned(),
                "The exhaustive option is not supported for contracts without containers."
                    .to_owned(),
            );
        }
        self.made(
            Form::Layers(Layers {
                stack,
                containers,
                exhaustive,
                exhaustive_ignores,
                ignored,
            }),
            &LAYERS,
        )
    }

    /// Returns an `independence` contract.
    fn independence(mut self) -> Form {
        let modules = self.expressions("modules", Need::Required, Twice::Once);
        let ignored = self.ignored();
        self.made(
            Form::Independence(Independence { modules, ignored }),
            &INDEPENDENCE,
        )
    }

    /// Returns a `protected` contract.
    fn protected(mut self) -> Form {
        let modules = self.expressions("protected_modules", Need::Required, Twice::Kept);
        let allowed = self.expressions("allowed_importers", Need::Required, Twice::Kept);
        let ignored = self.ignored();
        let scope = self.scope();
        self.made(
            Form::Protected(Protected {
                modules,
                allowed,
                scope,
                ignored,
            }),
            &PROTECTED,
        )
    }

    /// Returns an `acyclic_siblings` contract.
    fn siblings(mut self) -> Form {
        let ancestors = self.expressions("ancestors", Need::Required, Twice::Once);
        let depth = self.field("depth", Need::Optional, DEPTH, |raw| whole(raw, 0));
        let skipped = self.expressions("skip_descendants", Need::Optional, Twice::Once);
        let ignored = self.ignored();
        self.made(
            Form::Siblings(Siblings {
                ancestors,
                depth: usize::try_from(depth).unwrap_or(usize::MAX),
                skipped,
                ignored,
            }),
            &SIBLINGS,
        )
    }
}

/// Returns the slug of `name`: its letters and digits in lower case, each
/// run of other characters one `-`, none at either end.
#[must_use]
pub fn slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

/// Returns the contract that `declared` makes, `custom` the types that
/// the session names beside import-linter's own.
#[must_use]
pub(crate) fn made(declared: &Declared, custom: &[String]) -> Contract {
    let options = &declared.options;
    let name = match options.get("name") {
        Some(Raw::One(name) | Raw::Number(name)) => name.clone(),
        Some(Raw::Many(lines)) => lines.join("\n"),
        Some(Raw::Neither) | None => String::new(),
    };
    let kind = options
        .get("type")
        .and_then(|raw| text(raw).ok())
        .unwrap_or_default();
    let id = declared.id.clone().unwrap_or_else(|| slug(&name));
    let reading = Reading {
        options,
        errors: BTreeMap::new(),
    };
    let form = if options.contains_key("name") {
        match kind.as_str() {
            "forbidden" => reading.forbidden(),
            "layers" => reading.layers(),
            "independence" => reading.independence(),
            "protected" => reading.protected(),
            "acyclic_siblings" => reading.siblings(),
            other if custom.iter().any(|held| held == other) => Form::NotJudged(format!(
                "its type `{other}` is a custom type, whose code is never run"
            )),
            "" => Form::NotJudged("it has no type".to_owned()),
            other => Form::NotJudged(format!(
                "its type `{other}` is one that the reading does not read"
            )),
        }
    } else {
        Form::NotJudged("it has no name".to_owned())
    };
    Contract {
        id,
        name,
        kind,
        form,
    }
}
